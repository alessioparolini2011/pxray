use std::path::PathBuf;

enum Node {  // these nodes rapresent the different types of possibile nodes ths parser might find in the tree
    Directory(PathBuf),
    File(PathBuf),
    Class(String),
    Function(String),
    Method(String),
}

impl Node {
    fn show_name(&self) -> String {
        match self {
            Node::Directory(p) | Node::File(p) => p.file_name().unwrap_or_default().to_string_lossy().to_string(),
            Node::Class(name) | Node::Function(name) | Node::Method(name) => name.to_string()
        }
    }
}