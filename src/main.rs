#[path= "tree/tree.rs"]
mod tree;
mod cli;

use std::process;
use clap::Parser;

fn main()-> () {
    let args = cli::Cli::parse();

    if let Some(path) = args.tree {
        if !path.exists() {
            eprintln!("The given path ({}) doesn't exists!", path.display());
            process::exit(1);
        }
        if let Err(err) = tree::print_tree(&path) {
            eprintln!("{}", err.to_string());
            process::exit(1);
        }
    } else {
        eprintln!("Use --tree [PATH] to visualize the tree!")
    }
}