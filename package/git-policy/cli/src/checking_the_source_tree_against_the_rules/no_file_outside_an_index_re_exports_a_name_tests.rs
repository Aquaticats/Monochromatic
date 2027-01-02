//! What:
//!  The ban on a file outside an index file re-exporting a name or every name of a module:
//!  a statement written `pub use`,
//!  `pub(crate) use` or `pub(super) use`
//!  that names something of another file fails,
//!  and so does one that ends `::*`,
//!  and the message gives how many statements do it and one file and line to open.
//! Why:
//!  A re-export makes the path a caller writes name this file,
//!  so the use a consumer makes lands in a file the tree does not show,
//!  and the folder's own order of files cannot say what uses what
//!  (`AGENTS.md` rules `LYD` and `LYF`,
//!  which the owner switched on for this crate on 2026-11-25).
//!  A name belongs where it is defined:
//!  a reader,
//!  a folder's `uses/` links and the file order of its top doc
//!  all rest on the path naming the module that defines the name.
//!  An index file is a folder's door,
//!  and its re-exports stay.
//!
//! Scope.
//!  Every target the manifest names under this crate's source root,
//!  read through the shared module tree of this folder's scans:
//!  the library root,
//!  the executable's root,
//!  and both test targets,
//!  test-only modules included,
//!  because a facade in a test file hides a use as well.
//!  The roots come from `Cargo.toml` through `real_roots()`,
//!  so a target a split adds is read the day it lands and no round forgets one.
//!  A file is an index file when it is the library root `lib.rs` or is named `mod.rs`;
//!  the root re-exports nothing and a folder's `mod.rs` is how the folder is entered.
//!
//! The rule,
//!  and what it is not.
//!  A statement of another file's name is a finding,
//!  and its visibility is no part of the reading:
//!  `pub(crate) use` and `pub(super) use` hide a use from the folder's links exactly as `pub use` does,
//!  and the name each publishes is the name a consumer of it writes.
//!  A statement that ends `::*` carries every name of a module,
//!  which is the same hidden use at a width a reader cannot even list.
//!  Three shapes are not findings,
//!  and each is a rule rather than a line to add to a list:
//!  a statement inside an inline `mod other { ... }` body of its own file is read like any other,
//!  because a body compiles or not by its file's own gate
//!  (`the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_tests.rs` holds six of the executable's target's statements that way);
//!  a statement whose names come from a module written inside the same file re-exports nothing of another file,
//!  so `saving_copies_of_what_a_command_would_throw_away/keeping_the_copies_and_audit_of_discarded_work/discarded_store.rs` and `extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_ladder.rs` are right to write one;
//!  and a `pub use` inside a string,
//!  raw-string or character literal is no statement at all,
//!  so no line of a fixture is ever read.
//!  What a file would have to look like to be missed:
//!  a re-export whose statement text is written across a literal boundary
//!  (the opening visibility inside a string and the closing `;` outside it),
//!  and one that stands in a file no target reaches.
//!  Both are refusals of the reading rather than silent skips:
//!  a module no `mod` declaration reaches fails `classified_sources`,
//!  and the literal mask is the one the crate's own scan uses,
//!  so a literal it reads as open makes this check an error rather than a pass.
//!
//! Anchor.
//!  The scope must reach the library root's own file and its own words that name the rule
//!  (`the_scope_reaches_the_library_roots_own_words`),
//!  so a scope that reached nothing,
//!  or the wrong crate,
//!  fails here rather than passing every tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const findings = sources().filter((f) => !isIndex(f.path)).flatMap((f) => statementsIn(f.text));
//! expect(findings.filter((s) => namesAnotherFile(s))).toHaveLength(0);
//! ```

use crate::checking_the_source_tree_against_the_rules::blocking_code_off_the_runtime_tests::read_the_code_of;
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::tree::{
    CrateRoot,
    SourceFile,
    classified_sources,
    module_tree,
};
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::{
    WAITS_CRATE_SOURCE_PREFIX,
    both_classified_sources,
    both_release_sources,
    read_source_text,
    real_roots,
    source_root,
    waits_crate_roots,
    waits_crate_source_root,
};

/// The library root,
/// whose file is the one index file that is not named `mod.rs`.
const LIBRARY_ROOT: &str = "lib.rs";

/// The words the library root's own doc says about re-exporting,
/// which prove the scope is the tree this ban is about.
const THE_ROOTS_OWN_WORDS: &str = "and this root re-exports nothing";

/// The three visibilities a statement re-exports with,
/// each with the space after `use` so a longer word is no match.
/// Why the three and not every visibility:
///  the plan's sentence is "no `pub use`,
/// `pub(crate) use` or `pub(super) use` outside an index file",
///  and a `pub(in path) use` outside one is a statement of another file's name that no round has met.
const RE_EXPORT_OPENINGS: &[&str] = &["pub use ", "pub(crate) use ", "pub(super) use "];

/// What:
///  `pub(crate) struct ReExport { ... }` is one statement that re-exports a name of another file:
///  the file it stands in,
///  the line it starts on,
///  and its text,
///  which the report quotes so a reader can tell one statement from another.
/// Why:
///  A finding names a place to open and the statement to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReExport = { file: string; line: number; text: string }
/// ```
#[derive(Debug, PartialEq)]
pub(crate) struct ReExport {
    /// The file,
    /// relative to the crate's source root.
    pub(crate) file: String,
    /// The line the statement starts on.
    pub(crate) line: usize,
    /// The statement's own text,
    /// with its lines run together.
    pub(crate) text: String,
}

/// What:
///  `fn is_index_file(file: &str) -> bool` answers whether a file is an index file:
///  the library root,
///  or a folder's `mod.rs`.
/// Why:
///  A folder is entered through its `mod.rs`,
///  and the root states what the crate publishes,
///  so both are doors rather than facades.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isIndexFile = (file: string): boolean => file === 'lib.rs' || file.endsWith('/mod.rs') || file === 'mod.rs';
/// ```
fn is_index_file(file: &str) -> bool {
    return file == LIBRARY_ROOT || file.ends_with("/mod.rs") || file == "mod.rs";
}

/// What:
///  `fn module_chain(file: &str) -> Vec<String>` is the module path a file's own place spells:
///  `x/y.rs` is `x::y` and `x/mod.rs` is `x`.
/// Why:
///  A statement's path is resolved from the module it stands in,
///  and its own file's place is where that module begins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const moduleChain = (file: string): string[] => file.replace(/\.rs$/, '').split('/').filter((p) => p !== 'mod');
/// ```
fn module_chain(file: &str) -> Vec<String> {
    let mut parts: Vec<String> = file
        .strip_suffix(".rs")
        .unwrap_or(file)
        .split('/')
        .map(String::from)
        .collect();
    if parts.last().is_some_and(|last| return last == "mod") {
        parts.pop();
    }
    return parts;
}

/// What:
///  `fn inline_modules(masked: &[String]) -> Vec<String>` are the names of the modules one file writes a body for,
///  read from the lines whose comments and literal characters are spaces.
/// Why:
///  A `pub use other::{...}` whose `other` is a body of its own file re-exports nothing of another file,
///  and that is a rule the reading applies rather than a line a list excuses,
///  so `saving_copies_of_what_a_command_would_throw_away/keeping_the_copies_and_audit_of_discarded_work/discarded_store.rs` and `extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_ladder.rs` need no entry anywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inlineModules = (masked: string[]): string[] => [...masked.join('\n').matchAll(/\bmod\s+(\w+)\s*\{/g)].map((m) => m[1]);
/// ```
fn inline_modules(masked: &[String]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let text: String = masked.join("\n");
    let characters: Vec<char> = text.chars().collect();
    let mut index: usize = 0;
    while index < characters.len() {
        let word_starts_here: bool = index == 0
            || !characters
                .get(index - 1)
                .is_some_and(|before| return before.is_alphanumeric() || *before == '_');
        if !word_starts_here || characters.get(index) != Some(&'m') {
            index += 1;
            continue;
        }
        let rest: String = characters
            .get(index..(index + 3).min(characters.len()))
            .map(|slice| return slice.iter().collect())
            .unwrap_or_default();
        if rest != "mod" {
            index += 1;
            continue;
        }
        let mut cursor: usize = index + 3;
        if characters.get(cursor) != Some(&' ') && characters.get(cursor) != Some(&'\t') {
            index += 1;
            continue;
        }
        while characters
            .get(cursor)
            .is_some_and(|character| return *character == ' ' || *character == '\t')
        {
            cursor += 1;
        }
        let name_start: usize = cursor;
        while characters.get(cursor).is_some_and(|character| {
            return character.is_alphanumeric() || *character == '_';
        }) {
            cursor += 1;
        }
        if cursor == name_start {
            index += 1;
            continue;
        }
        let name: String = characters[name_start..cursor].iter().collect();
        while characters
            .get(cursor)
            .is_some_and(|character| return *character == ' ' || *character == '\t')
        {
            cursor += 1;
        }
        if characters.get(cursor) == Some(&'{') {
            names.push(name);
        }
        index = cursor;
    }
    return names;
}

/// What:
///  `fn path_of(statement: &str) -> Vec<String>` is the module path a statement re-exports from,
///  without the names it lists:
///  `pub(crate) use crate::a::b::{One, Two};` gives `["crate", "a", "b"]`.
/// Why:
///  A statement is a body of its own file when the module its path names stands in that file,
///  and the path is what says which module it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathOf = (statement: string): string[] => { const body = statement.split(/\suse\s/)[1].replace(/;$/, ''); const head = body.includes('{') ? body.split('{')[0].replace(/::$/, '') : body.slice(0, body.lastIndexOf('::')); return head.split('::').filter(Boolean); };
/// ```
fn path_of(statement: &str) -> Vec<String> {
    let after_use: &str = statement
        .split_once("use ")
        .map_or("", |(_visibility, rest)| return rest);
    let body: &str = after_use.trim().trim_end_matches(';').trim();
    let head: &str = match body.split_once('{') {
        Some((before, _names)) => before.trim().trim_end_matches("::"),
        None => match body.rfind("::") {
            Some(at) => &body[..at],
            None => "",
        },
    };
    return head
        .split("::")
        .filter(|segment| return !segment.is_empty())
        .map(String::from)
        .collect();
}

/// What:
///  `fn names_another_file(own_chain, path, inline, root) -> bool` answers whether a statement re-exports
///  something of another file.
/// Why:
///  The one shape that is not a finding is a statement of a module written inside its own file,
///  and the answer is the tree's:
///  the module its path names has no file of its own,
///  and its own file writes a body for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesAnotherFile(ownChain: string[], path: string[], inline: string[], root: string): boolean
/// ```
fn names_another_file(
    own_chain: &[String],
    path: &[String],
    inline: &[String],
    root: &std::path::Path,
) -> bool {
    let mut chain: Vec<String> = own_chain.to_vec();
    let mut rest: &[String] = path;
    match path.first().map(String::as_str) {
        Some("crate") => {
            chain.clear();
            rest = &path[1..];
        }
        Some("self") => {
            rest = &path[1..];
        }
        Some("super") => {
            while rest
                .first()
                .is_some_and(|segment| return segment == "super")
            {
                chain.pop();
                rest = &rest[1..];
            }
        }
        _ => {}
    }
    let target: Vec<String> = chain.iter().cloned().chain(rest.iter().cloned()).collect();
    if target.len() <= own_chain.len() {
        return true;
    }
    let first: &str = rest.first().map_or("", String::as_str);
    if !inline.iter().any(|name| return name == first) {
        return true;
    }
    let plain: std::path::PathBuf = root.join(format!("{}.rs", target.join("/")));
    let nested: std::path::PathBuf = root.join(format!("{}/mod.rs", target.join("/")));
    return plain.is_file() || nested.is_file();
}

/// What:
///  `fn statements_in(text: &str) -> Vec<(usize, String)>` reads one file's re-export statements,
///  each as the line it starts on and its text,
///  with every line of a statement over several lines joined by one space.
/// Why:
///  `pub use` splits over as many lines as its names take,
///  and a statement inside an inline `mod` body is indented,
///  so the reading trims the indentation rather than requiring the first column.
/// Gotcha:
///  The text is the masked reading of the file,
///  whose comments and whose literal characters are spaces:
///  a `pub use` a fixture writes inside a string is not a statement,
///  and the line numbers are the file's own because every blanked character kept its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function statementsIn(text: string): [number, string][]  // throws Error
/// ```
fn statements_in(text: &str) -> Result<Vec<(usize, String)>, String> {
    let code = read_the_code_of(text)?;
    let mut found: Vec<(usize, String)> = Vec::new();
    let mut index: usize = 0;
    while index < code.masked.len() {
        let line: &str = code.masked[index].as_str();
        let trimmed: &str = line.trim_start();
        let opening: Option<&str> = RE_EXPORT_OPENINGS
            .iter()
            .copied()
            .find(|opening| return trimmed.starts_with(opening));
        if opening.is_none() {
            index += 1;
            continue;
        }
        let mut statement: String = trimmed.to_owned();
        let mut end: usize = index;
        while !statement.trim_end().ends_with(';') && end + 1 < code.masked.len() {
            end += 1;
            statement.push(' ');
            statement.push_str(code.masked[end].trim());
        }
        found.push((index + 1, statement.trim().to_owned()));
        index = end + 1;
    }
    return Ok(found);
}

/// What:
///  `fn statements_of_another_file(text, file, root) -> Result<Vec<(usize, String)>, String>` is the reading this
///  check makes of one file's text:
///  the statements that re-export something of another file,
///  each as its line and its text.
/// Why:
///  The fixture controls below hand it a few lines of text and read the same answer the crate's own tree gives,
///  so a control states its layout in the test and no list decides anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function statementsOfAnotherFile(text: string, file: string, root: string): [number, string][]
/// ```
pub(crate) fn statements_of_another_file(
    text: &str,
    file: &str,
    root: &std::path::Path,
) -> Result<Vec<(usize, String)>, String> {
    let code = read_the_code_of(text)?;
    let inline: Vec<String> = inline_modules(code.masked.as_slice());
    let own_chain: Vec<String> = module_chain(file);
    let mut kept: Vec<(usize, String)> = Vec::new();
    for (line, statement) in statements_in(text)? {
        let path: Vec<String> = path_of(statement.as_str());
        if names_another_file(
            own_chain.as_slice(),
            path.as_slice(),
            inline.as_slice(),
            root,
        ) {
            kept.push((line, statement));
        }
    }
    return Ok(kept);
}

/// What:
///  `fn findings_in(root: &Path, roots: &[CrateRoot]) -> Result<Vec<ReExport>, String>` reads one source tree as the
///  manifest's targets and answers every statement outside an index file that re-exports a name of another file.
/// Why:
///  The scope is the tree's own classification rather than a folder list,
///  so a module a split adds is read the day it lands,
///  and a file the tree cannot place is an error rather than a silent skip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingsIn(root: string, roots: CrateRoot[]): ReExport[]  // throws Error
/// ```
fn findings_in(
    root: &std::path::Path,
    roots: &[CrateRoot],
) -> Result<Vec<ReExport>, String> {
    let mut found: Vec<ReExport> = Vec::new();
    let sources: Vec<SourceFile> = module_tree(root, roots)?;
    for source in sources {
        if is_index_file(source.path.as_str()) {
            continue;
        }
        let text: String = std::fs::read_to_string(root.join(source.path.as_str()))
            .map_err(|error| return format!("cannot read {}: {error}", source.path))?;
        for (line, statement) in
            statements_of_another_file(text.as_str(), source.path.as_str(), root)?
        {
            found.push(ReExport {
                file: source.path.clone(),
                line,
                text: statement,
            });
        }
    }
    return Ok(found);
}

/// Every statement of both crates' targets that re-exports a name of another file outside an index file.
fn the_findings() -> Vec<ReExport> {
    let placed: Vec<SourceFile> = both_classified_sources()
        .expect("every source file of both crates placed by a target of the manifests");
    assert!(
        placed.iter().any(|file| return file.path == LIBRARY_ROOT),
        "the manifests' targets must reach the library root"
    );
    let mut found: Vec<ReExport> = findings_in(source_root().as_path(), real_roots().as_slice())
        .expect("this crate's targets' sources");
    let waits_root: std::path::PathBuf = waits_crate_source_root();
    for mut finding in findings_in(waits_root.as_path(), waits_crate_roots().as_slice())
        .expect("the waits crate's targets' sources")
    {
        finding.file = format!("{WAITS_CRATE_SOURCE_PREFIX}{}", finding.file);
        found.push(finding);
    }
    return found;
}

/// No file outside an index file re-exports a name of another file,
/// or every name of a module.
#[test]
fn no_file_outside_an_index_re_exports_a_name_by_name() {
    let findings: Vec<ReExport> = the_findings();
    let Some(first) = findings.first() else {
        return;
    };
    let mut files: Vec<&str> = findings
        .iter()
        .map(|finding| return finding.file.as_str())
        .collect();
    files.sort_unstable();
    files.dedup();
    panic!(
        "{} statements in {} files of the crate's targets re-export a name of another file outside an \
         index file; every use must name the module that defines the name and the statement must go. \
         First: {}:{}, `{}`",
        findings.len(),
        files.len(),
        first.file,
        first.line,
        first.text
    );
}

/// The scope reaches the library root's own words that state the rule.
#[test]
fn the_scope_reaches_the_library_roots_own_words() {
    let text: String = read_source_text(LIBRARY_ROOT).expect("the library root's own file");
    assert!(
        text.contains(THE_ROOTS_OWN_WORDS),
        "the scope must reach the library root, whose doc says `{THE_ROOTS_OWN_WORDS}`; \
         a scope that reaches nothing passes every tree"
    );
}

/// The scope reaches the waits crate's release sources,
/// so a release file of that crate must appear in its finding list when it re-exports.
#[test]
fn the_scope_reaches_a_waits_crate_release_source() {
    let sources: Vec<String> = both_release_sources().expect("the release sources");
    assert!(
        sources
            .iter()
            .any(|path| return path.ends_with("lib.rs")
                && path.starts_with(WAITS_CRATE_SOURCE_PREFIX)),
        "the waits crate's library root is no release source, so this ban reads only the program crate"
    );
}

/// A statement over several lines is read once,
/// with every name it publishes,
/// and its line is the one it starts on.
#[test]
fn a_statement_over_several_lines_is_one_finding() {
    let text: &str = "pub(crate) use crate::a::b::{\n    First,\n    Second,\n};\npub(super) use crate::a::b::Third;\n";
    assert_eq!(
        statements_in(text),
        Ok(vec![
            (
                1,
                String::from("pub(crate) use crate::a::b::{ First, Second, };")
            ),
            (5, String::from("pub(super) use crate::a::b::Third;")),
        ])
    );
}

/// Each of the three visibilities is a finding,
/// and so is a statement that ends `::*`,
/// in the library target and in the executable's target alike.
#[test]
fn every_visibility_and_a_glob_are_findings() {
    let root: std::path::PathBuf = source_root();
    let text: &str = "pub use crate::a::b::One;\n\
                      pub(crate) use crate::a::b::Two;\n\
                      pub(super) use crate::a::b::Three;\n\
                      pub(crate) use crate::a::b::*;\n\
                      pub use crate::a::b::*;\n";
    let found: Vec<usize> = statements_of_another_file(text, "a/facade.rs", root.as_path())
        .expect("the fixture's text")
        .into_iter()
        .map(|(line, _statement)| return line)
        .collect();
    assert_eq!(found, vec![1, 2, 3, 4, 5]);
}

/// A statement inside an inline `mod` body is read,
/// which is where six of the executable's target's statements stand.
#[test]
fn a_statement_inside_an_inline_module_is_read() {
    let root: std::path::PathBuf = source_root();
    let text: &str =
        "mod the_destruction_plans_writer {\n    pub(crate) use crate::a::b::One;\n}\n";
    let found: Vec<usize> = statements_of_another_file(text, "a/facade.rs", root.as_path())
        .expect("the fixture's text")
        .into_iter()
        .map(|(line, _statement)| return line)
        .collect();
    assert_eq!(found, vec![2]);
}

/// A `pub use` a fixture writes inside a string,
/// a raw string or a character literal is no statement,
/// so no line of a fixture is ever read.
#[test]
fn a_pub_use_inside_a_literal_is_not_a_statement() {
    let root: std::path::PathBuf = source_root();
    let text: &str = "const FIXTURE: &str = \"pub use crate::a::b::One;\\npub(crate) use crate::a::b::*;\";\n\
                      const RAW: &str = r#\"pub use crate::a::b::Two;\"#;\n\
                      const CHARACTER: char = '\"';\n";
    let found: Vec<usize> = statements_of_another_file(text, "a/facade.rs", root.as_path())
        .expect("the fixture's text")
        .into_iter()
        .map(|(line, _statement)| return line)
        .collect();
    assert_eq!(found, Vec::<usize>::new());
}

/// A statement whose names come from a module written inside the same file is not a finding,
/// by the tree's own answer rather than by a list of lines.
#[test]
fn a_statement_of_a_module_written_in_the_same_file_is_not_a_finding() {
    use crate::checking_the_source_tree_against_the_rules::source_scan_tests::write_tree;
    use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
    let root: std::path::PathBuf = fixture("source-guard-no-re-export-of-an-inline-module");
    write_tree(
        root.as_path(),
        &[
            ("lib.rs", "pub mod folder;\n"),
            ("folder/mod.rs", "pub mod facade;\npub mod engine;\n"),
            ("folder/engine.rs", "pub struct Started;\n"),
            (
                "folder/facade.rs",
                "pub use other::Started;\npub use crate::folder::engine::Started;\n\nmod other {\n    pub struct Started;\n}\n",
            ),
        ],
    );
    let found: Vec<ReExport> = findings_in(
        root.as_path(),
        &[
            crate::checking_the_source_tree_against_the_rules::source_scan_tests::release_root(
                LIBRARY_ROOT,
            ),
        ],
    )
    .expect("the fixture's source tree");
    let places: Vec<(String, usize)> = found
        .into_iter()
        .map(|finding| return (finding.file, finding.line))
        .collect();
    assert_eq!(places, vec![(String::from("folder/facade.rs"), 2)]);
}

/// A facade outside an index file is found,
/// and the same statement in the library root and in a folder's `mod.rs` is not.
#[test]
fn a_facade_is_found_and_an_index_file_is_not() {
    use crate::checking_the_source_tree_against_the_rules::source_scan_tests::write_tree;
    use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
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
    let found: Vec<ReExport> = findings_in(
        root.as_path(),
        &[
            crate::checking_the_source_tree_against_the_rules::source_scan_tests::release_root(
                LIBRARY_ROOT,
            ),
        ],
    )
    .expect("the fixture's source tree");
    let places: Vec<(String, usize)> = found
        .into_iter()
        .map(|finding| return (finding.file, finding.line))
        .collect();
    assert_eq!(places, vec![(String::from("folder/facade.rs"), 1)]);
}
