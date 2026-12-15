use clap::Parser;
use std::path::PathBuf;
#[derive(Parser)]
#[command(name = "pxray", version, about, author)]
pub struct Cli {
    #[arg(short = 't', long, num_args = 0..=1, default_missing_value = ".", value_name = "PATH")]
    pub tree: Option<PathBuf>,
    #[arg(short = 'S', long)]
    pub no_symbols: bool,
    #[arg(short = 'C', long)]
    pub no_colors: bool
}