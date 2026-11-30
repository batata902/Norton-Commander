use crate::core::registry::ModuleRegistry;
use crate::core::traits::Module;
use crate::register;

// use tokio::fs::{File, OpenOptions};
// use tokio::io::AsyncWriteExt;
// use tokio::net::{TcpStream};
// use tokio::sync::Semaphore;
// use tokio::task::JoinSet;
// use tokio::time::timeout;
// use std::sync::Arc;
// use std::time::Duration;



pub struct HttpFuzzer {

}

impl HttpFuzzer {
    pub fn new() -> Box<dyn Module> {
        Box::new(Self {})
    }
}

#[async_trait::async_trait]
impl Module for HttpFuzzer {
    fn name(&self) ->  &'static str {
        "fuzz"
    }

    async fn parse_args(&mut self, _args: &[String]) -> () {
        ()
    }

    async fn run(&mut self) -> Result<(), String> {
        
        Ok(())
    }

}

register!(HttpFuzzer, "fuzz");