use clap::Parser;
use url::Url;

use crate::modules::httpfuzzer::config::{Headers, parse_raw_headers};
use crate::modules::httpfuzzer::http::HTTPRequest;
use crate::modules::traits::{Module, ModuleRegistry};
use crate::register;

use crate::modules::httpfuzzer::args::{Args, Filters};

// Developing
pub struct HttpFuzzer {
    url: String,
    method: String,
    body: String,
    headers: Option<Vec<String>>,
    filters: Option<Filters>,
    threads: u8,
}

impl HttpFuzzer {
    pub fn new() -> Box<dyn Module> {
        Box::new(Self {
            url: String::new(),
            method: String::new(),
            body: String::new(),
            threads: 10,
            headers: None,
            filters: None
        })
    }
}

#[async_trait::async_trait]
impl Module for HttpFuzzer {
    async fn init(&mut self, _args: &[String]) -> () {
        let args: Args = Args::parse_from(_args.iter());

        self.url = args.url.to_owned();
        self.headers = args.headers;
        self.threads = args.threads;
        self.filters = args.filters;
        self.method = args.method;
        self.body = args.body;
    }

    async fn run(&mut self) -> Result<(), String> {
        let url: Url = Url::parse(&self.url).map_err(|_| String::from("Invalid url"))?;

        let headers: Headers = if let Some(raw_headers) = &self.headers {
            parse_raw_headers(raw_headers)
        } else {
            Headers::new()
        };
        let http_request: HTTPRequest = HTTPRequest::new(&self.method, url.path(), headers, &self.body);

        println!("{}", http_request.to_string());

        Ok(())
    }

}

register!(HttpFuzzer, "fuzz");