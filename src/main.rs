mod tree;
use std::path::Path;

fn main()-> Result<(), String>{
    let path: &Path = Path::new("./src/");
    tree::check_dir(path)?;
    println!("Everything is ok!");
    tree::print_files(path)?;
    Ok(())
}