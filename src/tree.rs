use std::path::{Path, PathBuf}; //using resources to manage paths

pub fn print_tree(path: &Path)-> std::io::Result<()> {
    let mut entries: Vec<Option<PathBuf>> = Vec::from([Some(path.to_path_buf())]);  // creates the Vector to store entries
    let mut pipes: Vec<bool> = Vec::new(); // this vec stores the levels (where to put | or not)
    loop {
        let element = match entries.pop() {
            Some(entry) => entry,
            None => break,  // if the vector is empty, the directory is finished
        };
        match element {  // if the element contains a path, it prints it
            Some(path) => {
                let prefix: String = pipes.iter().map(|&has_pipe| if has_pipe {"│   "} else {"    "}).collect();  // build a prefix depending on which level it reached
                let has_next: bool = matches!(entries.last(), Some(Some(_)));
                let connector: &str = if has_next {"├─"} else {"└─"};
                println!("{}{}─ {}", prefix, connector, path.file_name().unwrap_or_default().display());
                if path.is_dir() {
                    entries.push(None); // dir end placeholder
                    pipes.push(has_next);
                    if let Ok(subdir) = path.read_dir() {
                        for e in subdir {
                            entries.push(Some(e?.path()))
                        }
                    }
                }
                continue
            },
            None => {  // if it's a None, it means a subdir is ended so we have to go back by 1
                pipes.pop();
                continue;
            },
        };
    }
    Ok(())
}

