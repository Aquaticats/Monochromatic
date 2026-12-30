//! What:
//!  The compiled root-part command run against a disposable Git repository.
//! Why:
//!  The command's version tags,
//!  Git tree read and exit statuses are exercised together only by running it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node bin/report-root-part-changed.ts v1 v2
//! ```

/// Import the shared Git program name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { gitProgram } from './rented-commit-git-query.ts';
/// ```
use git_policy_cli_container_tests::rented_commit_git_query::GIT_PROGRAM;
/// Import the bounded captured child runner for fixture Git and the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { outputOfWithinBound } from './shared-program-runner.ts';
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// Import the path types used by fixture folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the process command builder for the compiled command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;
/// Import the duration type for fixture Git bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const deadline = 60_000;
/// ```
use std::time::Duration;

/// The fixture crate manifest with the library root.
const FIXTURE_MANIFEST: &str = "[lib]\nname = \"git_policy_cli\"\npath = \"src/lib.rs\"\n";
/// The root-handler module path under the fixture crate's source folder.
const ROOT_MODULE: &str = "package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/running_the_root_handler_and_the_sweep_it_begins/mod.rs";
/// The parent module path that declares the root-handler module.
const PARENT_MODULE: &str =
    "package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/mod.rs";
/// The fixture library root.
const LIB_ROOT: &str = "package/git-policy/cli/src/lib.rs";
/// The fixture shared source file.
const SHARED_SOURCE: &str = "package/git-policy/cli/src/shared.rs";
/// The fixture unreached source file.
const UNUSED_SOURCE: &str = "package/git-policy/cli/src/unused.rs";

/// Make a disposable folder under the package target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scratch = () => mkdtemp(join(crateTarget, 'root-part-cli-'));
/// ```
fn scratch_folder() -> tempfile::TempDir {
    let target: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(target.as_path()).expect("the crate target folder exists");
    return tempfile::Builder::new()
        .prefix("root-part-cli-")
        .tempdir_in(target.as_path())
        .expect("the fixture folder is made");
}

/// Write one fixture file and its parent folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeFile = (root: string, path: string, text: string) => writeFileSync(join(root, path), text);
/// ```
fn write_fixture_file(
    root: &Path,
    relative: &str,
    text: &str,
) {
    let path: PathBuf = root.join(relative);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("the fixture parent folder exists");
    }
    std::fs::write(path.as_path(), text).expect("the fixture file is written");
}

/// The isolated environment a fixture Git command receives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env = { PATH: '/usr/bin:/bin', HOME, GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL, ... };
/// ```
fn fixture_environment(
    home: &Path,
    config: &Path,
) -> Vec<(String, String)> {
    return vec![
        (String::from("PATH"), String::from("/usr/bin:/bin")),
        (String::from("HOME"), home.to_string_lossy().into_owned()),
        (String::from("GIT_CONFIG_NOSYSTEM"), String::from("1")),
        (
            String::from("GIT_CONFIG_GLOBAL"),
            config.to_string_lossy().into_owned(),
        ),
        (
            String::from("GIT_AUTHOR_NAME"),
            String::from("Root Part Test"),
        ),
        (
            String::from("GIT_AUTHOR_EMAIL"),
            String::from("root-part@example.invalid"),
        ),
        (
            String::from("GIT_COMMITTER_NAME"),
            String::from("Root Part Test"),
        ),
        (
            String::from("GIT_COMMITTER_EMAIL"),
            String::from("root-part@example.invalid"),
        ),
    ];
}

/// Run one plain fixture Git command and require success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const git = (root, env, args) => execFileSync('git', args, { cwd: root, env });
/// ```
fn run_git(
    root: &Path,
    environment: &[(String, String)],
    args: &[&str],
) {
    let mut command: Command = Command::new(GIT_PROGRAM);
    command.args(args);
    command.current_dir(root);
    command.env_clear();
    for (name, value) in environment {
        command.env(name, value);
    }
    let output =
        output_of_within_bound(&mut command, Duration::from_secs(60)).expect("fixture git starts");
    assert!(
        output.status.success(),
        "fixture git {args:?} failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// Run the compiled command in the fixture repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runCommand = (root, env, from, to) => spawnSync(commandBinary, [from, to], { cwd: root, env });
/// ```
fn run_report(
    root: &Path,
    environment: &[(String, String)],
    from: &str,
    to: &str,
) -> std::process::Output {
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_report_root_part_changed"));
    command.current_dir(root);
    command.env_clear();
    for (name, value) in environment {
        command.env(name, value);
    }
    command.arg(from);
    command.arg(to);
    return output_of_within_bound(&mut command, Duration::from_secs(60))
        .expect("the report command starts");
}

/// The command answers a reached change with status one and an unreached change with status zero.
#[test]
fn root_part_changed_command_reads_version_tags_and_reports_reached_changes() {
    let scratch: tempfile::TempDir = scratch_folder();
    let repository: PathBuf = scratch.path().join("repo");
    let home: PathBuf = scratch.path().join("home");
    let config: PathBuf = scratch.path().join("gitconfig");
    std::fs::create_dir_all(repository.as_path()).expect("the fixture repo folder exists");
    std::fs::create_dir_all(home.as_path()).expect("the fixture home exists");
    std::fs::write(config.as_path(), "").expect("the fixture git config is written");
    let environment: Vec<(String, String)> = fixture_environment(home.as_path(), config.as_path());
    run_git(
        repository.as_path(),
        environment.as_slice(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    write_fixture_file(
        repository.as_path(),
        "package/git-policy/cli/Cargo.toml",
        FIXTURE_MANIFEST,
    );
    write_fixture_file(
        repository.as_path(),
        LIB_ROOT,
        "pub mod removing_a_worktree_clone_and_settling_what_it_leaves;\npub mod shared;\npub mod unused;\n",
    );
    write_fixture_file(
        repository.as_path(),
        PARENT_MODULE,
        "pub mod running_the_root_handler_and_the_sweep_it_begins;\n",
    );
    write_fixture_file(
        repository.as_path(),
        ROOT_MODULE,
        "use crate::shared::called;\n",
    );
    write_fixture_file(
        repository.as_path(),
        SHARED_SOURCE,
        "pub fn called() { 1; }\n",
    );
    write_fixture_file(repository.as_path(), UNUSED_SOURCE, "pub fn other() {}\n");
    run_git(repository.as_path(), environment.as_slice(), &["add", "-A"]);
    run_git(
        repository.as_path(),
        environment.as_slice(),
        &["commit", "--quiet", "--message=first"],
    );
    run_git(
        repository.as_path(),
        environment.as_slice(),
        &["tag", "monochromatic-git-policy-cli-v0.1.0"],
    );
    write_fixture_file(
        repository.as_path(),
        SHARED_SOURCE,
        "pub fn called() { 2; }\n",
    );
    run_git(
        repository.as_path(),
        environment.as_slice(),
        &["commit", "--quiet", "--all", "--message=second"],
    );
    run_git(
        repository.as_path(),
        environment.as_slice(),
        &["tag", "monochromatic-git-policy-cli-v0.2.0"],
    );
    write_fixture_file(
        repository.as_path(),
        UNUSED_SOURCE,
        "pub fn other() {}\npub fn more() {}\n",
    );
    run_git(
        repository.as_path(),
        environment.as_slice(),
        &["commit", "--quiet", "--all", "--message=third"],
    );
    run_git(
        repository.as_path(),
        environment.as_slice(),
        &["tag", "monochromatic-git-policy-cli-v0.3.0"],
    );
    let changed = run_report(
        repository.as_path(),
        environment.as_slice(),
        "0.1.0",
        "0.2.0",
    );
    assert_eq!(changed.status.code(), Some(1));
    let changed_text: String = String::from_utf8_lossy(changed.stdout.as_slice()).into_owned();
    assert!(changed_text.contains(SHARED_SOURCE), "{changed_text}");
    assert!(
        changed_text.contains("not checked: Cargo.lock"),
        "{changed_text}"
    );
    assert!(
        changed_text.contains("not checked: compiler or toolchain version"),
        "{changed_text}"
    );
    let unchanged = run_report(
        repository.as_path(),
        environment.as_slice(),
        "0.2.0",
        "0.3.0",
    );
    assert_eq!(unchanged.status.code(), Some(0));
    let unchanged_text: String = String::from_utf8_lossy(unchanged.stdout.as_slice()).into_owned();
    assert!(
        unchanged_text.contains("no file root's code can reach changed"),
        "{unchanged_text}"
    );
    assert!(!unchanged_text.contains(UNUSED_SOURCE), "{unchanged_text}");
}
