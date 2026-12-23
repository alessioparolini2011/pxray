use std::path::{PathBuf};
// using resources to manage paths
use super::lang::{SupportedLang, get_lang};
use super::cst::{get_cst_tree, get_children};
use super::types::TreeNode;

fn print_node(pipes: &str, connector: &str, content: &str) {
    println!("{}{} {}", pipes, connector, content);  // format the corret indentation and the node for the content
}

pub fn print_tree(root: TreeNode, no_color: bool, no_symbols: bool, get_whole_sign: bool, pipes: &mut Vec<bool>, lang: Option<&SupportedLang>, source_code: Option<&[u8]>)-> Result<(), String> {
    // this function scans the directory and prints the tree of the entries
    let mut entries: Vec<Option<TreeNode>> = Vec::from([Some(root)]);  // creates the Vector to store entries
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
                if let Some(name) = e.color_name(!no_color){  // avoids printing the empty cst root node
                    print_node(&prefix, connector, &name);
                }
                if !no_symbols && let TreeNode::File(path) = &e {
                    if let Some(lang) = get_lang(&path) {
                        if let Some((tree, source_code)) = get_cst_tree(&path, &lang) {
                            let root_node = TreeNode::Symbol(String::new(), tree.root_node());
                            pipes.push(has_next);  // adds the file level indentation before entering symbols
                            let res = print_tree(root_node, no_color, no_symbols, get_whole_sign, pipes, Some(&lang), Some(source_code.as_bytes()));
                            pipes.pop();  // restores the indentation level once the file is done
                            if res.is_err() {
                                return Err(String::from(format!("Error while parsing the code in file {}!", path.file_name().unwrap_or_default().display(), )))
                            }
                        }
                    }
                    continue
                }
                if let TreeNode::Directory(path) = &e {
                    entries.push(None); // dir end placeholder
                    pipes.push(has_next);  // this is necessary to print the line to connecting entries in previous levels
                    if let Ok(subdir) = path.read_dir() {
                        let mut children: Vec<PathBuf> = Vec::new();
                        for e in subdir {
                            match e {
                                Ok(e) => children.push(e.path()),
                                Err(_) => return Err(format!("Error during the reading of the resources in: {}", path.display())),
                            };
                        }
                        children.sort_by_key(|path| path.to_string_lossy().to_lowercase());  // it orders the resources like an IDE would do
                        children.reverse();  // this is necessary because the algorithm read the list starting backwards
                        for e in children {
                            let node = if e.is_dir() {
                                TreeNode::Directory(e)
                            } else if e.is_file() {
                                TreeNode::File(e)
                            } else {
                                continue;
                            };
                            entries.push(Some(node));
                        }
                    }
                }
                if let TreeNode::Symbol(_, node) = e {
                    if !e.show_name().is_empty() {  // pushes indentation only for real symbols, not the file root
                        entries.push(None);
                        pipes.push(has_next);
                    }
                    if let Some(lang) = lang && let Some(source_code) = source_code {
                        let children = get_children(node, &lang, source_code, get_whole_sign);  // already reversed inside get_children
                        entries.extend(children)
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
