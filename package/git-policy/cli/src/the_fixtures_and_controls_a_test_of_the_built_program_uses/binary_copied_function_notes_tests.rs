//! Binary-level controls for the note a commit prints when it brings a function
//! whose body stands word for word elsewhere.
//! Why:
//!  The note is a promise about the built program:
//!  only changed `.rs` and `.ts` files outside `doc/` count,
//!  only functions new against their parent version are asked about,
//!  the repository's one index file is optional,
//!  each hit is checked in the committer's own tree,
//!  a merge or refused commit and an unreadable index say nothing,
//!  and the note costs a one-file commit no extra Git process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const seen = runCommit(fixture, repo, ['commit', '--message=next', '--', 'a.rs']);
//! expect(seen.code).toBe(0);
//! expect(stderrOf(seen)).toContain('is the same, word for word, as');
//! ```

use super::budget_trace::{
    TRACED_CALLS,
    count,
};
use super::commit::{
    assert_nothing_left,
    git_text,
    keep_maintenance_in_the_foreground,
    remove_settled,
    run_commit,
    wrapped_commit,
};
use super::strace::{
    strace_available_or_acknowledged,
    strace_program,
};
use super::support_observation_waiting_for_the_after_commit_work::settle_service_work;
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_observation::Observed;
use crate::support_program_names_and_time_bound::REAL_GIT;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    stderr_of,
};
use monochromatic_copied_functions::{
    Function,
    IndexedFile,
    Language,
    build_index,
    functions_in,
    open_index,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// The one path of the repository's functions index,
/// which the service writes and a commit reads.
/// Why:
///  The control asks the same function where the index stands as both halves use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { functions_index_path } from '@monochromatic-dev/waits-logs-and-checksums';
/// ```
use monochromatic_waits_logs_and_checksums::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::functions_index_path;
/// How many paths one warning line names before the rest are left out.
/// Why:
///  The control compares the line with the package's own bound instead of a typed number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SHARED_PATHS_NAMED } from '@monochromatic-dev/waits-logs-and-checksums';
/// ```
use monochromatic_waits_logs_and_checksums::lines_printed_for_the_person::how_many_paths_a_message_names::SHARED_PATHS_NAMED;
use std::ffi::OsStr;
/// The borrowed and owned path types and the standard streams a measured commit closes.
/// Why:
///  A measured commit writes no output and its deadline ends a stuck one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// import { spawn } from 'node:child_process';
/// ```
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Stdio,
};
/// A span of time,
/// for the measurement's bound and its figures.
use std::time::Duration;

/// The phrase every copy sentence carries.
const COPY_PHRASE: &str = "is the same, word for word, as";

/// The summary line's phrase when more copies stand than were named.
const MORE_PHRASE: &str = "more copied functions are in this commit.";

/// The line of the log an unreadable index is written to.
const UNREADABLE_LOG_PHRASE: &str = "could not read the copied-functions index";

/// The warning event code every copied-function note carries.
const COPIED_FUNCTION_EVENT_CODE: &str = "commit/copied-functions";

/// The offset of the 32-bit format version in the index header,
/// taken from `package/copied-functions/core-rust/src/index_format.rs` (`HEADER_VERSION_OFFSET`).
const INDEX_FORMAT_VERSION_OFFSET: usize = 8;

/// The format version another release wrote,
/// one greater than the version this reader accepts.
const ANOTHER_RELEASE_FORMAT_VERSION: u32 = 2;

/// The path of the repository's one functions index under its common Git directory.
fn index_path(repo: &Path) -> PathBuf {
    return functions_index_path(repo.join(".git").as_path());
}

/// Write one index file with its parent folder made.
fn write_index(
    path: &Path,
    files: &[IndexedFile],
    commit: &[u8],
) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("index folder");
    }
    std::fs::write(path, build_index(files, commit)).expect("index file");
}

/// A Rust function whose body holds the given marker on its first code line.
fn rust_function(
    name: &str,
    marker: u32,
) -> String {
    return format!(
        "fn {name}() {{\n    let a = {marker};\n    let b = a + 2;\n    let c = b + 3;\n    let d = c + 4;\n    let e = d + 5;\n    return e;\n}}\n"
    );
}

/// A TypeScript function whose body holds the given marker on its first code line.
fn typescript_function(
    name: &str,
    marker: u32,
) -> String {
    return format!(
        "function {name}(): number {{\n  const a = {marker};\n  const b = a + 2;\n  const c = b + 3;\n  const d = c + 4;\n  const e = d + 5;\n  return e;\n}}\n"
    );
}

/// The one function a source text holds,
/// as the index stores it.
fn only_function(
    source: &str,
    language: Language,
) -> Function {
    let found: Vec<Function> = functions_in(source.as_bytes(), language, 5);
    assert_eq!(found.len(), 1, "one function in the source");
    return found[0].clone();
}

/// A place at a path whose source holds one function with the given name and body.
fn indexed_place(
    path: &str,
    language: Language,
    name: &str,
    source: &str,
) -> IndexedFile {
    let found: Function = only_function(source, language);
    return IndexedFile {
        path: path.as_bytes().to_vec(),
        functions: vec![Function {
            name: String::from(name),
            first_line: found.first_line,
            code_lines: found.code_lines,
            body_checksum: found.body_checksum,
        }],
    };
}

/// Write a file under the repository,
/// making its folders.
fn write_file(
    repo: &Path,
    path: &str,
    text: &str,
) {
    let full: PathBuf = repo.join(path);
    if let Some(parent) = full.parent() {
        std::fs::create_dir_all(parent).expect("file folder");
    }
    std::fs::write(full, text).expect("file");
}

/// Commit every file currently in the worktree with real Git directly.
fn commit_directly(
    fixture: &Fixture,
    repo: &Path,
    message: &str,
) {
    git(fixture, repo, &["add", "--all"]);
    git(fixture, repo, &["commit", "--quiet", "--message", message]);
}

/// Make a repository whose base commit holds the given files.
fn repository_with_base(
    fixture: &Fixture,
    name: &str,
    files: &[(&str, &str)],
) -> PathBuf {
    let repo: PathBuf = crate::support_running_a_command_and_reading_the_answer::repository(
        fixture,
        OsStr::new(name),
    );
    keep_maintenance_in_the_foreground(fixture, repo.as_path());
    for (path, text) in files {
        write_file(repo.as_path(), path, text);
    }
    if !files.is_empty() {
        commit_directly(fixture, repo.as_path(), "base");
    }
    return repo;
}

/// The message text of each copy warning line a run printed.
/// Why:
///  The built program prints warnings as JSON events,
///  so a control reads the message a person sees from the event's own field.
fn copy_lines(stderr: &str) -> Vec<String> {
    let mut messages: Vec<String> = Vec::new();
    for line in stderr.lines() {
        if !line.contains(COPY_PHRASE) {
            continue;
        }
        let event: serde_json::Value = serde_json::from_str(line).expect("a copy warning is JSON");
        let message: &str = event["message"]
            .as_str()
            .expect("a copy warning holds its message");
        messages.push(String::from(message));
    }
    return messages;
}

/// Run a commit of one newly written path and answer what the caller saw.
fn commit_new_file(
    fixture: &Fixture,
    repo: &Path,
    path: &str,
    text: &str,
    message: &str,
) -> Observed {
    write_file(repo, path, text);
    git(fixture, repo, &["add", "--", path]);
    let message_flag: String = format!("--message={message}");
    return run_commit(
        fixture,
        repo,
        &["commit", "--quiet", message_flag.as_str(), "--", path],
    );
}

/// A new function that matches an indexed place is named and the commit lands.
#[test]
fn a_new_function_that_matches_an_indexed_place_is_named_and_the_commit_lands() {
    let fixture: Fixture = fixture("copied-function-new");
    let other_source: String = rust_function("seek", 1);
    let repo: PathBuf = repository_with_base(
        &fixture,
        "repo",
        &[("package/b/src/y.rs", other_source.as_str())],
    );
    let main_index: PathBuf = index_path(repo.as_path());
    let place: IndexedFile = indexed_place(
        "package/b/src/y.rs",
        Language::Rust,
        "seek",
        other_source.as_str(),
    );
    write_index(main_index.as_path(), &[place], b"main");
    let observed: Observed = commit_new_file(
        &fixture,
        repo.as_path(),
        "package/a/src/x.rs",
        rust_function("seek", 1).as_str(),
        "next",
    );
    let said: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{said}");
    let lines: Vec<String> = copy_lines(said.as_str());
    assert_eq!(lines.len(), 1, "{said}");
    assert!(
        said.contains("`seek` in package/a/src/x.rs:1 is the same, word for word, as `seek` in package/b/src/y.rs:1. Use the one that is there, or move it into a package both use."),
        "{said}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-list", "--count", "HEAD"]).trim(),
        "3"
    );
    remove_settled(&fixture);
}

/// A function whose checksum stood in its parent version is not news,
/// and files under `doc/` are left out.
#[test]
fn a_function_in_its_parent_version_and_a_file_under_doc_are_not_news() {
    let fixture: Fixture = fixture("copied-function-parent-and-doc");
    let old_source: String = format!(
        "{}\n{}",
        rust_function("seek", 1),
        rust_function("other", 2),
    );
    let changed_before: String = rust_function("stay", 1);
    let repo: PathBuf = repository_with_base(
        &fixture,
        "repo",
        &[
            ("package/b/src/old.rs", old_source.as_str()),
            ("package/a/src/changed.rs", changed_before.as_str()),
        ],
    );
    let main_index: PathBuf = index_path(repo.as_path());
    let mut places: Vec<IndexedFile> = Vec::new();
    for function in functions_in(old_source.as_bytes(), Language::Rust, 5) {
        places.push(IndexedFile {
            path: b"package/b/src/old.rs".to_vec(),
            functions: vec![function],
        });
    }
    write_index(main_index.as_path(), places.as_slice(), b"main");
    let changed_after: String = format!(
        "{}\n{}",
        rust_function("stay", 1),
        rust_function("fresh", 2),
    );
    write_file(
        repo.as_path(),
        "package/a/src/changed.rs",
        changed_after.as_str(),
    );
    write_file(
        repo.as_path(),
        "doc/measure.rs",
        rust_function("fresh", 2).as_str(),
    );
    git(
        &fixture,
        repo.as_path(),
        &["add", "--", "package/a/src/changed.rs", "doc/measure.rs"],
    );
    let observed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=next",
            "--",
            "package/a/src/changed.rs",
            "doc/measure.rs",
        ],
    );
    let said: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{said}");
    let lines: Vec<String> = copy_lines(said.as_str());
    assert_eq!(lines.len(), 1, "{said}");
    assert!(said.contains("package/a/src/changed.rs"), "{said}");
    assert!(said.contains("`fresh`"), "{said}");
    assert!(!said.contains("`stay`"), "{said}");
    assert!(!said.contains("doc/measure.rs"), "{said}");
    remove_settled(&fixture);
}

/// A TypeScript function is found and named as a Rust one is.
#[test]
fn a_typescript_function_is_looked_up_and_named() {
    let fixture: Fixture = fixture("copied-function-typescript");
    let other_source: String = typescript_function("seek", 1);
    let repo: PathBuf = repository_with_base(
        &fixture,
        "repo",
        &[("package/b/src/y.ts", other_source.as_str())],
    );
    let main_index: PathBuf = index_path(repo.as_path());
    let place: IndexedFile = indexed_place(
        "package/b/src/y.ts",
        Language::TypeScript,
        "seek",
        other_source.as_str(),
    );
    write_index(main_index.as_path(), &[place], b"main");
    let observed: Observed = commit_new_file(
        &fixture,
        repo.as_path(),
        "package/a/src/x.ts",
        typescript_function("seek", 1).as_str(),
        "next",
    );
    let said: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{said}");
    assert_eq!(copy_lines(said.as_str()).len(), 1, "{said}");
    assert!(said.contains("`seek` in package/a/src/x.ts:1"), "{said}");
    remove_settled(&fixture);
}

/// A missing index still compares two copies within one commit,
/// while an index at the old worktree place is not read.
#[test]
fn a_missing_index_still_compares_one_commit_and_no_worktree_index_is_read() {
    let old_fixture: Fixture = fixture("copied-function-old-worktree-place");
    let other_source: String = rust_function("seek", 3);
    let repo: PathBuf = repository_with_base(
        &old_fixture,
        "old-worktree-place",
        &[("package/b/src/y.rs", other_source.as_str())],
    );
    assert!(!index_path(repo.as_path()).exists());
    let place: IndexedFile = indexed_place(
        "package/b/src/y.rs",
        Language::Rust,
        "seek",
        other_source.as_str(),
    );
    let old_worktree_index: PathBuf =
        repo.join(".git/monochromatic-copied-functions/worktree.index");
    write_index(old_worktree_index.as_path(), &[place], b"worktree");
    let observed: Observed = commit_new_file(
        &old_fixture,
        repo.as_path(),
        "package/a/src/x.rs",
        rust_function("seek", 3).as_str(),
        "next",
    );
    let said: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{said}");
    assert_eq!(copy_lines(said.as_str()).len(), 0, "{said}");
    remove_settled(&old_fixture);

    let fixture_two: Fixture = fixture("copied-function-both-missing");
    let repo_two: PathBuf = repository_with_base(&fixture_two, "both-missing", &[]);
    let missing_main: PathBuf = index_path(repo_two.as_path());
    assert!(!missing_main.exists());
    write_file(
        repo_two.as_path(),
        "package/a/src/first.rs",
        rust_function("first", 4).as_str(),
    );
    write_file(
        repo_two.as_path(),
        "package/a/src/second.rs",
        rust_function("second", 4).as_str(),
    );
    git(
        &fixture_two,
        repo_two.as_path(),
        &[
            "add",
            "--",
            "package/a/src/first.rs",
            "package/a/src/second.rs",
        ],
    );
    let both: Observed = run_commit(
        &fixture_two,
        repo_two.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=two",
            "--",
            "package/a/src/first.rs",
            "package/a/src/second.rs",
        ],
    );
    let both_said: String = stderr_of(&both);
    assert_eq!(both.code, Some(0), "{both_said}");
    let both_lines: Vec<String> = copy_lines(both_said.as_str());
    assert_eq!(both_lines.len(), 1, "{both_said}");
    assert_eq!(
        both_lines[0],
        "`first` in package/a/src/first.rs:1 is the same, word for word, as `second` in package/a/src/second.rs:1. Use one of them, or move it into a package both use."
    );
    remove_settled(&fixture_two);
}

/// New places stand first and the place the body stood at before stands last,
/// all on one line with today's advice.
#[test]
fn the_new_places_come_first_and_where_it_stood_before_comes_last() {
    let fixture: Fixture = fixture("copied-function-new-then-old");
    let source: String = rust_function("seek", 71);
    let repo: PathBuf = repository_with_base(
        &fixture,
        "repo",
        &[
            ("package/b/src/y.rs", source.as_str()),
            ("package/b/src/z.rs", source.as_str()),
        ],
    );
    let main_index: PathBuf = index_path(repo.as_path());
    let y_place: IndexedFile = indexed_place(
        "package/b/src/y.rs",
        Language::Rust,
        "seek",
        source.as_str(),
    );
    let z_place: IndexedFile = indexed_place(
        "package/b/src/z.rs",
        Language::Rust,
        "seek",
        source.as_str(),
    );
    write_index(main_index.as_path(), &[y_place, z_place], b"main");
    write_file(repo.as_path(), "package/a/src/c.rs", source.as_str());
    write_file(repo.as_path(), "package/a/src/a.rs", source.as_str());
    git(
        &fixture,
        repo.as_path(),
        &["add", "--", "package/a/src/a.rs", "package/a/src/c.rs"],
    );
    let observed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=next",
            "--",
            "package/a/src/a.rs",
            "package/a/src/c.rs",
        ],
    );
    let said: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{said}");
    let lines: Vec<String> = copy_lines(said.as_str());
    assert_eq!(lines.len(), 1, "{said}");
    assert_eq!(
        lines[0],
        "`seek` in package/a/src/a.rs:1 is the same, word for word, as `seek` in package/a/src/c.rs:1, `seek` in package/b/src/y.rs:1 and `seek` in package/b/src/z.rs:1. Use the one that is there, or move it into a package both use."
    );
    remove_settled(&fixture);
}

/// A function moved from one file to another inside one commit says nothing.
#[test]
fn a_function_moved_inside_one_commit_stays_silent() {
    let fixture: Fixture = fixture("copied-function-move");
    let source: String = rust_function("seek", 91);
    let repo: PathBuf = repository_with_base(
        &fixture,
        "repo",
        &[("package/a/src/old.rs", source.as_str())],
    );
    let main_index: PathBuf = index_path(repo.as_path());
    let place: IndexedFile = indexed_place(
        "package/a/src/old.rs",
        Language::Rust,
        "seek",
        source.as_str(),
    );
    write_index(main_index.as_path(), &[place], b"main");
    std::fs::remove_file(repo.join("package/a/src/old.rs")).expect("the old file goes");
    write_file(repo.as_path(), "package/a/src/new.rs", source.as_str());
    git(
        &fixture,
        repo.as_path(),
        &["add", "--", "package/a/src/old.rs", "package/a/src/new.rs"],
    );
    let observed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=move",
            "--",
            "package/a/src/old.rs",
            "package/a/src/new.rs",
        ],
    );
    let said: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{said}");
    assert!(
        copy_lines(said.as_str()).is_empty(),
        "a move within one commit names no copy: {said}"
    );
    remove_settled(&fixture);
}

/// One body in more places than a line names keeps the first places and leaves the count out.
#[test]
fn places_beyond_the_shared_bound_are_left_out_with_no_count() {
    let fixture: Fixture = fixture("copied-function-bound");
    let source: String = rust_function("seek", 81);
    let repo: PathBuf = repository_with_base(&fixture, "repo", &[]);
    let mut paths: Vec<String> = Vec::new();
    for index in 0..SHARED_PATHS_NAMED + 2 {
        let relative: String = format!("package/a/src/f{index:03}.rs");
        write_file(repo.as_path(), relative.as_str(), source.as_str());
        paths.push(relative);
    }
    let mut add_arguments: Vec<&str> = vec!["add", "--"];
    for path in &paths {
        add_arguments.push(path.as_str());
    }
    git(&fixture, repo.as_path(), add_arguments.as_slice());
    let mut commit_arguments: Vec<&str> = vec!["commit", "--quiet", "--message=next", "--"];
    for path in &paths {
        commit_arguments.push(path.as_str());
    }
    let observed: Observed = run_commit(&fixture, repo.as_path(), commit_arguments.as_slice());
    let said: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{said}");
    let lines: Vec<String> = copy_lines(said.as_str());
    assert_eq!(lines.len(), 1, "{said}");
    let mut named: Vec<String> = Vec::new();
    for index in 0..SHARED_PATHS_NAMED {
        named.push(format!("`seek` in package/a/src/f{index:03}.rs:1"));
    }
    let expected: String = format!(
        "{} is the same, word for word, as {} and more. Use one of them, or move it into a package both use.",
        named[0],
        named[1..].join(", ")
    );
    assert_eq!(lines[0], expected);
    for index in SHARED_PATHS_NAMED..SHARED_PATHS_NAMED + 2 {
        let absent: String = format!("package/a/src/f{index:03}.rs");
        assert!(!lines[0].contains(absent.as_str()), "{said}");
    }
    remove_settled(&fixture);
}

/// Each hit is checked in the committer's own tree:
/// a missing path,
/// a different body
/// and a place on another branch alone are never named,
/// while a real place is.
#[test]
fn a_hit_absent_from_the_committers_tree_is_not_named() {
    let fixture: Fixture = fixture("copied-function-tree-check");
    let other_source: String = rust_function("seek", 5);
    let different_source: String = rust_function("seek", 6);
    let repo: PathBuf = repository_with_base(
        &fixture,
        "repo",
        &[
            ("package/b/src/y.rs", other_source.as_str()),
            ("package/b/src/different.rs", different_source.as_str()),
        ],
    );
    // A file that exists only on another branch.
    git(&fixture, repo.as_path(), &["switch", "--create", "side"]);
    write_file(
        repo.as_path(),
        "package/b/src/side_only.rs",
        rust_function("seek", 5).as_str(),
    );
    commit_directly(&fixture, repo.as_path(), "side");
    git(&fixture, repo.as_path(), &["switch", "main"]);
    assert!(!repo.join("package/b/src/side_only.rs").exists());
    let main_index: PathBuf = index_path(repo.as_path());
    let good: IndexedFile = indexed_place(
        "package/b/src/y.rs",
        Language::Rust,
        "seek",
        other_source.as_str(),
    );
    let mut missing: IndexedFile = good.clone();
    missing.path = b"package/b/src/missing.rs".to_vec();
    let mut wrong: IndexedFile = good.clone();
    wrong.path = b"package/b/src/different.rs".to_vec();
    let mut side: IndexedFile = good.clone();
    side.path = b"package/b/src/side_only.rs".to_vec();
    let mut middle_line: Function = good.functions[0].clone();
    middle_line.first_line = 90;
    let good_with_wrong_line: IndexedFile = IndexedFile {
        path: good.path.clone(),
        functions: vec![middle_line],
    };
    write_index(
        main_index.as_path(),
        &[good_with_wrong_line, missing, wrong, side],
        b"main",
    );
    let observed: Observed = commit_new_file(
        &fixture,
        repo.as_path(),
        "package/a/src/x.rs",
        rust_function("seek", 5).as_str(),
        "next",
    );
    let said: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{said}");
    let lines: Vec<String> = copy_lines(said.as_str());
    assert_eq!(lines.len(), 1, "{said}");
    assert!(said.contains("package/b/src/y.rs:1"), "{said}");
    assert!(!said.contains("missing.rs"), "{said}");
    assert!(!said.contains("different.rs"), "{said}");
    assert!(!said.contains("side_only.rs"), "{said}");
    // The message names the line the function stands at in the committer's own file.
    assert!(!said.contains("package/b/src/y.rs:90"), "{said}");
    remove_settled(&fixture);
}

/// Many copies in one commit make ten copy lines and one line saying how many more there are.
#[test]
fn ten_copy_lines_are_named_and_one_line_counts_the_rest() {
    let fixture: Fixture = fixture("copied-function-ten");
    let mut other_source: String = String::new();
    let mut incoming_source: String = String::new();
    let mut functions: Vec<Function> = Vec::new();
    for index in 0..12_u32 {
        let name: String = format!("copy_{index}");
        let body: String = rust_function(name.as_str(), index + 10);
        other_source.push_str(body.as_str());
        incoming_source.push_str(body.as_str());
        functions.push(only_function(body.as_str(), Language::Rust));
    }
    let repo: PathBuf = repository_with_base(
        &fixture,
        "repo",
        &[("package/b/src/all.rs", other_source.as_str())],
    );
    let main_index: PathBuf = index_path(repo.as_path());
    write_index(
        main_index.as_path(),
        &[IndexedFile {
            path: b"package/b/src/all.rs".to_vec(),
            functions,
        }],
        b"main",
    );
    let observed: Observed = commit_new_file(
        &fixture,
        repo.as_path(),
        "package/a/src/all.rs",
        incoming_source.as_str(),
        "next",
    );
    let said: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{said}");
    assert_eq!(copy_lines(said.as_str()).len(), 10, "{said}");
    let summary: Vec<&str> = said
        .lines()
        .filter(|line| return line.contains(MORE_PHRASE))
        .collect();
    assert_eq!(summary.len(), 1, "{said}");
    assert!(summary[0].contains("2 more copied functions"), "{said}");
    remove_settled(&fixture);
}

/// A merge commit says nothing about copies,
/// while an ordinary commit in the same repository does.
#[test]
fn a_merge_commit_says_nothing_about_copies() {
    let fixture: Fixture = fixture("copied-function-merge");
    let other_source: String = rust_function("seek", 21);
    let repo: PathBuf = repository_with_base(
        &fixture,
        "repo",
        &[("package/b/src/y.rs", other_source.as_str())],
    );
    let main_index: PathBuf = index_path(repo.as_path());
    let place: IndexedFile = indexed_place(
        "package/b/src/y.rs",
        Language::Rust,
        "seek",
        other_source.as_str(),
    );
    write_index(main_index.as_path(), &[place], b"main");
    let ordinary: Observed = commit_new_file(
        &fixture,
        repo.as_path(),
        "package/a/src/ordinary.rs",
        rust_function("seek", 21).as_str(),
        "ordinary",
    );
    let ordinary_said: String = stderr_of(&ordinary);
    assert_eq!(ordinary.code, Some(0), "{ordinary_said}");
    assert_eq!(
        copy_lines(ordinary_said.as_str()).len(),
        1,
        "{ordinary_said}"
    );
    git(&fixture, repo.as_path(), &["switch", "--create", "feature"]);
    write_file(
        repo.as_path(),
        "package/a/src/feature.rs",
        rust_function("seek", 21).as_str(),
    );
    commit_directly(&fixture, repo.as_path(), "feature");
    git(&fixture, repo.as_path(), &["switch", "main"]);
    git(
        &fixture,
        repo.as_path(),
        &["merge", "--no-commit", "--no-ff", "feature"],
    );
    let merged: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=merge"],
    );
    let merged_said: String = stderr_of(&merged);
    assert_eq!(merged.code, Some(0), "{merged_said}");
    assert!(
        copy_lines(merged_said.as_str()).is_empty(),
        "a merge commit names no copy: {merged_said}"
    );
    let parents: String = git_text(
        &fixture,
        repo.as_path(),
        &["rev-list", "--parents", "-n", "1", "HEAD"],
    );
    assert_eq!(parents.split_whitespace().count(), 3, "{parents}");
    remove_settled(&fixture);
}

/// A commit refused by another policy says nothing about copies,
/// while an accepted commit in the same repository does.
#[test]
fn a_refused_commit_says_nothing_about_copies() {
    let fixture: Fixture = fixture("copied-function-refused");
    let needle: String = ["PLANTED", "COPY", "NEEDLE"].join("_");
    let other_source: String = rust_function("seek", 31);
    let config: String = format!(
        "{{ \"policies\": {{ \"security/forbidden-strings\": [\"error\", {{ \"builtinRules\": false, \"rulesFile\": \"rules/private.txt\" }}] }} }}\n"
    );
    let rules: String = format!("{needle}\n");
    let repo: PathBuf = repository_with_base(
        &fixture,
        "repo",
        &[
            ("package/b/src/y.rs", other_source.as_str()),
            ("rules/private.txt", rules.as_str()),
            ("monochromatic-git-policy-cli.config.jsonc", config.as_str()),
        ],
    );
    let main_index: PathBuf = index_path(repo.as_path());
    let place: IndexedFile = indexed_place(
        "package/b/src/y.rs",
        Language::Rust,
        "seek",
        other_source.as_str(),
    );
    write_index(main_index.as_path(), &[place], b"main");
    let ordinary: Observed = commit_new_file(
        &fixture,
        repo.as_path(),
        "package/a/src/ordinary.rs",
        rust_function("seek", 31).as_str(),
        "ordinary",
    );
    let ordinary_said: String = stderr_of(&ordinary);
    assert_eq!(ordinary.code, Some(0), "{ordinary_said}");
    assert_eq!(
        copy_lines(ordinary_said.as_str()).len(),
        1,
        "{ordinary_said}"
    );
    let refused_text: String = format!("{}// {needle}\n", rust_function("seek", 31),);
    let refused: Observed = commit_new_file(
        &fixture,
        repo.as_path(),
        "package/a/src/refused.rs",
        refused_text.as_str(),
        "refused",
    );
    let refused_said: String = stderr_of(&refused);
    assert_ne!(refused.code, Some(0), "{refused_said}");
    assert!(
        copy_lines(refused_said.as_str()).is_empty(),
        "a refused commit names no copy: {refused_said}"
    );
    remove_settled(&fixture);
}

/// An unreadable index says nothing about copies and is written to the log.
#[test]
fn an_unreadable_index_says_nothing_and_is_written_to_the_log() {
    let fixture: Fixture = fixture("copied-function-unreadable");
    let other_source: String = rust_function("seek", 41);
    let repo: PathBuf = repository_with_base(
        &fixture,
        "repo",
        &[("package/b/src/y.rs", other_source.as_str())],
    );
    let main_index: PathBuf = index_path(repo.as_path());
    std::fs::create_dir_all(main_index.parent().expect("index folder")).expect("index folder");
    std::fs::write(main_index.as_path(), b"not an index at all").expect("corrupt index");
    let observed: Observed = commit_new_file(
        &fixture,
        repo.as_path(),
        "package/a/src/x.rs",
        rust_function("seek", 41).as_str(),
        "next",
    );
    let said: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{said}");
    assert!(
        copy_lines(said.as_str()).is_empty(),
        "an unreadable index names no copy: {said}"
    );
    assert!(said.contains(UNREADABLE_LOG_PHRASE), "{said}");
    remove_settled(&fixture);
}

/// Run one wrapped command under `strace` and return its trace text,
/// counts and streams.
fn traced_commit_arguments(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
    trace: &Path,
) -> (String, super::budget_trace::Counts, std::process::Output) {
    let inner: Command = wrapped_commit(fixture, repo, arguments);
    let mut outer: Command = Command::new(strace_program().expect("strace is installed"));
    outer
        .arg("--follow-forks")
        .arg("--quiet")
        .arg("--string-limit=4096")
        .arg("--no-abbrev")
        .arg("--decode-fds=path")
        .arg(format!("--output={}", trace.display()))
        .arg(format!("--trace={TRACED_CALLS},openat,openat2"))
        .arg(inner.get_program())
        .args(inner.get_args());
    outer.stdin(Stdio::null());
    outer.env_clear();
    for (name, setting) in inner.get_envs() {
        if let Some(text) = setting {
            outer.env(name, text);
        }
    }
    if let Some(directory) = inner.get_current_dir() {
        outer.current_dir(directory);
    }
    let run: std::process::Output = output_of_within_bound(&mut outer, Duration::from_secs(240))
        .expect("strace starts the commit and ends within its bound");
    let text: String = std::fs::read_to_string(trace).expect("trace");
    let counts: super::budget_trace::Counts = count(
        text.as_str(),
        fixture.root.to_str().expect("UTF-8 root"),
        REAL_GIT,
    );
    return (text, counts, run);
}

/// Run one wrapped commit of one path under `strace` and return its trace text,
/// counts and streams.
fn traced_commit(
    fixture: &Fixture,
    repo: &Path,
    path: &str,
    trace: &Path,
) -> (String, super::budget_trace::Counts, std::process::Output) {
    return traced_commit_arguments(
        fixture,
        repo,
        &["commit", "--quiet", "--message=traced", "--", path],
        trace,
    );
}

/// A commit of one file opens each index file once and starts no more Git processes
/// than the same commit with no index files does.
#[test]
fn a_one_file_commit_opens_its_indices_once_and_starts_no_more_git() {
    if !strace_available_or_acknowledged("copied-function-count") {
        return;
    }
    let other_source: String = rust_function("seek", 51);
    let new_source: String = rust_function("seek", 51);
    let with_fixture: Fixture = fixture("copied-function-count-with");
    let with_repo: PathBuf = repository_with_base(
        &with_fixture,
        "repo",
        &[("package/b/src/y.rs", other_source.as_str())],
    );
    let main_index: PathBuf = index_path(with_repo.as_path());
    let place: IndexedFile = indexed_place(
        "package/b/src/y.rs",
        Language::Rust,
        "seek",
        other_source.as_str(),
    );
    write_index(main_index.as_path(), std::slice::from_ref(&place), b"main");
    write_file(
        with_repo.as_path(),
        "package/a/src/x.rs",
        new_source.as_str(),
    );
    git(
        &with_fixture,
        with_repo.as_path(),
        &["add", "--", "package/a/src/x.rs"],
    );
    let without_fixture: Fixture = fixture("copied-function-count-without");
    let without_repo: PathBuf = repository_with_base(
        &without_fixture,
        "repo",
        &[("package/b/src/y.rs", other_source.as_str())],
    );
    write_file(
        without_repo.as_path(),
        "package/a/src/x.rs",
        new_source.as_str(),
    );
    git(
        &without_fixture,
        without_repo.as_path(),
        &["add", "--", "package/a/src/x.rs"],
    );
    let with_trace: PathBuf = with_fixture.root.join("trace.txt");
    let without_trace: PathBuf = without_fixture.root.join("trace.txt");
    let (with_text, with_counts, with_run): (String, _, std::process::Output) = traced_commit(
        &with_fixture,
        with_repo.as_path(),
        "package/a/src/x.rs",
        with_trace.as_path(),
    );
    let (without_text, without_counts, without_run): (String, _, std::process::Output) =
        traced_commit(
            &without_fixture,
            without_repo.as_path(),
            "package/a/src/x.rs",
            without_trace.as_path(),
        );
    assert_eq!(
        with_run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(with_run.stderr.as_slice())
    );
    assert_eq!(
        without_run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(without_run.stderr.as_slice())
    );
    assert_eq!(
        with_counts.git_starts,
        without_counts.git_starts,
        "the index hit starts no more Git processes than the same commit without it:\n{}",
        with_counts.commands.join("\n")
    );
    let main_opens: usize = with_text
        .lines()
        .filter(|line| return line.contains(" openat(") && line.contains("functions-index"))
        .count();
    assert_eq!(main_opens, 1, "the index is opened once:\n{with_text}");
    // The checked place's file is read once more with the index than without it.
    let with_hit_opens: usize = with_text
        .lines()
        .filter(|line| {
            return line.contains(" openat(") && line.contains("package/b/src/y.rs");
        })
        .count();
    let without_hit_opens: usize = without_text
        .lines()
        .filter(|line| {
            return line.contains(" openat(") && line.contains("package/b/src/y.rs");
        })
        .count();
    assert_eq!(
        with_hit_opens,
        without_hit_opens + 1,
        "the checked file is opened once more with the index:\n{with_text}"
    );
    for fixture in [&with_fixture, &without_fixture] {
        settle_service_work(if fixture.root.ends_with("copied-function-count-with") {
            with_repo.as_path()
        } else {
            without_repo.as_path()
        });
    }
    assert_nothing_left(&with_fixture, with_repo.as_path());
    assert_nothing_left(&without_fixture, without_repo.as_path());
    remove_settled(&with_fixture);
    remove_settled(&without_fixture);
}

/// The service writes the index of main after a function lands there,
/// and a commit in another worktree that brings the same function lands
/// and names both places;
/// without an index,
/// with a broken one
/// or with one from another release,
/// such a commit lands quietly as it does today.
#[test]
fn the_service_index_of_main_lets_a_worktree_commit_name_both_places() {
    let fixture: Fixture = fixture("copied-function-end-to-end");
    let function_source: String = rust_function("seek", 61);
    let repo: PathBuf = repository_with_base(&fixture, "repo", &[]);
    write_file(
        repo.as_path(),
        "package/b/src/y.rs",
        function_source.as_str(),
    );
    git(
        &fixture,
        repo.as_path(),
        &["add", "--", "package/b/src/y.rs"],
    );
    let landed_on_main: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=land the function",
            "--",
            "package/b/src/y.rs",
        ],
    );
    let main_said: String = stderr_of(&landed_on_main);
    assert_eq!(landed_on_main.code, Some(0), "{main_said}");
    settle_service_work(repo.as_path());
    let main_index: PathBuf = index_path(repo.as_path());
    let index_bytes: Vec<u8> =
        std::fs::read(main_index.as_path()).expect("the service wrote the index of main");
    let main_head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let mut index = open_index(index_bytes.as_slice()).expect("the service's index opens");
    assert_eq!(index.commit(), main_head.as_bytes());
    let probe: IndexedFile = IndexedFile {
        path: b"package/probe.rs".to_vec(),
        functions: vec![only_function(function_source.as_str(), Language::Rust)],
    };
    let copies = index
        .find_copies(std::slice::from_ref(&probe))
        .expect("the index answers");
    assert!(
        copies
            .iter()
            .flat_map(|copy| return copy.other_places.iter())
            .any(|place| return place.path.as_slice() == b"package/b/src/y.rs"),
        "the service indexed the function of main"
    );

    let linked: PathBuf = fixture.root.join("topic");
    let linked_text: &str = linked.to_str().expect("UTF-8 linked path");
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            linked_text,
            "main",
        ],
    );
    let commit_in_topic = |path: &str, marker_message: &str| -> Observed {
        return commit_new_file(
            &fixture,
            linked.as_path(),
            path,
            function_source.as_str(),
            marker_message,
        );
    };
    let topic_before: String = git_text(&fixture, linked.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let named: Observed = commit_in_topic("package/a/src/one.rs", "bring the function");
    let named_said: String = stderr_of(&named);
    assert_eq!(named.code, Some(0), "{named_said}");
    assert!(
        named_said.contains(COPIED_FUNCTION_EVENT_CODE),
        "the note carries its event code: {named_said}"
    );
    assert!(
        named_said.contains(
            "`seek` in package/a/src/one.rs:1 is the same, word for word, as `seek` in package/b/src/y.rs:1."
        ),
        "the note names both places: {named_said}"
    );
    assert_ne!(
        git_text(&fixture, linked.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_owned(),
        topic_before,
        "the commit went through"
    );

    std::fs::remove_file(main_index.as_path()).expect("the index is removed");
    let before_without: String = git_text(&fixture, linked.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let without_index: Observed = commit_in_topic("package/a/src/two.rs", "without index");
    let without_said: String = stderr_of(&without_index);
    assert_eq!(without_index.code, Some(0), "{without_said}");
    assert_ne!(
        git_text(&fixture, linked.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_owned(),
        before_without,
        "the commit without an index went through"
    );
    assert!(
        !without_said.contains(COPY_PHRASE) && !without_said.contains(COPIED_FUNCTION_EVENT_CODE),
        "without an index nothing is named: {without_said}"
    );

    std::fs::write(main_index.as_path(), b"not an index at all").expect("the broken index");
    let before_broken: String = git_text(&fixture, linked.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let broken: Observed = commit_in_topic("package/a/src/three.rs", "broken index");
    let broken_said: String = stderr_of(&broken);
    assert_eq!(broken.code, Some(0), "{broken_said}");
    assert_ne!(
        git_text(&fixture, linked.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_owned(),
        before_broken,
        "the commit with a broken index went through"
    );
    assert!(
        !broken_said.contains(COPY_PHRASE) && !broken_said.contains(COPIED_FUNCTION_EVENT_CODE),
        "a broken index names nothing: {broken_said}"
    );
    assert!(
        broken_said.contains(UNREADABLE_LOG_PHRASE),
        "a broken index is written to the log: {broken_said}"
    );

    let mut another_release: Vec<u8> = index_bytes.clone();
    another_release[INDEX_FORMAT_VERSION_OFFSET..INDEX_FORMAT_VERSION_OFFSET + 4]
        .copy_from_slice(&ANOTHER_RELEASE_FORMAT_VERSION.to_le_bytes());
    std::fs::write(main_index.as_path(), another_release.as_slice())
        .expect("the other release's index");
    let before_other: String = git_text(&fixture, linked.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let other: Observed = commit_in_topic("package/a/src/four.rs", "another release");
    let other_said: String = stderr_of(&other);
    assert_eq!(other.code, Some(0), "{other_said}");
    assert_ne!(
        git_text(&fixture, linked.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_owned(),
        before_other,
        "the commit with another release's index went through"
    );
    assert!(
        !other_said.contains(COPY_PHRASE) && !other_said.contains(COPIED_FUNCTION_EVENT_CODE),
        "another release's index names nothing: {other_said}"
    );
    assert!(
        other_said.contains(UNREADABLE_LOG_PHRASE),
        "another release's index is written to the log: {other_said}"
    );
    settle_service_work(linked.as_path());
    remove_settled(&fixture);
}

/// The commit sizes the committed index costs are measured at.
/// Why:
///  One file is the common commit,
///  ten a small batch,
///  and two hundred a large correction pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASUREMENT_COMMIT_SIZES = [1, 10, 200];
/// ```
const MEASUREMENT_COMMIT_SIZES: [usize; 3] = [1, 10, 200];

/// The turn order every measured series runs in:
/// without an index,
/// with one,
/// without one,
/// with one.
/// Why:
///  The two arms take turns so both share the host's load and its disk state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASUREMENT_ARM_TURNS = [false, true, false, true];
/// ```
const MEASUREMENT_ARM_TURNS: [bool; 4] = [false, true, false, true];

/// How many baseline source files main holds for the measurement's index.
/// Why:
///  Each copied function the measured commits bring must stand in main's index,
///  and two hundred baseline files give an index of the shape a package has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASUREMENT_BASELINE_FILES = 200;
/// ```
const MEASUREMENT_BASELINE_FILES: usize = 200;

/// The bound of one measured commit.
/// Why:
///  A measured command the host stalls must end rather than hold the measurement for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASUREMENT_COMMIT_BOUND = 120_000; // milliseconds
/// ```
const MEASUREMENT_COMMIT_BOUND: Duration = Duration::from_secs(120);

/// The baseline source text of function `number` in main's tree.
/// Why:
///  Every measured commit copies one or more of these bodies so its index lookup hits a place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const baselineFunction = (number) => rustFunction(`base_${number}`, number + 1);
/// ```
fn baseline_function(number: usize) -> String {
    return rust_function(
        format!("base_{number}").as_str(),
        u32::try_from(number + 1).expect("the baseline number fits"),
    );
}

/// The processor time every child this test has waited for used so far.
/// Why:
///  The kernel adds a child's time,
///  with that of the children it waited for,
///  to this figure when the child is reaped,
///  so the difference around one commit is that commit's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const used = process.resourceUsageOfChildren(); // user + system
/// ```
fn processor_time_of_children_so_far() -> Duration {
    // SAFETY: a `rusage` is plain numbers, for which zero bytes are a value.
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    // SAFETY: getrusage writes into the struct this function owns and keeps no reference to it.
    let answered: i32 = unsafe { libc::getrusage(libc::RUSAGE_CHILDREN, &mut usage) };
    assert_eq!(answered, 0, "the system tells the time of the children");
    let seconds: u64 = u64::try_from(usage.ru_utime.tv_sec + usage.ru_stime.tv_sec)
        .expect("a processor time is not negative");
    let microseconds: u64 = u64::try_from(usage.ru_utime.tv_usec + usage.ru_stime.tv_usec)
        .expect("a processor time is not negative");
    return Duration::from_secs(seconds) + Duration::from_micros(microseconds);
}

/// The processor time one wrapped commit and the children it waited for used.
/// Why:
///  Processor time keeps the cost of a commit apart from how busy the host is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = processorTimeOfChildrenSoFar();
/// await endedWithin(spawn(wrappedCommit(...)), bound);
/// return processorTimeOfChildrenSoFar() - before;
/// ```
fn processor_time_of_commit(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
) -> Duration {
    let mut command: Command = wrapped_commit(fixture, repo, arguments);
    command.stdin(Stdio::null());
    let before: Duration = processor_time_of_children_so_far();
    let ended: std::process::Output =
        output_of_within_bound(&mut command, MEASUREMENT_COMMIT_BOUND)
            .expect("the measured commit ends within its bound");
    assert!(
        ended.status.success(),
        "the measured commit ended with {}: {}",
        ended.status,
        String::from_utf8_lossy(&ended.stderr)
    );
    return processor_time_of_children_so_far() - before;
}

/// The number of files a traced commit opened successfully,
/// and how many of those opens named the functions index.
/// Why:
///  The strace lines carry failed opens too,
///  and only a call that returned a descriptor opened a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const opened = line.includes(' openat(') && / = \d/.test(line);
/// ```
fn open_counts_of_trace(trace_text: &str) -> (usize, usize) {
    let mut opened: usize = 0;
    let mut index_opens: usize = 0;
    for line in trace_text.lines() {
        if !line.contains(" openat(") && !line.contains(" openat2(") {
            continue;
        }
        let Some((_call, result)) = line.rsplit_once(") = ") else {
            continue;
        };
        if !result
            .chars()
            .next()
            .is_some_and(|character| return character.is_ascii_digit())
        {
            continue;
        }
        opened += 1;
        if line.contains("functions-index") {
            index_opens += 1;
        }
    }
    return (opened, index_opens);
}

/// Write one batch of `size` files that copy the first `size` baseline functions,
/// stage them,
/// and put the index in the state the next arm asks for.
/// Why:
///  Each arm commits fresh paths so no function stands in that file's parent version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stageBatch(...args): string[] { ... }
/// ```
fn stage_measurement_batch(
    fixture: &Fixture,
    linked: &Path,
    size: usize,
    batch: usize,
    main_index: &Path,
    index_bytes: &[u8],
    with_index: bool,
) -> Vec<String> {
    if with_index {
        std::fs::create_dir_all(main_index.parent().expect("index folder")).expect("index folder");
        std::fs::write(main_index, index_bytes).expect("the saved index is written");
    } else if main_index.exists() {
        std::fs::remove_file(main_index).expect("the index is removed");
    }
    let mut paths: Vec<String> = Vec::new();
    for number in 0..size {
        let relative: String = format!("package/a/src/batch_{batch}_{number}.rs");
        write_file(
            linked,
            relative.as_str(),
            baseline_function(number).as_str(),
        );
        paths.push(relative);
    }
    let mut add_arguments: Vec<String> = vec![String::from("add"), String::from("--")];
    add_arguments.extend(paths.iter().cloned());
    git(fixture, linked, add_arguments.as_slice());
    return paths;
}

/// The arguments of the commit that brings `paths`.
/// Why:
///  Both measured helpers commit the same staged paths through the built program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commitArguments = (paths) => ['commit', '--quiet', '--message=measurement', '--', ...paths];
/// ```
fn measurement_commit_arguments(paths: &[String]) -> Vec<String> {
    let mut arguments: Vec<String> = vec![
        String::from("commit"),
        String::from("--quiet"),
        String::from("--message=measurement"),
        String::from("--"),
    ];
    arguments.extend(paths.iter().cloned());
    return arguments;
}

/// What a commit of one,
/// ten and two hundred files costs over the same commit without an index,
/// in processor time and in files opened,
/// and what one update of the index costs the service on this repository's own tree.
/// Why:
///  The owner's decision asks for these figures before the check lands:
///  a commit must stay within the commit bound of the larger of five seconds and twice real Git's time,
///  and the index's cost must be known rather than guessed.
///  This is a measurement and not a control,
///  so the ordinary suite does not run it.
///  Run it on a rented machine with:
/// `native.rented.test.binary -- <machine> --run-ignored only --no-capture the_copied_functions_index_cost_measurement`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// measureCommitCosts([1, 10, 200], [false, true, false, true]);
/// ```
#[test]
#[ignore = "a measurement of the copied-functions index cost, not a control"]
fn the_copied_functions_index_cost_measurement() {
    if !strace_available_or_acknowledged("copied-function-cost") {
        return;
    }
    let fixture: Fixture = fixture("copied-function-cost");
    let repo: PathBuf = repository_with_base(&fixture, "repo", &[]);
    let mut baseline_paths: Vec<String> = Vec::new();
    for number in 0..MEASUREMENT_BASELINE_FILES {
        let relative: String = format!("package/b/src/base_{number}.rs");
        write_file(
            repo.as_path(),
            relative.as_str(),
            baseline_function(number).as_str(),
        );
        baseline_paths.push(relative);
    }
    let mut baseline_add: Vec<String> = vec![String::from("add"), String::from("--")];
    baseline_add.extend(baseline_paths.iter().cloned());
    git(&fixture, repo.as_path(), baseline_add.as_slice());
    commit_directly(&fixture, repo.as_path(), "the baseline sources");
    write_file(
        repo.as_path(),
        "package/b/src/trigger.rs",
        rust_function("trigger", 9_001).as_str(),
    );
    git(
        &fixture,
        repo.as_path(),
        &["add", "--", "package/b/src/trigger.rs"],
    );
    let trigger: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=trigger the index",
            "--",
            "package/b/src/trigger.rs",
        ],
    );
    let trigger_said: String = stderr_of(&trigger);
    assert_eq!(trigger.code, Some(0), "{trigger_said}");
    settle_service_work(repo.as_path());
    let main_index: PathBuf = index_path(repo.as_path());
    let index_bytes: Vec<u8> =
        std::fs::read(main_index.as_path()).expect("the service wrote the index of main");
    let linked: PathBuf = fixture.root.join("topic");
    let linked_text: &str = linked.to_str().expect("UTF-8 linked path");
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            linked_text,
            "main",
        ],
    );
    let mut lines: Vec<String> = Vec::new();
    let mut batch: usize = 0;
    for size in MEASUREMENT_COMMIT_SIZES {
        let mut cpu_without: Vec<u128> = Vec::new();
        let mut cpu_with: Vec<u128> = Vec::new();
        for with_index in MEASUREMENT_ARM_TURNS {
            let paths: Vec<String> = stage_measurement_batch(
                &fixture,
                linked.as_path(),
                size,
                batch,
                main_index.as_path(),
                index_bytes.as_slice(),
                with_index,
            );
            batch += 1;
            let arguments: Vec<String> = measurement_commit_arguments(paths.as_slice());
            let borrowed: Vec<&str> = arguments.iter().map(String::as_str).collect();
            let used: Duration =
                processor_time_of_commit(&fixture, linked.as_path(), borrowed.as_slice());
            settle_service_work(linked.as_path());
            if with_index {
                cpu_with.push(used.as_micros());
            } else {
                cpu_without.push(used.as_micros());
            }
        }
        let without_one: u128 = cpu_without[0];
        let with_one: u128 = cpu_with[0];
        let without_two: u128 = cpu_without[1];
        let with_two: u128 = cpu_with[1];
        lines.push(format!(
            "CPU {size} files: without {without_one} us, with {with_one} us, without {without_two} us, with {with_two} us; with adds {} us and {} us",
            with_one.saturating_sub(without_one),
            with_two.saturating_sub(without_two)
        ));
        let mut opens_without: Vec<usize> = Vec::new();
        let mut opens_with: Vec<usize> = Vec::new();
        let mut index_opens_with: Vec<usize> = Vec::new();
        for with_index in MEASUREMENT_ARM_TURNS {
            let paths: Vec<String> = stage_measurement_batch(
                &fixture,
                linked.as_path(),
                size,
                batch,
                main_index.as_path(),
                index_bytes.as_slice(),
                with_index,
            );
            batch += 1;
            let arguments: Vec<String> = measurement_commit_arguments(paths.as_slice());
            let borrowed: Vec<&str> = arguments.iter().map(String::as_str).collect();
            let trace: PathBuf = fixture.root.join(format!("trace-{size}-{batch}.txt"));
            let (text, _counts, run) = traced_commit_arguments(
                &fixture,
                linked.as_path(),
                borrowed.as_slice(),
                trace.as_path(),
            );
            assert_eq!(
                run.status.code(),
                Some(0),
                "{}",
                String::from_utf8_lossy(run.stderr.as_slice())
            );
            settle_service_work(linked.as_path());
            let (opened, index_opens): (usize, usize) = open_counts_of_trace(text.as_str());
            if with_index {
                opens_with.push(opened);
                index_opens_with.push(index_opens);
            } else {
                opens_without.push(opened);
            }
        }
        lines.push(format!(
            "OPENS {size} files: without {} and {}, with {} and {} (index opened {} and {} times); with adds {} and {}",
            opens_without[0],
            opens_without[1],
            opens_with[0],
            opens_with[1],
            index_opens_with[0],
            index_opens_with[1],
            opens_with[0].saturating_sub(opens_without[0]),
            opens_with[1].saturating_sub(opens_without[1])
        ));
    }
    for line in &lines {
        println!("{line}");
    }
    remove_settled(&fixture);
}
