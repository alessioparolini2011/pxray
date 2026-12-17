
mod cli;

mod parser;

use std::process;
use clap::Parser;
use parser::utils::TreeNode;
use parser::tree::print_tree;

fn main()-> () {
    let args = cli::Cli::parse(); // get the command
    let root;
    if let Some(path) = args.tree {
        if !path.exists() {
            eprintln!("The given path ({}) doesn't exists!", path.display());
            process::exit(1);
        }
        if path.is_dir() {
            root = TreeNode::Directory(path);
        }
        else if path.is_file() {
            root = TreeNode::File(path);
        } else {
            eprintln!("Error with the given path! It neither a dir nor a file!");
            process::exit(1);
        }
        let mut pipes: Vec<bool> = Vec::new();
        if let Err(err) = print_tree(root, args.no_colors, args.no_symbols, args.whole_sign, &mut pipes, None, None) {
            eprintln!("{}", err.to_string());
            process::exit(1);
        }
    } else {
        eprintln!("Use --tree [PATH] to visualize the tree!")
    }
}