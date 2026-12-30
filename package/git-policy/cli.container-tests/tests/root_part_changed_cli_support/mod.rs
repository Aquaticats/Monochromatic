//! What:
//!  Shared fixture helpers for the compiled root-part command tests.
//! Why:
//!  More than one test target runs the command against disposable Git repositories,
//!  and each needs the same isolated environment and file writers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { fixtureEnvironment, runGit, runReport, writeFixtureFile } from './support.ts';
//! ```

/// Import the shared Git program name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { gitProgram } from '../src/rented-commit-git-query.ts';
/// ```
use git_policy_cli_container_tests::rented_commit_git_query::GIT_PROGRAM;
/// Import the bounded captured child runner for fixture Git and the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { outputOfWithinBound } from 'monochromatic-starting-and-watching-programs';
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixtureManifest = '[lib]\nname = "git_policy_cli"\npath = "src/lib.rs"\n';
/// ```
pub const FIXTURE_MANIFEST: &str = "[lib]\nname = \"git_policy_cli\"\npath = \"src/lib.rs\"\n";
/// The root-handler module path under the fixture crate's source folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rootModule = 'package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/running_the_root_handler_and_the_sweep_it_begins/mod.rs';
/// ```
pub const ROOT_MODULE: &str = "package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/running_the_root_handler_and_the_sweep_it_begins/mod.rs";
/// The parent module path that declares the root-handler module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parentModule = 'package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/mod.rs';
/// ```
pub const PARENT_MODULE: &str =
    "package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/mod.rs";
/// The fixture library root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const libRoot = 'package/git-policy/cli/src/lib.rs';
/// ```
pub const LIB_ROOT: &str = "package/git-policy/cli/src/lib.rs";
/// The fixture shared source file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sharedSource = 'package/git-policy/cli/src/shared.rs';
/// ```
pub const SHARED_SOURCE: &str = "package/git-policy/cli/src/shared.rs";
/// The fixture unreached source file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unusedSource = 'package/git-policy/cli/src/unused.rs';
/// ```
pub const UNUSED_SOURCE: &str = "package/git-policy/cli/src/unused.rs";

/// Make a disposable folder under the package target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scratch = () => mkdtemp(join(crateTarget, 'root-part-cli-'));
/// ```
pub fn scratch_folder() -> tempfile::TempDir {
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
pub fn write_fixture_file(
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
pub fn fixture_environment(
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
pub fn run_git(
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
pub fn run_report(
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
