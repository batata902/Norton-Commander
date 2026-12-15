use crate::modules::traits::{Module, ModuleRegistry};

use std::time::Instant;

pub mod core;
pub mod modules;
pub mod config;
pub mod tampers;
pub mod utils;


fn load_module(module: &str) -> Result<Box<dyn Module>, ()> {
    for reg_module in inventory::iter::<ModuleRegistry> {
        if reg_module.name == module {
            return Ok((reg_module.create)());
        }
    }
    Err(())
}

fn help() {
    println!("Usage: ncomm <module> [args]")
}


#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        return help();
    }

    match load_module(&args[1]) {
        Ok(mut module) => {
            module.init(&args[1..]).await;
            println!("INFO: Running {} module", &args[1]);

            let start: Instant = Instant::now();
            
            if let Err(e) = module.run().await {
                println!("ERR: {}", e);
            }

            let time: std::time::Duration = start.elapsed();

            println!("End of module -> elapsed :: {:6}", time.as_secs_f64());
        },
        Err(_) => println!("Err: Module not found")
    }

}
