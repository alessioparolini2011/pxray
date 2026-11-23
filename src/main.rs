mod tree;
use std::path::Path;

fn main() {
    println!("Welcome to melpot!");
    println!("A CLI tool that, in the messy melting pot of your Python project, helps you get clear data and info!");
    let path: &Path = Path::new("src/main.rs");
    tree::print_path(path);
}