use clap::Parser;

#[derive(Parser)]
pub struct FuzzerArgs {
    #[arg(short, long)]
    pub url: String,

    #[arg(short, long, default_value_t=10)]
    pub threads: u8,

    #[arg(short = 'H', long = "header")]
    pub headers: Option<Vec<String>>, // Recebe -> Header: HeaderValue
    
    #[command(flatten)]
    pub filters: Filters,
}

#[derive(clap::Args)]
pub struct Filters { // Inspirado no FFUF, aqui os filtros dizem quais dados não devem aparecer nos resultados
    #[arg(short)]
    pub fs: Option<u16>,

    #[arg(short)]
    pub fc: Option<Vec<u16>>,

    #[arg(short)]
    pub fw: Option<u16>,
}


