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
    check_dir(path).expect("Cannot get the tree, there's an error!");
    for entry in path.read_dir().expect("There's an error with the directory") {
        if let Ok(entry) = entry {
            if entry.path().is_file() {
                println!("{}", entry.path().display());
            }
        }
    }
    Ok(())
}
