//! What:
//!     Controls for the not-found message builder.
//! Why:
//!     Rule `DGT` asks the message to name every place searched,
//!     every skipped manifest,
//!     and the path workaround.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as lookupMessage from './crate_lookup_message.ts';
//! ```

/// What:
///     Every item in `crate_lookup_message.rs`.
/// Why:
///     The controls call the private message builder directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as lookupMessage from './crate_lookup_message.ts';
/// ```
use super::*;

/// What:
///     Checks that the message names an absent workspace,
///     the repository root and depth searched,
///     a skipped manifest,
///     and the path workaround.
/// Why:
///     Rule `DGT` asks the diagnostic to name every place looked and every valid way to choose a crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const message = packageNotFoundError('missing', '/work', { kind: 'no-manifest' }, repo).message;
/// expect(message).toContain('package/*/*');
/// ```
#[test]
fn a_not_found_message_names_the_workspace_repository_skipped_manifest_and_path_hint() {
    let current_directory: PathBuf = PathBuf::from("/work");
    let absence: WorkspaceAbsence = WorkspaceAbsence::NoManifest {
        current_directory: current_directory.clone(),
    };
    let lookup: RepositorySearchInfo = RepositorySearchInfo {
        repository_root: Some(PathBuf::from("/repo")),
        skipped: vec![SkippedRepositoryEntry {
            path: PathBuf::from("/repo/package/demo/bad/Cargo.toml"),
            problem: String::from("cannot parse crate manifest: line 1\nbroken"),
        }],
    };
    let message: String =
        package_not_found_error("missing", &current_directory, &absence, &lookup).to_string();
    assert!(
        message.contains("no package named \"missing\""),
        "{message}"
    );
    assert!(
        message.contains("no Cargo.toml at or above /work"),
        "{message}"
    );
    assert!(message.contains("the repository at /repo"), "{message}");
    assert!(message.contains("package/*/*/Cargo.toml"), "{message}");
    assert!(
        message.contains("/repo/package/demo/bad/Cargo.toml"),
        "{message}"
    );
    assert!(
        message.contains("cannot parse crate manifest: line 1 broken"),
        "{message}"
    );
    assert!(
        message.contains("crate folder or its Cargo.toml"),
        "{message}"
    );
    assert!(message.contains("always works"), "{message}");
}

/// What:
///     Checks that the message names a loaded workspace,
///     that no repository root was found,
///     and that no manifest was skipped.
/// Why:
///     Rule `DGT` asks the diagnostic to state each place looked even when one did not exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const message = packageNotFoundError('missing', '/work', { kind: 'no-package', workspaceRoot: '/ws' }, repo).message;
/// expect(message).toContain('no repository root was found');
/// ```
#[test]
fn a_not_found_message_names_a_loaded_workspace_and_missing_repository_root() {
    let current_directory: PathBuf = PathBuf::from("/work");
    let absence: WorkspaceAbsence = WorkspaceAbsence::NoPackage {
        workspace_root: PathBuf::from("/ws"),
    };
    let lookup: RepositorySearchInfo = RepositorySearchInfo {
        repository_root: None,
        skipped: Vec::new(),
    };
    let message: String =
        package_not_found_error("missing", &current_directory, &absence, &lookup).to_string();
    assert!(message.contains("the Cargo workspace at /ws"), "{message}");
    assert!(
        message.contains("no package named \"missing\""),
        "{message}"
    );
    assert!(
        message.contains("where no package named \"missing\" exists"),
        "{message}"
    );
    assert!(
        message.contains("no repository root was found at or above /work"),
        "{message}"
    );
    assert!(
        message.contains("no repository manifests were skipped"),
        "{message}"
    );
    assert!(message.contains("always works"), "{message}");
}
