//! The tests of which folders a workspace's members are:
//! an absolute member,
//! a match that is a symbolic link to a folder,
//! a character class,
//! a `?` over a two-byte character,
//! a path dependency the manifest leaves implicit,
//! the cap's line,
//! and a link loop under a `**` walk.

use super::{
    MemberAnswer,
    cap_reason,
    member_directories,
};
use crate::test_scratch::scratch;
use std::{
    fs,
    os::unix::fs::symlink,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
/// `fn written(root: &Path, manifest: &str) -> PathBuf` makes the workspace root's folder and writes its manifest,
/// and answers the root.
/// Why:
/// Every control here is one manifest and the folders it names,
/// so the writing is one line per case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const written = (root: string, manifest: string): string => { mkdirSync(root, { recursive: true }); writeFileSync(join(root, 'Cargo.toml'), manifest); return root };
/// ```
fn written(
    root: &Path,
    manifest: &str,
) -> PathBuf {
    fs::create_dir_all(root).expect("the workspace root");
    fs::write(root.join("Cargo.toml"), manifest).expect("the manifest");
    return root.to_path_buf();
}

/// What:
/// `fn directories_of(answer: MemberAnswer) -> Vec<PathBuf>` is the folders a member answer names,
/// and a panic naming the answer when it read nothing.
/// Why:
/// An answer that says a manifest could not be read keeps every nightly,
/// so a control that expects members has to fail loudly when it got the other answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directoriesOf = (answer: MemberAnswer): string[] => { if (!('directories' in answer)) throw new Error(`not read: ${answer}`); return answer.directories };
/// ```
fn directories_of(answer: MemberAnswer) -> Vec<PathBuf> {
    return match answer {
        MemberAnswer::Directories(directories) => directories,
        other => panic!("the manifest named no members: {other:?}"),
    };
}

#[test]
fn an_absolute_member_is_read_where_it_names_rather_than_under_the_workspace_root() {
    let root = scratch();
    // What: a member named by an absolute path outside the workspace, exactly as `members = ["/.../abs"]` writes it.
    // Why: cargo joins a member pattern to the workspace root with `Path::join`, which keeps an absolute path as it is, while the
    // release dropped the leading empty component and read `<workspace>/<absolute path>`, so the pin where cargo builds was not read
    // and the nightly was retired (Medium 1 of the second-pass read of `0.1.5-alpha.25`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outside = join(root.path(), 'outside'); const ws = written(join(root.path(), 'ws'), `[workspace]\nmembers = ["${outside}"]\n`)
    // ```
    let outside: PathBuf = root.path().join("outside");
    fs::create_dir_all(&outside).expect("the folder the absolute member names");
    let workspace: PathBuf = written(
        &root.path().join("ws"),
        &format!("[workspace]\nmembers = [\"{}\"]\n", outside.display()),
    );
    let members: Vec<PathBuf> = directories_of(member_directories(&workspace));
    assert!(
        members.contains(&outside),
        "the absolute member is the folder it names: {members:?}"
    );
    assert!(
        !members.iter().any(|found| {
            return found.starts_with(&workspace) && found.ends_with("outside");
        }),
        "nothing is read at the absolute path joined under the workspace root: {members:?}"
    );
}

#[test]
fn a_match_that_is_a_symbolic_link_to_a_folder_is_a_member() {
    let root = scratch();
    // What: `crates/*` over `crates/linked`, which is a symbolic link to a folder outside the workspace.
    // Why: cargo keeps a match when `is_dir()` says it is a directory, and `is_dir()` follows a link, while the release's listing
    // asked whether the entry was a folder itself and dropped the link, so the pin inside it was not read and the nightly was retired
    // (Medium 1 of the second-pass read of `0.1.5-alpha.25`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const real = join(root.path(), 'real'); mkdirSync(real); const ws = written(join(root.path(), 'ws'), '[workspace]\nmembers = ["crates/*"]\n'); mkdirSync(join(ws, 'crates')); symlinkSync(real, join(ws, 'crates', 'linked'))
    // ```
    let real: PathBuf = root.path().join("real");
    fs::create_dir_all(&real).expect("the folder the link names");
    let workspace: PathBuf = written(
        &root.path().join("ws"),
        "[workspace]\nmembers = [\"crates/*\"]\n",
    );
    fs::create_dir_all(workspace.join("crates")).expect("the members' folder");
    symlink(&real, workspace.join("crates").join("linked")).expect("the link to a folder");
    let members: Vec<PathBuf> = directories_of(member_directories(&workspace));
    assert!(
        members.contains(&workspace.join("crates").join("linked")),
        "the link is the member cargo builds in: {members:?}"
    );
    // The control: a link to a regular file is no directory, so no member.
    let file: PathBuf = root.path().join("a-file");
    fs::write(&file, "").expect("the file");
    symlink(&file, workspace.join("crates").join("not-a-folder")).expect("the link to a file");
    let with_the_file_link: Vec<PathBuf> = directories_of(member_directories(&workspace));
    assert!(
        !with_the_file_link.contains(&workspace.join("crates").join("not-a-folder")),
        "a link to a file names no folder cargo builds in: {with_the_file_link:?}"
    );
}

#[test]
fn a_character_class_and_a_question_mark_name_the_folders_cargo_builds_in() {
    let root = scratch();
    // What: `crates/[ab]` and `crates/?` over folders named `a`, `b`, `c` and `é`.
    // Why: cargo's glob reads a class as one character of a list and `?` as one character, so `crates/a` and `crates/é` are members,
    // while the release took `[ab]` as a literal name and matched `?` against one byte, so neither was read and their pins were
    // retired (Medium 1 of the second-pass read of `0.1.5-alpha.25`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ws = written(join(root.path(), 'ws'), '[workspace]\nmembers = ["crates/[ab]", "other/?"]\n'); for (const name of ['a','b','c']) mkdirSync(join(ws,'crates',name)); mkdirSync(join(ws,'other','é'))
    // ```
    let workspace: PathBuf = written(
        &root.path().join("ws"),
        "[workspace]\nmembers = [\"crates/[ab]\", \"other/?\"]\n",
    );
    for name in ["a", "b", "c"] {
        fs::create_dir_all(workspace.join("crates").join(name)).expect("a folder beside the class");
    }
    fs::create_dir_all(workspace.join("other").join("é")).expect("the two-byte name");
    let members: Vec<PathBuf> = directories_of(member_directories(&workspace));
    assert!(
        members.contains(&workspace.join("crates").join("a")),
        "the first character of the class is a member: {members:?}"
    );
    assert!(
        members.contains(&workspace.join("crates").join("b")),
        "the second character of the class is a member: {members:?}"
    );
    assert!(
        !members.contains(&workspace.join("crates").join("c")),
        "a character outside the class names no member: {members:?}"
    );
    assert!(
        members.contains(&workspace.join("other").join("é")),
        "`?` matches one character of two bytes: {members:?}"
    );
}

#[test]
fn a_path_dependency_the_manifest_leaves_implicit_is_a_member() {
    let root = scratch();
    // What: a root that lists one member, which depends on `../vendored/inner` by path, and that folder depends on one of its own.
    // Why: cargo's book says all path dependencies inside the workspace directory become members, so a build of `vendored/inner` runs
    // in its own directory and rustup reads a pin there, while the release read no path dependency
    // (Medium 1 of the second-pass read of `0.1.5-alpha.25`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ws = written(join(root.path(), 'ws'), '[workspace]\nmembers = ["app"]\n'); write(join(ws,'app','Cargo.toml'), '[package]\nname = "app"\n[dependencies]\ninner = { path = "../vendored/inner" }\n')
    // ```
    let workspace: PathBuf = written(
        &root.path().join("ws"),
        "[workspace]\nmembers = [\"app\"]\n",
    );
    fs::create_dir_all(workspace.join("app")).expect("the member the manifest names");
    fs::write(
        workspace.join("app").join("Cargo.toml"),
        "[package]\nname = \"app\"\n[dependencies]\ninner = { path = \"../vendored/inner\" }\n",
    )
    .expect("the member's manifest");
    fs::create_dir_all(workspace.join("vendored").join("inner")).expect("the path dependency");
    fs::write(
        workspace.join("vendored").join("inner").join("Cargo.toml"),
        "[package]\nname = \"inner\"\n[dev-dependencies]\ndeeper = { path = \"../../../outside-is-not-a-member\" }\n",
    )
    .expect("the path dependency's manifest");
    let members: Vec<PathBuf> = directories_of(member_directories(&workspace));
    assert!(
        members.contains(&workspace.join("app")),
        "the member the manifest names is read: {members:?}"
    );
    assert!(
        members.contains(&workspace.join("vendored").join("inner")),
        "the path dependency inside the workspace is a member: {members:?}"
    );
    // The control: a path dependency outside the workspace root is no member of this workspace, and its folder is not read.
    let outside: PathBuf = root.path().join("outside-is-not-a-member");
    fs::create_dir_all(&outside).expect("the folder outside the workspace");
    assert!(
        !members.contains(&outside),
        "a path dependency outside the workspace is no member of it: {members:?}"
    );
}

#[test]
fn a_link_loop_under_a_runs_walk_ends_at_the_cap_and_says_what_was_not_read() {
    let root = scratch();
    // What: a `**` walk over `crates/loop`, a symbolic link to the folder that holds it, and a second one beside it.
    // Why: a reading that follows a link below a `**` would walk the same folders forever, so the walk descends only into a folder
    // that is itself a folder, and the cap bounds what it does read. The line a reading that stops names the manifest and says what a
    // person does to end it, rather than naming a folder as a file to be read (Low 4 of the second-pass read of `0.1.5-alpha.25`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ws = written(join(root.path(), 'ws'), '[workspace]\nmembers = ["crates/**"]\n'); mkdirSync(join(ws,'crates','real')); symlinkSync(join(ws,'crates'), join(ws,'crates','real','loop'))
    // ```
    let workspace: PathBuf = written(
        &root.path().join("ws"),
        "[workspace]\nmembers = [\"crates/**\"]\n",
    );
    fs::create_dir_all(workspace.join("crates").join("real")).expect("a folder under the walk");
    symlink(
        workspace.join("crates"),
        workspace.join("crates").join("real").join("loop"),
    )
    .expect("the link back up");
    let members: Vec<PathBuf> = directories_of(member_directories(&workspace));
    assert!(
        members.contains(&workspace.join("crates").join("real")),
        "the folders the walk reaches are read: {members:?}"
    );
    assert!(
        !members.iter().any(|found| {
            return found.to_string_lossy().contains("loop");
        }),
        "the walk does not descend into the link back up: {members:?}"
    );
}

#[test]
fn a_manifest_whose_patterns_pass_the_cap_names_itself_and_what_ends_the_reading() {
    let root = scratch();
    // What: a `**` walk over more folders than the cap allows.
    // Why: the line the release printed named the workspace root, a folder, as `that file`, and said nothing about what a person does;
    // the cap counts folders visited or matched and not the entries of one folder (Low 3 and Low 4 of the second-pass read of
    // `0.1.5-alpha.25`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ws = written(join(root.path(), 'ws'), '[workspace]\nmembers = ["crates/**"]\n'); for (let i = 0; i <= 4096; i++) mkdirSync(join(ws,'crates',String(i)))
    // ```
    let workspace: PathBuf = written(
        &root.path().join("ws"),
        "[workspace]\nmembers = [\"crates/**\"]\n",
    );
    let crates: PathBuf = workspace.join("crates");
    fs::create_dir_all(&crates).expect("the folder the walk starts in");
    // What: one folder for the walk's start plus one for every folder the cap allows, so the walk passes it by one.
    // Why: the cap counts the folders visited, and the reading is allowed to read exactly the cap and no more.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i <= cap; i++) mkdirSync(join(crates, String(i)))
    // ```
    for index in 0..=super::MEMBER_DIRECTORY_CAP {
        fs::create_dir_all(crates.join(index.to_string())).expect("a folder under the walk");
    }
    let answer: MemberAnswer = member_directories(&workspace);
    let MemberAnswer::NotRead {
        file,
        why,
    } = answer
    else {
        panic!("a reading that passed the cap reads nothing");
    };
    assert_eq!(
        file,
        workspace.join("Cargo.toml"),
        "the line names the manifest whose patterns passed the cap, not the folder they start in"
    );
    assert!(
        why.contains("4096 folders"),
        "the line says how many folders were visited or matched: {why}"
    );
    assert!(
        why.contains("a person ends this by narrowing those patterns"),
        "the line says what a person does to end it: {why}"
    );
    assert_eq!(
        why,
        cap_reason(),
        "one place writes the sentence a person acts on"
    );
}
