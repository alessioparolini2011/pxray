use std::fs;
use std::path::Path;
use super::types::TreeNode;
use super::lang::SupportedLang;
use tree_sitter::{Parser, Tree};

pub fn get_cst_tree(path: &Path, lang: &SupportedLang) -> Option<(Tree, String)> {
    let source_code = match fs::read_to_string(path) {  // reading the file content
        Ok(s) => s,
        Err(_) => return None,
    };
    let mut parser = Parser::new();
    let language = lang.set_parser();
    if parser.set_language(&language).is_err() { // checks if language can be configured
        return None;
    }
    let tree =parser.parse(&source_code, None)?;
    Some((tree, source_code))
}

pub fn get_children<'n>(node: tree_sitter::Node<'n>, _lang: &SupportedLang, _source_code: &[u8]) -> Vec<TreeNode<'n>> {
    let mut children: Vec<TreeNode> = Vec::new();
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        children.push(TreeNode::Symbol(child));
    }
    children.reverse(); // reverses the order so the stack reads them top-to-bottom
    children
}
