//! The tests of the member folders cargo adds without the manifest naming them:
//! a path dependency of the root,
//! of a member,
//! an outside folder that is no member,
//! a cycle that ends,
//! and a manifest of a member that could not be read.

use super::implicit_member_directories;
use crate::test_scratch::scratch;
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
/// `fn workspace(root: &Path, manifest: &str) -> PathBuf` makes a workspace root and writes its manifest.
/// Why:
/// Every control here is one workspace and the path dependencies its manifests name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const workspace = (root: string, manifest: string): string => { mkdirSync(join(root, 'ws'), { recursive: true }); writeFileSync(join(root, 'ws', 'Cargo.toml'), manifest); return join(root, 'ws') };
/// ```
fn workspace(
    root: &Path,
    manifest: &str,
) -> PathBuf {
    let ws: PathBuf = root.join("ws");
    fs::create_dir_all(&ws).expect("the workspace root");
    fs::write(ws.join("Cargo.toml"), manifest).expect("the manifest");
    return ws;
}

/// What:
/// `fn package(directory: &Path, manifest: &str)` makes one package's folder and writes its manifest.
/// Why:
/// A path dependency is named by a manifest,
/// so each case is the manifest of a package and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const package = (directory: string, manifest: string): void => { mkdirSync(directory, { recursive: true }); writeFileSync(join(directory, 'Cargo.toml'), manifest) };
/// ```
fn package(
    directory: &Path,
    manifest: &str,
) {
    fs::create_dir_all(directory).expect("the package's folder");
    fs::write(directory.join("Cargo.toml"), manifest).expect("the package's manifest");
}

#[test]
fn the_path_dependencies_of_the_root_and_of_a_member_are_read_inside_the_workspace_only() {
    let root = scratch();
    // What: a root whose own manifest names `tooling` by path and lists `app` as a member, and `app` names `../vendored/inner`, whose
    // own build dependency is a folder outside the workspace.
    // Why: cargo follows the path dependencies of the root manifest and of every member, and adds one outside the root only when its
    // own workspace root is this one, so a reading that followed every `../..` would leave the workspace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ws = workspace(root.path(), '[workspace]\nmembers = ["app"]\n[workspace.dependencies]\ntooling = { path = "tooling" }\n')
    // ```
    let ws: PathBuf = workspace(
        root.path(),
        "[workspace]\nmembers = [\"app\"]\n[workspace.dependencies]\ntooling = { path = \"tooling\" }\n",
    );
    package(
        &ws.join("app"),
        "[package]\nname = \"app\"\n[dependencies]\ninner = { path = \"../vendored/inner\" }\n",
    );
    package(&ws.join("tooling"), "[package]\nname = \"tooling\"\n");
    package(
        &ws.join("vendored").join("inner"),
        "[package]\nname = \"inner\"\n[build-dependencies]\nfar = { path = \"../../../far\" }\n",
    );
    let mut visited: usize = 0;
    let found: Vec<PathBuf> = implicit_member_directories(&ws, &[ws.join("app")], &mut visited)
        .expect("a walk of path dependencies inside the workspace");
    assert!(
        found.contains(&ws.join("vendored").join("inner")),
        "the member's path dependency is read: {found:?}"
    );
    assert!(
        found.contains(&ws.join("tooling")),
        "the root's own path dependency is read: {found:?}"
    );
    assert!(
        !found.contains(&root.path().join("far")),
        "a path dependency outside the workspace root is no member of it: {found:?}"
    );
}

#[test]
fn two_members_that_name_each_other_end_the_walk_and_a_manifest_it_cannot_read_says_so() {
    let root = scratch();
    // What: two folders that name each other by path, and then the same shape with one of the two manifests denied.
    // Why: a cycle read twice would be read forever, and a manifest of a member that could not be read may name any folder, so the
    // reading stops and says which file it could not read rather than reading on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ws = workspace(root.path(), '[workspace]\nmembers = ["one"]\n'); package(join(ws,'one'), '...path = "../two"...'); package(join(ws,'two'), '...path = "../one"...')
    // ```
    let ws: PathBuf = workspace(root.path(), "[workspace]\nmembers = [\"one\"]\n");
    package(
        &ws.join("one"),
        "[package]\nname = \"one\"\n[dependencies]\ntwo = { path = \"../two\" }\n",
    );
    package(
        &ws.join("two"),
        "[package]\nname = \"two\"\n[dependencies]\none = { path = \"../one\" }\n",
    );
    let mut visited: usize = 0;
    let found: Vec<PathBuf> = implicit_member_directories(&ws, &[ws.join("one")], &mut visited)
        .expect("a walk of two folders that name each other");
    assert!(
        found.contains(&ws.join("two")),
        "the folder the cycle names is read once: {found:?}"
    );
    // What: the same shape, with the manifest of `two` a folder rather than a file.
    // Why: a manifest that cannot be read is a file this pass could not read, which keeps every dated nightly and names the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(join(ws,'two','Cargo.toml')); mkdirSync(join(ws,'two','Cargo.toml')); expect(walk()).rejects.toContain('could not be read')
    // ```
    fs::remove_file(ws.join("two").join("Cargo.toml")).expect("the member's manifest");
    fs::create_dir_all(ws.join("two").join("Cargo.toml")).expect("a folder at the manifest's name");
    let mut second_visited: usize = 0;
    let why: String = implicit_member_directories(&ws, &[ws.join("one")], &mut second_visited)
        .expect_err("a manifest that is a folder is one the walk could not read");
    assert!(
        why.contains(&ws.join("two").join("Cargo.toml").display().to_string()),
        "the reason names the manifest it could not read: {why}"
    );
    assert!(
        why.contains("could not be read"),
        "the reason says it could not be read rather than that it is absent: {why}"
    );
}
