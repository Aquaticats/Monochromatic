//! What:
//!  Controls of `uses` folder reading.
//! Why:
//!  Every kind of wrong entry must be named,
//! and a right one must pass,
//! because a link is how the tree shows
//!  who depends on whom.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a broken link is reported', () => expect(readLinks(folder, sources, base).findings[0].message).toContain('broken'));
//! ```

use super::{
    LinkRead,
    link_command,
    read_links,
};
use crate::layout_test_support::package_with;
use std::{
    collections::BTreeMap,
    path::{
        Path,
        PathBuf,
    },
};

/// The source folders of a fixture,
/// keyed by their real paths.
fn sources_of(
    root: &Path,
    folders: &[&str],
) -> BTreeMap<PathBuf, PathBuf> {
    let mut sources: BTreeMap<PathBuf, PathBuf> = BTreeMap::<PathBuf, PathBuf>::new();
    for folder in folders {
        let path: PathBuf = root.join(folder);
        sources.insert(std::fs::canonicalize(&path).expect("fixture folder"), path);
    }
    return sources;
}

/// The messages of a read,
/// with the fixture folder removed.
fn messages(
    read: &LinkRead,
    root: &Path,
) -> Vec<String> {
    let prefix: String = format!("{}/", root.display());
    return read
        .findings
        .iter()
        .map(|found| return found.message.replace(prefix.as_str(), ""))
        .collect::<Vec<String>>();
}

/// A folder without a `uses` folder links to nothing and has nothing wrong.
#[test]
fn a_folder_without_uses_links_to_nothing() {
    let fixture = package_with(&[("src/a/mod.rs", "")]);
    let sources = sources_of(&fixture.path, &["src/a"]);
    let read: LinkRead = read_links(&fixture.path.join("src/a"), &sources, &fixture.path);
    assert!(read.links.is_empty());
    assert!(read.findings.is_empty());
}

/// A relative link to a source folder,
/// named like it,
/// is a good entry.
#[cfg(unix)]
#[test]
fn a_correct_link_is_a_good_entry() {
    let fixture = package_with(&[("src/a/mod.rs", ""), ("src/b/mod.rs", "")]);
    crate::layout_test_support::link(&fixture.path, "src/a/uses/b", "../../b");
    let sources = sources_of(&fixture.path, &["src/a", "src/b"]);
    let read: LinkRead = read_links(&fixture.path.join("src/a"), &sources, &fixture.path);
    assert!(read.findings.is_empty(), "{:?}", read.findings);
    assert_eq!(read.links.len(), 1);
    assert_eq!(read.links[0].target, fixture.path.join("src/b"));
    assert_eq!(read.links[0].entry, fixture.path.join("src/a/uses/b"));
}

/// Each kind of wrong entry is named in its own finding and gives no link.
#[cfg(unix)]
#[test]
fn every_kind_of_wrong_entry_is_named() {
    let fixture = package_with(&[
        ("src/a/mod.rs", ""),
        ("src/b/mod.rs", ""),
        ("src/plain/mod.rs", "mod x;"),
        ("outside/mod.rs", ""),
        ("src/a/uses/not_a_link/mod.rs", ""),
        ("src/a/uses/readme.txt", "words"),
        ("src/a/file_target.rs", ""),
    ]);
    crate::layout_test_support::link(&fixture.path, "src/a/uses/broken", "../../missing");
    crate::layout_test_support::link(
        &fixture.path,
        "src/a/uses/file_target.rs",
        "../file_target.rs",
    );
    crate::layout_test_support::link(&fixture.path, "src/a/uses/outside", "../../../outside");
    crate::layout_test_support::link(&fixture.path, "src/a/uses/not_a_source", "../../../src");
    crate::layout_test_support::link(&fixture.path, "src/a/uses/a", "..");
    crate::layout_test_support::link(&fixture.path, "src/a/uses/wrong_name", "../../b");
    let sources = sources_of(&fixture.path, &["src/a", "src/b"]);
    let read: LinkRead = read_links(&fixture.path.join("src/a"), &sources, &fixture.path);
    assert!(read.links.is_empty(), "{:?}", read.links);
    let text: Vec<String> = messages(&read, &fixture.path);
    let expect = |needle: &str| {
        assert!(
            text.iter().any(|message| return message.contains(needle)),
            "no finding with {needle:?} in {text:#?}"
        );
    };
    expect("src/a/uses/broken is a broken link");
    expect("src/a/uses/file_target.rs points to ../file_target.rs, which is a file");
    expect("src/a/uses/outside points to ../../../outside, which is not a source folder");
    expect("src/a/uses/not_a_source points to ../../../src, which is not a source folder");
    expect("src/a/uses/a points to the folder it is in");
    expect("src/a/uses/wrong_name points to the folder b, so the link must be named b");
    expect("src/a/uses/not_a_link is not a symbolic link");
    expect("src/a/uses/readme.txt is not a symbolic link");
    assert_eq!(text.len(), 8);
}

/// `uses` as a file,
/// or as a link,
/// is one finding about it and nothing more.
#[cfg(unix)]
#[test]
fn uses_must_be_a_real_folder() {
    let fixture = package_with(&[
        ("src/a/mod.rs", ""),
        ("src/b/mod.rs", ""),
        ("src/b/uses", "a file"),
    ]);
    crate::layout_test_support::link(&fixture.path, "src/a/uses", "../b");
    let sources = sources_of(&fixture.path, &["src/a", "src/b"]);
    for folder in ["src/a", "src/b"] {
        let read: LinkRead = read_links(&fixture.path.join(folder), &sources, &fixture.path);
        assert_eq!(read.findings.len(), 1, "{folder}: {:?}", read.findings);
        assert!(
            read.findings[0]
                .message
                .contains("must be a folder of links"),
            "{}",
            read.findings[0].message
        );
        assert_eq!(
            read.findings[0].key,
            format!("link {folder}/uses uses-is-not-a-folder")
        );
        assert!(read.links.is_empty());
    }
}

/// The command in a finding creates a relative link named after the folder.
#[test]
fn the_link_command_is_relative_and_named_after_the_target() {
    let base: PathBuf = PathBuf::from("/pkg");
    let command: String = link_command(&base.join("src/top"), &base.join("src/middle"), &base);
    assert_eq!(
        command,
        "mkdir --parents src/top/uses && ln --symbolic ../../middle src/top/uses/middle"
    );
}

/// A `uses` path that cannot be read for a reason other than being absent is reported,
///  not taken for a folder with no links.
#[test]
fn layout_a_uses_path_that_cannot_be_read_is_reported_and_not_skipped() {
    let fixture = package_with(&[("plain.txt", "")]);
    let read: LinkRead = read_links(
        &fixture.path.join("plain.txt"),
        &BTreeMap::<PathBuf, PathBuf>::new(),
        &fixture.path,
    );
    let found: Vec<String> = messages(&read, &fixture.path);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("cannot be read"), "{}", found[0]);
    // The fault is part of the key, so a line records which fault the path had.
    assert_eq!(read.findings[0].key, "link plain.txt/uses uses-unreadable");
}

/// An entry that cannot be read at all is reported as unreadable,
///  and its key names that fault,
///  so a line for a broken link does not tolerate it.
#[test]
fn an_entry_that_cannot_be_read_is_reported() {
    let fixture = package_with(&[("src/a/mod.rs", "")]);
    let missing: PathBuf = fixture.path.join("src/a/uses/gone");
    let found = super::check_entry(
        &missing,
        &fixture.path.join("src/a"),
        &BTreeMap::<PathBuf, PathBuf>::new(),
        &fixture.path,
    )
    .expect_err("a path that is not there is no link");
    assert_eq!(found.key, "link src/a/uses/gone unreadable");
    assert!(
        found.message.contains("cannot be read"),
        "{}",
        found.message
    );
}

/// A `uses` folder that cannot be listed is reported,
///  and its key names that fault.
///  A run as the superuser can list any folder,
///  so it exercises nothing and returns.
#[cfg(unix)]
#[test]
fn layout_a_uses_folder_that_cannot_be_listed_is_reported() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = package_with(&[("src/a/mod.rs", "")]);
    let uses: PathBuf = fixture.path.join("src/a/uses");
    std::fs::create_dir_all(&uses).expect("uses folder");
    std::fs::set_permissions(&uses, std::fs::Permissions::from_mode(0o000))
        .expect("fixture permissions");
    // The superuser lists any folder, so a run as root exercises nothing here.
    if std::fs::read_dir(&uses).is_ok() {
        std::fs::set_permissions(&uses, std::fs::Permissions::from_mode(0o700))
            .expect("restore fixture permissions");
        return;
    }
    let read: LinkRead = read_links(
        &fixture.path.join("src/a"),
        &BTreeMap::<PathBuf, PathBuf>::new(),
        &fixture.path,
    );
    // The fixture removes its own tree, which needs to read the folder again,
    // so the mode is restored before any assertion can unwind through it.
    std::fs::set_permissions(&uses, std::fs::Permissions::from_mode(0o700))
        .expect("restore fixture permissions");
    assert_eq!(read.findings.len(), 1, "{:?}", read.findings);
    assert_eq!(read.findings[0].key, "link src/a/uses uses-unlistable");
    assert!(read.links.is_empty());
}

/// Each kind of wrong entry writes its own fault into its key,
///  so one line of a list tolerates one fault and not whichever fault the entry has later.
#[cfg(unix)]
#[test]
fn every_kind_of_wrong_entry_names_its_fault_in_its_key() {
    let fixture = package_with(&[
        ("src/a/mod.rs", ""),
        ("src/b/mod.rs", ""),
        ("src/a/uses/readme.txt", "words"),
        ("src/a/file_target.rs", ""),
        ("src/plain/mod.rs", ""),
    ]);
    crate::layout_test_support::link(&fixture.path, "src/a/uses/broken", "../../missing");
    crate::layout_test_support::link(
        &fixture.path,
        "src/a/uses/file_target.rs",
        "../file_target.rs",
    );
    crate::layout_test_support::link(&fixture.path, "src/a/uses/a", "..");
    crate::layout_test_support::link(&fixture.path, "src/a/uses/wrong_name", "../../b");
    crate::layout_test_support::link(&fixture.path, "src/a/uses/plain", "../../plain");
    let sources = sources_of(&fixture.path, &["src/a", "src/b"]);
    let read: LinkRead = read_links(&fixture.path.join("src/a"), &sources, &fixture.path);
    let mut keys: Vec<String> = read
        .findings
        .iter()
        .map(|found| return found.key.clone())
        .collect::<Vec<String>>();
    keys.sort();
    assert_eq!(
        keys,
        [
            "link src/a/uses/a points-to-its-own-folder",
            "link src/a/uses/broken broken",
            "link src/a/uses/file_target.rs points-to-a-file",
            "link src/a/uses/plain not-a-source-folder",
            "link src/a/uses/readme.txt not-a-symbolic-link",
            "link src/a/uses/wrong_name named-after-another-folder",
        ]
    );
}
