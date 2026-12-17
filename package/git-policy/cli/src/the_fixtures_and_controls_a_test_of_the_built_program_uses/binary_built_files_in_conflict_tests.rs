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

use super::support_fixture_directories::fixture;
use super::support_fixture_service::Fixture;
use super::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_wrapped,
    stderr_of,
};
use std::path::PathBuf;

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
    std::fs::write(
        repo.join("mise.toml"),
        format!(
            "monorepo_root = true\n\n[monorepo]\nconfig_roots = [\"package/*/*\"]\n\n[tasks.{TASK_NAME}]\nrun = \"{task_command_line}\"\n"
        ),
    )
    .expect("mise.toml");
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
    let paths: [&str; 5] = [
        "mise.toml",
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
/// the merge names the task on standard error,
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
    let trusted_configs: PathBuf = fixture.root.join("home/.local/state/mise/trusted-configs");
    let trusted_names: Vec<String> = std::fs::read_dir(trusted_configs.as_path())
        .map(|entries| {
            return entries
                .flatten()
                .map(|entry| return entry.file_name().to_string_lossy().into_owned())
                .filter(|name| return name.contains("built-files-"))
                .collect();
        })
        .unwrap_or_default();
    assert!(
        trusted_names.is_empty(),
        "the task's build folder was not added to the person's trusted-configs list: {trusted_names:?}"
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

/// A task that fails makes the merge a real conflict,
/// says which task failed and keeps the failure's reason on standard error,
/// and leaves the build folder out of the main checkout.
#[test]
fn a_failed_build_ends_as_a_real_conflict_and_says_why() {
    let fixture: Fixture = fixture("built-files-failure");
    let repo: PathBuf = conflicting_built_file_repository(&fixture, "exit 3", false);
    let merged = run_wrapped(&fixture, repo.as_path(), &["merge", "--no-edit", "topic"]);
    let said: String = stderr_of(&merged);
    assert_ne!(merged.code, Some(0), "the merge conflicts: {said}");
    assert!(
        said.contains("task demo failed"),
        "the message names the task and that it failed: {said}"
    );
    assert!(
        repo.join(".git/MERGE_HEAD").exists(),
        "the merge is left open as real Git leaves a conflict"
    );
}

/// A task that writes a file outside its built pattern makes the merge a real conflict,
/// names the file,
/// and the other file was written only in the separate folder.
#[test]
fn a_task_that_writes_another_file_makes_a_real_conflict() {
    let fixture: Fixture = fixture("built-files-extra-file");
    let repo: PathBuf = conflicting_built_file_repository(
        &fixture,
        "cp plugin/src.txt plugin/built.txt && cp plugin/src.txt stray.txt",
        false,
    );
    let merged = run_wrapped(&fixture, repo.as_path(), &["merge", "--no-edit", "topic"]);
    let said: String = stderr_of(&merged);
    assert_ne!(merged.code, Some(0), "the merge conflicts: {said}");
    assert!(
        said.contains("task demo wrote other files") && said.contains("stray.txt"),
        "the message names the task and the other file: {said}"
    );
    assert!(
        repo.join(".git/MERGE_HEAD").exists(),
        "the merge is left open as real Git leaves a conflict"
    );
    assert!(
        !repo.join("stray.txt").exists(),
        "the separate folder kept the other file out of the main checkout"
    );
}

/// A conflict outside the built pattern is a real conflict,
/// and the configured task does not run.
#[test]
fn a_conflict_outside_the_built_pattern_runs_no_task() {
    let fixture: Fixture = fixture("built-files-other-conflict");
    let repo: PathBuf = conflicting_built_file_repository(&fixture, "touch task-ran.txt", true);
    let merged = run_wrapped(&fixture, repo.as_path(), &["merge", "--no-edit", "topic"]);
    let said: String = stderr_of(&merged);
    assert_ne!(merged.code, Some(0), "the merge conflicts: {said}");
    assert!(
        repo.join(".git/MERGE_HEAD").exists(),
        "the merge stays open as native Git leaves a conflict"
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

/// A build folder that cannot be made makes the merge a real conflict and says why.
#[test]
fn a_build_folder_that_cannot_be_made_ends_as_a_real_conflict() {
    let fixture: Fixture = fixture("built-files-no-folder");
    let repo: PathBuf =
        conflicting_built_file_repository(&fixture, "cp plugin/src.txt plugin/built.txt", false);
    let home: PathBuf = fixture.root.join("home");
    let _removed = std::fs::remove_dir_all(home.as_path());
    std::fs::write(home.as_path(), b"not a folder\n").expect("a file where HOME should be");
    let merged = run_wrapped(&fixture, repo.as_path(), &["merge", "--no-edit", "topic"]);
    let said: String = stderr_of(&merged);
    assert_ne!(merged.code, Some(0), "the merge conflicts: {said}");
    assert!(
        said.contains("could not be made"),
        "the message says the folder could not be made: {said}"
    );
    assert!(
        repo.join(".git/MERGE_HEAD").exists(),
        "the merge is left open as real Git leaves a conflict"
    );
}

/// Without the setting a built-file conflict is left as real Git leaves it.
#[test]
fn without_the_setting_a_built_file_conflict_stays_a_real_conflict() {
    let fixture: Fixture = fixture("built-files-no-setting");
    let repo: PathBuf = conflicting_built_file_repository(&fixture, "touch task-ran.txt", false);
    std::fs::write(
        repo.join("monochromatic-git-policy-cli.config.jsonc"),
        b"{}\n",
    )
    .expect("configuration without builtFiles");
    let merged = run_wrapped(&fixture, repo.as_path(), &["merge", "--no-edit", "topic"]);
    let said: String = stderr_of(&merged);
    assert_ne!(merged.code, Some(0), "the merge conflicts: {said}");
    assert!(
        repo.join(".git/MERGE_HEAD").exists(),
        "the merge stays open as native Git leaves a conflict"
    );
    assert!(
        !repo.join("task-ran.txt").exists(),
        "no task runs without the setting"
    );
}
