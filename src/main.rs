mod tree;
use std::path::Path;

fn main() {
    let path: &Path = Path::new("./src/main.rs");
    tree::check_path(path);
}