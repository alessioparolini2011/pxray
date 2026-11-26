mod tree;
use std::path::Path;
fn main()-> Result<(), String>{
    let path: &Path = Path::new(".");
    tree::print_tree(path).expect("There's an error!");
    Ok(())
}