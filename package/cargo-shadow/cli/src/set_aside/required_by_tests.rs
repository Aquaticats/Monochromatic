//! The unit tests of the chain that requires a refused release,
//! and of the nearest requiring crate that was locked at an older version before this run.

// What: `use ...;` imports names from a sibling module so the tests can name them unqualified.
// Why: the tests compare the function's answers with these two types directly.
//
// In TS you'd write (pseudocode):
// ```ts
// import { HeldBackCandidate, holdBackCandidates } from './required_by.ts';
// ```
use super::{
    HeldBackCandidate,
    hold_back_candidates,
};

const REGISTRY: &str = "registry+https://github.com/rust-lang/crates.io-index";

/// Builds one package table line for a fixture lockfile.
fn package(
    name: &str,
    version: &str,
    source: &str,
    dependencies: &[&str],
) -> String {
    let mut text: String = format!("\n[[package]]\nname = \"{name}\"\nversion = \"{version}\"\n");
    if !source.is_empty() {
        text.push_str(&format!("source = \"{source}\"\n"));
    }
    if !dependencies.is_empty() {
        text.push_str("dependencies = [");
        let mut first: bool = true;
        for dependency in dependencies {
            if !first {
                text.push_str(", ");
            }
            first = false;
            text.push_str(&format!("\"{dependency}\""));
        }
        text.push_str("]\n");
    }
    return text;
}

/// Builds a lockfile from package tables in the order given.
fn lock(entries: &[String]) -> String {
    let mut text: String = "version = 4\n".to_string();
    for entry in entries {
        text.push_str(entry);
    }
    return text;
}

/// Builds one held-back candidate from the three version texts.
fn candidate(
    name: &str,
    current: &str,
    locked: &str,
) -> HeldBackCandidate {
    return HeldBackCandidate {
        name: name.to_string(),
        current_version: current.to_string(),
        locked_version: locked.to_string(),
    };
}

#[test]
fn the_nearest_requiring_crate_with_an_older_locked_version_comes_first() {
    let current: String = lock(&[
        package("fixture", "0.1.0", "", &["jsonschema"]),
        package("jsonschema", "0.68.0", REGISTRY, &["email_address"]),
        package("email_address", "0.3.1", REGISTRY, &["diesel"]),
        package("diesel", "2.4.1", REGISTRY, &["sqlstate"]),
        package("sqlstate", "0.2.0", REGISTRY, &[]),
    ]);
    let before: String = lock(&[
        package("fixture", "0.1.0", "", &["jsonschema"]),
        package("jsonschema", "0.67.0", REGISTRY, &["email_address"]),
        package("email_address", "0.3.0", REGISTRY, &[]),
    ]);

    let found: Vec<HeldBackCandidate> =
        hold_back_candidates(&current, &before, "sqlstate", "0.2.0").expect("parses");

    assert_eq!(
        found,
        vec![
            candidate("email_address", "0.3.1", "0.3.0"),
            candidate("jsonschema", "0.68.0", "0.67.0"),
        ],
        "diesel was never locked before and must be skipped; the nearer email_address must come before jsonschema"
    );
}

#[test]
fn a_requiring_crate_that_kept_its_version_is_skipped() {
    let current: String = lock(&[
        package("fixture", "0.1.0", "", &["outer"]),
        package("outer", "1.1.0", REGISTRY, &["middle"]),
        package("middle", "1.0.0", REGISTRY, &["leaf"]),
        package("leaf", "2.0.0", REGISTRY, &[]),
    ]);
    let before: String = lock(&[
        package("fixture", "0.1.0", "", &["outer"]),
        package("outer", "1.0.0", REGISTRY, &["middle"]),
        package("middle", "1.0.0", REGISTRY, &[]),
    ]);

    let found: Vec<HeldBackCandidate> =
        hold_back_candidates(&current, &before, "leaf", "2.0.0").expect("parses");

    assert_eq!(found, vec![candidate("outer", "1.1.0", "1.0.0")]);
}

#[test]
fn a_chain_with_no_older_locked_crate_answers_no_candidates() {
    let current: String = lock(&[
        package("fixture", "0.1.0", "", &["outer"]),
        package("outer", "1.1.0", REGISTRY, &["leaf"]),
        package("leaf", "2.0.0", REGISTRY, &[]),
    ]);
    let before: String = lock(&[package("fixture", "0.1.0", "", &[])]);

    let found: Vec<HeldBackCandidate> =
        hold_back_candidates(&current, &before, "leaf", "2.0.0").expect("parses");

    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_dependency_entry_names_the_package_with_its_version_and_source() {
    let current: String = lock(&[
        package("fixture", "0.1.0", "", &["two"]),
        package(
            "two",
            "1.0.0",
            "",
            &["leaf 2.0.0 (registry+https://example.invalid/index)"],
        ),
        package(
            "leaf",
            "2.0.0",
            "registry+https://example.invalid/index",
            &[],
        ),
        package(
            "leaf",
            "1.0.0",
            "registry+https://example.invalid/index",
            &[],
        ),
    ]);
    let before: String = lock(&[
        package("fixture", "0.1.0", "", &["two"]),
        package("two", "0.9.0", "", &[]),
    ]);

    let found: Vec<HeldBackCandidate> =
        hold_back_candidates(&current, &before, "leaf", "2.0.0").expect("parses");

    assert_eq!(found, vec![candidate("two", "1.0.0", "0.9.0")]);
}
