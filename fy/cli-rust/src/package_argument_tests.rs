//! What:
//!     Controls for deciding whether a crate argument names a path and whether a workspace can stand above it.
//! Why:
//!     Existing paths and path-like words must reach path lookup;
//!     bare names reach workspace lookup unless no ancestor manifest exists.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as packageArgument from './package_argument.ts';
//! ```

/// What:
///     Every item in `package_argument.rs`.
/// Why:
///     The controls call the private path-shape and ancestor tests directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as packageArgument from './package_argument.ts';
/// ```
use super::*;

/// What:
///     Checks that absolute paths,
///     paths with separators and `.toml` names count as paths.
/// Why:
///     A missing manifest must report the missing path,
///     not a missing package name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(looksLikePath('missing/Cargo.toml')).toBe(true);
/// expect(looksLikePath('Cargo.toml')).toBe(true);
/// expect(looksLikePath('missing/plain-folder')).toBe(true);
/// ```
#[test]
fn absolute_paths_separators_and_toml_names_are_paths() {
    assert!(looks_like_path(Path::new(env!("CARGO_MANIFEST_DIR"))));
    assert!(looks_like_path(Path::new("missing/Cargo.toml")));
    assert!(looks_like_path(Path::new("Cargo.toml")));
    assert!(looks_like_path(Path::new("missing/plain-folder")));
}

/// What:
///     Checks that a bare word that is not a path on disk counts as a package name.
/// Why:
///     Cargo workspace packages are named by one bare word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(looksLikePath('monochromatic-fs-id')).toBe(false);
/// ```
#[test]
fn a_bare_word_that_is_not_on_disk_is_a_package_name() {
    assert!(!looks_like_path(Path::new("not-a-file-or-folder-9f8e7d6c")));
}

/// What:
///     Checks that a path with no ancestor manifest has no Cargo workspace to ask.
/// Why:
///     The lookup skips `cargo metadata` only when no `Cargo.toml` stands at or above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(hasCargoManifestAncestor('/nonexistent-rust-cli-fy-root/child')).toBe(false);
/// ```
#[test]
fn a_path_without_an_ancestor_manifest_has_no_cargo_workspace() {
    assert!(!has_cargo_manifest_ancestor(Path::new(
        "/nonexistent-rust-cli-fy-root-for-tests/child"
    )));
}
