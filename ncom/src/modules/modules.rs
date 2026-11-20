use crate::core::core::ExecuteContext;
use crate::core::registry::ModuleRegistry;
use crate::core::traits::Module;

use tokio::net::TcpStream;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use std::io::{self, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;

pub struct PortScanner;

#[async_trait::async_trait]
impl Module for PortScanner {
    fn name(&self) -> &'static str {
        "pscanner"
    }

    async fn run(&self, context: ExecuteContext) -> Result<(), String> {
        let max_workers: usize = context.meta.get("max_workers")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(1000);
        

        let semaphore: Arc<Semaphore> = Arc::new(Semaphore::new(max_workers));

        let mut results: JoinSet<Option<u16>> = JoinSet::new();
        let target: &str = &context.target;
        
        let ip: IpAddr = IpAddr::V4(target.parse::<Ipv4Addr>().unwrap());

        for port in 1..65535 {
            let permit = semaphore.clone().acquire_owned().await.unwrap();
            let addr: SocketAddr = SocketAddr::new(ip, port);

            results.spawn(async move {
                let _permit: tokio::sync::OwnedSemaphorePermit = permit;


                if let Ok(_) = TcpStream::connect(addr).await {
                    return Some(port);
                }
                None

            });

            while let Some(res) = results.try_join_next() {
                if let Ok(Some(p)) = res {
                    println!("\r\x1b[2K[ + ] {}/tcp open", p);
                    
                    io::stdout().flush().unwrap();
                }
            }
            print!("\r\x1b[2K[ INFO ] Progress :: {}/65535", port);
        }

        Ok(())

    }
}

fn create_portscanner() -> Box<dyn Module> {
    Box::new(PortScanner)
}


inventory::submit! {ModuleRegistry {
    name: "pscanner",
    create: create_portscanner
}}