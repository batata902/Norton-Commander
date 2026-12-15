use crate::modules::traits::{Module, ModuleRegistry};
use crate::register;

/*
Module placement:
- Create modules under src/modules/.
- A module can be a single file or a directory containing its own files.
- Declare the module in src/modules/mod.rs and follow the structure below.
*/

pub struct Example;

impl Example {
    pub fn new() -> Box<dyn Module> {
        Box::new(Self {}) // Required by the register! macro.
    }
}

#[async_trait::async_trait]
impl Module for Example {
    async fn init(&mut self, _args: &[String]) -> () {
        /*
        Initialization:
        - Receives the module arguments.
        */
        ()
    }

    async fn run(&mut self) -> Result<(), String> {
        /*
        Execution:
        - Runs the initialized module.
        - Returns Ok(()) on success or an error message on failure.
        */
        Ok(())
    }
}

// Register the module so it is included in the final binary.
// Arguments: the module struct and its name (&str).
register!(Example, "example_module");