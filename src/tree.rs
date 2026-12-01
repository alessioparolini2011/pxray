use std::path::{Path, PathBuf}; // using resources to manage paths
use std::fs::read_to_string; // to read the Python file content
use rustpython_parser::{Parse, ast}; // this helps with the Python files structure reading

pub fn print_tree(path: &Path)-> Result<(), String> {
    // this function scans the directory and prints the tree of the entries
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
                let has_next: bool = matches!(entries.last(), Some(Some(_)));  // checks if this entry is the last of his directory
                let connector: &str = if has_next {"├─"} else {"└─"};  // and depending on that decide what char to use
                println!("{}{}─ {}", prefix, connector, path.file_name().unwrap_or_default().to_string_lossy());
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

fn print_ast(path: &Path)-> Result<(), String> {
    if let Some("py" | "pyw" | "pyi") = path.extension().unwrap_or_default().to_str() {
        let code = match read_to_string(path) {
            Ok(c) => c,
            Err(_) => return Err(format!("Error during the reading of the file {}", path.display()))
        };
        match ast::Suite::parse(&code, path.file_name().unwrap_or_default().to_str().unwrap()) {
            Ok(suite) => println!("Statement in this file: {}", suite.len()),
            Err(err) => println!("This file contains a syntax error: {}", err),
        }
    }
    return Ok(())
}