use std::path::Path; //using resources to manage paths

pub fn check_dir(path: &Path)-> Result<String, String> {  // this function checks if the path is a dir
    if !path.exists() {
        return Err(format!("path {} doesn't exist!", path.display()));
    }
    if !path.is_dir() {
        return Err(format!("path {} doesn't point to a directory!", path.display()));
    }
    Ok(String::from("Your path is a directory!"))
}
