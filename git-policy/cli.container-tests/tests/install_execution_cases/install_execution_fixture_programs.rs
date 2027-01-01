//! What:
//!  Disposable fixture folders,
//!  native stand-in symlinks and plain Git repository setup.
//! Why:
//!  The Rust install tests run no shell or Node fixture program,
//!  isolate an explicit temporary home,
//!  and create throwaway Git checkouts with plain `git`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fixture helper functions of stand-in-install-programs-for-tests.ts
//! ```

/// Import `Path` and `PathBuf` for fixture locations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import `Duration` for the bounded fixture Git bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // deadlineMilliseconds
/// ```
use std::time::Duration;
/// Import `Command` and `Output` for plain fixture Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};
/// Import the supervisor bound for each fixture Git command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await runGateCommandOrThrow(...)
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;

/// What:
///  `scratch_directory` creates a disposable folder under the crate's build directory.
///  Its sibling `tempfile::tempdir` uses the system temporary directory,
///  which the repository's rule `ATH` avoids.
/// Why:
///  Every fixture stays in the build directory and is removed on drop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directory = await mkdtemp(join(crateTarget, prefix));
/// ```
pub fn scratch_directory(prefix: &str) -> tempfile::TempDir {
    // `target` is the crate's build directory.
    let target: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    // `create_dir_all` makes the build directory when the runner did not.
    std::fs::create_dir_all(target.as_path()).expect("the crate target folder exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(target.as_path())
        .expect("the disposable fixture folder is created");
}

/// What:
///  `link_stand_in` creates one symlink named `name` to the native stand-in binary.
/// Why:
///  The install fixture puts these names first on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await symlink(standInProgram, join(folder, name));
/// ```
pub fn link_stand_in(
    folder: &Path,
    name: &str,
) {
    // `destination` is the program path the fixture PATH lookup asks for.
    let destination: PathBuf = folder.join(name);
    // `source` is the compiled native helper executable.
    let source: &str = env!("CARGO_BIN_EXE_install_execution_program_stand_in");
    // `symlink` points the fixture name at the helper binary.
    std::os::unix::fs::symlink(source, destination.as_path())
        .expect("the native stand-in symlink is created");
}

/// What:
///  `fixture_git_environment` builds the isolated environment plain fixture Git receives.
///  Its sibling would inherit the host's Git configuration and identity.
/// Why:
///  Fixture commits never read the account's Git configuration or a wrapper on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fixtureGitEnvironment()
/// ```
pub fn fixture_git_environment(home: &Path) -> Vec<(String, String)> {
    // `home_text` is the fixture home folder text.
    let home_text: String = home.to_string_lossy().into_owned();
    // `environment` holds the complete child environment pairs.
    let environment: Vec<(String, String)> = vec![
        (String::from("PATH"), String::from("/usr/bin:/bin")),
        (String::from("HOME"), home_text),
        (String::from("GIT_CONFIG_NOSYSTEM"), String::from("1")),
        (String::from("GIT_CONFIG_GLOBAL"), String::from(git_policy_cli_container_tests::fixture_global_git_configuration::FIXTURE_GLOBAL_CONFIG)),
        (
            String::from("GIT_AUTHOR_NAME"),
            String::from("Install Test"),
        ),
        (
            String::from("GIT_AUTHOR_EMAIL"),
            String::from("install-test@example.invalid"),
        ),
        (
            String::from("GIT_COMMITTER_NAME"),
            String::from("Install Test"),
        ),
        (
            String::from("GIT_COMMITTER_EMAIL"),
            String::from("install-test@example.invalid"),
        ),
    ];
    return environment;
}

/// What:
///  `plain_git_output` runs one plain `git` command in a fixture folder with an isolated environment and a bound.
/// Why:
///  Fixture repository setup and post-install reads never use the wrapper on the host's `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureGit({ directory, args }): Promise<string>
/// ```
pub fn plain_git_output(
    working_directory: &Path,
    home: &Path,
    args: &[&str],
) -> Output {
    // `command` builds plain git with no shell.
    let mut command: Command = Command::new("git");
    command.args(args);
    command.env_clear();
    for (name, value) in fixture_git_environment(home) {
        command.env(name, value);
    }
    command.current_dir(working_directory);
    // `completed` is the bounded child output.
    let completed: Output = output_of_within_bound(&mut command, Duration::from_secs(60))
        .expect("plain fixture git answers within its bound");
    // `success` requires a zero exit status.
    assert!(
        completed.status.success(),
        "plain fixture git {args:?} failed: {}",
        String::from_utf8_lossy(completed.stderr.as_slice())
    );
    return completed;
}

/// What:
///  `plain_git_stdout` returns one plain Git command's standard output text.
/// Why:
///  Repository state questions read Git's printed text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await fixtureGit({ directory, args })).stdout
/// ```
pub fn plain_git_stdout(
    working_directory: &Path,
    home: &Path,
    args: &[&str],
) -> String {
    // `completed` is the completed plain Git command.
    let completed: Output = plain_git_output(working_directory, home, args);
    // `from_utf8_lossy` decodes Git's output as text.
    return String::from_utf8_lossy(completed.stdout.as_slice()).into_owned();
}

/// What:
///  `plain_git_lines` splits Git's nonempty output lines.
/// Why:
///  Commit subjects and staged path lists are printed one per line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// output.split('\n').filter(line => line !== '')
/// ```
pub fn plain_git_lines(
    working_directory: &Path,
    home: &Path,
    args: &[&str],
) -> Vec<String> {
    // `text` owns the command's standard output.
    let text: String = plain_git_stdout(working_directory, home, args);
    // `lines` collects the nonempty printed lines.
    let mut lines: Vec<String> = Vec::new();
    for line in text.split('\n') {
        if !line.is_empty() {
            lines.push(line.to_owned());
        }
    }
    return lines;
}
