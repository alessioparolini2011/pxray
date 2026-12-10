use std::path::PathBuf;
use colored::Colorize;

struct RawSymbol {
    name: String,  // the symbol name
    range: std::ops::Range<usize>  // his range
}
pub enum Node {  // these nodes rapresent the different types of possibile nodes ths parser might find in the tree
    Directory(PathBuf),  // a classic OS directory
    File(PathBuf),  // a classic OS file
    Class(RawSymbol),  // a code container (represents a generic structure that contains ohter symbols like classes or structs and their impl)
    Function(RawSymbol),  // a function
    Method(RawSymbol),  // a function inside a class
}
impl Node {
    fn show_name(&self) -> String {  // return the String with the effective object name
        match self {
            Node::Directory(p) | Node::File(p) => p.file_name().unwrap_or_default().to_string_lossy().to_string(),
            Node::Class(sym) | Node::Function(sym) | Node::Method(sym) => sym.name.to_string()
        }
    }
    pub fn color_name(&self, color: bool)-> String {
        match self {
            Node::Directory(_) => if color {self.show_name().green().to_string()} else {self.show_name()},
            Node::File(_) => if color {self.show_name().blue().to_string()} else {self.show_name()},
            Node::Class(_) => if color {self.show_name().magenta().to_string()} else {self.show_name()},
            Node::Function(_) => if color {self.show_name().red().to_string()} else {self.show_name()},
            Node::Method(_) => if color {self.show_name().cyan().to_string()} else {self.show_name()},
        }
    }
}