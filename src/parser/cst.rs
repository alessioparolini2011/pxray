use std::fs;
use std::path::Path;
use tree_sitter::{Language, Parser, Query, QueryCursor, StreamingIterator};
use tree_sitter_python::LANGUAGE as LANG_PYTHON;
use tree_sitter_rust::LANGUAGE as LANG_RUST;
use tree_sitter_java::LANGUAGE as LANG_JAVA;
use colored::Colorize;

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
pub fn get_ast_structures(path: &Path) -> Option<Vec<String>> {
    let mut symbols: Vec<String> = vec![];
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
    while let Some(m) = matches.next() { // advances through each matched pattern
        for capture in m.captures() { // iterates over captured sub-nodes
            let capture_name = &query.capture_names()[capture.index as usize];
            let node_text = &source_code[capture.node.byte_range()];
            symbols.push(format!("{} {}", capture_name.color("#88C0D0"), node_text.color("#A3BE8C")).to_string());
        }
    }
    Some(symbols)
}