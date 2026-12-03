use std::fs;
use std::path::Path;
use tree_sitter::{Language, Parser, Query, QueryCursor, StreamingIterator};
use tree_sitter_python::LANGUAGE as LANG_PYTHON;
use tree_sitter_rust::LANGUAGE as LANG_RUST;
use tree_sitter_java::LANGUAGE as LANG_JAVA;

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
            SupportedLang::Python => "
                (source_file (function_definition name: (identifier) @func.name))
                ",
            SupportedLang::Rust => "
                (source_file (function_item name: (identifier) @func.name))
                ",
            SupportedLang::Java => "
                (source_file (function_item name: (identifier) @func.name))
                ",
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
pub fn get_ast_structures(path: &Path) -> Option<String> {
    let lang = match get_lang(path) {  // configuration of the right language
        Some(l) => l,
        None => return None,
    };
    let source_code = match fs::read_to_string(path) {  // reading the file content
        Ok(s) => s,
        Err(_) => return Some("Error during file reading".to_string()),
    };
    let mut parser = Parser::new();
    let language = lang.set_parser();
    if parser.set_language(&language).is_err() { // checks if language can be configured
        return Some("Error during code analyzing".to_string());
    }
    let tree = match parser.parse(&source_code, None) { // parses source code into ast
        Some(t) => t,
        None => return Some("Error during code analyzing".to_string()),
    };
    let query_str = lang.get_query_source();
    let query = match Query::new(&language, query_str) { // compiles query pattern
        Ok(q) => q,
        Err(_) => return Some("Error during code analyzing".to_string()),
    };
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(&query, tree.root_node(), source_code.as_bytes()); // initializes streaming iterator
    while let Some(m) = matches.next() { // advances through each matched pattern
        for capture in m.captures() { // iterates over captured sub-nodes
            let node_text = &source_code[capture.node.byte_range()];
            return Some(format!("Found function: {}", node_text));
        }
    }
    Some("There's nothing to see here!".to_string())
}