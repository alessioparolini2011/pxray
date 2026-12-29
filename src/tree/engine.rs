use std::io::{self, Write};
use std::path::PathBuf;
use super::cst::{get_children, get_cst_tree};
use super::lang::{get_lang, SupportedLang};
use super::types::{TraversalItem, TreeNode};
use tree_sitter::Node;

fn print_node(writer: &mut impl Write, pipes: &[bool], has_next: bool, content: &str) -> io::Result<()> {
    let indentation: String = pipes.iter().map(|&has_pipe| if has_pipe { "│   " } else { "    " }).collect();
    let connector = if has_next { "├─" } else { "└─" };
    writeln!(writer, "{}{} {}", indentation, connector, content)
}

fn show_symbols(root_node: Node, writer: &mut impl Write, no_color: bool, lang: &SupportedLang, source_code: &[u8], pipes: &mut Vec<bool>) -> Result<(), String> {
    let declaration_kinds = lang.get_language_syntax().declaration_kinds;
    let mut entries: Vec<TraversalItem> = get_children(root_node).into_iter().map(TraversalItem::Node).collect();
    loop {
        let element = match entries.pop() {
            Some(entry) => entry,
            None => break,
        };
        match element {
            TraversalItem::Node(symbol) => {
                let has_next = matches!(entries.last(), Some(TraversalItem::Node(_)));
                let is_declaration = match &symbol {
                    TreeNode::Symbol(node) => declaration_kinds.contains(&node.kind()),
                    _ => false,
                };
                let label = if is_declaration { symbol.color_name(!no_color, source_code) } else { None };
                if let Some(name) = label.as_ref() {
                    if print_node(writer, pipes, has_next, name).is_err() {
                        return Err("The printing process has been interrupted!".to_string());
                    }
                    entries.push(TraversalItem::EndBranch); // popped after this node's pending children
                    pipes.push(has_next);
                }
                if let TreeNode::Symbol(node) = symbol {
                    entries.extend(get_children(node).into_iter().map(TraversalItem::Node)); // traverse even when this node is only a grammar wrapper
                }
            }
            TraversalItem::EndBranch => {
                pipes.pop();
            }
        }
    }
    Ok(())
}

pub fn show_tree(root: TreeNode, writer: &mut impl Write, no_color: bool, no_symbols: bool) -> Result<(), String> {
    let mut entries: Vec<TraversalItem> = vec![TraversalItem::Node(root)];
    let mut pipes: Vec<bool> = Vec::new();

    loop {
        let element = match entries.pop() {
            Some(entry) => entry,
            None => break,
        };
        match element {
            TraversalItem::Node(e) => {
                let has_next = matches!(entries.last(), Some(TraversalItem::Node(_)));
                if let Some(name) = e.color_name(!no_color, &[]) {
                    if print_node(writer, &pipes, has_next, &name).is_err() {
                        return Err("The printing process has been interrupted!".to_string());
                    }
                }

                match e {
                    TreeNode::File(path) => {
                        if !no_symbols {
                            if let Some(lang) = get_lang(&path) {
                                if let Some((tree, source_code)) = get_cst_tree(&path, &lang) {
                                    pipes.push(has_next);
                                    let result = show_symbols(tree.root_node(), writer, no_color, &lang, source_code.as_bytes(), &mut pipes); // tree and source stay alive during symbol traversal
                                    pipes.pop();
                                    result?;
                                }
                            }
                        }
                    }
                    TreeNode::Directory(path) => {
                        entries.push(TraversalItem::EndBranch);
                        pipes.push(has_next);
                        if let Ok(subdir) = path.read_dir() {
                            let mut children: Vec<PathBuf> = Vec::new();
                            for entry in subdir {
                                match entry {
                                    Ok(entry) => children.push(entry.path()),
                                    Err(err) => return Err(format!("Error during resources reading: {}", err)),
                                }
                            }
                            children.sort_by_key(|path| path.to_string_lossy().to_lowercase());
                            children.reverse();
                            for child in children {
                                let node = if child.is_dir() {
                                    TreeNode::Directory(child)
                                } else if child.is_file() {
                                    TreeNode::File(child)
                                } else {
                                    continue;
                                };
                                entries.push(TraversalItem::Node(node));
                            }
                        }
                    }
                    TreeNode::Symbol(_) => {}
                }
            }
            TraversalItem::EndBranch => {
                pipes.pop();
            }
        }
    }

    Ok(())
}
