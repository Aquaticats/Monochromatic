//! Controls of the repository's one index of the functions on `main`:
//! a fresh repository gets it after its first commit,
//! a later landing reads only the changed files and starts a fixed number of Git processes,
//! a broken index is built anew,
//! a killed build leaves the old index or none,
//! and the left-out `doc/` folder and the five-line floor are obeyed.

use super::*;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::switch_off;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_maintenance::maintenance;
use crate::the_background_commit_helper::after_commit_work_of_the_service::what_counts_as_a_copied_function::FEWEST_CODE_LINES;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_git_handlers::GitHandlers;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::FAULT_VARIABLE;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::{
    Verdict,
    WorkKind,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use monochromatic_copied_functions::{
    IndexedFile,
    Language,
    functions_in,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::{
    ChildTest,
    started,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_waits_logs_and_checksums::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::functions_index_path;
use monochromatic_waits_logs_and_checksums::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    take_bytes_read,
    take_reads,
};
use monochromatic_waits_logs_and_checksums::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::ffi::OsStr;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::path::PathBuf;
/// A span and a reading of the clock,
/// for the update measurement's wall time and deadline.
use std::time::{
    Duration,
    Instant,
};

/// The source files a baseline repository holds beside the one whose second landing is counted,
/// so the tree holds ten thousand source files.
const BASELINE_SOURCE_FILES: usize = 9_999;

/// One Git process for the main branch's commit,
/// one for the tree listing and one object reader
/// for the whole fresh build.
const FRESH_BUILD_GIT_PROCESSES: usize = 3;

/// One Git process to read main,
/// one to check the indexed commit,
/// one diff listing and one object reader
/// for a later landing that changes source files.
const LATER_LANDING_GIT_PROCESSES: usize = 4;

/// The line count of the short body the five-line floor leaves out.
const FOUR_CODE_LINES: usize = 4;

/// The number of source files read by the second landing.
const CHANGED_SOURCE_FILES: usize = 1;

/// The commit whose body the probe of a skipped large file stands for.
const BIG_FILE_FUNCTION_NUMBER: usize = 9_998;

/// The name a child test reads to learn which repository the parent wants it to update.
const CHILD_REPOSITORY_VARIABLE: &str = "MONOCHROMATIC_FUNCTIONS_INDEX_CHILD_REPOSITORY";

/// What:
///  A Rust function body with at least five code lines and a checksum unique to `number`.
/// Why:
///  Every test file must carry a distinct function so a place found by its body checksum names that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rustBody = (name: string, number: number): string => `fn ${name}() {\n  let one = ${number};\n ... }`;
/// ```
fn rust_body(
    name: &str,
    number: usize,
) -> String {
    return format!(
        "fn {name}() {{\n    let one = {number};\n    let two = {number} + 1;\n    let three = {number} + 2;\n    let four = {number} + 3;\n    let five = {number} + 4;\n    let _sum = one + two + three + four + five;\n}}\n"
    );
}

/// What:
///  A four-line Rust function body the five-line floor leaves out.
/// Why:
///  The floor must exclude a function whose body holds one line fewer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shortRustBody = (): string => 'fn short() { ... }';
/// ```
fn short_rust_body() -> String {
    return String::from(
        "fn short() {\n    let one = 1;\n    let two = 2;\n    let three = 3;\n    let _sum = one + two + three;\n}\n",
    );
}

/// What:
///  A TypeScript function body with more than five code lines and a checksum unique to `number`.
/// Why:
///  A `doc/` TypeScript measuring program must be left out as a `.rs` one is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tsBody = (name: string, number: number): string => `function ${name}() { ... }`;
/// ```
fn ts_body(
    name: &str,
    number: usize,
) -> String {
    return format!(
        "function {name}() {{\n  const one = {number};\n  const two = {number} + 1;\n  const three = {number} + 2;\n  const four = {number} + 3;\n  const five = {number} + 4;\n  const sum = one + two + three + four + five;\n}}\n"
    );
}

/// What:
///  Writes `text` at `relative` under `repo`,
///  making its folders.
/// Why:
///  Several controls build a small source tree one file at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeSource = (repo, relative, text) => writeFileSync(join(repo, relative), text);
/// ```
fn write_source(
    repo: &Path,
    relative: &str,
    text: &str,
) {
    let path: PathBuf = repo.join(relative);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("the source folder");
    }
    std::fs::write(path.as_path(), text.as_bytes()).expect("the source file");
}

/// What:
///  Stages every change and commits it on the fixture's current branch.
/// Why:
///  A landing is a commit on `main` in the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commitAll = (repo, message) => { git(repo, ['add', '--all']); git(repo, ['commit', '--quiet', `--message=${message}`]); };
/// ```
fn commit_all(
    repo: &Path,
    message: &str,
) {
    git(repo, &["add", "--all"]);
    git(repo, &["commit", "--quiet", "--message", message]);
}

/// What:
///  The commit `HEAD` names in `repo`.
/// Why:
///  Tests compare the index's commit bytes with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const headOf = (repo) => gitText(repo, ['rev-parse', 'HEAD']);
/// ```
fn head_of(repo: &Path) -> String {
    return git_text(repo, &["rev-parse", "HEAD"]);
}

/// What:
///  The indexed paths whose function body matches the one function in `source`.
/// Why:
///  The crate answers places only by a body checksum,
///  so a probe file with one function lists every indexed path holding that body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const indexedPathsOf = (indexBytes, source, language) => { const index = openIndex(indexBytes); const functions = functionsIn(source, language, FEWEST_CODE_LINES); return index.findCopies([{ path: Buffer.from('probe.rs'), functions }]).flatMap(c => c.otherPlaces.map(p => p.path.toString())); };
/// ```
fn indexed_paths_of(
    index_bytes: &[u8],
    source: &str,
    language: Language,
) -> Vec<String> {
    let mut index = open_index(index_bytes).expect("an index that opens");
    let functions = functions_in(source.as_bytes(), language, FEWEST_CODE_LINES);
    let incoming: [IndexedFile; 1] = [IndexedFile {
        path: b"probe.rs".to_vec(),
        functions,
    }];
    let copies = index
        .find_copies(incoming.as_slice())
        .expect("the index answers");
    let mut paths: Vec<String> = Vec::new();
    for copy in copies {
        for place in copy.other_places {
            paths.push(String::from_utf8(place.path).expect("a UTF-8 test path"));
        }
    }
    return paths;
}

/// What:
///  The maintenance work item a landing on `main` in the fixture's main checkout queues.
/// Why:
///  The service's upkeep runs the index update only for the main checkout's own Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const maintenanceItem = (repo) => ({ kind: 'maintenance', repository: repo, gitDir: join(repo, '.git'), branchRef: 'refs/heads/main', oid: headOf(repo), parent: '', created: '...', tries: 0, transport: false });
/// ```
fn maintenance_item(repo: &Path) -> WorkItem {
    return WorkItem {
        kind: WorkKind::Maintenance,
        repository: repo.to_path_buf(),
        git_dir: repo.join(".git"),
        branch_ref: String::from("refs/heads/main"),
        oid: head_of(repo),
        parent: String::new(),
        created: String::from("2026-01-01T00:00:00.000Z"),
        tries: 0,
        transport: false,
    };
}

/// What:
///  A counting `git` program that records one line per process start and then runs real Git.
/// Why:
///  A control must count every Git process the update starts through the operating system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const countingGit = (root) => { const program = join(root, 'counting-bin', 'git'); const count = join(root, 'count'); writeExecutable(program, `#!/bin/sh\nprintf 'start\\n' >> '${count}'\nexec ${REAL_GIT} "$@"\n`); return [program, count]; };
/// ```
fn counting_git(root: &Path) -> (PathBuf, PathBuf) {
    let directory: PathBuf = root.join("counting-bin");
    std::fs::create_dir_all(directory.as_path()).expect("the counting directory");
    let program: PathBuf = directory.join("git");
    let count: PathBuf = root.join("count");
    executable(
        program.as_path(),
        format!(
            "#!/bin/sh\nprintf 'start\\n' >> '{}'\nexec {REAL_GIT} \"$@\"\n",
            count.display()
        )
        .as_bytes(),
    );
    return (program, count);
}

/// What:
///  How many Git starts the counting stand-in recorded.
/// Why:
///  The control compares the delta before and after one update.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startsOf = (count) => existsSync(count) ? readFileSync(count, 'utf8').trim().split('\n').length : 0;
/// ```
fn starts_of(count: &Path) -> usize {
    match std::fs::read_to_string(count) {
        Ok(text) => return text.lines().count(),
        Err(error) => {
            assert_eq!(error.kind(), std::io::ErrorKind::NotFound, "{error}");
            return 0;
        }
    }
}

/// What:
///  A Git context that starts the counting stand-in and never answers a query in process.
/// Why:
///  The process count must count every command the update sends to Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const countingContext = (program) => ({ ...gitContext(), realGit: program, overlay: [...overlay, ['CLI_GIT_IN_PROCESS_READS', 'off']] });
/// ```
fn counting_context(program: &Path) -> GitContext {
    let mut context: GitContext = git_context();
    context.real_git = program.to_path_buf();
    context.overlay.extend(switch_off());
    return context;
}

/// What:
///  The test path of the child body a parent test starts.
/// Why:
///  Libtest's `--exact` needs the module path without the crate's first segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const childTestName = (name) => `${modulePathWithoutCrate}::${name}`;
/// ```
fn child_test_name(name: &str) -> String {
    let module: &str = module_path!()
        .split_once("::")
        .expect("a module below the crate")
        .1;
    return format!("{module}::{name}");
}

/// The child body that runs the index update until the armed fault kills it.
#[test]
fn the_child_that_updates_the_index_until_a_fault_kills_it() {
    let Some(repo_text) = std::env::var_os(CHILD_REPOSITORY_VARIABLE) else {
        return;
    };
    let repo: PathBuf = PathBuf::from(repo_text);
    let context: GitContext = git_context();
    let _result =
        update_the_functions_index_of_main(&context, repo.as_path(), repo.join(".git").as_path());
    panic!("the fault did not kill the child before the index write");
}

/// A fresh repository gets its index after the first commit on main,
/// through the service's upkeep.
#[test]
fn a_fresh_repository_gets_its_index_after_the_first_commit_on_main() {
    let root: PathBuf = fixture("functions-index-fresh");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let body: String = rust_body("fresh_function", 1);
    write_source(repo.as_path(), "src/fresh.rs", body.as_str());
    commit_all(repo.as_path(), "add the first source file");
    let handlers: GitHandlers = GitHandlers::new_for_a_test(git_context());
    let item: WorkItem = maintenance_item(repo.as_path());
    assert_eq!(maintenance(&handlers, &item), Verdict::Done);
    let index_path: PathBuf = functions_index_path(repo.join(".git").as_path());
    let bytes: Vec<u8> = std::fs::read(index_path.as_path()).expect("the fresh index exists");
    let index = open_index(bytes.as_slice()).expect("the fresh index opens");
    assert_eq!(index.commit(), head_of(repo.as_path()).as_bytes());
    assert_eq!(
        indexed_paths_of(bytes.as_slice(), body.as_str(), Language::Rust),
        vec![String::from("src/fresh.rs")],
        "the first commit's function is indexed"
    );
    remove(root.as_path());
}

/// A later landing reads only the file that changed and starts a fixed number of Git processes.
#[test]
fn a_later_landing_reads_only_the_changed_file_and_counts_its_work() {
    let root: PathBuf = fixture("functions-index-second-landing");
    let (program, count) = counting_git(root.as_path());
    let context: GitContext = counting_context(program.as_path());
    let repo: PathBuf = repository(root.as_path(), "repo");
    let mut baseline_bytes: Vec<u8> = Vec::new();
    for index in 0..BASELINE_SOURCE_FILES {
        let text: String = rust_body(format!("baseline_{index}").as_str(), index + 1);
        baseline_bytes.extend_from_slice(text.as_bytes());
        write_source(
            repo.as_path(),
            format!("src/baseline_{index}.rs").as_str(),
            text.as_str(),
        );
    }
    let changed_before: String = rust_body("changed", 20_001);
    write_source(repo.as_path(), "src/changed.rs", changed_before.as_str());
    baseline_bytes.extend_from_slice(changed_before.as_bytes());
    commit_all(repo.as_path(), "the baseline tree");
    let git_dir: PathBuf = repo.join(".git");
    let index_path: PathBuf = functions_index_path(git_dir.as_path());
    let first_starts: usize = starts_of(count.as_path());
    let first: FunctionsIndexUpdate =
        update_the_functions_index_of_main(&context, repo.as_path(), git_dir.as_path())
            .expect("the fresh build runs");
    assert!(first.rebuilt, "the first update built the index anew");
    assert_eq!(
        first.files_read,
        BASELINE_SOURCE_FILES + CHANGED_SOURCE_FILES,
        "the fresh build read every source file"
    );
    assert_eq!(
        first.source_bytes_read,
        baseline_bytes.len() as u64,
        "the fresh build read only the source blobs"
    );
    assert_eq!(
        starts_of(count.as_path()) - first_starts,
        FRESH_BUILD_GIT_PROCESSES,
        "the fresh build starts a fixed number of Git processes"
    );
    let old_index: Vec<u8> = std::fs::read(index_path.as_path()).expect("the first index");
    let changed_after: String = rust_body("changed", 20_002);
    write_source(repo.as_path(), "src/changed.rs", changed_after.as_str());
    commit_all(repo.as_path(), "change one source file");
    let _old_reads = take_reads();
    let _old_bytes = take_bytes_read();
    let second_starts: usize = starts_of(count.as_path());
    let second: FunctionsIndexUpdate =
        update_the_functions_index_of_main(&context, repo.as_path(), git_dir.as_path())
            .expect("the later landing is brought forward");
    assert!(
        !second.rebuilt,
        "the later landing brought the index forward"
    );
    assert_eq!(
        second.files_read, CHANGED_SOURCE_FILES,
        "only the changed source file was read"
    );
    assert_eq!(
        second.source_bytes_read,
        changed_after.len() as u64,
        "only the changed source file's bytes were read from Git"
    );
    assert_eq!(
        starts_of(count.as_path()) - second_starts,
        LATER_LANDING_GIT_PROCESSES,
        "the later landing starts a fixed number of Git processes"
    );
    assert_eq!(
        take_reads(),
        vec![index_path.clone()],
        "the later landing opened only the index file"
    );
    assert_eq!(
        take_bytes_read(),
        old_index.len() as u64,
        "the later landing read the old index's bytes"
    );
    let new_index: Vec<u8> = std::fs::read(index_path.as_path()).expect("the new index");
    let index = open_index(new_index.as_slice()).expect("the new index opens");
    assert_eq!(index.commit(), head_of(repo.as_path()).as_bytes());
    assert_eq!(
        indexed_paths_of(new_index.as_slice(), changed_after.as_str(), Language::Rust),
        vec![String::from("src/changed.rs")],
        "the changed function is indexed at its path"
    );
    assert!(
        indexed_paths_of(
            new_index.as_slice(),
            changed_before.as_str(),
            Language::Rust
        )
        .is_empty(),
        "the old body left no place behind"
    );
    remove(root.as_path());
}

/// A damaged index whose header opens and whose place record does not is built anew after a landing.
#[test]
fn a_broken_index_file_is_built_anew() {
    let root: PathBuf = fixture("functions-index-broken");
    let context: GitContext = git_context();
    let repo: PathBuf = repository(root.as_path(), "repo");
    let first_body: String = rust_body("first", 10);
    write_source(repo.as_path(), "src/first.rs", first_body.as_str());
    commit_all(repo.as_path(), "the first tree");
    let git_dir: PathBuf = repo.join(".git");
    let index_path: PathBuf = functions_index_path(git_dir.as_path());
    let first: FunctionsIndexUpdate =
        update_the_functions_index_of_main(&context, repo.as_path(), git_dir.as_path())
            .expect("the first build runs");
    assert!(first.rebuilt);
    let valid: Vec<u8> = std::fs::read(index_path.as_path()).expect("the valid index");
    std::fs::write(index_path.as_path(), b"not an index at all").expect("the broken index");
    let second_body: String = rust_body("second", 11);
    write_source(repo.as_path(), "src/second.rs", second_body.as_str());
    commit_all(repo.as_path(), "the second tree");
    let rebuilt: FunctionsIndexUpdate =
        update_the_functions_index_of_main(&context, repo.as_path(), git_dir.as_path())
            .expect("the broken index is rebuilt");
    assert!(rebuilt.rebuilt, "a broken header is built anew");
    let after_broken: Vec<u8> = std::fs::read(index_path.as_path()).expect("the rebuilt index");
    assert!(
        indexed_paths_of(
            after_broken.as_slice(),
            second_body.as_str(),
            Language::Rust
        )
        .contains(&String::from("src/second.rs")),
        "the rebuilt index holds the new source"
    );
    let mut damaged_interior: Vec<u8> = valid.clone();
    let last: usize = damaged_interior.len() - 1;
    damaged_interior[last] ^= 0xff;
    assert!(
        open_index(damaged_interior.as_slice()).is_ok(),
        "the damage leaves the header readable so bringing forward is what meets it"
    );
    std::fs::write(index_path.as_path(), damaged_interior.as_slice())
        .expect("the interior damage is written");
    let third_body: String = rust_body("third", 12);
    write_source(repo.as_path(), "src/third.rs", third_body.as_str());
    commit_all(repo.as_path(), "the third tree");
    let rebuilt_again: FunctionsIndexUpdate =
        update_the_functions_index_of_main(&context, repo.as_path(), git_dir.as_path())
            .expect("the damaged interior is rebuilt");
    assert!(
        rebuilt_again.rebuilt,
        "an unreadable place record is built anew"
    );
    let after_interior: Vec<u8> = std::fs::read(index_path.as_path()).expect("the index");
    assert_eq!(
        open_index(after_interior.as_slice())
            .expect("the rebuilt index opens")
            .commit(),
        head_of(repo.as_path()).as_bytes()
    );
    remove(root.as_path());
}

/// A service killed at the build's fault point leaves the old index whole and no half new one.
#[test]
fn a_killed_build_leaves_nothing_half() {
    let root: PathBuf = fixture("functions-index-killed");
    let context: GitContext = git_context();
    let repo: PathBuf = repository(root.as_path(), "repo");
    let first_body: String = rust_body("old_function", 20);
    write_source(repo.as_path(), "src/old.rs", first_body.as_str());
    commit_all(repo.as_path(), "the old tree");
    let git_dir: PathBuf = repo.join(".git");
    let index_path: PathBuf = functions_index_path(git_dir.as_path());
    let _first: FunctionsIndexUpdate =
        update_the_functions_index_of_main(&context, repo.as_path(), git_dir.as_path())
            .expect("the old index is built");
    let old_bytes: Vec<u8> = std::fs::read(index_path.as_path()).expect("the old index");
    let new_body: String = rust_body("new_function", 21);
    write_source(repo.as_path(), "src/new.rs", new_body.as_str());
    commit_all(repo.as_path(), "the new tree");
    let exact: String = child_test_name("the_child_that_updates_the_index_until_a_fault_kills_it");
    let environment: [(&str, &OsStr); 2] = [
        (CHILD_REPOSITORY_VARIABLE, repo.as_os_str()),
        (FAULT_VARIABLE, OsStr::new("functions-index-built")),
    ];
    let child = started(ChildTest {
        exact_test: exact.as_str(),
        environment: environment.as_slice(),
        ..ChildTest::default()
    });
    let status = wait_within(child, Duration::from_secs(60)).expect("the killed child is reaped");
    assert_eq!(
        status.signal(),
        Some(libc::SIGKILL),
        "the child died at the fault point before the write"
    );
    assert_eq!(
        std::fs::read(index_path.as_path()).expect("the old index stays"),
        old_bytes,
        "the old index is whole and untouched"
    );
    let index = open_index(old_bytes.as_slice()).expect("the old index still opens");
    assert_ne!(
        index.commit(),
        head_of(repo.as_path()).as_bytes(),
        "the old index names the commit before the moved main"
    );
    remove(root.as_path());
}

/// Measuring programs under `doc/` are left out,
/// and a function shorter than five code lines is not indexed.
#[test]
fn doc_programs_and_short_bodies_stay_out_of_the_index() {
    let root: PathBuf = fixture("functions-index-left-out");
    let context: GitContext = git_context();
    let repo: PathBuf = repository(root.as_path(), "repo");
    let kept: String = rust_body("kept", 30);
    let doc_rs: String = rust_body("doc_measured", 31);
    let doc_ts: String = ts_body("doc_measured_ts", 32);
    let short: String = short_rust_body();
    write_source(repo.as_path(), "src/kept.rs", kept.as_str());
    write_source(repo.as_path(), "doc/measured.rs", doc_rs.as_str());
    write_source(
        repo.as_path(),
        "package/sample/doc/measure.ts",
        doc_ts.as_str(),
    );
    write_source(repo.as_path(), "src/short.rs", short.as_str());
    commit_all(repo.as_path(), "sources under doc and a short body");
    let git_dir: PathBuf = repo.join(".git");
    let index_path: PathBuf = functions_index_path(git_dir.as_path());
    let update: FunctionsIndexUpdate =
        update_the_functions_index_of_main(&context, repo.as_path(), git_dir.as_path())
            .expect("the index builds");
    assert!(update.rebuilt);
    let bytes: Vec<u8> = std::fs::read(index_path.as_path()).expect("the index");
    assert_eq!(
        indexed_paths_of(bytes.as_slice(), kept.as_str(), Language::Rust),
        vec![String::from("src/kept.rs")],
        "the ordinary source file is indexed"
    );
    assert!(
        indexed_paths_of(bytes.as_slice(), doc_rs.as_str(), Language::Rust).is_empty(),
        "a Rust measuring program under doc/ is left out"
    );
    assert!(
        indexed_paths_of(bytes.as_slice(), doc_ts.as_str(), Language::TypeScript).is_empty(),
        "a TypeScript measuring program under a package's doc/ is left out"
    );
    assert!(
        indexed_paths_of(bytes.as_slice(), short.as_str(), Language::Rust).is_empty(),
        "a four-line body is left out"
    );
    remove(root.as_path());
}

/// A later landing removes deleted and renamed paths and reads only the renamed file's new blob.
#[test]
fn a_later_landing_removes_deleted_and_renamed_paths() {
    let root: PathBuf = fixture("functions-index-rename-delete");
    let context: GitContext = git_context();
    let repo: PathBuf = repository(root.as_path(), "repo");
    let keep: String = rust_body("keep", 50);
    let gone: String = rust_body("gone", 51);
    let renamed: String = rust_body("renamed", 52);
    write_source(repo.as_path(), "src/keep.rs", keep.as_str());
    write_source(repo.as_path(), "src/gone.rs", gone.as_str());
    write_source(repo.as_path(), "src/old_name.rs", renamed.as_str());
    commit_all(repo.as_path(), "three source files");
    let git_dir: PathBuf = repo.join(".git");
    let index_path: PathBuf = functions_index_path(git_dir.as_path());
    let _first: FunctionsIndexUpdate =
        update_the_functions_index_of_main(&context, repo.as_path(), git_dir.as_path())
            .expect("the first index builds");
    std::fs::remove_file(repo.join("src/gone.rs")).expect("delete gone");
    std::fs::rename(repo.join("src/old_name.rs"), repo.join("src/new_name.rs")).expect("rename");
    commit_all(repo.as_path(), "delete and rename");
    let second: FunctionsIndexUpdate =
        update_the_functions_index_of_main(&context, repo.as_path(), git_dir.as_path())
            .expect("the later landing updates");
    assert!(!second.rebuilt);
    assert_eq!(
        second.files_read, CHANGED_SOURCE_FILES,
        "only the new path is read"
    );
    assert_eq!(
        second.source_bytes_read,
        renamed.len() as u64,
        "the renamed file's new blob is the only source read"
    );
    let bytes: Vec<u8> = std::fs::read(index_path.as_path()).expect("the index");
    assert_eq!(
        indexed_paths_of(bytes.as_slice(), keep.as_str(), Language::Rust),
        vec![String::from("src/keep.rs")],
        "the unchanged file stays"
    );
    assert_eq!(
        indexed_paths_of(bytes.as_slice(), renamed.as_str(), Language::Rust),
        vec![String::from("src/new_name.rs")],
        "the renamed file stands at its new path only"
    );
    assert!(
        indexed_paths_of(bytes.as_slice(), gone.as_str(), Language::Rust).is_empty(),
        "the deleted path left no place"
    );
    remove(root.as_path());
}

/// A source blob larger than the program's content ceiling is skipped,
/// with no place left behind.
#[test]
fn a_source_blob_larger_than_the_content_ceiling_is_skipped() {
    let root: PathBuf = fixture("functions-index-too-large");
    let context: GitContext = git_context();
    let repo: PathBuf = repository(root.as_path(), "repo");
    let small: String = rust_body("small", 60);
    let big_function: String = rust_body("big_function", BIG_FILE_FUNCTION_NUMBER);
    let mut big: Vec<u8> = big_function.as_bytes().to_vec();
    big.resize(
        crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_a_cat_file_batch_reply::CONTENT_CEILING + 1,
        b' ',
    );
    write_source(repo.as_path(), "src/small.rs", small.as_str());
    let big_path: PathBuf = repo.join("src/big.rs");
    std::fs::write(big_path.as_path(), big.as_slice()).expect("the oversized source");
    commit_all(repo.as_path(), "a small source and an oversized one");
    let git_dir: PathBuf = repo.join(".git");
    let index_path: PathBuf = functions_index_path(git_dir.as_path());
    let update: FunctionsIndexUpdate =
        update_the_functions_index_of_main(&context, repo.as_path(), git_dir.as_path())
            .expect("the index builds past the oversized file");
    assert!(update.rebuilt);
    assert_eq!(
        update.files_read, CHANGED_SOURCE_FILES,
        "only the file within the ceiling was read"
    );
    let bytes: Vec<u8> = std::fs::read(index_path.as_path()).expect("the index");
    assert_eq!(
        indexed_paths_of(bytes.as_slice(), small.as_str(), Language::Rust),
        vec![String::from("src/small.rs")],
        "the small source is indexed"
    );
    assert!(
        indexed_paths_of(bytes.as_slice(), big_function.as_str(), Language::Rust).is_empty(),
        "the oversized source is skipped"
    );
    remove(root.as_path());
}

/// A four-code-line function is below the five-line floor even alone.
#[test]
fn a_four_code_line_function_is_below_the_floor() {
    let root: PathBuf = fixture("functions-index-four-lines");
    let context: GitContext = git_context();
    let repo: PathBuf = repository(root.as_path(), "repo");
    let short: String = short_rust_body();
    write_source(repo.as_path(), "src/short.rs", short.as_str());
    commit_all(repo.as_path(), "a four-line body");
    let git_dir: PathBuf = repo.join(".git");
    let index_path: PathBuf = functions_index_path(git_dir.as_path());
    let _update: FunctionsIndexUpdate =
        update_the_functions_index_of_main(&context, repo.as_path(), git_dir.as_path())
            .expect("the index builds");
    let bytes: Vec<u8> = std::fs::read(index_path.as_path()).expect("the index");
    assert!(
        indexed_paths_of(bytes.as_slice(), short.as_str(), Language::Rust).is_empty(),
        "the floor is five lines, and the body has {FOUR_CODE_LINES}"
    );
    remove(root.as_path());
}

/// The processor time this process and its waited-for children have used.
/// Why:
///  The measured update runs on a thread of this one test process,
///  so a before-and-after reading of `RUSAGE_SELF` is the update's processor time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const used = getrusage(RUSAGE_SELF); // utime + stime
/// ```
fn process_processor_time() -> Duration {
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    let result: libc::c_int = unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) };
    assert_eq!(
        result,
        0,
        "getrusage failed: {}",
        std::io::Error::last_os_error()
    );
    let seconds: u64 = usage.ru_utime.tv_sec as u64 + usage.ru_stime.tv_sec as u64;
    let microseconds: i64 = usage.ru_utime.tv_usec as i64 + usage.ru_stime.tv_usec as i64;
    let nanos: u32 = u32::try_from(microseconds * 1_000).expect("microseconds fit in u32");
    return Duration::new(seconds, nanos);
}

/// What one update of the functions index costs the service on this repository's own tree.
/// Why:
///  The owner's decision asks that the index's cost is measured before it lands,
///  and only a rented machine's detached checkout holds the whole tree with a `main` this test may name.
///  This is a measurement and not a control,
///  so the ordinary suite does not run it.
///  Run it on a rented machine with:
/// `native.rented.test -- <machine> --run-ignored only --no-capture the_copied_functions_index_update_cost_measurement`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const update = updateTheFunctionsIndexOfMain(context, repoRoot, gitDir);
/// ```
#[test]
#[ignore = "a measurement of the functions index update cost, not a control"]
fn the_copied_functions_index_update_cost_measurement() {
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo: PathBuf = manifest
        .ancestors()
        .nth(3)
        .expect("the repository root")
        .to_path_buf();
    let head_ref: String = git_text(repo.as_path(), &["rev-parse", "--abbrev-ref", "HEAD"])
        .trim()
        .to_owned();
    if head_ref != "HEAD" {
        println!(
            "SKIPPED functions index update measurement: {} is not a detached rented checkout",
            repo.display()
        );
        return;
    }
    git(repo.as_path(), &["update-ref", "refs/heads/main", "HEAD"]);
    let context: GitContext = git_context();
    let git_dir: PathBuf = repo.join(".git");
    let index_path: PathBuf = functions_index_path(git_dir.as_path());
    if index_path.exists() {
        std::fs::remove_file(index_path.as_path()).expect("the old index is removed");
    }
    let cpu_before: Duration = process_processor_time();
    let started: Instant = Instant::now();
    let update: FunctionsIndexUpdate =
        update_the_functions_index_of_main(&context, repo.as_path(), git_dir.as_path())
            .expect("the fresh update runs");
    let wall: Duration = started.elapsed();
    let cpu: Duration = process_processor_time().saturating_sub(cpu_before);
    let index_bytes: u64 = std::fs::metadata(index_path.as_path())
        .map(|metadata| return metadata.len())
        .unwrap_or(0);
    println!(
        "INDEX_UPDATE fresh rebuilt={} changed_files={} files_read={} source_bytes_read={} wall_ms={} cpu_ms={} index_bytes={}",
        update.rebuilt,
        update.changed_files,
        update.files_read,
        update.source_bytes_read,
        wall.as_millis(),
        cpu.as_millis(),
        index_bytes
    );
    let cpu_before_second: Duration = process_processor_time();
    let started_second: Instant = Instant::now();
    let second: FunctionsIndexUpdate =
        update_the_functions_index_of_main(&context, repo.as_path(), git_dir.as_path())
            .expect("the unchanged update runs");
    let wall_second: Duration = started_second.elapsed();
    let cpu_second: Duration = process_processor_time().saturating_sub(cpu_before_second);
    println!(
        "INDEX_UPDATE unchanged rebuilt={} changed_files={} files_read={} source_bytes_read={} wall_ms={} cpu_ms={}",
        second.rebuilt,
        second.changed_files,
        second.files_read,
        second.source_bytes_read,
        wall_second.as_millis(),
        cpu_second.as_millis()
    );
}
