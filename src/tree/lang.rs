use std::path::Path;
use tree_sitter::Language;
use tree_sitter_python::LANGUAGE as LANG_PYTHON;
use tree_sitter_rust::LANGUAGE as LANG_RUST;
use tree_sitter_java::LANGUAGE as LANG_JAVA;

pub struct LangSyntax {  // contains the right names for every supported lang parser sintax
    pub declaration_kinds: &'static [&'static str],
}

pub enum SupportedLang {
    Python,
    Rust,
    Java,
}

impl SupportedLang {
    pub fn set_parser(&self) -> Language {  // this function sets the correct parser for the language
        match self {
            SupportedLang::Python => LANG_PYTHON.into(),
            SupportedLang::Rust => LANG_RUST.into(),
            SupportedLang::Java => LANG_JAVA.into(),
        }
    }

    pub fn get_language_syntax(&self) -> LangSyntax {
        match self {
            SupportedLang::Python => LangSyntax {
                declaration_kinds: &["class_definition", "function_definition"],
            },
            SupportedLang::Java => LangSyntax {
                declaration_kinds: &["class_declaration", "interface_declaration", "enum_declaration", "method_declaration", "constructor_declaration"],
            },
            SupportedLang::Rust => LangSyntax {
                declaration_kinds: &["struct_item", "enum_item", "trait_item", "function_item", "impl_item", "declaration_list"],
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