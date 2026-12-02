use std::path::{Path, PathBuf}; // using resources to manage paths
use tree_sitter::Language;
use tree_sitter_python::LANGUAGE as LANG_PYTHON;
use tree_sitter_rust::LANGUAGE as LANG_RUST;
use tree_sitter_java::LANGUAGE as LANG_JAVA;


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

enum SupportedLang {
    Python,
    Rust,
    Java,
}

impl SupportedLang {
    pub fn get_language(&self) -> Language {  // this function sets the correct parser for the language
        match self {
            SupportedLang::Python => LANG_PYTHON.into(),
            SupportedLang::Rust => LANG_RUST.into(),
            SupportedLang::Java => LANG_JAVA.into(),
        }
    }
    pub fn get_query_source(&self) -> &'static str {  // this function match the correct pattern for every query
        match self {
            SupportedLang::Python => "
                (function_definition name: (identifier) @func.name)
                (class_definition name: (identifier) @class.name)
            ",
            SupportedLang::Rust => "
                (function_item name: (identifier) @func.name)
                (struct_item name: (identifier) @class.name)
            ",
            SupportedLang::Java => "
                (method_declaration name: (identifier) @func.name)
                (class_declaration name: (identifier) @class.name)
            ",
        }
    }
}

fn print_ast(path: &Path)-> Result<(), String> {
    let extension = path.extension().and_then(|ext| ext.to_str()).unwrap_or_default();
    Ok(())
}