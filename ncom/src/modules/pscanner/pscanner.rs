use crate::core::registry::ModuleRegistry;
use crate::core::traits::Module;
use crate::register;

use tokio::fs::{File, OpenOptions};
use tokio::io::AsyncWriteExt;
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
    max_workers: u16,

    #[arg(short, long, default_value = None)]
    output: Option<String>
}

pub struct PortScanner {
    pub target: String,
    pub max_workers: u16,
    pub output: Option<File>
}

impl PortScanner {
    pub fn new() -> Box<dyn Module> {
        Box::new(Self { target: String::new(), max_workers: 0, output: None })
    }

    pub async fn write_line(&mut self, port: u16) -> () {
        if let Some(f) = &mut self.output {
            let line: String = format!("{}:{}\n", &self.target, port);
    
            match f.write_all(&line.as_bytes()).await {
                Ok(_) => return,
                Err(e) => {
                    println!("ERR: {}", e);
                    std::process::exit(1)
                }
            }
        } 
    }
}

#[async_trait::async_trait]
impl Module for PortScanner {
    async fn parse_args(&mut self, args: &[String]) {
        let _args: PSArgs = PSArgs::parse_from(
            args.iter()
        );

        self.target = _args.target;
        self.max_workers = _args.max_workers;

        if let Some(output) = _args.output {
            match OpenOptions::new().append(true).create(true).open(output).await {
                Ok(f) => {
                    self.output = Some(f);
                },
                Err(_) => {
                    println!("ERR: Output file not found");
                    std::process::exit(1);
                }
            }
        } 
    }

    fn name(&self) -> &'static str {
        "pscan"
    }

    async fn run(&mut self) -> Result<(), String> {
        let max_workers: u16 = self.max_workers;
        

        let semaphore: Arc<Semaphore> = Arc::new(Semaphore::new(max_workers as usize));

        let mut results: JoinSet<Option<u16>> = JoinSet::new();
        let _timeout: Duration = Duration::from_secs(5);
        let target: String = self.target.clone();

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

                    self.write_line(p).await;
                }
            }
        }

        // Pega o restante das portas que podem ter sobrado
        while let Some(res) = results.join_next().await {
            if let Ok(Some(p)) = res {
                println!("\r\x1b[2K[ + ] {}/tcp open", p);
                self.write_line(p).await;
            }
        }

        Ok(())
        

    }
}



register!(PortScanner, "pscan");