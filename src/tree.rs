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

pub fn print_tree(path: &Path)-> std::io::Result<()> {
    let mut entries: Vec<Option<PathBuf>> = Vec::from([Some(path.to_path_buf())]);
    let mut depth: usize = 0;
    loop {
        let element = match entries.pop() {
            Some(entry) => entry,
            None => break,
        };
        match element {
            Some(path) => {
                println!("{}{}", "    ".repeat(depth), path.file_name().unwrap_or_default().display());
                if path.is_dir() {
                    entries.push(None);
                    depth += 1;
                    if let Ok(subdir) = path.read_dir() {
                        for e in subdir {
                            entries.push(Some(e?.path()));
                        }
                    }
                    continue;
                }
            },
            None => {
                depth -= 1;
                continue;
            },
        };
    }
    Ok(())
}

