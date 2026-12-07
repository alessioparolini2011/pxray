use std::path::{Path, PathBuf}; // using resources to manage paths
use super::cst::get_ast_structures;
use colored::Colorize;


pub fn print_tree(path: &Path, symbols: bool)-> Result<(), String> {
    // this function scans the directory and prints the tree of the entries
    let root = if path.is_dir() {
        Node::Directory(path.to_path_buf())
    }
    else if path.is_file() {
        Node::File(path.to_path_buf())
    } else {
        return Err(format!("Error during the parsing: the given path {} is neither a directory nor a file!", path.display()))
    };
    let mut entries: Vec<Option<Node>> = Vec::from([Some(root)]);  // creates the Vector to store entries
    let mut pipes: Vec<bool> = Vec::new(); // this vec stores the levels (where to put | or not)
    loop {
        let element = match entries.pop() {
            Some(entry) => entry,
            None => break,  // if the vector is empty, the directory is finished
        };
        match element {  // if the element contains a path, it prints it
            Some(e) => {
                let prefix: String = pipes.iter().map(|&has_pipe| if has_pipe {"│   "} else {"    "}).collect();  // build a prefix depending on which level it reached
                let has_next: bool = matches!(entries.last(), Some(Some(_)));  // checks if this entry is the last of his directory
                let connector: &str = if has_next {"├─"} else {"└─"};  // and depending on that decide what char to use
                let name: String = e.file_name().unwrap_or_default().to_string_lossy().to_string();
                println!("{}{}─ {}", prefix, connector, if path.is_dir() {name.color("#F28B66")} else {name.white()});
                if !symbols && path.is_file() {
                    if let Some(structures) = get_ast_structures(&path) {
                        pipes.push(has_next);
                        let file_prefix: String = pipes.iter().map(|&has_pipe| if has_pipe {"│   "} else {"    "}).collect();
                        for s in structures {
                            println!("{} {}", file_prefix, s);
                        }
                        pipes.pop();
                    }
                }
                if path.is_dir() {
                    entries.push(None); // dir end placeholder
                    pipes.push(has_next);  // this is necessary to print the line to connecting entries in previous levels
                    if let Ok(subdir) = path.read_dir() {
                        let mut children: Vec<PathBuf> = Vec::new();
                        for e in subdir {
                            match e {
                                Ok(e) => children.push(e.path()),
                                Err(err) => return Err(format!("Error during resources reading: {}", err)),
                            };
                        }
                        children.sort_by_key(|path| path.to_string_lossy().to_lowercase());  // it orders the resources like an IDE would do
                        children.reverse();  // this is necessary because the algorithm read the list starting from the end
                        for e in children {
                            entries.push(Some(e));  // adds the new entries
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