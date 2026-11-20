use crate::core::core::ExecuteContext;
use async_trait::async_trait;

#[async_trait]
pub trait Module {
    fn name(&self) -> &'static str;

    async fn run(&self, context: ExecuteContext) -> Result<(), String>;
}

