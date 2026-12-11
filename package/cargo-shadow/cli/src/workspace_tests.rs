//! The unit tests of the repository and workspace lookup.

use std::fs;
use std::path::Path;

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
