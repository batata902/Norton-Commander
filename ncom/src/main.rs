use std::collections::HashMap;

use crate::core::{core::ExecuteContext, registry::ModuleRegistry, traits::Module};


pub mod core;
pub mod modules;
pub mod config;
pub mod tampers;
pub mod utils;

fn load_modules(map: &mut HashMap<&'static str, Box<dyn Module>>) {
    for module in inventory::iter::<ModuleRegistry>() {
        let m: Box<dyn Module> = (module.create)();
        map.insert(module.name, m);
    }
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();

    let mut meta: HashMap<&str, &str> = HashMap::new(); // Em testes por enquanto, em breve isso virá dos argumentos
    meta.insert("max_workers", "10000");

    let context: ExecuteContext = ExecuteContext { target: "127.0.0.1", meta: meta };

    match args.get(1) {
        Some(m) => {
            if m == "mods" {
                println!("[ + ] All modules:");
                return;
            }

            let mut modules: HashMap<&'static str, Box<dyn Module>> = HashMap::new();
            load_modules(&mut modules);

            let selected_module: Option<&Box<dyn Module>> = modules.get(m.as_str());

            if let Some(m) = selected_module {
                if let Err(e) = m.run(context).await {
                    println!("{}", e)
                }
                return;
            }
            println!("[ ERR ] Module not found");
            
        },
        None => {
            println!("You need to select a module!")
        }
    }
}
