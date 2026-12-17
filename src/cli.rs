use clap::Parser;
use std::path::PathBuf;
#[derive(Parser)]
#[command(name = "pxray", version, about, author)]
pub struct Cli {
    #[arg(short = 't', long, num_args = 0..=1, default_missing_value = ".", value_name = "PATH", help="Shows the tree of the path given as his argument.")]
    pub tree: Option<PathBuf>,
    #[arg(short = 'S', long, help="Hides the symbol, keeping only the OS resources (like dirs and files) tree.")]
    pub no_symbols: bool,
    #[arg(short = 'C', long, help="Hides the color, keeping the tree white.")]
    pub no_colors: bool,
    #[arg(short = 'W', long, help="Shows the entire declaration sign of the symbol!")]
    pub whole_sign: bool,
}