mod tree;
use std::path::Path;

fn main()-> Result<(), String>{
    let path: &Path = Path::new("./src/");
    let message = tree::check_dir(path)?;
    println!("{message}");
    Ok(())
}