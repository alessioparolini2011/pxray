mod tree;
use std::path::Path;
fn main()-> Result<(), String>{
    let path: &Path = Path::new(".");
    println!("Everything is ok!");
    tree::read_dir(path)?;
    tree::print_tree(path).expect("There's an error!");
    Ok(())
}