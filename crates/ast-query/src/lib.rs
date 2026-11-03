//! Which languages are read, what parses them, and the named queries asked of
//! them.
//!
//! Every grammar is compiled in, so this is one table rather than a file to
//! find: an extension names a language, a language carries its parser, and
//! nothing has to be installed beside the binary that links this crate.
//!
//! A template name and an outline both stand for an s-expression written
//! against one grammar's own node names, so they sit beside the table: adding
//! a language means one file rather than two that have to be kept in step.

use anyhow::{Context, Result};
use tree_sitter::{
    Language, Node, Parser, Query, QueryCursor, QueryError, StreamingIterator, Tree,
};
use tree_sitter_language::LanguageFn;

pub use tree_sitter;

/// This crate's version. Spans can differ between versions, so a caller that
/// stores them records this beside them.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// A language: what it is called, what parses it, and which crate the parser
/// came from.
pub struct Grammar {
    pub name: &'static str,
    pub extensions: &'static [&'static str],
    pub crate_name: &'static str,
    language: Option<LanguageFn>,
}

impl Grammar {
    /// The parser for this language, or `None` where the language has one that
    /// is not a tree-sitter grammar.
    pub fn language(&self) -> Option<Language> {
        self.language.map(Language::from)
    }
}

/// A grammar whose cargo feature is off is absent, so its extensions read as
/// unsupported.
///
/// One table, so that the language a file is read as and the parser that reads
/// it cannot disagree. Markdown is here without a grammar: comrak parses it.
pub static GRAMMARS: &[Grammar] = &[
    #[cfg(feature = "bash")]
    Grammar {
        name: "bash",
        extensions: &["sh", "bash", "zsh", "ksh"],
        crate_name: "tree-sitter-bash",
        language: Some(tree_sitter_bash::LANGUAGE),
    },
    #[cfg(feature = "c")]
    Grammar {
        name: "c",
        extensions: &["c", "h"],
        crate_name: "tree-sitter-c",
        language: Some(tree_sitter_c::LANGUAGE),
    },
    #[cfg(feature = "cpp")]
    Grammar {
        name: "cpp",
        extensions: &["cpp", "cc", "cxx", "hpp"],
        crate_name: "tree-sitter-cpp",
        language: Some(tree_sitter_cpp::LANGUAGE),
    },
    #[cfg(feature = "go")]
    Grammar {
        name: "go",
        extensions: &["go"],
        crate_name: "tree-sitter-go",
        language: Some(tree_sitter_go::LANGUAGE),
    },
    #[cfg(feature = "html")]
    Grammar {
        name: "html",
        extensions: &["html", "htm"],
        crate_name: "tree-sitter-html",
        language: Some(tree_sitter_html::LANGUAGE),
    },
    #[cfg(feature = "java")]
    Grammar {
        name: "java",
        extensions: &["java"],
        crate_name: "tree-sitter-java",
        language: Some(tree_sitter_java::LANGUAGE),
    },
    #[cfg(feature = "javascript")]
    Grammar {
        name: "javascript",
        extensions: &["js", "jsx", "mjs", "cjs"],
        crate_name: "tree-sitter-javascript",
        language: Some(tree_sitter_javascript::LANGUAGE),
    },
    #[cfg(feature = "json")]
    Grammar {
        name: "json",
        extensions: &["json"],
        crate_name: "tree-sitter-json",
        language: Some(tree_sitter_json::LANGUAGE),
    },
    #[cfg(feature = "lua")]
    Grammar {
        name: "lua",
        extensions: &["lua"],
        crate_name: "tree-sitter-lua",
        language: Some(tree_sitter_lua::LANGUAGE),
    },
    Grammar {
        name: "markdown",
        extensions: &["md", "markdown"],
        crate_name: "comrak",
        language: None,
    },
    #[cfg(feature = "nix")]
    Grammar {
        name: "nix",
        extensions: &["nix"],
        crate_name: "tree-sitter-nix",
        language: Some(tree_sitter_nix::LANGUAGE),
    },
    #[cfg(feature = "python")]
    Grammar {
        name: "python",
        extensions: &["py"],
        crate_name: "tree-sitter-python",
        language: Some(tree_sitter_python::LANGUAGE),
    },
    #[cfg(feature = "rust")]
    Grammar {
        name: "rust",
        extensions: &["rs"],
        crate_name: "tree-sitter-rust",
        language: Some(tree_sitter_rust::LANGUAGE),
    },
    #[cfg(feature = "swift")]
    Grammar {
        name: "swift",
        extensions: &["swift"],
        crate_name: "tree-sitter-swift",
        language: Some(tree_sitter_swift::LANGUAGE),
    },
    #[cfg(feature = "toml")]
    Grammar {
        name: "toml",
        extensions: &["toml"],
        crate_name: "tree-sitter-toml-ng",
        language: Some(tree_sitter_toml_ng::LANGUAGE),
    },
    #[cfg(feature = "typescript")]
    Grammar {
        name: "tsx",
        extensions: &["tsx"],
        crate_name: "tree-sitter-typescript",
        language: Some(tree_sitter_typescript::LANGUAGE_TSX),
    },
    #[cfg(feature = "typescript")]
    Grammar {
        name: "typescript",
        extensions: &["ts", "mts", "cts"],
        crate_name: "tree-sitter-typescript",
        language: Some(tree_sitter_typescript::LANGUAGE_TYPESCRIPT),
    },
    #[cfg(feature = "yaml")]
    Grammar {
        name: "yaml",
        extensions: &["yaml", "yml"],
        crate_name: "tree-sitter-yaml",
        language: Some(tree_sitter_yaml::LANGUAGE),
    },
];

/// The language an extension is read as, with or without a leading dot.
pub fn grammar_for_extension(ext: &str) -> Option<&'static Grammar> {
    let wanted = ext.trim_start_matches('.').to_ascii_lowercase();
    GRAMMARS
        .iter()
        .find(|grammar| grammar.extensions.contains(&wanted.as_str()))
}

/// The name of the language an extension is read as.
pub fn language_for_extension(ext: &str) -> Option<&'static str> {
    grammar_for_extension(ext).map(|grammar| grammar.name)
}

/// The name of the language an extension is read as, or an error naming the
/// extension.
pub fn language_name(ext: &str) -> Result<String> {
    language_for_extension(ext)
        .map(str::to_string)
        .with_context(|| format!("Unsupported extension: {}", ext))
}

/// The s-expression a named template stands for, or None when the language
/// has no such template.
///
/// A definition with a name carries it as `@name` inside the match, the way
/// tree-sitter's tags queries do. The capture is optional wherever the grammar
/// allows the definition without one, so adding it matches the same nodes as
/// leaving it out.
pub fn template_query(lang: &str, template: &str) -> Option<&'static str> {
    Some(match (lang, template) {
        // Rust
        ("rust", "functions") => "(function_item name: (_) @name) @function",
        ("rust", "classes") => "(struct_item name: (_) @name) @class",
        ("rust", "imports") => "(use_declaration) @import",
        ("rust", "traits") => "(trait_item name: (_) @name) @trait",
        ("rust", "impls") => "(impl_item type: (_) @name) @impl",

        // Python
        ("python", "functions") => "(function_definition name: (_) @name) @function",
        ("python", "classes") => "(class_definition name: (_) @name) @class",
        ("python", "imports") => "(import_statement) @import",

        // Go. A `type ( A ...; B ... )` group is one declaration with several
        // names, so `classes` names none rather than matching it once per name.
        ("go", "functions") => {
            "[(function_declaration name: (_) @name) (method_declaration name: (_) @name)] @function"
        }
        ("go", "classes") => "(type_declaration) @class",
        ("go", "imports") => "(import_declaration) @import",
        ("go", "interfaces") => {
            "(type_declaration (type_spec name: (_) @name type: (interface_type))) @interface"
        }
        ("go", "structs") => {
            "(type_declaration (type_spec name: (_) @name type: (struct_type))) @struct"
        }

        // JavaScript / TypeScript / TSX
        ("javascript" | "typescript" | "tsx", "functions") => {
            "[(function_declaration name: (_) @name) (arrow_function) (method_definition name: (_) @name)] @function"
        }
        ("javascript" | "typescript" | "tsx", "classes") => {
            "(class_declaration name: (_) @name) @class"
        }
        ("javascript" | "typescript" | "tsx", "imports") => "(import_statement) @import",

        // Java
        ("java", "functions") => "(method_declaration name: (_) @name) @function",
        ("java", "classes") => {
            "[(class_declaration name: (_) @name) (interface_declaration name: (_) @name)] @class"
        }
        ("java", "imports") => "(import_declaration) @import",

        // C / C++. A function returning a pointer wraps its declarator in a
        // pointer_declarator, so the name is optional rather than a filter.
        ("c" | "cpp", "functions") => {
            "(function_definition declarator: (function_declarator declarator: (_) @name)?) @function"
        }
        // C has no class_specifier, and naming a node a grammar does not have
        // is a query that will not compile rather than one that finds nothing.
        ("c", "classes") => "(struct_specifier name: (_)? @name) @class",
        ("cpp", "classes") => {
            "[(struct_specifier name: (_)? @name) (class_specifier name: (_)? @name)] @class"
        }
        ("c" | "cpp", "imports") => "(preproc_include) @import",
        ("c" | "cpp", "macros") => {
            "[(preproc_def name: (_) @name) (preproc_function_def name: (_) @name)] @macro"
        }

        // Bash
        ("bash", "functions") => "(function_definition name: (_) @name) @function",

        // Swift
        ("swift", "functions") => "(function_declaration name: (_) @name) @function",
        ("swift", "classes") => "(class_declaration name: (_) @name) @class",
        ("swift", "imports") => "(import_declaration) @import",

        _ => return None,
    })
}

/// Every kind of definition a language declares, as one query with a capture
/// per kind. `outline` used to borrow the `classes` and `functions` templates,
/// which name what several languages have in common rather than what any one
/// of them declares: a Rust `enum`, a TypeScript `interface` and a C `typedef`
/// were each absent from a listing that says it holds the file's definitions.
///
/// Node names are the grammar's own, read from `outline --sexp` rather than
/// guessed. A name a grammar does not have is a query that will not compile,
/// and the caller below passes over a query that will not compile, so a wrong
/// name here is a language that silently lists nothing.
pub fn outline_query(lang: &str) -> Option<&'static str> {
    Some(match lang {
        "rust" => {
            "(function_item) @function
             (struct_item) @struct
             (union_item) @struct
             (enum_item) @enum
             (trait_item) @trait
             (type_item) @type
             (const_item) @const
             (static_item) @const
             (macro_definition) @macro
             (mod_item) @module"
        }
        "python" => {
            "(function_definition) @function
             (class_definition) @class"
        }
        "go" => {
            "(function_declaration) @function
             (method_declaration) @function
             (type_declaration (type_spec type: (interface_type))) @interface
             (type_declaration (type_spec type: (struct_type))) @struct
             (const_declaration) @const"
        }
        // TypeScript's own declarations on top of what JavaScript has. `tsx`
        // is the same grammar with JSX, so it takes the same list.
        "typescript" | "tsx" => {
            "(function_declaration) @function
             (method_definition) @function
             (class_declaration) @class
             (abstract_class_declaration) @class
             (interface_declaration) @interface
             (type_alias_declaration) @type
             (enum_declaration) @enum"
        }
        "javascript" => {
            "(function_declaration) @function
             (method_definition) @function
             (class_declaration) @class"
        }
        "java" => {
            "(method_declaration) @function
             (constructor_declaration) @function
             (class_declaration) @class
             (interface_declaration) @interface
             (enum_declaration) @enum
             (record_declaration) @record"
        }
        "c" => {
            "(function_definition) @function
             (struct_specifier) @struct
             (union_specifier) @struct
             (enum_specifier) @enum
             (type_definition) @type"
        }
        "cpp" => {
            "(function_definition) @function
             (struct_specifier) @struct
             (class_specifier) @class
             (union_specifier) @struct
             (enum_specifier) @enum
             (type_definition) @type
             (namespace_definition) @module"
        }
        // A struct and an enum are `class_declaration` in this grammar, so one
        // capture covers all three and the signature line tells them apart.
        "swift" => {
            "(function_declaration) @function
             (class_declaration) @class
             (protocol_declaration) @protocol"
        }
        "bash" => "(function_definition) @function",
        "lua" => "(function_declaration) @function",
        _ => return None,
    })
}

/// Parse `code` with the grammar for `ext`, with a parser of its own.
pub fn parse(ext: &str, code: &str) -> Result<(Tree, Language)> {
    let grammar = grammar_for_extension(ext)
        .with_context(|| format!("Unsupported file extension: {}", ext))?;
    let language = grammar
        .language()
        .with_context(|| format!("No tree-sitter grammar for {}", grammar.name))?;
    let mut parser = Parser::new();
    parser
        .set_language(&language)
        .with_context(|| format!("Failed to set the {} grammar on a parser", grammar.name))?;
    let tree = parser.parse(code, None).context("Failed to parse code")?;
    Ok((tree, language))
}

/// One node a query captured, with the text of the `@name` captured in the
/// same match. `@name` itself is never a capture here: it names the others.
pub struct Capture<'tree> {
    pub capture_name: String,
    pub node: Node<'tree>,
    pub name: Option<String>,
}

/// Run `query` over `root`, in match order. An error is the grammar refusing
/// the query, which is a different answer from a query that matched nothing.
pub fn run_query<'tree>(
    language: &Language,
    root: Node<'tree>,
    code: &str,
    query: &str,
) -> Result<Vec<Capture<'tree>>, QueryError> {
    let query = Query::new(language, query)?;
    let names = query.capture_names();
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(&query, root, code.as_bytes());
    let mut captures = Vec::new();
    while let Some(m) = matches.next() {
        let name = m
            .captures()
            .iter()
            .find(|c| names[c.index as usize] == "name")
            .and_then(|c| c.node.utf8_text(code.as_bytes()).ok())
            .map(str::to_string);
        for c in m.captures() {
            let capture_name = names[c.index as usize];
            if capture_name != "name" {
                captures.push(Capture {
                    capture_name: capture_name.to_string(),
                    node: c.node,
                    name: name.clone(),
                });
            }
        }
    }
    Ok(captures)
}

/// What a template found: the capture it stands for, the definition's name
/// when it has one, and the lines it spans, 1-indexed and inclusive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub capture_name: String,
    pub name: Option<String>,
    pub start_line: usize,
    pub end_line: usize,
    /// The grammar recovered from an error inside this node, so what it
    /// captured may be something else read as a definition.
    pub has_error: bool,
}

/// Parse `code` as the language `ext` names and run the named `template` over
/// it. An error is an extension no grammar covers or a template the language
/// does not have.
pub fn template(ext: &str, code: &str, template: &str) -> Result<Vec<Span>> {
    let lang = language_name(ext)?;
    let query = template_query(&lang, template)
        .with_context(|| format!("No template '{}' for {}", template, lang))?;
    let (tree, language) = parse(ext, code)?;
    let captures = run_query(&language, tree.root_node(), code, query)
        .map_err(|e| anyhow::anyhow!("{:?}", e))?;
    Ok(captures
        .into_iter()
        .map(|c| Span {
            capture_name: c.capture_name,
            name: c.name,
            start_line: c.node.start_position().row + 1,
            end_line: c.node.end_position().row + 1,
            has_error: c.node.has_error(),
        })
        .collect())
}

// The cases below read Rust, C and JavaScript.
#[cfg(all(test, feature = "rust", feature = "c", feature = "javascript"))]
mod tests {
    use super::*;

    fn names(spans: &[Span]) -> Vec<Option<&str>> {
        spans.iter().map(|s| s.name.as_deref()).collect()
    }

    #[test]
    fn every_template_compiles_under_its_grammar() {
        let templates = [
            "functions",
            "classes",
            "imports",
            "traits",
            "impls",
            "interfaces",
            "structs",
            "macros",
        ];
        for grammar in GRAMMARS {
            let Some(language) = grammar.language() else {
                continue;
            };
            for template in templates {
                if let Some(query) = template_query(grammar.name, template) {
                    Query::new(&language, query).unwrap_or_else(|e| {
                        panic!("{} {} does not compile: {:?}", grammar.name, template, e)
                    });
                }
            }
            if let Some(query) = outline_query(grammar.name) {
                Query::new(&language, query).unwrap_or_else(|e| {
                    panic!("{} outline does not compile: {:?}", grammar.name, e)
                });
            }
        }
    }

    #[test]
    fn a_template_answers_with_the_name_and_the_lines() {
        let spans = template("rs", "fn alpha() {\n}\n\nfn beta() {}\n", "functions").unwrap();
        assert_eq!(
            spans,
            vec![
                Span {
                    capture_name: "function".into(),
                    name: Some("alpha".into()),
                    start_line: 1,
                    end_line: 2,
                    has_error: false,
                },
                Span {
                    capture_name: "function".into(),
                    name: Some("beta".into()),
                    start_line: 4,
                    end_line: 4,
                    has_error: false,
                },
            ]
        );
    }

    #[test]
    fn a_definition_without_a_name_is_still_found_once() {
        let c = "int *make(void) { return 0; }\nint plain(void) { return 0; }\n";
        assert_eq!(
            names(&template("c", c, "functions").unwrap()),
            vec![None, Some("plain")]
        );

        let js = "const f = () => 1;\nfunction g() {}\n";
        assert_eq!(
            names(&template("js", js, "functions").unwrap()),
            vec![None, Some("g")]
        );

        let structs = "struct named { int a; };\nstruct { int b; } anon;\n";
        assert_eq!(
            names(&template("c", structs, "classes").unwrap()),
            vec![Some("named"), None]
        );
    }

    #[test]
    fn a_span_says_when_the_grammar_recovered_inside_it() {
        let spans = template("rs", "fn broken() { let = ; }\nfn fine() {}\n", "functions").unwrap();
        let flags: Vec<_> = spans
            .iter()
            .map(|s| (s.name.as_deref(), s.has_error))
            .collect();
        assert_eq!(flags, vec![(Some("broken"), true), (Some("fine"), false)]);
    }

    #[test]
    fn refuses_what_it_does_not_carry() {
        assert!(template("unheardof", "x", "functions").is_err());
        assert!(template("rs", "fn a() {}", "macros").is_err());
    }
}
