//! Shared Rust support for mutation testing.
//!
//! Keeps the shared mutation operations separate from the Git-specific controls.
//! See the accepted comparison and removal protocol in
//! `doc/planning/git-policy-cli-typescript-to-rust.md`.

/// Refusal messages and the error type shared by the Rust module scanners.
pub mod rust_module_error;

/// Insertion-ordered sets of names used by the scanners.
pub mod rust_module_string_set;

/// Lexical path resolution and source reading for the scanners.
pub mod rust_module_paths;

/// Rust lexical token scanner used by the module and import scanners.
pub mod rust_module_tokens;

/// `mod name;` declarations,
/// path attributes and inline module nesting.
pub mod rust_module_declarations;

/// Names a file references through crate roots and root re-exports.
pub mod rust_module_scan;

/// Cargo target discovery from `Cargo.toml`.
pub mod rust_module_cargo_targets;

/// Target module trees,
/// file references and root re-exports.
pub mod rust_module_target_scan;

/// Test scopes that can reach mutated files,
/// as nextest filtersets.
pub mod rust_module_test_scope;

/// Repository-wide mutant kinds excluded from campaigns.
pub mod rust_module_excluded_mutants;

/// Shared fixture readers and disposable crate copies for the scanner tests.
#[cfg(test)]
mod rust_module_test_support;

/// Assertion helpers for the captured scanner fixture suites.
#[cfg(test)]
mod rust_module_test_cases;
