//! What:
//!  The ban on a link or a staging name of the private-record module's own.
//! Why:
//!  The exclusive publish belongs to the tempfile crate,
//!  so a file of the private-record module that grows its own link is a finding.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(linesTheModuleMayNotHold(sources)).toEqual([]);
//! ```

use super::{
    HoldingLine,
    MayHold,
    anchors_the_scope_no_longer_holds,
    lines_calling_one_of,
    lines_holding_one_of,
    lines_no_entry_excuses,
    modules_the_scope_no_longer_reads,
    release_sources_named,
};

/// What:
///  `THE_MODULE` names the release sources of the private-record module by module name:
///  the publish itself,
///  the files it was split into,
///  the publish over a taken name,
///  and the folder whose entries a private read lists.
///  A file answers for a name here where its own name is that name or begins it on an underscore,
///  so `private_storage_replacing_a_record` is `private_storage`'s.
/// Why:
///  The ban below is about the module,
///  and the alpha.48 split spread that module over files of its own,
///  so the scope is stated as the modules rather than as the one file it used to be:
///  a receiver a later split makes from one of them is covered without anyone remembering it,
///  and a move that carries the module into another folder changes nothing this ban reads.
///  A module of this family named here that the tree no longer holds,
///  and a file of it named without one of these names,
///  are what `THE_TREE_MODULES` fails on;
///  a link or a staging name in a file of this folder that is no part of the module is outside this ban,
///  which is why the scope is the module's names and not the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_MODULE = ['saving_private_files', 'private_storage_replacing_a_record', 'a_record', 'entries_of_one_open_folder'];
/// ```
const THE_MODULE: &[&str] = &[
    "saving_private_files",
    // The publish over an existing record kept its own name through the move, so it is read by that name.
    "private_storage_replacing_a_record",
    "a_record",
    "entries_of_one_open_folder",
];

/// What:
///  `THE_TREE_MODULES` is every module file of that family the tree must still hold,
///  which the reading of `THE_MODULE` names by its own name.
/// Why:
///  A name that stops matching is a scope that quietly shrank,
///  and the ban would pass over no file at all;
///  a file a split renames fails here,
///  and the round that renames it writes the new name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_TREE_MODULES = ['private_storage', 'private_storage_replacing_a_record', 'a_record_made_durable_with_a_sync', 'a_record_or_folder_the_account_alone_may_read_and_write', 'a_record_read_with_the_reason_it_was_refused', 'entries_of_one_open_folder'];
/// ```
const THE_TREE_MODULES: &[&str] = &[
    "saving_private_files",
    "private_storage_replacing_a_record",
    "a_record_made_durable_with_a_sync",
    "a_record_or_folder_the_account_alone_may_read_and_write",
    "a_record_read_with_the_reason_it_was_refused",
    "entries_of_one_open_folder",
];

/// What:
///  `THE_TEMPFILE_CRATES` is every name of the work the module does not do itself:
///  the link the exclusive publish is made through,
///  and the random name a staging file is given.
/// Why:
///  The owner's answer put them in the `tempfile` crate,
///  so a file of this module that grows its own link is the finding,
///  and a link is read by its name where a line spells it as a call,
///  as a path's last segment,
///  or with its types written out.
///  Another crate's name for the same system call is banned too (`rustix::fs::linkat`,
///  `libc::link`),
///  which is why the list names the calls and not one library's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_TEMPFILE_CRATES = ['hard_link', 'link', 'linkat', 'symlink', 'symlinkat', 'random_uuid'];
/// ```
const THE_TEMPFILE_CRATES: &[&str] = &[
    "hard_link",
    "link",
    "linkat",
    "symlink",
    "symlinkat",
    "random_uuid",
];

/// What:
///  `THE_STAGING_NAME` is how a file of this module would build a staging name of its own.
/// Why:
///  The staging file's name belongs to the `tempfile` crate as well,
///  and `fn staging_path` is how a file of the module would take it back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_STAGING_NAME = ['fn staging_path'];
/// ```
const THE_STAGING_NAME: &[&str] = &["fn staging_path"];

/// What:
///  `MAY_HOLD` is empty:
///  no file of the private-record module makes a link of its own or builds a staging name.
/// Why:
///  The ban reaches the whole module,
///  so a file added here fails until a reader decides whether the crate's own publish answers,
///  and that decision is what an entry in this list would record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAY_HOLD: MayHold[] = [];
/// ```
const MAY_HOLD: &[MayHold] = &[];

/// What:
///  `SCOPE_ANCHORS` is the text that proves the scope still reaches the publish this ban was written for.
/// Why:
///  A prefix that reached nothing would pass every tree,
///  and `persist_noclobber` is the one call that says the publish is still the crate's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCOPE_ANCHORS = [['persist_noclobber', 'no file of the module publishes through the tempfile crate any more']];
/// ```
const SCOPE_ANCHORS: &[(&str, &str)] = &[(
    "persist_noclobber",
    "no release file of the private-record module publishes through the tempfile crate any more, so this ban reaches nothing",
)];

/// What:
///  `lines_the_module_may_not_hold(sources)` is every code line of those sources that spells one of
///  `THE_TEMPFILE_CRATES` or writes `THE_STAGING_NAME`.
/// Why:
///  The ban is one list of findings over one scope,
///  so the two readings are joined here rather than in each control that asks what the ban found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const linesTheModuleMayNotHold = (sources) => [...linesCallingOneOf(sources, THE_TEMPFILE_CRATES), ...linesHoldingOneOf(sources, THE_STAGING_NAME)];
/// ```
fn lines_the_module_may_not_hold(sources: &[(String, String)]) -> Vec<HoldingLine> {
    let mut holding: Vec<HoldingLine> = lines_calling_one_of(sources, THE_TEMPFILE_CRATES);
    holding.extend(lines_holding_one_of(sources, THE_STAGING_NAME));
    return holding;
}

/// The owner's rulings of 2026-11-07 ("safe-file-saving shouldn't be something we own at all",
/// and the answer "Keep the
///  fallback (Recommended)" on a filesystem that has neither `renameat2` with `RENAME_NOREPLACE` nor hard links) put the exclusive
///  publish in the `tempfile` crate (`persist_noclobber`);
/// the module keeps only the checked rename for that one case,
/// so it holds no hard link of its own and builds no staging name of its own,
/// in every file the split made of it.
#[test]
fn the_exclusive_publish_is_the_tempfile_crates_and_the_module_links_nothing() {
    let sources: Vec<(String, String)> =
        release_sources_named(THE_MODULE).expect("the crate's release sources");
    let unread: Vec<String> =
        modules_the_scope_no_longer_reads(sources.as_slice(), THE_TREE_MODULES);
    assert!(
        unread.is_empty(),
        "these modules of the private-record family answer to no release file, so the ban reaches less than it says:\n{}",
        unread.join("\n")
    );
    let abandoned: Vec<String> =
        anchors_the_scope_no_longer_holds(sources.as_slice(), SCOPE_ANCHORS);
    assert!(
        abandoned.is_empty(),
        "the scope reached no file holding what this ban is about:\n{}",
        abandoned.join("\n")
    );
    let holding = lines_the_module_may_not_hold(sources.as_slice());
    let unexplained: Vec<String> = lines_no_entry_excuses(holding.as_slice(), MAY_HOLD);
    assert!(
        unexplained.is_empty(),
        "the private-record module keeps no hard link and builds no staging name of its own, because the publish belongs to the tempfile crate:\n{}",
        unexplained.join("\n")
    );
}

/// What:
///  Every spelling of a link a file of the module could write:
///  the standard library's calls,
///  the same system call through another crate,
///  a path taken as a value,
///  and a rename's import.
/// Why:
///  The review of release 0.6.1-alpha.50 found that `rustix::fs::linkat` and `libc::link` are the same link through
///  another name and held none of the three texts the ban read (issue 6613).
const SPELLINGS_OF_A_LINK: &[&str] = &[
    "let _ = std::fs::hard_link(from, to);",
    "let _ = std::os::unix::fs::symlink(from, to);",
    "let _ = libc::link(from, to);",
    "let _ = libc::linkat(from, to, at);",
    "let _ = std::os::unix::fs::hard_link::<_, _>(from, to);",
    "let f = std::fs::hard_link;",
    "use std::fs::hard_link as make_link;",
    "use std::fs::{hard_link as make_link};",
    "let _ = rustix::fs::linkat(rustix::fs::CWD, from, rustix::fs::CWD, to, rustix::fs::AtFlags::empty());",
];

/// What:
///  The names that end in a link's name,
///  and the publish the module makes instead.
/// Why:
///  `private_storage.rs` holds `fn link_file`,
///  which names a link and makes none,
///  and the crate's own publish is `persist_noclobber`.
const READINGS_OF_A_NAME: &[&str] = &[
    "fn link_file(from: &Path, to: &Path) -> std::io::Result<()> {",
    "let _ = kind.is_symlink();",
    "let _ = std::fs::read_link(path);",
    "let _ = std::fs::symlink_metadata(path);",
    "let _ = staged.persist_noclobber(path);",
];

/// The scan flags a link a split carried into a receiver,
/// in every spelling of the call,
/// and reads the publish's own call as no finding.
#[test]
fn the_scan_flags_a_link_in_a_receiver_file() {
    for spelling in SPELLINGS_OF_A_LINK {
        let planted: Vec<(String, String)> = vec![(
            String::from("a_record_planted.rs"),
            format!(
                "fn planted(from: &std::path::Path, to: &std::path::Path) {{\n    {spelling}\n}}\n"
            ),
        )];
        let holding: Vec<HoldingLine> = lines_the_module_may_not_hold(planted.as_slice());
        let unexplained: Vec<String> = lines_no_entry_excuses(holding.as_slice(), MAY_HOLD);
        assert_eq!(
            unexplained.len(),
            1,
            "{spelling} makes one link and is {} finding(s): {unexplained:?}",
            unexplained.len()
        );
    }
    for reading in READINGS_OF_A_NAME {
        let planted: Vec<(String, String)> = vec![(
            String::from("private_storage.rs"),
            format!("fn planted() {{\n    {reading}\n}}\n"),
        )];
        assert!(
            lines_the_module_may_not_hold(planted.as_slice()).is_empty(),
            "{reading} makes no link"
        );
    }
    let publish: Vec<(String, String)> = vec![(
        String::from("private_storage.rs"),
        String::from(
            "fn published(staged: tempfile::NamedTempFile) { staged.persist_noclobber(path); }\n",
        ),
    )];
    assert!(
        lines_the_module_may_not_hold(publish.as_slice()).is_empty(),
        "the crate's own publish is no link and no staging name"
    );
}
