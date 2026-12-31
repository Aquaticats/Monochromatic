//! What:
//!  Direct Rust controls for the split dependency uses public surface and typed rejections.
//! Why:
//!  These cover the facade exports,
//!  the typed manifest and lifted crate records,
//!  the empty readings and a direct unreadable manifest refusal beyond the corpus envelope comparison.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(() => decode('unknown')).toThrow();
//! ```

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::split_dependency_uses::{
    LibraryManifestUse,
    LiftedCrates,
    library_manifest_of,
    library_manifest_uses_of,
    lifted_crates_of,
    named_in_tree,
};
use git_policy_cli_container_tests::split_library_code_uses_library_path_counts::Use;
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::path::PathBuf;

/// The disposable scratch parent under the package build directory.
fn scratch_parent() -> PathBuf {
    // What: The scratch parent path beside build output.
    // Why:  Tests never write scratch under `/tmp` or a shared host folder.
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("split-dependency-uses-direct");
    fs::create_dir_all(parent.as_path()).expect("direct scratch parent is created");
    return parent;
}

/// The public facade re-exports both helpers and both readings.
#[test]
fn split_dependency_uses_public_facade_reexports_every_operation() {
    // What: A pure manifest path answer.
    // Why:  It proves the facade reaches the manifest helper.
    let manifest: PathBuf = library_manifest_of(Path::new("/repo"), "a-library");
    assert_eq!(
        manifest,
        PathBuf::from("/repo/package/a-library/core-rust/Cargo.toml")
    );
    // What: A pure tree-relative name answer.
    // Why:  It proves the facade reaches the tree-name helper.
    let named: String = named_in_tree(Path::new("/repo"), Path::new("/repo/package/a.rs"));
    assert_eq!(named, "package/a.rs");
    // What: The empty manifest uses answer.
    // Why:  A missing root names no standing manifest.
    let uses: Vec<LibraryManifestUse> = library_manifest_uses_of(
        Path::new("/no-such-split-dependency-uses-root"),
        &["a-library".to_string()],
        &[],
        &["a-library".to_string(), "cli".to_string()],
    )
    .expect("a missing manifest is no uses");
    assert!(uses.is_empty());
    // What: The empty lifted crates answer.
    // Why:  No lifted sources yield two empty ordered maps.
    let held: LiftedCrates = lifted_crates_of(&[], &BTreeSet::new());
    assert_eq!(held.crates, BTreeMap::new());
    assert_eq!(held.chains_of_files, BTreeMap::new());
}

/// The manifest use record serializes its `use` field and rejects unknown spellings.
#[test]
fn split_dependency_uses_manifest_use_record_round_trips_and_rejects_unknown_use() {
    // What: A valid manifest use record in captured JSON shape.
    // Why:  It proves the field rename and all required fields decode.
    let record: LibraryManifestUse = serde_json::from_str(
        "{\"use\":\"unplaced\",\"manifest\":\"package/a/core-rust/Cargo.toml\",\"table\":\"dependencies\",\"key\":\"program\",\"package\":\"program\"}",
    )
    .expect("valid manifest use record decodes");
    assert_eq!(record.use_kind, Use::Unplaced);
    assert_eq!(record.key, "program");
    // What: An unknown use spelling.
    // Why:  The shared Use enum rejects it.
    assert!(
        serde_json::from_str::<LibraryManifestUse>(
            "{\"use\":\"sideways\",\"manifest\":\"m\",\"table\":\"t\",\"key\":\"k\",\"package\":\"p\"}",
        )
        .is_err()
    );
    // What: A record missing its package field.
    // Why:  Required typed fields never default silently.
    assert!(
        serde_json::from_str::<LibraryManifestUse>(
            "{\"use\":\"program\",\"manifest\":\"m\",\"table\":\"t\",\"key\":\"k\"}",
        )
        .is_err()
    );
}

/// An unreadable standing manifest is a typed read refusal with its path and kind.
#[test]
fn split_dependency_uses_unreadable_manifest_returns_read_refusal() {
    // What: A disposable tree holding one unreadable standing manifest.
    // Why:  This calls the typed API directly rather than only comparing the corpus envelope.
    let temporary: tempfile::TempDir = tempfile::Builder::new()
        .prefix("split-dependency-uses-unreadable-")
        .tempdir_in(scratch_parent())
        .expect("disposable direct fixture is created");
    // What: The manifest path under the disposable root.
    // Why:  The library helper derives this same path from the root and library.
    let manifest: PathBuf = library_manifest_of(temporary.path(), "first-library");
    fs::create_dir_all(manifest.parent().expect("manifest has its package folder"))
        .expect("manifest parent is created");
    fs::write(
        manifest.as_path(),
        "[package]\nname = \"monochromatic-first-library\"\n",
    )
    .expect("manifest is written");
    let unreadable = fs::Permissions::from_mode(0o000);
    fs::set_permissions(manifest.as_path(), unreadable).expect("manifest mode is set");
    // What: The result of reading that standing manifest.
    // Why:  It must be a read refusal, not an empty use list.
    let outcome = library_manifest_uses_of(
        temporary.path(),
        &["first-library".to_string()],
        &[],
        &["first-library".to_string(), "cli".to_string()],
    );
    let readable = fs::Permissions::from_mode(0o600);
    fs::set_permissions(manifest.as_path(), readable).expect("manifest mode is restored");
    let error = outcome.expect_err("an unreadable manifest refuses the reading");
    assert_eq!(error.name(), "Error");
    assert_eq!(error.code(), Some("EACCES"));
    assert_eq!(error.path(), Some(manifest.as_path()));
}
