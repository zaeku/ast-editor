//! Which languages the tool reads, what reads them, and what it asks them.
//!
//! The table and its queries live in `ast-query`, which other programs link
//! too. Every grammar there is compiled in at a version `Cargo.lock` pins
//! (D-01M28RAGW19ZZC), and what this file adds is the binary's report of those
//! versions.

use anyhow::Result;

pub(crate) use ast_query::{
    grammar_for_extension, language_for_extension, language_name, outline_query, template_query,
    GRAMMARS,
};

include!(concat!(env!("OUT_DIR"), "/grammar_versions.rs"));

/// The version of a grammar crate compiled in, as Cargo.lock pinned it.
fn version(grammar: &ast_query::Grammar) -> &'static str {
    GRAMMAR_VERSIONS
        .iter()
        .find(|(package, _)| *package == grammar.crate_name)
        .map(|(_, version)| *version)
        .unwrap_or("unknown")
}

/// Every language the binary carries, in the order `--version` reports them:
/// what it is called, the grammar's version, and the extensions it claims.
pub(crate) fn describe_languages() -> Result<Vec<(String, String, String)>> {
    Ok(GRAMMARS
        .iter()
        .map(|grammar| {
            (
                grammar.name.to_string(),
                version(grammar).to_string(),
                grammar
                    .extensions
                    .iter()
                    .map(|extension| format!(".{extension}"))
                    .collect::<Vec<_>>()
                    .join(" "),
            )
        })
        .collect())
}
