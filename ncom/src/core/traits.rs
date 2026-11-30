use async_trait::async_trait;

#[async_trait]
pub trait Module {
    fn name(&self) -> &'static str;

    async fn parse_args(&mut self, args: &[String]) -> ();

    async fn run(&mut self) -> Result<(), String>;
}

