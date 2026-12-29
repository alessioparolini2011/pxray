use std::path::{PathBuf}; // using resources to manage paths
use std::io::{self, Write}; //
use super::types::{TraversalItem, TreeNode};
use tree_sitter::Node;

fn print_node(writer: &mut impl Write, pipes: &str, connector: &str, content: &str) -> io::Result<()> {
    writeln!(writer, "{}{} {}", pipes, connector, content)
}


pub fn show_tree(root: TreeNode, writer: &mut impl Write, no_color: bool, no_symbols: bool)->Result<(), String> {
    let mut entries: Vec<TraversalItem> = vec![TraversalItem::Node(root)];  // creates the vec to store the entries
    let mut pipes: Vec<bool> = vec![];  // this vec manage the indentation (the number of the elements means the indentation, t/f if there's a vertical pipe "│" or not
    let mut source_code: String = String::new();
    let mut root_node: Node;  // I'm creating here these two variables for scope problems (in this way I can avoid ricorsion)
    loop {
        let element = match entries.pop() {
            Some(entry) => entry,  // if there's an element, the loop continues
            None => break,  // else, if there are no elements, the function ends
        };
        match element {
            TraversalItem::Node(e) => {
                let indentation: String = pipes.iter().map(|&has_pipe| if has_pipe {"│   "} else {"    "}).collect();  // walks the pipes vec to create the correct indentation String to print before the element
                let has_next: bool = matches!(entries.last(), Some(TraversalItem::Node(_)));  // checks if it's the last element of the directory
                let connector: &str = if has_next {"├─"} else {"└─"};  // basing on has_next, chooses the right connector
                if let Some(name) = e.color_name(!no_color, source_code.as_bytes()) {
                    if let Err(_) = print_node(writer, &indentation, connector, &name) {
                        return Err("The printing process has been interrupted!".to_string())  // if the stdout is interrupted, it returns his own error
                    }
                }
            },
            TraversalItem::EndBranch => {
                pipes.pop();
                continue;  // if directory is ended, it removes an indentation level
            }
        }
    }
    Ok(())
}
