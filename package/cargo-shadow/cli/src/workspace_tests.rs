//! The unit tests of the repository and workspace lookup.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use crate::constants::CATALOG_ROOT_CRATE_DIR;
use crate::test_scratch::scratch;
use crate::workspace::{
    find_cargo_root,
    find_catalog_root,
    relative_crate_dir,
};

#[test]
fn the_catalog_root_is_the_nearest_ancestor_with_the_marker() {
    let root = scratch();
    fs::write(root.path().join("rust-catalog.toml"), "").expect("marker");
    fs::create_dir_all(root.path().join("package/a/b")).expect("dirs");

    assert_eq!(
        find_catalog_root(&root.path().join("package/a/b")),
        Some(root.path().to_path_buf())
    );
    assert_eq!(
        find_catalog_root(root.path()),
        Some(root.path().to_path_buf())
    );
}

#[test]
fn no_marker_means_no_catalog_root() {
    let root = scratch();
    fs::create_dir_all(root.path().join("x")).expect("dirs");

    assert_eq!(
        find_catalog_root(&root.path().join("x")).filter(|found| {
            return found.starts_with(root.path());
        }),
        None
    );
}

#[test]
fn a_member_belongs_to_the_nearest_ancestor_workspace() {
    let root = scratch();
    fs::create_dir_all(root.path().join("ws/member/src")).expect("dirs");
    fs::write(
        root.path().join("ws/Cargo.toml"),
        "[workspace]\nmembers = [\"member\"]\n",
    )
    .expect("root");
    fs::write(
        root.path().join("ws/member/Cargo.toml"),
        "[package]\nname = \"member\"\nversion = \"0.1.0\"\n",
    )
    .expect("member");

    assert_eq!(
        find_cargo_root(&root.path().join("ws/member/src")),
        Some(root.path().join("ws"))
    );
}

#[test]
fn a_package_without_any_workspace_is_its_own_root() {
    let root = scratch();
    fs::create_dir_all(root.path().join("solo")).expect("dirs");
    fs::write(
        root.path().join("solo/Cargo.toml"),
        "[package]\nname = \"solo\"\nversion = \"0.1.0\"\n",
    )
    .expect("manifest");

    assert_eq!(
        find_cargo_root(&root.path().join("solo")),
        Some(root.path().join("solo"))
    );
}

#[test]
fn a_directory_with_no_manifest_above_it_has_no_cargo_root() {
    let root = scratch();
    fs::create_dir_all(root.path().join("empty")).expect("dirs");

    assert_eq!(
        find_cargo_root(&root.path().join("empty")).filter(|found| {
            return found.starts_with(root.path());
        }),
        None
    );
}

/// What:
/// A package in a folder that the ancestor workspace's `exclude` list names is its own workspace root,
/// so cargo resolves that package's own lockfile and not the workspace's.
/// Why:
/// `cargo metadata --no-deps` answers the excluded package's own folder as `workspace_root`
/// (measured with cargo 1.102.0-nightly on 2026-12-11),
/// and each entry is a path below the workspace root:
/// `a`,
/// `./a` and `a/` all name the same folder.
#[test]
fn a_package_the_ancestor_workspace_excludes_is_its_own_root() {
    for exclude in ["a", "./a", "a/"] {
        let root = scratch();
        fs::create_dir_all(root.path().join("ws/a/src")).expect("dirs");
        fs::write(
            root.path().join("ws/Cargo.toml"),
            format!("[workspace]\nmembers = []\nexclude = [\"{exclude}\"]\n"),
        )
        .expect("root");
        fs::write(
            root.path().join("ws/a/Cargo.toml"),
            "[package]\nname = \"a\"\nversion = \"0.1.0\"\n",
        )
        .expect("package");

        assert_eq!(
            find_cargo_root(&root.path().join("ws/a/src")),
            Some(root.path().join("ws/a")),
            "the workspace manifest spelled the folder {exclude}"
        );
    }
}

/// What:
/// An `exclude` entry that names another folder leaves a member of the same workspace where cargo puts it.
/// Why:
/// A walk that answered the nearest manifest whenever a workspace states any `exclude` at all
/// would resolve the wrong lockfile for every member of that workspace.
#[test]
fn an_exclude_that_names_another_folder_keeps_the_member_in_the_workspace() {
    let root = scratch();
    fs::create_dir_all(root.path().join("ws/a/src")).expect("dirs");
    fs::write(
        root.path().join("ws/Cargo.toml"),
        "[workspace]\nmembers = [\"a\"]\nexclude = [\"b\"]\n",
    )
    .expect("root");
    fs::write(
        root.path().join("ws/a/Cargo.toml"),
        "[package]\nname = \"a\"\nversion = \"0.1.0\"\n",
    )
    .expect("member");

    assert_eq!(
        find_cargo_root(&root.path().join("ws/a/src")),
        Some(root.path().join("ws"))
    );
}

/// What:
/// A named pipe at a manifest's name is skipped without waiting for a writer,
/// and the walk continues to the workspace above it.
/// Why:
/// A pipe holds a plain read until a writer arrives and no writer is promised;
/// the workspace above still names the crate root cargo resolves from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a pipe at a manifest is skipped without waiting for a writer', () => { ... });
/// ```
#[test]
fn a_pipe_at_a_manifest_is_skipped_without_waiting_for_a_writer() {
    let root = scratch();
    fs::create_dir_all(root.path().join("ws/child")).expect("dirs");
    fs::write(
        root.path().join("ws/Cargo.toml"),
        "[workspace]\nmembers = []\n",
    )
    .expect("workspace manifest");
    let manifest: PathBuf = root.path().join("ws/child/Cargo.toml");
    // What: `make_pipe` makes a named pipe with no reader and no writer at the manifest's name.
    // Why: a plain blocking read of this name waits for a writer that never comes.
    crate::lean_test_support::make_pipe(&manifest);
    let walked: PathBuf = root.path().join("ws/child");
    // What: `within` runs the walk on another thread and fails when it has not answered in ten seconds.
    // Why: the defect under test never returns, so the test cannot wait on the walk in its own thread.
    let found: Option<PathBuf> = crate::lean_test_support::within(move || {
        // What: `find_cargo_root(&walked)` walks from the folder that holds the pipe.
        // Why: it must skip the pipe and answer the workspace above it.
        return find_cargo_root(&walked);
    });
    assert_eq!(found, Some(root.path().join("ws")));
}

/// What:
/// A manifest reached through a symbolic link still names its folder as a workspace root,
/// and a folder with no manifest answers none.
/// Why:
/// The non-waiting reader follows links and reports a missing name as absent,
/// so legitimate links and missing manifests keep the answers they had before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a linked manifest still names its folder and a missing one names none', () => { ... });
/// ```
#[test]
fn a_linked_manifest_still_names_its_folder_and_a_missing_one_names_none() {
    let root = scratch();
    fs::create_dir_all(root.path().join("linked")).expect("dirs");
    let target: PathBuf = root.path().join("real-manifest.toml");
    fs::write(&target, "[workspace]\nmembers = []\n").expect("manifest");
    std::os::unix::fs::symlink(&target, root.path().join("linked/Cargo.toml"))
        .expect("manifest link");
    assert_eq!(
        find_cargo_root(&root.path().join("linked")),
        Some(root.path().join("linked"))
    );
    let empty: PathBuf = root.path().join("missing");
    fs::create_dir_all(&empty).expect("dirs");
    assert_eq!(
        find_cargo_root(&empty).filter(|found| {
            return found.starts_with(root.path());
        }),
        None
    );
}

/// What:
/// `relative_crate_dir` names a crate root inside the catalog repository by its folder with forward slashes,
/// names the catalog root itself `.`,
/// and answers none for a crate root that stands above the catalog repository.
/// Why:
/// That text is the crate dir the install,
/// the journal and the remembered passes file one crate root under:
/// the empty text would name no folder,
/// and a leading `/` would name a lockfile outside the repository.
#[test]
fn a_crate_dir_is_named_below_the_catalog_root_and_dot_at_the_catalog_root() {
    let catalog: &Path = Path::new("/a/catalog");

    assert_eq!(
        relative_crate_dir(catalog, Path::new("/a/catalog")),
        Some(CATALOG_ROOT_CRATE_DIR.to_string())
    );
    assert_eq!(
        relative_crate_dir(catalog, Path::new("/a/catalog/package/x")),
        Some("package/x".to_string())
    );
    assert_eq!(relative_crate_dir(catalog, Path::new("/a")), None);
}
