use reqwest::header::{HeaderMap, HeaderName, HeaderValue};

pub struct Config {

}

pub struct HTTPRequest {
    pub url: &'static str,
    pub method: &'static str,
    pub headers: HeaderMap,
    pub body: &'static str,
}

async fn parse_header(k: &str, v: &str) -> Result<(HeaderName, HeaderValue), Box<dyn std::error::Error>> {
    let name: HeaderName = HeaderName::from_bytes(k.trim().as_bytes())?;

    let value: HeaderValue = HeaderValue::from_bytes(v.trim().as_bytes())?;

    Ok((name, value))
}

async fn parse_headers(headers: &Vec<String>) -> HeaderMap {
    let mut _headers: HeaderMap = HeaderMap::new();

    for header in headers {
        if let Some((k, v)) = header.split_once(":") {

            match parse_header(k, v).await {
                Ok((name, value)) => {
                    _headers.append(name, value);
                },
                Err(_) => continue
            }
        }
    }
    _headers
}

impl HTTPRequest {
    pub async fn new(url: &'static str, method: &'static str, headers: &'static Vec<String>, body: &'static str) -> Self {
        let _headers: HeaderMap = parse_headers(headers).await;
        Self { 
            url, 
            method, 
            headers: _headers, 
            body 
        }
    }
}