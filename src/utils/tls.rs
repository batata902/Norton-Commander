use std::sync::Arc;
use std::net::SocketAddr;
use tokio::net::{TcpStream, lookup_host};
use tokio_rustls::{client::{TlsConnector, TlsStream}, rustls::{RootCertStore, crypto::{CryptoProvider, aws_lc_rs}, pki_types::ServerName}};
use tokio_rustls::rustls::ClientConfig;

pub fn get_tls_connector() -> Result<TlsConnector, Box<dyn std::error::Error>> {
    let mut roots: RootCertStore = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());

    let provider: Arc<CryptoProvider> = Arc::new(aws_lc_rs::default_provider());

    let config: ClientConfig = ClientConfig::builder_with_provider(provider)
    .with_safe_default_protocol_versions()?
    .with_root_certificates(roots)
    .with_no_client_auth();

    Ok(TlsConnector::from(Arc::new(config)))
}

pub async fn lookup(host: &str) -> Result<SocketAddr, Box<dyn std::error::Error>> {
    let addresses: Vec<_> = lookup_host(host).await?.collect();
    
    let addr: &std::net::SocketAddr = addresses.first().ok_or_else(|| {
        Box::new(
            std::io::Error::new(
                std::io::ErrorKind::NotFound, 
                "Address Lookup Failed"
            )
        )
    })?;

    Ok(addr.to_owned())
}

pub async fn connect_tls(host: &str, port: usize) -> Result<TlsStream<TcpStream>, Box<dyn std::error::Error>> {
    /* Connect over a TLS layer (for HTTPS connections) */
    let addr: SocketAddr = lookup(host).await?;

    let tcp: TcpStream = TcpStream::connect(format!("{}{}", addr, port)).await?;

    let connector: TlsConnector = get_tls_connector()?;

    let domain: ServerName<'_> = ServerName::try_from(host.to_owned())?;

    match connector.connect(domain, tcp).await {
        Ok(tls_stream) => Ok(tls_stream),
        Err(e) => Err(Box::new(e))
    }

}

pub async fn connect(host: &str, port: usize) -> Result<TcpStream, Box<dyn std::error::Error>> {
    /* Connects without TLS layer */
    let addr: SocketAddr = lookup(host).await?;

    let stream: TcpStream = TcpStream::connect(format!("{}:{}", addr, port)).await?;

    Ok(stream)
}