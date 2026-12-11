use std::fs;
use std::path::Path;
use tree_sitter::{Language, Parser, Query, QueryCursor, StreamingIterator};
use tree_sitter_python::LANGUAGE as LANG_PYTHON;
use tree_sitter_rust::LANGUAGE as LANG_RUST;
use tree_sitter_java::LANGUAGE as LANG_JAVA;
use crate::parser::utils::TreeNode::{Class, Function};
use super::utils::TreeNode;

struct LangSyntax {  // contains the right names for every supported lang parser sintax
    pub class_kinds: &'static [&'static str],
    pub function_kinds: &'static [&'static str]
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
    fn get_query_source(&self) -> &'static str {  // this function match the correct pattern for every query
        match self {
            SupportedLang::Python => include_str!("queries/python.scm"),
            SupportedLang::Rust => include_str!("queries/rust.scm"),
            SupportedLang::Java => include_str!("queries/java.scm"),
        }
    }

    fn get_language_syntax(&self) -> LangSyntax {
        match self {
            SupportedLang::Python => LangSyntax {
                class_kinds: &["class_definition"],
                function_kinds: &["function_definition"],
            },
            SupportedLang::Java => LangSyntax {
                class_kinds: &["class_declaration", "interface_declaration"],
                function_kinds: &["method_declaration", "constructor_declaration"],
            },
            SupportedLang::Rust => LangSyntax {
                class_kinds: &["struct_item", "enum_item", "trait_item"],
                function_kinds: &["function_item"],
            }
        }
    }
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

fn get_members(node: tree_sitter::Node, lang: &SupportedLang, source_code: &[u8]) -> Option<Vec<Option<TreeNode>>> {
    let mut children: Vec<Option<TreeNode>> = Vec::new();
    let lang_class_syntax = lang.get_language_syntax().class_kinds;
    let lang_func_syntax = lang.get_language_syntax().function_kinds;

    if let Some(body_node) = node.child_by_field_name("body") {  // gets the body
        let mut cursor = body_node.walk();
        for child in body_node.named_children(&mut cursor) {  // analyzes every child node in the body
            if lang_class_syntax.contains(&child.kind()) {
                if let Some(name_node) = child.child_by_field_name("name") {
                    let name = name_node.utf8_text(&source_code).unwrap_or_default().to_string();
                    children.push(Some(Class(name)));
                }
            }
            if lang_func_syntax.contains(&child.kind()) {
                if let Some(name_node) = child.child_by_field_name("name") {
                    let name = name_node.utf8_text(&source_code).unwrap_or_default().to_string();
                    children.push(Some(Function(name)))
                }
            }
        }
        return Some(children);
    }
    None
}

pub fn get_ast_structures(path: &Path) -> Option<Vec<TreeNode>> {
    let lang = match get_lang(path) {  // configuration of the right language
        Some(l) => l,
        None => return None,
    };
    let source_code = match fs::read_to_string(path) {  // reading the file content
        Ok(s) => s,
        Err(_) => return None,
    };
    let mut parser = Parser::new();
    let language = lang.set_parser();
    if parser.set_language(&language).is_err() { // checks if language can be configured
        return None;
    }
    let tree = match parser.parse(&source_code, None) { // parses source code into ast
        Some(t) => t,
        None => return None,
    };
    let query_str = lang.get_query_source();
    let query = match Query::new(&language, query_str) { // compiles query pattern
        Ok(q) => q,
        Err(_) => return None,
    };
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(&query, tree.root_node(), source_code.as_bytes()); // initializes streaming iterator
    let mut symbols: Vec<Option<TreeNode>> = vec![];
    while let Some(m) = matches.next() { // advances through each matched pattern
        for c in m.captures() {
            
            if let Some(subsymbols) = get_members(c.node, &lang, &source_code.as_bytes()) {
               
            }
        }
    }
    None
}
