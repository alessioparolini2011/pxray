use std::path::Path; //using resources to manage paths

fn print_path(path: &Path) {
    println!("Your path is: {}", path.display())
}
pub fn check_path(path: &Path) {
    if !path.exists() {
        println!("Error! I'm sorry, but your path ({}) doesn't exits! :-)", path.display());
        return
    }
    if path.is_file() {
        println!("Hey, your path points to a file! Cool!");
    }
    else {
        println!("Hey, your file is a directory! Cool!");
    }
    print_path(path);
    return
}

pub fn get_dir(path: &Path) {
    if !path.exists() {
        println!("I'm sorry, but your path ({}) doesn't exist or isn't available in this folder.", path.display())
    }
    if !path.is_dir() {
        println!("I'm sorry, but your your path doesn't point a dir. ")
    }
}  