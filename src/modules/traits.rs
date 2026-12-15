use async_trait::async_trait;

#[async_trait]
pub trait Module {
    async fn init(&mut self, args: &[String]) -> ();

    async fn run(&mut self) -> Result<(), String>;
}


pub struct ModuleRegistry {
    pub name: &'static str,
    pub create: fn() -> Box<dyn Module>
}

inventory::collect!(ModuleRegistry);