use std::path::Path; //using resources to manage paths

pub fn print_path(path: &Path) {
    println!("Your path is: {}", path.display())
}