use std::path::{Path, PathBuf}; // using resources to manage paths
// use std::fs;
use tree_sitter::{Language, Parser};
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
                println!("{}    {}", prefix, get_ast_structures(&path).unwrap_or_default());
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
    fn set_parser(&self) -> Language {  // this function sets the correct parser for the language
        match self {
            SupportedLang::Python => LANG_PYTHON.into(),
            SupportedLang::Rust => LANG_RUST.into(),
            SupportedLang::Java => LANG_JAVA.into(),
        }
    }
/*    fn get_query_source(&self) -> &'static str {  // this function match the correct pattern for every query
        match self {
            SupportedLang::Python => "
                (source_file (function_definition name: (identifier) @func.name))
                (source_file (class_definition name: (identifier) @class.name))
                (class_definition
                  name: (identifier) @class.name
                  body: (block
                    (function_definition name: (identifier) @method.name)
                  )
                )
            ",
            SupportedLang::Rust => "
                (source_file (function_item name: (identifier) @func.name))
                (source_file (struct_item name: (identifier) @class.name))
                (impl_item
                  type: (type_identifier) @class.name
                  body: (declaration_list
                    (function_item name: (identifier) @method.name)
                  )
                )
            ",
            SupportedLang::Java => "
                (source_file (function_item name: (identifier) @func.name))
                (source_file (struct_item name: (identifier) @class.name))
                (impl_item
                  type: (type_identifier) @class.name
                  body: (declaration_list
                    (function_item name: (identifier) @method.name)
                  )
                )
            ",
        }
    } */
}

fn get_lang(path: &Path)-> Option<SupportedLang> {
    let extension = path.extension().and_then(|ext| ext.to_str()).unwrap_or_default();
    match extension {  // match the extension with the related language
        "py" | "pyw" | "pyi" => Some(SupportedLang::Python),
        "rs" => Some(SupportedLang::Rust),
        "java" => Some(SupportedLang::Java),
        _ => None
    }
}

fn get_ast_structures(path: &Path)-> Option<String> {
    let lang = match get_lang(path) {
        Some(l) => l,
        None => return None,
    };
//    let source_code =  match fs::read_to_string(path) {
//        Ok(s) => s,
//        Err(_) => return Some("Error during file reading".to_string())
//    };
    let mut parser = Parser::new();
    let language = lang.set_parser();
    match parser.set_language(&language) {
        Ok(_) => Some("Language set correctly!".to_string()),
        Err(_) => Some("Error during language setting for this file!".to_string()),
    }
}