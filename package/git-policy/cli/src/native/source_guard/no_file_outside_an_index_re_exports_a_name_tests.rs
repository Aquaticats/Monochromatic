//! What:
//!  The ban on a file of the library target,
//!  outside an index file,
//!  re-exporting a name by name:
//!  `pub use a_module::{OneName, Another};` at the first column of such a file fails,
//!  and the message gives how many statements do it and one file and line to open.
//! Why:
//!  A re-export makes the path a caller writes name this file,
//!  so the use a consumer makes lands in a file the tree does not show,
//!  and the folder's own order of files cannot say what uses what
//!  (`AGENTS.md` rules `LYD` and `LYF`,
//!  which the owner switched on for this crate on 2026-11-25).
//!  A name belongs where it is defined:
//!  a reader, a folder's `uses/` links and the file order of its top doc
//!  all rest on the path naming the module that defines the name.
//!  A re-export by glob is left to another round and an index file is a folder's door,
//!  whose re-exports stay:
//!  the ban's scope is below, and each excuse is a statement that cannot go.
//!
//! Scope.
//!  The library target only: every file this crate's `lib.rs` root reaches,
//!  read through the shared module tree of this folder's scans,
//!  test-only modules included,
//!  because a facade in a test file hides a use as well.
//!  Outside the scope, and named so a reader looking for them does not widen it:
//!  the nine statements of the two test targets under `binary/`
//!  (`binary/binary_supervisor.rs` lines 129, 132, 143, 156, 162, 170 and 175,
//!  `binary/binary_support_fixture_directories.rs` line 260 and
//!  `binary/binary_support_fixture_service.rs` line 375),
//!  which no `lib.rs` root reaches,
//!  and the one library glob re-export
//!  (`worktree_copying/worktree_copy_stage_claim_reaping.rs` line 67),
//!  which re-exports every name of a module and is not a name-by-name statement;
//!  the round that wrote this check deleted the other one, in `landing/service_work.rs`.
//!  A file is an index file when it is the library root `lib.rs` or is named `mod.rs`;
//!  the root re-exports nothing and a folder's `mod.rs` is how the folder is entered.
//!
//! Excuses.
//!  An entry names one file,
//!  the line its statement starts on,
//!  and why that statement cannot go.
//!  The line is named rather than a count,
//!  so a statement moved or deleted makes its entry stale and this check fails twice over,
//!  and `every_excuse_takes_one_statement` says each entry still covers exactly one finding.
//!  Each entry's reason is on the entry.
//!  Two statements are excused,
//!  both re-exporting the names of an inline `mod other` body that only a build for another platform compiles:
//!  `conflict/discarded_store.rs` line 44 and `worktree/worktree_ladder.rs` line 116.
//!  A third statement the round expected to excuse,
//!  the `#[cfg(test)] pub use super::{...}` of
//!  `worktree_clone_forced_removal/the_copy_taken_out_of_a_namespace.rs`,
//!  went at no cost: its five names' six consumers stand in its own folder and name the modules that define them,
//!  so the round removed it instead.
//!
//! Anchor.
//!  The scope must reach the library root's own file and its own words that name the rule
//!  (`the_scope_reaches_the_library_roots_own_words`),
//!  so a scope that reached nothing, or the wrong crate, fails here rather than passing every tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const findings = librarySources().filter((f) => !isIndex(f.path)).flatMap((f) => namingReExports(f.text));
//! expect(findings.filter(notExcused)).toHaveLength(0);
//! ```

use crate::source_guard::source_scan_tests::{
    CrateRoot,
    SourceFile,
    classified_sources,
    module_tree,
    real_roots,
    release_root,
    source_root,
};

/// The library root, whose file is the one index file that is not named `mod.rs`.
const LIBRARY_ROOT: &str = "lib.rs";

/// The words the library root's own doc says about re-exporting,
/// which prove the scope is the tree this ban is about.
const THE_ROOTS_OWN_WORDS: &str = "and this root re-exports nothing";

/// What:
///  `pub(crate) struct NamingReExport { ... }` is one statement that re-exports a name by name:
///  the file it stands in,
///  the line it starts on,
///  and its text,
///  which the report quotes so a reader can tell one statement from another.
/// Why:
///  A finding names a place to open and the statement to read,
///  and the excuse list compares both.
struct NamingReExport {
    /// The file, relative to `src/native/`.
    file: String,
    /// The line the statement starts on.
    line: usize,
    /// The statement's own text, with its lines run together.
    text: String,
}

/// What:
///  `pub(crate) struct Excused { ... }` is one statement this ban may not see yet:
///  the file,
///  the line the statement starts on,
///  and the reason.
/// Why:
///  The three statements the first round of this ban could not remove
///  are named one by one rather than skipped by a pattern,
///  so each is a decision a reader sees and the list can only shrink.
struct Excused {
    /// The file, relative to `src/native/`.
    file: &'static str,
    /// The line the statement starts on.
    line: usize,
    /// Why the statement cannot go without an edit this round may not make.
    why: &'static str,
}

/// The statements this ban excuses,
/// each with the edit that would remove it.
const EXCUSES: &[Excused] = &[
    Excused {
        file: "conflict/discarded_store.rs",
        line: 44,
        why: "it re-exports the names of an inline `mod other` body that only a build for another platform compiles, \
              and no path can name a module inside a body the crate's own tree does not reach; removing it takes \
              moving those three names into a file the tree reaches, which changes what a non-unix build exports \
              from a file this round does not otherwise touch",
    },
    Excused {
        file: "worktree/worktree_ladder.rs",
        line: 116,
        why: "it re-exports the names of an inline `mod other` body that only a build for a system without btrfs \
              subvolumes compiles, and removing it takes moving those four names into a file the tree reaches, \
              which changes what such a build exports",
    },
];

/// What:
///  `fn is_index_file(file: &str) -> bool` answers whether a file of the library target is an index file:
///  the library root,
///  or a folder's `mod.rs`.
/// Why:
///  A folder is entered through its `mod.rs`,
///  and the root states what the crate publishes,
///  so both are doors rather than facades.
fn is_index_file(file: &str) -> bool {
    return file == LIBRARY_ROOT || file.ends_with("/mod.rs") || file == "mod.rs";
}

/// What:
///  `fn naming_re_exports(text: &str) -> Vec<(usize, String)>` reads one file's statements that re-export a name by
///  name,
///  each as the line it starts on and its text,
///  with every line of a statement over several lines run together.
/// Why:
///  `pub use` splits over as many lines as its names take,
///  and a statement that ends in `::*` re-exports every name of a module,
///  which this ban leaves to the round that takes the glob re-exports.
/// Gotcha:
///  Only a statement at the file's first column is read,
///  which is where a module's own items stand;
///  a line that starts with `//` is not code and ends a statement being collected as an unfinished one would hide it.
fn naming_re_exports(text: &str) -> Vec<(usize, String)> {
    let mut found: Vec<(usize, String)> = Vec::new();
    let mut collected: Option<(usize, String)> = None;
    for (index, line) in text.lines().enumerate() {
        if collected.is_none() {
            if !line.starts_with("pub use ") {
                continue;
            }
            collected = Some((index + 1, line.to_owned()));
        } else {
            let statement: &mut String = &mut collected
                .as_mut()
                .expect("a statement is being collected")
                .1;
            statement.push(' ');
            statement.push_str(line.trim());
        }
        if line.trim_end().ends_with(';') {
            let finished: (usize, String) = collected.take().expect("the statement just collected");
            found.push(finished);
        }
    }
    return found
        .into_iter()
        .filter(|(_line, statement): &(usize, String)| {
            return !statement.trim_end().ends_with("::*;");
        })
        .collect();
}

/// What:
///  `fn findings_in(root: &Path, roots: &[CrateRoot]) -> Result<Vec<NamingReExport>, String>` reads one source tree as
///  the library target and answers every statement outside an index file that re-exports a name by name.
/// Why:
///  The scope is the tree's own classification rather than a folder list,
///  so a module a split adds is read the day it lands,
///  and a file the tree cannot place is an error rather than a silent skip.
fn findings_in(
    root: &std::path::Path,
    roots: &[CrateRoot],
) -> Result<Vec<NamingReExport>, String> {
    let mut found: Vec<NamingReExport> = Vec::new();
    let sources: Vec<SourceFile> = module_tree(root, roots)?;
    for source in sources {
        if is_index_file(source.path.as_str()) {
            continue;
        }
        let text: String = std::fs::read_to_string(root.join(source.path.as_str()))
            .map_err(|error| return format!("cannot read {}: {error}", source.path))?;
        for (line, statement) in naming_re_exports(text.as_str()) {
            found.push(NamingReExport {
                file: source.path.clone(),
                line,
                text: statement,
            });
        }
    }
    return Ok(found);
}

/// The library target's statements that re-export a name by name outside an index file.
fn the_findings() -> Vec<NamingReExport> {
    let root: std::path::PathBuf = source_root();
    // Every file of the source root must be placed by some target before a part of it is read:
    // a file no `mod` declaration reaches is text this ban would otherwise skip in silence.
    let placed: Vec<SourceFile> = classified_sources(root.as_path(), real_roots().as_slice())
        .expect("every source file of this crate placed by a target of the manifest");
    assert!(
        placed.iter().any(|file| return file.path == LIBRARY_ROOT),
        "the manifest's targets must reach the library root"
    );
    let roots: [CrateRoot; 1] = [release_root(LIBRARY_ROOT)];
    return findings_in(root.as_path(), roots.as_slice()).expect("the library target's sources");
}

/// What:
///  `fn is_excused(finding: &NamingReExport) -> bool` answers whether one excuse names this finding's file and line.
/// Why:
///  The three excused statements are matched by place,
///  and the excuse's reason is read where it is written rather than repeated in the message.
fn is_excused(finding: &NamingReExport) -> bool {
    return EXCUSES
        .iter()
        .any(|entry| return entry.file == finding.file && entry.line == finding.line);
}

/// No file of the library target outside an index file re-exports a name by name.
#[test]
fn no_file_outside_an_index_re_exports_a_name_by_name() {
    let findings: Vec<NamingReExport> = the_findings();
    let unexplained: Vec<&NamingReExport> = findings
        .iter()
        .filter(|finding| return !is_excused(finding))
        .collect();
    let Some(first) = unexplained.first() else {
        return;
    };
    let mut files: Vec<&str> = unexplained
        .iter()
        .map(|finding| return finding.file.as_str())
        .collect();
    files.sort_unstable();
    files.dedup();
    panic!(
        "{} statements in {} files of the library target re-export a name by name outside an index file; \
         every use must name the module that defines the name and the statement must go. \
         First: {}:{}, `{}`",
        unexplained.len(),
        files.len(),
        first.file,
        first.line,
        first.text
    );
}

/// Each excuse still covers exactly one statement,
/// so the list can only shrink.
#[test]
fn every_excuse_takes_one_statement() {
    let findings: Vec<NamingReExport> = the_findings();
    let mut stale: Vec<String> = Vec::new();
    for entry in EXCUSES {
        let taken: usize = findings
            .iter()
            .filter(|finding| return finding.file == entry.file && finding.line == entry.line)
            .count();
        if taken != 1 {
            stale.push(format!(
                "{}:{} takes {taken} statements ({})",
                entry.file, entry.line, entry.why
            ));
        }
    }
    assert!(
        stale.is_empty(),
        "an excuse must cover one statement and no more: {stale:?}"
    );
}

/// The scope reaches the library root's own words that state the rule.
#[test]
fn the_scope_reaches_the_library_roots_own_words() {
    let root: std::path::PathBuf = source_root().join(LIBRARY_ROOT);
    let text: String =
        std::fs::read_to_string(root.as_path()).expect("the library root's own file");
    assert!(
        text.contains(THE_ROOTS_OWN_WORDS),
        "the scope must reach the library root, whose doc says `{THE_ROOTS_OWN_WORDS}`; \
         a scope that reaches nothing passes every tree"
    );
}

/// A statement over several lines is read once,
/// with every name it publishes,
/// and its line is the one it starts on.
#[test]
fn a_statement_over_several_lines_is_one_finding() {
    let text: &str =
        "pub use crate::a::b::{\n    First,\n    Second,\n};\npub use crate::a::b::Third;\n";
    assert_eq!(
        naming_re_exports(text),
        vec![
            (1, String::from("pub use crate::a::b::{ First, Second, };")),
            (5, String::from("pub use crate::a::b::Third;")),
        ]
    );
}

/// A glob re-export and an indented statement are not findings,
/// and an index file is not read at all.
#[test]
fn a_glob_and_an_indented_statement_are_not_read() {
    let text: &str = "pub use crate::a::b::*;\n    pub use crate::a::b::Indented;\n// pub use crate::a::b::Commented;\n";
    assert_eq!(naming_re_exports(text), Vec::new());
}

/// A facade outside an index file is found,
/// and the same statement in the library root and in a folder's `mod.rs` is not.
#[test]
fn a_facade_is_found_and_an_index_file_is_not() {
    use crate::source_guard::source_scan_tests::write_tree;
    use crate::testing::test_support::fixture;
    let root: std::path::PathBuf = fixture("source-guard-no-named-re-export-outside-an-index");
    write_tree(
        root.as_path(),
        &[
            (
                "lib.rs",
                "pub mod folder;\npub use folder::engine::Started;\n",
            ),
            (
                "folder/mod.rs",
                "pub mod engine;\nmod facade;\npub use engine::Started;\n",
            ),
            ("folder/engine.rs", "pub struct Started;\n"),
            (
                "folder/facade.rs",
                "pub use crate::folder::engine::Started;\n",
            ),
        ],
    );
    let found: Vec<NamingReExport> = findings_in(root.as_path(), &[release_root(LIBRARY_ROOT)])
        .expect("the fixture's source tree");
    let places: Vec<(String, usize)> = found
        .into_iter()
        .map(|finding| return (finding.file, finding.line))
        .collect();
    assert_eq!(places, vec![(String::from("folder/facade.rs"), 1)]);
}
