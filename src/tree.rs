use std::path::Path; //using resources to manage paths

pub fn check_dir(path: &Path)-> Result<(), String> {  // this function checks if the path is a dir
    if !path.exists() {
        return Err(format!("path {} doesn't exist!", path.display()));
    }
    if !path.is_dir() {
        return Err(format!("path {} doesn't point to a directory!", path.display()));
    }
    Ok(())
}

pub fn print_files(path: &Path)-> Result<(), String> {
    for entry in path.read_dir().expect("you're not pointing to a existing directory") {
        if let Ok(entry) = entry {
            if entry.path().is_file() {
                println!("Here's a file: {}", entry.path().display());
            }
            else if entry.path().is_dir() {
                println!("Here's a directory: {}", entry.path().display());
            }
            else {
                return Err(String::from("Error: one of the resources in the directory isn't a file or a directory!"))
            }
        }
    }
    Ok(())
}
