use std::path::PathBuf;
use colored::Colorize;
use tree_sitter::Node;
pub enum TreeNode<'n> {  // these nodes rapresent the different types of possibile nodes ths parser might find in the tree
    Directory(PathBuf),  // a classic OS directory
    File(PathBuf),  // a classic OS file
    Symbol(String, Node<'n>),  // a code symbol name (a class, a function, an impl...)
}
impl<'n> TreeNode<'n> {
    fn show_name(&self) -> String {  // return the String with the effective object name
        match self {
            TreeNode::Directory(p) | TreeNode::File(p) => p.file_name().unwrap_or_default().to_string_lossy().to_string(),
            TreeNode::Symbol(s, _) => s.to_string()
        }
    }
    pub fn color_name(&self, color: bool)-> String {
        match self {
            TreeNode::Directory(_) => if color {self.show_name().red().to_string()} else {self.show_name()},
            TreeNode::File(_) => self.show_name(), // files are blank
            TreeNode::Symbol(_, _) => if color {self.show_name().magenta().to_string()} else {self.show_name()}
        }
    }
}

pub fn print_node(pipes: &str, connector: &str, content: &str) {
    println!("{}{} {}", pipes, connector, content);  // format the corret indentation and the node for the content
}