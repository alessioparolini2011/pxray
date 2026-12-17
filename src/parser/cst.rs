use std::fs;
use std::path::Path;
use tree_sitter::{Language, Parser, Tree};
use tree_sitter_python::LANGUAGE as LANG_PYTHON;
use tree_sitter_rust::LANGUAGE as LANG_RUST;
use tree_sitter_java::LANGUAGE as LANG_JAVA;
use super::utils::TreeNode;

struct LangSyntax {  // contains the right names for every supported lang parser sintax
    pub declaration_kinds: &'static [&'static str],
}

pub enum SupportedLang {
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

    fn get_language_syntax(&self) -> LangSyntax {
        match self {
            SupportedLang::Python => LangSyntax {
                declaration_kinds: &["class_definition", "function_definition"],
            },
            SupportedLang::Java => LangSyntax {
                declaration_kinds: &["class_declaration", "interface_declaration", "enum_declaration", "method_declaration", "constructor_declaration"],
            },
            SupportedLang::Rust => LangSyntax {
                declaration_kinds: &["struct_item", "enum_item", "trait_item", "function_item"],
            }
        }
    }
}

pub fn get_lang(path: &Path)-> Option<SupportedLang> {
    let extension = path.extension().and_then(|ext| ext.to_str()).unwrap_or_default();
    match extension {  // match the extension with the related language
        "py" | "pyw" | "pyi" => Some(SupportedLang::Python),
        "rs" => Some(SupportedLang::Rust),
        "java" => Some(SupportedLang::Java),
        _ => None
    }
}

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

pub fn get_children<'n>(node: tree_sitter::Node<'n>, lang: &SupportedLang, source_code: &[u8], get_whole_sign: bool)-> Vec<Option<TreeNode<'n>>> {
    let mut children: Vec<Option<TreeNode>> = Vec::new();
    let lang_declaration_syntax = lang.get_language_syntax().declaration_kinds;
    let target_node = node.child_by_field_name("body").unwrap_or(node);  // gets the body if it exists, otherwise uses the node itself
    let mut cursor = target_node.walk();
    for child in target_node.named_children(&mut cursor) {  // analyzes every child node in the body
        if lang_declaration_syntax.contains(&child.kind()) {
            let text = if get_whole_sign {
                if let Some(body) = child.child_by_field_name("body") {
                    let start = child.start_byte();
                    let end = body.start_byte();
                    std::str::from_utf8(&source_code[start..end])
                        .unwrap_or_default()
                        .trim_end()
                        .to_string()
                } else {
                    child.utf8_text(source_code).unwrap_or_default().to_string()
                }
            } else {
                child
                    .child_by_field_name("name")
                    .map(|n| n.utf8_text(source_code).unwrap_or_default().to_string())
                    .unwrap_or_default()
            };
                children.push(Some(TreeNode::Symbol(text, child)));
            }
        }
    children.reverse();  // reverses the order so the stack reads them top-to-bottom
    children
}
