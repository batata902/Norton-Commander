use async_trait::async_trait;

#[async_trait]
pub trait Module {
    fn set_args(&mut self, args: &[String]) -> ();

    fn name(&self) -> &'static str;

    async fn run(&self) -> Result<(), String>;
}

