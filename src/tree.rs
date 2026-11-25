use std::path::{Path, PathBuf}; //using resources to manage paths

pub fn read_dir(path: &Path)-> Result<(), String> {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut dirs: Vec<PathBuf> = Vec::new();
    for entry in path.read_dir().expect("The path must point to an existing directory!") {
        if let Ok(entry) = entry {
            let p = entry.path();
            if p.is_file() { files.push(p) }
            else if p.is_dir() { dirs.push(p) }
            else { eprintln!("There's a resources that it's neither a file nor a directory") }
        }
    }
    println!("Here's the directories:");
    for dir in dirs {
        println!("{}", dir.display())
    }
    println!("Here's the files:");
    for file in files {
        println!("{}", file.display())
    }
    Ok(())
}
