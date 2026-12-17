use clap::Parser;

#[derive(Parser)]
pub struct Args {
    #[arg(short, long)]
    pub url: String,

    #[arg(short = 'X', long, default_value="GET")]
    pub method: String,

    #[arg(short, long, default_value_t=10)]
    pub threads: u8,

    #[arg(short = 'H', long = "header")]
    pub headers: Option<Vec<String>>, // Recebe -> Header: HeaderValue

    #[arg(short, long, default_value="")]
    pub body: String,
    
    #[command(flatten)]
    pub filters: Option<Filters>,
}

#[derive(clap::Args)]
pub struct Filters { // Inspirado no FFUF, aqui os filtros dizem quais dados não devem aparecer nos resultados
    #[arg(long = "fs")]
    pub fs: Option<u16>,

    #[arg(long = "fc")]
    pub fc: Option<Vec<u16>>,

    #[arg(long = "fw")]
    pub fw: Option<u16>,
}


