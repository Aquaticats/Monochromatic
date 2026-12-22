//! What:
//!  What the import scanners read out of one Rust file's tokens:
//!  referenced modules and root re-exports.
//! Why:
//!  Test scope follows `use` paths,
//!  root globs,
//!  root re-exports and `include!` calls
//!  without running Cargo,
//!  over-approximating so a reachable test is not missed.
//!  Captured from `package/mutation-test/cli-cargo-mutants/src/rust-module-scan.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { everyModule, referencedNames, rootReexports } from './rust-module-scan.ts';
//! ```

/// Import the insertion-ordered name set that matches a JavaScript set.
use crate::rust_module_string_set::StringSet;
/// Import token kinds and punctuation checks for path scanning.
use crate::rust_module_tokens::{
    RustToken,
    TokenKind,
    is_punct,
};
/// Import the sorted map carrying root re-export sources.
use std::collections::BTreeMap;

/// Name that stands for every module of the crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const everyModule = '*';
/// ```
pub const EVERY_MODULE: &str = "*";

/// Add the names a `use` group opens at its first nesting level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addGroupNames(tokens, open, names): boolean { ... }
/// ```
fn add_group_names(
    tokens: &[RustToken],
    open: usize,
    names: &mut StringSet,
) -> bool {
    // Open-brace depth, started at zero before the opening brace is read.
    let mut depth: usize = 0;
    // Whether the next identifier at the first level starts a group item.
    let mut item_start: bool = false;
    // Whether a glob was listed at the first level.
    let mut glob: bool = false;
    // Current token position.
    let mut index: usize = open;
    while index < tokens.len() {
        // Token at the current position.
        let token: &RustToken = &tokens[index];
        if is_punct(tokens, index, "{") {
            depth += 1;
            item_start = depth == 1;
        } else if is_punct(tokens, index, "}") {
            depth -= 1;
            if depth == 0 {
                return glob;
            }
        } else if is_punct(tokens, index, ",") && depth == 1 {
            item_start = true;
        } else if item_start && token.kind == TokenKind::Ident && depth == 1 {
            names.insert(token.text.clone());
            item_start = false;
        } else {
            if is_punct(tokens, index, "*") && depth == 1 {
                glob = true;
            }
            item_start = false;
        }
        index += 1;
    }
    return glob;
}

/// List the names a file reaches through a path starting at one of the given roots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function referencedNames({ tokens, roots, depth }): Set<string> { ... }
/// ```
pub fn referenced_names(
    tokens: &[RustToken],
    roots: &StringSet,
    depth: usize,
) -> StringSet {
    // Names found so far.
    let mut names: StringSet = StringSet::new();
    for index in 0..tokens.len() {
        // Token at the current position.
        let token: &RustToken = &tokens[index];
        if token.kind == TokenKind::Ident
            && token.text == "include"
            && is_punct(tokens, index + 1, "!")
        {
            names.insert(String::from(EVERY_MODULE));
        }
        if token.kind != TokenKind::Ident
            || !roots.contains(&token.text)
            || tokens
                .get(index + 1)
                .map(|found| return found.text.as_str())
                != Some("::")
        {
            continue;
        }
        // Index of the token after the root and its separator.
        let mut next: usize = index + 2;
        // How many `super` steps the path takes.
        let mut steps: usize = if token.text == "super" { 1 } else { 0 };
        while tokens.get(next).map(|found| return found.text.as_str()) == Some("super")
            && tokens.get(next + 1).map(|found| return found.text.as_str()) == Some("::")
        {
            next += 2;
            steps += 1;
        }
        // Token that names the first segment after the root.
        let first: Option<&RustToken> = tokens.get(next);
        // Whether the path ends at the crate root.
        let at_root: bool = if token.text == "super" {
            steps == depth
        } else {
            token.text != "self"
        };
        // Whether the path imports everything the root holds.
        let glob: bool = is_punct(tokens, next, "*")
            || (is_punct(tokens, next, "{") && add_group_names(tokens, next, &mut names));
        if at_root && glob {
            // Every identifier of the file is brought into scope.
            for each in tokens {
                if each.kind == TokenKind::Ident {
                    names.insert(each.text.clone());
                }
            }
        } else if let Some(segment) = first
            && segment.kind == TokenKind::Ident
        {
            names.insert(segment.text.clone());
        }
    }
    names.remove("self");
    names.remove("super");
    names.remove("crate");
    return names;
}

/// List what a root module re-exports with `use`,
/// by the module each name may come from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rootReexports(tokens: RustToken[]): Map<string, string[]> { ... }
/// ```
pub fn root_reexports(tokens: &[RustToken]) -> BTreeMap<String, Vec<String>> {
    // Item names and the modules they may come from.
    let mut sources: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for index in 0..tokens.len() {
        if tokens[index].kind != TokenKind::Ident || tokens[index].text != "use" {
            continue;
        }
        // Index of the statement's semicolon, or the token count when absent.
        let mut end: usize = tokens.len();
        for at in (index + 1)..tokens.len() {
            if is_punct(tokens, at, ";") {
                end = at;
                break;
            }
        }
        // Statement tokens after `use` without path separators.
        let mut statement: Vec<&RustToken> = Vec::new();
        for token in &tokens[index + 1..end] {
            if token.kind == TokenKind::Punct && token.text == "::" {
                continue;
            }
            statement.push(token);
        }
        // Statement without a leading `crate` or `self`.
        let mut rest_start: usize = 0;
        if let Some(first) = statement.first()
            && (first.text == "crate" || first.text == "self")
        {
            rest_start = 1;
        }
        // Statement after the leading keyword.
        let rest: &[&RustToken] = &statement[rest_start..];
        // Module the statement takes names from.
        let module: &RustToken = match rest.first() {
            Some(found) => *found,
            None => continue,
        };
        if module.kind != TokenKind::Ident {
            continue;
        }
        // Statement tokens after the module name.
        let items: &[&RustToken] = &rest[1..];
        for item in items {
            if item.kind == TokenKind::Ident {
                if item.text == "self" || item.text == "as" {
                    continue;
                }
                sources
                    .entry(item.text.clone())
                    .or_default()
                    .push(module.text.clone());
            } else if item.kind == TokenKind::Punct && item.text == "*" {
                sources
                    .entry(String::from(EVERY_MODULE))
                    .or_default()
                    .push(module.text.clone());
            }
        }
    }
    return sources;
}

/// Captured reference and root re-export fixture cases.
#[cfg(test)]
#[path = "rust_module_scan_cases_tests.rs"]
mod tests;
