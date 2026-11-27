mod tree;
use std::process;
use std::path::Path;
fn main()-> () {
    let path: &Path = Path::new(".");
    if let Err(err) = tree::print_tree(path) {
        eprintln!("{}", err.to_string());
        process::exit(1);
    }
}