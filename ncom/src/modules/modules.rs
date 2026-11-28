use crate::core::registry::ModuleRegistry;
use crate::core::traits::Module;

use tokio::net::{TcpStream};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tokio::time::timeout;
use clap::Parser;
use std::sync::Arc;
use std::time::Duration;

#[derive(Parser, Debug)]
struct PSArgs {
    #[arg(short, long)]
    target: String,

    #[arg(short, long, default_value_t = 1000)]
    max_workers: u16
}

pub struct PortScanner {
    pub target: String,
    pub max_workers: u16
}

impl PortScanner {
    pub fn new() -> Box<dyn Module> {
        Box::new(Self { target: String::new(), max_workers: 0 })
    }
}

#[async_trait::async_trait]
impl Module for PortScanner {
    fn set_args(&mut self, _args: &[String]) {
        let args: PSArgs = PSArgs::parse_from(
            _args.iter()
        );

        self.target = args.target;
        self.max_workers = args.max_workers;
    }

    fn name(&self) -> &'static str {
        "pscanner"
    }

    async fn run(&self) -> Result<(), String> {
        let max_workers: u16 = self.max_workers;
        

        let semaphore: Arc<Semaphore> = Arc::new(Semaphore::new(max_workers as usize));

        let mut results: JoinSet<Option<u16>> = JoinSet::new();
        let _timeout: Duration = Duration::from_secs(5);
        let target: &str = &self.target;

        for port in 1..65535 {
            let permit = semaphore.clone().acquire_owned().await.unwrap();
            let addr: String = format!("{}:{}", target, port);
            
            results.spawn(async move {
                let _permit: tokio::sync::OwnedSemaphorePermit = permit;


                if let Ok(Ok(_)) = timeout(_timeout, TcpStream::connect(addr)).await {
                    return Some(port);
                }
                None

            });

            while let Some(res) = results.try_join_next() {
                if let Ok(Some(p)) = res {
                    println!("\r\x1b[2K[ + ] {}/tcp open", p);
                }
            }
        }

        // Pega o restante das portas que podem ter sobrado
        while let Some(res) = results.join_next().await {
            if let Ok(Some(p)) = res {
                println!("\r\x1b[2K[ + ] {}/tcp open", p);
            }
        }

        Ok(())
        

    }
}



inventory::submit! {
    ModuleRegistry {
        name: "pscanner",
        create: PortScanner::new
    }
}