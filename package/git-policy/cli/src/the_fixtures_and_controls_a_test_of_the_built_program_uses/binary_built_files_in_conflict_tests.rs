//! What:
//!  The owner's answer on built files in conflict,
//!  run through the built executable in a throwaway repository:
//!  a merge whose only conflicts are built files rebuilds them by running the configured task in a separate folder,
//!  takes what it built into the merge commit,
//!  and keeps the main checkout untouched;
//!  a task that fails or writes another file makes the merge a real conflict and says why,
//!  and without the setting nothing changes.
//! Why:
//!  Issue 7001;
//!  the decision is `doc/decision/cli-git-a-merge-in-conflict-is-parked-and-built-files-are-built-again.md`,
//!  "Built files in conflict".
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const merged = await wrapped(['merge','--no-edit','topic']);
//! expect(merged.code).toBe(0); expect(read('plugin/built.txt')).toBe('topic source\\n');
//! ```

use super::support_fixture_directories::{
    chromapm_package_links_calls,
    fixture,
    remove,
};
use super::support_fixture_service::Fixture;
use super::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_wrapped,
    stderr_of,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use std::path::{
    Path,
    PathBuf,
};

/// The source text a successful task copies into the built file.
const TOPIC_SOURCE: &str = "topic source\n";

/// The task name every fixture configuration names.
const TASK_NAME: &str = "demo";

/// Build one repository whose `main` and `topic` conflict only on `plugin/built.txt`,
/// unless `other_conflicts` adds a second conflicted file.
fn conflicting_built_file_repository(
    fixture: &Fixture,
    task_command_line: &str,
    other_conflicts: bool,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, std::ffi::OsStr::new("repo"));
    std::fs::create_dir_all(repo.join("plugin")).expect("plugin folder");
    let pants_path: PathBuf = fixture.root.join("bin/pants");
    std::fs::write(
        pants_path.as_path(),
        format!("#!/bin/sh\n{task_command_line}\n"),
    )
    .expect("pants stand-in");
    std::fs::set_permissions(
        pants_path.as_path(),
        <std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o755),
    )
    .expect("make the pants stand-in executable");
    std::fs::write(repo.join("plugin/src.txt"), b"base source\n").expect("source");
    std::fs::write(repo.join("plugin/built.txt"), b"base built\n").expect("built");
    std::fs::write(repo.join("other.txt"), b"base other\n").expect("other");
    std::fs::write(
        repo.join("monochromatic-git-policy-cli.config.jsonc"),
        format!(
            "{{ \"builtFiles\": [{{ \"pattern\": \"plugin/built.txt\", \"task\": \"{TASK_NAME}\" }}] }}\n"
        ),
    )
    .expect("configuration");
    let paths: [&str; 4] = [
        "plugin/src.txt",
        "plugin/built.txt",
        "other.txt",
        "monochromatic-git-policy-cli.config.jsonc",
    ];
    let mut add: Vec<&str> = vec!["add", "--"];
    add.extend(paths);
    git(fixture, repo.as_path(), add.as_slice());
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "topic"],
    );
    std::fs::write(repo.join("plugin/src.txt"), TOPIC_SOURCE.as_bytes()).expect("topic source");
    std::fs::write(repo.join("plugin/built.txt"), b"topic built\n").expect("topic built");
    if other_conflicts {
        std::fs::write(repo.join("other.txt"), b"topic other\n").expect("topic other");
    }
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=topic work"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("plugin/built.txt"), b"main built\n").expect("main built");
    if other_conflicts {
        std::fs::write(repo.join("other.txt"), b"main other\n").expect("main other");
    }
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main work"],
    );
    return repo;
}

/// A built-file-only conflict is rebuilt by running the configured task in a separate folder,
/// the merge lands with the built bytes,
/// the merge names what it builds and why on standard error,
/// and the build folder is gone afterwards.
#[test]
fn a_built_file_conflict_is_built_again_and_taken_into_the_merge() {
    let fixture: Fixture = fixture("built-files-success");
    let repo: PathBuf =
        conflicting_built_file_repository(&fixture, "cp plugin/src.txt plugin/built.txt", false);
    let merged = run_wrapped(&fixture, repo.as_path(), &["merge", "--no-edit", "topic"]);
    let said: String = stderr_of(&merged);
    assert_eq!(merged.code, Some(0), "the merge lands: {said}");
    assert!(
        said.contains("rebuilding conflicted built files plugin/built.txt"),
        "the line names the built file it rebuilds: {said}"
    );
    assert!(
        said.contains("running task demo"),
        "the merge names the task it runs on standard error: {said}"
    );
    assert!(
        said.contains("built 1 file")
            && said.contains("plugin/built.txt")
            && said.contains(" seconds"),
        "the merge says what the task built and how long it took: {said}"
    );
    assert!(
        said.contains("because the merge conflicts only on those built files"),
        "the line says why the build runs: {said}"
    );
    assert!(
        !repo.join(".git/MERGE_HEAD").exists(),
        "the merge is committed, not left open"
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("plugin/built.txt")).expect("built file"),
        TOPIC_SOURCE,
        "the built file is what the task built from the merged source"
    );
    assert_eq!(
        git(
            &fixture,
            repo.as_path(),
            &["rev-list", "--merges", "--count", "HEAD"]
        )
        .stdout,
        b"1\n",
        "one merge commit landed"
    );
    let scratch: PathBuf = fixture
        .root
        .join("home/.local/state/monochromatic-git-policy-cli/scratch");
    let leftovers: Vec<String> = std::fs::read_dir(scratch.as_path())
        .map(|entries| {
            return entries
                .flatten()
                .map(|entry| return entry.file_name().to_string_lossy().into_owned())
                .filter(|name| return name.starts_with("built-files-"))
                .collect();
        })
        .unwrap_or_default();
    assert!(
        leftovers.is_empty(),
        "no build folder is left: {leftovers:?}"
    );
}

/// A task that fails parks the merge in the main checkout,
/// says which task failed and why it did not help,
/// says the merge is parked,
/// and leaves the main checkout unchanged.
#[test]
fn a_failed_build_parks_the_merge_and_says_why() {
    let fixture: Fixture = fixture("built-files-failure");
    let repo: PathBuf = conflicting_built_file_repository(&fixture, "exit 3", false);
    let merged = run_wrapped(&fixture, repo.as_path(), &["merge", "--no-edit", "topic"]);
    let said: String = stderr_of(&merged);
    assert_eq!(merged.code, Some(1), "the merge is parked: {said}");
    assert!(
        said.contains("task demo failed"),
        "the message names the task and that it failed: {said}"
    );
    assert!(
        said.contains("parked on refs/cli-git/kept/")
            && said.contains("conflicts in plugin/built.txt"),
        "the message says the merge is parked for the built file: {said}"
    );
    assert!(
        !repo.join(".git/MERGE_HEAD").exists(),
        "the parked merge leaves no open merge in the checkout"
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("plugin/built.txt")).expect("built file"),
        "main built\n",
        "the main checkout's built file is unchanged"
    );
}

/// A task that writes a file outside its built pattern parks the merge,
/// names the file,
/// and the other file was written only in the separate folder.
#[test]
fn a_task_that_writes_another_file_parks_the_merge() {
    let fixture: Fixture = fixture("built-files-extra-file");
    let repo: PathBuf = conflicting_built_file_repository(
        &fixture,
        "cp plugin/src.txt plugin/built.txt && cp plugin/src.txt stray.txt",
        false,
    );
    let merged = run_wrapped(&fixture, repo.as_path(), &["merge", "--no-edit", "topic"]);
    let said: String = stderr_of(&merged);
    assert_eq!(merged.code, Some(1), "the merge is parked: {said}");
    assert!(
        said.contains("task demo wrote other files") && said.contains("stray.txt"),
        "the message names the task and the other file: {said}"
    );
    assert!(
        said.contains("parked on refs/cli-git/kept/"),
        "the message says the merge is parked: {said}"
    );
    assert!(
        !repo.join(".git/MERGE_HEAD").exists(),
        "the parked merge leaves no open merge in the checkout"
    );
    assert!(
        !repo.join("stray.txt").exists(),
        "the separate folder kept the other file out of the main checkout"
    );
}

/// A conflict outside the built pattern parks the merge,
/// and the configured task does not run.
#[test]
fn a_conflict_outside_the_built_pattern_parks_the_merge_and_runs_no_task() {
    let fixture: Fixture = fixture("built-files-other-conflict");
    let repo: PathBuf = conflicting_built_file_repository(&fixture, "touch task-ran.txt", true);
    let merged = run_wrapped(&fixture, repo.as_path(), &["merge", "--no-edit", "topic"]);
    let said: String = stderr_of(&merged);
    assert_eq!(merged.code, Some(1), "the merge is parked: {said}");
    assert!(
        said.contains("parked on refs/cli-git/kept/") && said.contains("conflicts in "),
        "the message says the merge is parked: {said}"
    );
    assert!(
        !repo.join(".git/MERGE_HEAD").exists(),
        "the parked merge leaves no open merge in the checkout"
    );
    assert!(
        !repo.join("task-ran.txt").exists(),
        "the task did not run for a merge holding another conflict"
    );
    assert!(
        !said.contains("running task"),
        "the merge never started the task for another conflict: {said}"
    );
}

/// A build folder that cannot be made parks the merge and says why.
#[test]
fn a_build_folder_that_cannot_be_made_parks_the_merge() {
    let fixture: Fixture = fixture("built-files-no-folder");
    let repo: PathBuf =
        conflicting_built_file_repository(&fixture, "cp plugin/src.txt plugin/built.txt", false);
    let home: PathBuf = fixture.root.join("home");
    let _removed = std::fs::remove_dir_all(home.as_path());
    std::fs::write(home.as_path(), b"not a folder\n").expect("a file where HOME should be");
    let merged = run_wrapped(&fixture, repo.as_path(), &["merge", "--no-edit", "topic"]);
    let said: String = stderr_of(&merged);
    assert_eq!(merged.code, Some(1), "the merge is parked: {said}");
    assert!(
        said.contains("could not be made"),
        "the message says the folder could not be made: {said}"
    );
    assert!(
        said.contains("parked on refs/cli-git/kept/"),
        "the message says the merge is parked: {said}"
    );
    assert!(
        !repo.join(".git/MERGE_HEAD").exists(),
        "the parked merge leaves no open merge in the checkout"
    );
}

/// Without the setting a built-file conflict is parked like any other conflict.
#[test]
fn without_the_setting_a_built_file_conflict_is_parked() {
    let fixture: Fixture = fixture("built-files-no-setting");
    let repo: PathBuf = conflicting_built_file_repository(&fixture, "touch task-ran.txt", false);
    std::fs::write(
        repo.join("monochromatic-git-policy-cli.config.jsonc"),
        b"{}\n",
    )
    .expect("configuration without builtFiles");
    let merged = run_wrapped(&fixture, repo.as_path(), &["merge", "--no-edit", "topic"]);
    let said: String = stderr_of(&merged);
    assert_eq!(merged.code, Some(1), "the merge is parked: {said}");
    assert!(
        said.contains("parked on refs/cli-git/kept/")
            && said.contains("conflicts in plugin/built.txt"),
        "the message says the merge is parked: {said}"
    );
    assert!(
        !repo.join(".git/MERGE_HEAD").exists(),
        "the parked merge leaves no open merge in the checkout"
    );
    assert!(
        !repo.join("task-ran.txt").exists(),
        "no task runs without the setting"
    );
}

/// A parked merge whose source conflict went away while the built files still conflict
/// is built again by the next command and lands,
/// with the line naming what is built and why.
#[test]
fn a_parked_merge_whose_source_conflict_went_away_is_built_again_and_lands() {
    let fixture: Fixture = fixture("built-files-parked-retry");
    let repo: PathBuf =
        conflicting_built_file_repository(&fixture, "cp plugin/src.txt plugin/built.txt", true);
    let parked = run_wrapped(&fixture, repo.as_path(), &["merge", "--no-edit", "topic"]);
    let parked_said: String = stderr_of(&parked);
    assert_eq!(
        parked.code,
        Some(1),
        "the first merge is parked: {parked_said}"
    );
    assert!(
        parked_said.contains("parked on refs/cli-git/kept/"),
        "the first merge parks: {parked_said}"
    );
    assert!(
        !parked_said.contains("running task"),
        "the first merge runs no build while another path conflicts: {parked_said}"
    );
    std::fs::write(repo.join("other.txt"), b"topic other\n").expect("other");
    git(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--all",
            "--message=main takes topic other",
        ],
    );
    let landed = run_wrapped(&fixture, repo.as_path(), &["status", "--short"]);
    let said: String = stderr_of(&landed);
    assert_eq!(landed.code, Some(0), "the later command lands it: {said}");
    assert!(
        said.contains("rebuilding conflicted built files plugin/built.txt"),
        "the line names what is being built: {said}"
    );
    assert!(
        said.contains("running task demo"),
        "the line names the task that builds it: {said}"
    );
    assert!(
        said.contains("because the merge conflicts only on those built files"),
        "the line says why it builds: {said}"
    );
    assert!(
        said.contains("the parked merge saved on refs/cli-git/kept/") && said.contains("landed"),
        "the line says the parked merge landed: {said}"
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("plugin/built.txt")).expect("built file"),
        TOPIC_SOURCE,
        "the landed merge holds the bytes the task built"
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("other.txt")).expect("other file"),
        "topic other\n",
        "the source conflict is settled in the landed merge"
    );
    assert_eq!(
        git(
            &fixture,
            repo.as_path(),
            &["rev-list", "--merges", "--count", "HEAD"]
        )
        .stdout,
        b"1\n",
        "one merge commit landed"
    );
}

/// A task that rewrites an existing file outside its pattern with the same length is noticed and makes a real conflict.
#[test]
fn a_task_that_rewrites_a_file_of_the_same_length_parks_the_merge() {
    let fixture: Fixture = fixture("built-files-same-length-rewrite");
    let repo: PathBuf = conflicting_built_file_repository(
        &fixture,
        "cp plugin/src.txt plugin/built.txt && printf 'other sourc\\n' > plugin/src.txt",
        false,
    );
    let merged = run_wrapped(&fixture, repo.as_path(), &["merge", "--no-edit", "topic"]);
    let said: String = stderr_of(&merged);
    assert_eq!(merged.code, Some(1), "the merge is parked: {said}");
    assert!(
        said.contains("task demo wrote other files") && said.contains("plugin/src.txt"),
        "the message names the task and the rewritten file: {said}"
    );
    assert!(
        said.contains("parked on refs/cli-git/kept/"),
        "the message says the merge is parked: {said}"
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("plugin/src.txt")).expect("source"),
        "base source\n",
        "the main checkout's source file is unchanged"
    );
}

/// The package value the main checkout holds,
/// so a build that read it instead of chromapm's link is noticed.
const MAIN_CHECKOUT_PACKAGE: &str = "from main checkout\n";

/// The package value the stand-in chromapm writes into the build folder.
const CHROMAPM_PACKAGE: &str = "from chromapm\n";

/// Put a package under the main checkout's root `node_modules`.
fn put_a_package_in_the_main_checkout(repo: &Path) {
    let package: PathBuf = repo.join("node_modules/dep");
    std::fs::create_dir_all(package.as_path()).expect("the main checkout's package folder");
    std::fs::write(package.join("value.txt"), MAIN_CHECKOUT_PACKAGE.as_bytes())
        .expect("the main checkout's package file");
}

/// Write the action the fixture's stand-in chromapm runs for `package-links`,
/// after it records the call.
/// This is a stand-in,
/// and no claim about the real chromapm rests on it.
fn write_package_links_action(
    fixture: &Fixture,
    script: &str,
) {
    executable(
        fixture.root.join("bin/chromapm-package-links").as_path(),
        script.as_bytes(),
    );
}

/// The build folders left in the merge's scratch directory.
fn build_folders_left_in_scratch(fixture: &Fixture) -> Vec<String> {
    let scratch: PathBuf = fixture
        .root
        .join("home/.local/state/monochromatic-git-policy-cli/scratch");
    return std::fs::read_dir(scratch.as_path())
        .map(|entries| {
            return entries
                .flatten()
                .map(|entry| return entry.file_name().to_string_lossy().into_owned())
                .filter(|name| return name.starts_with("built-files-"))
                .collect();
        })
        .unwrap_or_default();
}

/// A conflicted built file that reads a package gets it from the one `chromapm package-links` call,
/// with the build folder and the main checkout as its two folders,
/// and not from the main checkout's own package copied by the wrapper.
#[test]
fn a_conflict_built_file_gets_its_package_links_from_chromapm_once() {
    let fixture: Fixture = fixture("built-files-package-links");
    let repo: PathBuf = conflicting_built_file_repository(
        &fixture,
        "cat node_modules/dep/value.txt > plugin/built.txt",
        false,
    );
    put_a_package_in_the_main_checkout(repo.as_path());
    write_package_links_action(
        &fixture,
        "#!/bin/sh\nmkdir -p \"$3/node_modules/dep\"\nprintf 'from chromapm\\n' > \"$3/node_modules/dep/value.txt\"\nprintf 'chromapm package-links: noisy standard output\\n'\nprintf 'chromapm package-links: noisy standard error\\n' >&2\nexit 0\n",
    );
    let merged = run_wrapped(&fixture, repo.as_path(), &["merge", "--no-edit", "topic"]);
    let said: String = stderr_of(&merged);
    assert_eq!(merged.code, Some(0), "the merge lands: {said}");
    assert_eq!(
        std::fs::read_to_string(repo.join("plugin/built.txt")).expect("built file"),
        CHROMAPM_PACKAGE,
        "the built file read the package chromapm linked, not the main checkout's copy"
    );
    assert!(
        !said.contains("noisy standard"),
        "nothing of chromapm's own output reaches the person when it succeeded: {said}"
    );
    let calls: Vec<String> = chromapm_package_links_calls(&fixture);
    assert_eq!(
        calls.len(),
        1,
        "chromapm package-links was called once: {calls:?}"
    );
    let words: Vec<&str> = calls[0].split_whitespace().collect();
    assert_eq!(words.first(), Some(&"package-links"), "{calls:?}");
    let folder_at: usize = words
        .iter()
        .position(|word| return *word == "--folder")
        .expect("the call names the folder flag");
    let from_at: usize = words
        .iter()
        .position(|word| return *word == "--from")
        .expect("the call names the from flag");
    let folder: PathBuf = PathBuf::from(words[folder_at + 1]);
    let from: PathBuf = PathBuf::from(words[from_at + 1]);
    assert_eq!(
        std::fs::canonicalize(from.as_path()).expect("the from folder exists"),
        std::fs::canonicalize(repo.as_path()).expect("the repository exists"),
        "the from folder is the main checkout: {calls:?}"
    );
    let scratch: PathBuf = fixture
        .root
        .join("home/.local/state/monochromatic-git-policy-cli/scratch");
    assert!(
        folder.starts_with(scratch.as_path()),
        "the folder is the merge's build folder: {calls:?}"
    );
    assert!(
        folder
            .file_name()
            .and_then(|name| return name.to_str())
            .is_some_and(|name| return name.starts_with("built-files-")),
        "the folder is a merge build folder: {calls:?}"
    );
    assert!(
        !folder.exists(),
        "the build folder is gone once the merge ends: {calls:?}"
    );
    assert!(
        !words.contains(&"--leave-out"),
        "the wrapper asks for no leave-out of its own: {calls:?}"
    );
    remove(&fixture);
}

/// The task a conflict whose built file needs no package runs.
const NO_PACKAGE_TASK: &str = "cp plugin/src.txt plugin/built.txt";

/// The task a conflict whose built file needs a package runs.
const NEEDS_A_PACKAGE_TASK: &str = "cat node_modules/dep/value.txt > plugin/built.txt";

/// Write the stand-in chromapm that knows no `package-links`.
fn write_old_chromapm_action(fixture: &Fixture) {
    write_package_links_action(
        fixture,
        "#!/bin/sh\nprintf \"error: unrecognized subcommand 'package-links'\\n\" >&2\nexit 2\n",
    );
}

/// Write the stand-in chromapm that makes a partial folder,
/// removes it again,
/// and fails.
fn write_halfway_chromapm_action(fixture: &Fixture) {
    write_package_links_action(
        fixture,
        "#!/bin/sh\nmkdir -p \"$3/node_modules\"\nprintf 'partial\\n' > \"$3/node_modules/partial.txt\"\nrm -f \"$3/node_modules/partial.txt\"\nrmdir \"$3/node_modules\"\nprintf 'chromapm package-links: the copy failed halfway; nothing was left\\n' >&2\nexit 1\n",
    );
}

/// One merge over a built file with the named task.
fn merge_with_task(
    fixture: &Fixture,
    task: &str,
) -> (PathBuf, super::support_observation::Observed) {
    let repo: PathBuf = conflicting_built_file_repository(fixture, task, false);
    let merged = run_wrapped(fixture, repo.as_path(), &["merge", "--no-edit", "topic"]);
    return (repo, merged);
}

/// A merge without chromapm builds a built file that needs no package quietly.
#[test]
fn a_merge_without_chromapm_builds_a_file_that_needs_no_package_quietly() {
    let fixture: Fixture = fixture("built-files-no-chromapm-succeeds");
    remove_file_the_stand_in(&fixture);
    let (repo, merged) = merge_with_task(&fixture, NO_PACKAGE_TASK);
    let said: String = stderr_of(&merged);
    assert_eq!(merged.code, Some(0), "the merge lands: {said}");
    assert!(
        !said.contains("chromapm"),
        "nothing is said about chromapm when the task needed no packages: {said}"
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("plugin/built.txt")).expect("built file"),
        TOPIC_SOURCE,
        "the task built the file from the merged source"
    );
    remove(&fixture);
}

/// A merge without chromapm parks a built file that needs a package and names both reasons.
#[test]
fn a_merge_without_chromapm_parks_a_file_that_needs_a_package_and_names_both_reasons() {
    let fixture: Fixture = fixture("built-files-no-chromapm-parked");
    remove_file_the_stand_in(&fixture);
    let (repo, merged) = merge_with_task(&fixture, NEEDS_A_PACKAGE_TASK);
    let said: String = stderr_of(&merged);
    assert_eq!(merged.code, Some(1), "the merge is parked: {said}");
    assert!(
        said.contains("chromapm was not found") && said.contains("task demo failed"),
        "the reason names the missing chromapm and the failed task: {said}"
    );
    assert!(
        said.contains("parked on refs/cli-git/kept/"),
        "the merge takes its ordinary conflict path: {said}"
    );
    assert!(
        !repo.join(".git/MERGE_HEAD").exists(),
        "the parked merge leaves no open merge in the checkout"
    );
    remove(&fixture);
}

/// A chromapm too old to know `package-links` builds a file that needs no package quietly.
#[test]
fn an_old_chromapm_builds_a_file_that_needs_no_package_quietly() {
    let fixture: Fixture = fixture("built-files-old-chromapm-succeeds");
    write_old_chromapm_action(&fixture);
    let (repo, merged) = merge_with_task(&fixture, NO_PACKAGE_TASK);
    let said: String = stderr_of(&merged);
    assert_eq!(merged.code, Some(0), "the merge lands: {said}");
    assert!(
        !said.contains("chromapm"),
        "nothing is said about chromapm when the task needed no packages: {said}"
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("plugin/built.txt")).expect("built file"),
        TOPIC_SOURCE,
        "the task built the file from the merged source"
    );
    remove(&fixture);
}

/// A chromapm too old to know `package-links` parks a file that needs a package and names both reasons.
#[test]
fn an_old_chromapm_parks_a_file_that_needs_a_package_and_names_both_reasons() {
    let fixture: Fixture = fixture("built-files-old-chromapm-parked");
    write_old_chromapm_action(&fixture);
    let (repo, merged) = merge_with_task(&fixture, NEEDS_A_PACKAGE_TASK);
    let said: String = stderr_of(&merged);
    assert_eq!(merged.code, Some(1), "the merge is parked: {said}");
    assert!(
        said.contains("chromapm is too old to answer package-links")
            && said.contains("task demo failed"),
        "the reason names the old chromapm and the failed task: {said}"
    );
    assert!(
        said.contains("parked on refs/cli-git/kept/"),
        "the merge takes its ordinary conflict path: {said}"
    );
    assert!(
        !repo.join(".git/MERGE_HEAD").exists(),
        "the parked merge leaves no open merge in the checkout"
    );
    remove(&fixture);
}

/// A chromapm that fails halfway builds a file that needs no package and sees no partial folder.
#[test]
fn a_chromapm_that_fails_halfway_builds_a_file_that_sees_no_partial_folder_quietly() {
    let fixture: Fixture = fixture("built-files-chromapm-halfway-succeeds");
    write_halfway_chromapm_action(&fixture);
    let (repo, merged) = merge_with_task(
        &fixture,
        "if [ -e node_modules/partial.txt ]; then exit 7; fi; cp plugin/src.txt plugin/built.txt",
    );
    let said: String = stderr_of(&merged);
    assert_eq!(merged.code, Some(0), "the merge lands: {said}");
    assert!(
        !said.contains("chromapm"),
        "nothing is said about chromapm when the task needed no packages: {said}"
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("plugin/built.txt")).expect("built file"),
        TOPIC_SOURCE,
        "the task built the file and saw no partial folder"
    );
    remove(&fixture);
}

/// A chromapm that fails halfway parks a file that needs a package and names both reasons.
#[test]
fn a_chromapm_that_fails_halfway_parks_a_file_that_needs_a_package_and_names_both_reasons() {
    let fixture: Fixture = fixture("built-files-chromapm-halfway-parked");
    write_halfway_chromapm_action(&fixture);
    let (repo, merged) = merge_with_task(&fixture, NEEDS_A_PACKAGE_TASK);
    let said: String = stderr_of(&merged);
    assert_eq!(merged.code, Some(1), "the merge is parked: {said}");
    assert!(
        said.contains("chromapm package-links --folder")
            && said.contains("failed (1):")
            && said.contains("the copy failed halfway")
            && said.contains("task demo failed"),
        "the reason names chromapm, its failure and the failed task: {said}"
    );
    assert!(
        said.contains("parked on refs/cli-git/kept/"),
        "the merge takes its ordinary conflict path: {said}"
    );
    assert!(
        !repo.join(".git/MERGE_HEAD").exists(),
        "the parked merge leaves no open merge in the checkout"
    );
    assert!(
        build_folders_left_in_scratch(&fixture).is_empty(),
        "the build folder is removed: {:?}",
        build_folders_left_in_scratch(&fixture)
    );
    remove(&fixture);
}

/// Remove the fixture's stand-in chromapm.
fn remove_file_the_stand_in(fixture: &Fixture) {
    std::fs::remove_file(fixture.root.join("bin/chromapm")).expect("the stand-in chromapm");
}
