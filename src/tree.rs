use std::path::{Path, PathBuf}; //using resources to manage paths

pub fn print_tree(path: &Path)-> std::io::Result<()> {
    let mut entries: Vec<Option<PathBuf>> = Vec::from([Some(path.to_path_buf())]);  // creates the Vector to store entries
    let mut depth: usize = 0;
    let mut binary: bool = false;
    loop {
        let element = match entries.pop() {
            Some(entry) => entry,
            None => break,  // if the vector is empty, the directory is finished
        };
        match element {  // if the element contains a path, it prints it
            Some(path) => {
                if path.is_dir() {
                    println!("{}{}──{}", " ".repeat(depth), if let Some(Some(_)) = entries.last() {"├"} else {"└"} , path.file_name().unwrap_or_default().display());
                    entries.push(None);  // this means that there's a subdir
                    depth += 1;  // so we increase the depth by 1
                    if let Ok(subdir) = path.read_dir() {
                        for e in subdir {
                            entries.push(Some(e?.path()));  // and pushes the element of this subdir in the back - they will be printed with more depth
                        }
                    }
                    continue;
                }
            },
            None => {  // if it's a None, it means a subdir is ended so we have to go back by 1
                depth -= 1;
                continue;
            },
        };
    }
    Ok(())
}

