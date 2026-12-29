use std::path::PathBuf;
use colored::Colorize;
use tree_sitter::Node;
pub enum TreeNode<'n> {  // these nodes rapresent the different types of possibile nodes ths parser might find in the tree
    Directory(PathBuf),  // a classic OS directory
    File(PathBuf),  // a classic OS file
    Symbol(Node<'n>),  // a code symbol name (a class, a function, an impl...)
}

pub enum TraversalItem<'n> {
    Node(TreeNode<'n>),
    EndBranch,
}

impl<'n> TreeNode<'n> {
    pub fn show_name(&self, source_code: Option<&[u8]>) -> String {  // return the String with the effective object name
        match self {
            TreeNode::Directory(p) | TreeNode::File(p) => p.file_name().unwrap_or_default().to_string_lossy().to_string(),
            TreeNode::Symbol(node) => {
                let Some(source_code) = source_code else {
                    return String::new();
                };
                let end_byte = node.child_by_field_name("name").map(|name| name.end_byte()).unwrap_or_else(|| node.end_byte());
                source_code.get(node.start_byte()..end_byte).and_then(|text| std::str::from_utf8(text).ok()).map(str::to_string).unwrap_or_else(|| node.utf8_text(source_code).unwrap_or_default().to_string())
            }
        }
    }
    pub fn color_name(&self, color: bool, source_code: Option<&[u8]>) -> Option<String> {
        let name = self.show_name(source_code);  // getting the name of the node
        match self {
            TreeNode::Directory(_) => {
                if color {
                    Some(name.green().to_string())
                } else {
                    Some(name)
                }
            }
            TreeNode::File(_) => Some(name),
            TreeNode::Symbol(_) => {
                if name.is_empty() {
                    None
                } else if color {
                    Some(name.cyan().to_string())
                } else {
                    Some(name)
                }
            }
        }
    }
}
