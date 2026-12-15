use crate::modules::traits::{Module, ModuleRegistry};
use crate::register;

// Developing
pub struct HttpFuzzer {

}

impl HttpFuzzer {
    pub fn new() -> Box<dyn Module> {
        Box::new(Self {})
    }
}

#[async_trait::async_trait]
impl Module for HttpFuzzer {
    async fn init(&mut self, _args: &[String]) -> () {
        ()
    }

    async fn run(&mut self) -> Result<(), String> {
        
        Ok(())
    }

}

register!(HttpFuzzer, "fuzz");