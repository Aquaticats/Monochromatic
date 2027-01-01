//! What:
//!  Replays captured `readOrEmpty` and `gitCommonDirectory` cases against disposable roots.
//! Why:
//!  The installation helpers read a file and ask Git for the common directory;
//!  both need file-error and Git-refusal coverage without touching a real installation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Replay file-operations.json cases through the ported functions and disposable roots.
//! ```

/// Import the shared fixture helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadFixture, cases, ... } from './support.ts';
/// ```
use crate::installation_fixture_support::{
    case_input,
    case_name,
    cases,
    expected,
    expected_value,
    load_fixture,
    operation,
    string_field,
    disposable_fixture_parent,
};
/// Import the shared refusal type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // NativeGateError is the captured refusal class.
/// ```
use git_policy_cli_container_tests::git_not_a_repository_sentence::normalize_git_not_a_repository_sentence;
use git_policy_cli_container_tests::installation_gate_error::InstallationGateError;
/// Import the file reader under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { read_or_empty } from 'git_policy_cli_container_tests';
/// ```
use git_policy_cli_container_tests::installation_steps::read_or_empty;
/// Import the Git common-directory query under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { git_common_directory_within } from 'git_policy_cli_container_tests';
/// ```
use git_policy_cli_container_tests::installation_git_common_directory::git_common_directory_within;
/// Import JSON values for captured fixture records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON fixture trees.
/// ```
use serde_json::Value;
/// Import `Path` and `PathBuf` for disposable paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import `Duration` for the Git query bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // timeout: deadlineMilliseconds
/// ```
use std::time::Duration;
/// Import `Command` to create the disposable Git repository with plain `git`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { execFileSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};
/// Import the watch library to run fixture Git with a bound and cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await runGateCommand(...)
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;

/// What:
///  `replace_detail_after` replaces the documented runtime detail after one marker.
/// Why:
///  The captured fixture stores `<os error>` instead of Node's OS wording,
///  while the message prefix remains exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceDetailAfter(text: string, marker: string, replacement: string): string
/// ```
fn replace_detail_after(
    text: &str,
    marker: &str,
    replacement: &str,
) -> String {
    // What: `position` finds the marker when the sentence reaches that detail.
    // Why:
    //  Only the detail after the marker is normalized.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const position = text.indexOf(marker);
    // ```
    let position: Option<usize> = text.find(marker);
    // What: `Some(index)` carries the found byte offset.
    // Why:
    //  The stable prefix ends at the marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (position === -1) return text;
    // ```
    let Some(index) = position else {
        // What: `.to_owned()` copies the unchanged sentence.
        // Why:
        //  No detail marker matched.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return text;
        // ```
        return text.to_owned();
    };
    // What: `prefix_end` is the byte offset just after the marker.
    // Why:
    //  The placeholder replaces only the detail after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefixEnd = position + marker.length;
    // ```
    let prefix_end: usize = index + marker.len();
    // What: `format!` joins the exact prefix with the placeholder.
    // Why:
    //  The fixture compares the stable sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.slice(0, prefixEnd) + replacement;
    // ```
    return format!("{}{replacement}", &text[..prefix_end]);
}

/// What:
///  `normalized_message` replaces the disposable root and OS detail placeholders.
/// Why:
///  The fixture cannot hold a scratch path or Node's underlying OS error text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizedMessage(message: string, root: string): string { ... }
/// ```
fn normalized_message(
    message: &str,
    root: &Path,
) -> String {
    // What: `root_text` borrows the disposable root as text.
    // Why:
    //  Every scratch path in the sentence becomes `<root>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rootText = root;
    // ```
    let root_text: std::borrow::Cow<'_, str> = root.to_string_lossy();
    // What: `.replace` swaps every occurrence of the root with the placeholder.
    // Why:
    //  The captured path prefix remains exact around it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rooted = message.replaceAll(rootText, '<root>');
    // ```
    let rooted: String = message.replace(root_text.as_ref(), "<root>");
    // What: Normalize the OS read detail after the captured marker.
    // Why:
    //  Rust and Node word OS errors differently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rooted.replace(/could not be read: .*/, 'could not be read: <os error>');
    // ```
    return replace_detail_after(rooted.as_str(), "could not be read: ", "<os error>");
}

/// What:
///  `replay_read_case` materializes and checks one captured `readOrEmpty` case.
/// Why:
///  The captured cases cover missing files,
///  empty files,
///  UTF-8 text and directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replayReadCase(item: Value): void { ... }
/// ```
fn replay_read_case(item: &Value) {
    // What: `scratch` is an exclusive disposable folder under the crate target.
    // Why:
    //  No test touches the repository's own files or the system temporary directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = mkdtemp(join(targetDir, 'installation-file-read-'));
    // ```
    let scratch =
        tempfile::tempdir_in(disposable_fixture_parent()).expect("disposable read root is created");
    // What: `subject` is the path read for this case.
    // Why:
    //  Every state is materialized at this one path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const subject = join(scratch, 'subject');
    // ```
    let subject: PathBuf = scratch.path().join("subject");
    // What: `state` borrows the captured file state record.
    // Why:
    //  Its kind decides what the test creates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = item.input.state;
    // ```
    let state: &Value = case_input(item).get("state").expect("captured read state");
    // What: `state_kind` borrows the state kind.
    // Why:
    //  The test materializes only the named state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stateKind = state.kind;
    // ```
    let state_kind: &str = string_field(state, "kind");
    // What: Create a regular file when the fixture asks for one.
    // Why:
    //  The reader returns its exact text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stateKind === 'file') writeFileSync(subject, state.text);
    // ```
    if state_kind == "file" {
        // What: `file_text` borrows the captured file contents.
        // Why:
        //  The reader must return these exact bytes decoded as UTF-8.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fileText = state.text;
        // ```
        let file_text: &str = string_field(state, "text");
        // What: Write the captured text to the disposable path.
        // Why:
        //  The reader sees a present file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeFileSync(subject, fileText);
        // ```
        std::fs::write(subject.as_path(), file_text.as_bytes())
            .expect("read fixture file is written");
    }
    // What: Create a directory when the fixture asks for one.
    // Why:
    //  A directory is present but unreadable as text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stateKind === 'directory') mkdirSync(subject);
    // ```
    if state_kind == "directory" {
        std::fs::create_dir(subject.as_path()).expect("read fixture directory is created");
    }
    // What: `actual` is the Result of reading the disposable path.
    // Why:
    //  Missing and present files return text; a directory returns a refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actual = await readOrEmpty({ path: subject });
    // ```
    let actual: Result<String, InstallationGateError> = read_or_empty(subject.as_path());
    // What: `expected_object` borrows the expected member.
    // Why:
    //  It decides whether this case expects text or refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectedObject = item.expected;
    // ```
    let expected_object: &Value = expected(item);
    // What: Match the result shape.
    // Why:
    //  Captured cases include success and rejection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (expectedObject.error) { ... } else { ... }
    // ```
    match actual {
        Ok(text) => {
            // What: Compare the returned text with the captured value.
            // Why:
            //  The reader must preserve line endings and Unicode.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(text).toBe(item.expected.value);
            // ```
            assert_eq!(
                Value::from(text),
                *expected_value(item),
                "{}",
                case_name(item)
            );
        }
        Err(error) => {
            // What: `expected_error` borrows the captured refusal fields.
            // Why:
            //  Both the class name and normalized sentence are checked.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const expectedError = expectedObject.error;
            // ```
            let expected_error: &Value = expected_object
                .get("error")
                .expect("captured refusal has an error object");
            // What: `expected_name` borrows the recorded class name.
            // Why:
            //  The port reports NativeGateError.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const expectedName = expectedError.name;
            // ```
            let expected_name: &str = string_field(expected_error, "name");
            // What: `expected_message` borrows the recorded sentence.
            // Why:
            //  The prefix must stay exact while the OS detail is normalized.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const expectedMessage = expectedError.message;
            // ```
            let expected_message: &str = string_field(expected_error, "message");
            // What: Compare the produced error name.
            // Why:
            //  Callers distinguish NativeGateError.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(error.name).toBe(expectedName);
            // ```
            assert_eq!(error.name(), expected_name, "{}", case_name(item));
            // What: Compare the normalized sentence.
            // Why:
            //  The captured message names the file and refusal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(normalizedMessage(error.message, scratch)).toBe(expectedMessage);
            // ```
            assert_eq!(
                normalized_message(error.message(), scratch.path()),
                expected_message,
                "{}",
                case_name(item)
            );
        }
    }
}

/// What:
///  `run_plain_git` runs disposable fixture Git with an isolated environment.
/// Why:
///  The repository rule requires plain `git` and a fixture environment with no session bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// execFileSync('git', args, { cwd, env: { HOME, XDG_RUNTIME_DIR, GIT_CONFIG_NOSYSTEM, GIT_CONFIG_GLOBAL } });
/// ```
fn run_plain_git(
    repository: &Path,
    environment: &[(String, String)],
    args: &[&str],
) -> Output {
    // What: `command` builds a plain `git` child.
    // Why:
    //  The repository requires the program name, never an absolute Git path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command('git');
    // ```
    let mut command: Command = Command::new("git");
    // What: `.current_dir(repository)` sets only the child's working directory.
    // Why:
    //  Tests never change the process's own directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cwd: repository
    // ```
    command.current_dir(repository);
    // What: `.env_clear()` clears inherited variables for the child only.
    // Why:
    //  No fixture Git reads this session's bus address or real home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // env: environment
    // ```
    command.env_clear();
    // What: `for` sets each explicit fixture environment pair.
    // Why:
    //  Human Git configuration is isolated.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, value] of environment) command.env(name, value);
    // ```
    for (name, value) in environment {
        // What: `.env(name, value)` sets one variable in the child.
        // Why:
        //  It does not alter this process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.env(name, value);
        // ```
        command.env(name, value);
    }
    // What: `.args(args)` passes each argument whole with no shell.
    // Why:
    //  The fixture Git args are trusted literals passed as an array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.args(args);
    // ```
    command.args(args);
    // What: `.output()` runs and collects both streams.
    // Why:
    //  Fixture Git commands must finish before the next step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return spawnSync('git', args, { cwd, env });
    // ```
    return output_of_within_bound(&mut command, Duration::from_secs(60))
        .expect("fixture git runs");
}

/// What:
///  `prepare_fixture_git` creates one disposable repository with a linked worktree.
/// Why:
///  The captured Git common-directory cases use a main repository,
///  a linked worktree and a plain folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareFixtureGit(root: string): { repo: string; worktree: string; plain: string; environment: Map<string,string> }
/// ```
fn prepare_fixture_git(root: &Path) -> (PathBuf, PathBuf, PathBuf, Vec<(String, String)>) {
    // What: `repo` is the main disposable repository path.
    // Why:
    //  Its common Git directory is the captured answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repo = join(root, 'repo');
    // ```
    let repo: PathBuf = root.join("repo");
    // What: `worktree` is a linked worktree of that repository.
    // Why:
    //  A linked worktree shares the main repository's common Git directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktree = join(root, 'worktree');
    // ```
    let worktree: PathBuf = root.join("worktree");
    // What: `plain` is a folder that is not a Git repository.
    // Why:
    //  The captured query refuses it with Git's own status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plain = join(root, 'plain');
    // ```
    let plain: PathBuf = root.join("plain");
    // What: `home` is the fixture's separate home folder.
    // Why:
    //  Git must not read the account's global configuration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = join(root, 'home');
    // ```
    let home: PathBuf = root.join("home");
    // What: `runtime` is the fixture's private runtime folder.
    // Why:
    //  No fixture child needs this session's runtime directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = join(root, 'runtime');
    // ```
    let runtime: PathBuf = root.join("runtime");
    // What: Create the two fixture folders and top-level folder.
    // Why:
    //  Git needs the repository folder and the main folder to exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(repo, { recursive: true }); mkdirSync(plain, { recursive: true }); mkdirSync(home); mkdirSync(runtime);
    // ```
    std::fs::create_dir_all(repo.as_path()).expect("fixture repo folder is created");
    std::fs::create_dir_all(plain.as_path()).expect("fixture plain folder is created");
    std::fs::create_dir_all(home.as_path()).expect("fixture home is created");
    std::fs::create_dir_all(runtime.as_path()).expect("fixture runtime is created");
    // What: `environment` holds only isolated Git settings and the fixture folders.
    // Why:
    //  The fixture Git cannot read real configuration or a session bus.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = { HOME: home, XDG_RUNTIME_DIR: runtime, GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: FIXTURE_GLOBAL_CONFIG };
    // ```
    let path: String = std::env::var("PATH").unwrap_or_default();
    let environment: Vec<(String, String)> = vec![
        (String::from("PATH"), path),
        (String::from("HOME"), home.to_string_lossy().into_owned()),
        (String::from("XDG_RUNTIME_DIR"), runtime.to_string_lossy().into_owned()),
        (String::from("GIT_CONFIG_NOSYSTEM"), String::from("1")),
        (String::from("GIT_CONFIG_GLOBAL"), String::from(git_policy_cli_container_tests::fixture_global_git_configuration::FIXTURE_GLOBAL_CONFIG)),
    ];
    // What: `init` creates the disposable main repository.
    // Why:
    //  The captured Git answers name its common Git directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runPlainGit(repo, environment, ['init', '--quiet']);
    // ```
    assert!(
        run_plain_git(repo.as_path(), environment.as_slice(), &["init", "--quiet"])
            .status
            .success(),
        "fixture git init succeeds"
    );
    // What: Write one tracked file.
    // Why:
    //  The fixture needs one commit for a worktree to attach.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(repo, 'a.txt'), 'a\n');
    // ```
    std::fs::write(repo.join("a.txt"), "a\n").expect("fixture file is written");
    // What: Stage the fixture file.
    // Why:
    //  The initial commit needs a staged path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runPlainGit(repo, environment, ['add', 'a.txt']);
    // ```
    assert!(
        run_plain_git(repo.as_path(), environment.as_slice(), &["add", "a.txt"])
            .status
            .success(),
        "fixture git add succeeds"
    );
    // What: Commit the fixture file with explicit identity and pathspec.
    // Why:
    //  Wrapper policy requires an explicit pathspec for commit-only enforcement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runPlainGit(repo, environment, ['-c', 'user.email=...', '-c', 'user.name=Fixture', 'commit', '--quiet', '--message=first', '--', 'a.txt']);
    // ```
    assert!(
        run_plain_git(
            repo.as_path(),
            environment.as_slice(),
            &[
                "-c",
                "user.email=fixture@example.invalid",
                "-c",
                "user.name=Fixture",
                "commit",
                "--quiet",
                "--message=first",
                "--",
                "a.txt",
            ],
        )
        .status
        .success(),
        "fixture git commit succeeds"
    );
    // What: Attach the linked worktree at a detached commit.
    // Why:
    //  Its common Git directory must match the main repository's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runPlainGit(repo, environment, ['worktree', 'add', '--quiet', '--detach', worktree]);
    // ```
    let worktree_text: String = worktree.to_string_lossy().into_owned();
    assert!(
        run_plain_git(
            repo.as_path(),
            environment.as_slice(),
            &[
                "worktree",
                "add",
                "--quiet",
                "--detach",
                worktree_text.as_str(),
            ],
        )
        .status
        .success(),
        "fixture git worktree succeeds"
    );
    // What: Return the three paths and the isolated child environment.
    // Why:
    //  The caller runs each captured repository kind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { repo, worktree, plain, environment };
    // ```
    return (repo, worktree, plain, environment);
}

/// What:
///  `replay_git_common_directory_case` checks each captured repository kind against a disposable fixture.
/// Why:
///  The captured query answers the common directory and refuses a non-repository with Git's last lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replayGitCommonDirectoryCase(item: Value, fixture: Fixture): void { ... }
/// ```
fn replay_git_common_directory_case(
    item: &Value,
    scratch: &Path,
    repo: &Path,
    worktree: &Path,
    plain: &Path,
    environment: &[(String, String)],
) {
    // What: `kind` borrows the captured repository kind.
    // Why:
    //  It selects which disposable path to ask about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kind = caseInput(item).repositoryKind;
    // ```
    let kind: &str = string_field(case_input(item), "repositoryKind");
    // What: `target` borrows one of the three fixture paths.
    // Why:
    //  The query receives the path matching the captured kind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = kind === 'main repository' ? repo : kind === 'linked worktree' ? worktree : plain;
    // ```
    let target: &Path = match kind {
        "main repository" => repo,
        "linked worktree" => worktree,
        "not a repository" => plain,
        other => panic!("unknown captured repository kind {other}"),
    };
    // What: `actual` queries the disposable checkout with the captured Git bound.
    // Why:
    //  The query is bounded and uses the fixture's isolated environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actual = await gitCommonDirectoryWithWithin({ repository: target, environment, deadline: ... });
    // ```
    let actual: Result<String, InstallationGateError> = git_common_directory_within(
        target.to_string_lossy().as_ref(),
        environment,
        Duration::from_millis(60_000),
    );
    // What: `expected_object` borrows the expected member.
    // Why:
    //  It decides whether this case expects a directory or refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectedObject = item.expected;
    // ```
    let expected_object: &Value = expected(item);
    // What: Match the result shape.
    // Why:
    //  Both main repository and linked worktree succeed, plain folder refuses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (expectedObject.error) { ... } else { ... }
    // ```
    match actual {
        Ok(directory) => {
            // What: `rooted` replaces the disposable root with the fixture placeholder.
            // Why:
            //  The captured output names `<root>`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const rooted = directory.replaceAll(scratch, '<root>');
            // ```
            let root_text: std::borrow::Cow<'_, str> = scratch.to_string_lossy();
            let rooted: String = directory.replace(root_text.as_ref(), "<root>");
            // What: Compare the rooted directory with the captured value.
            // Why:
            //  It proves the main repository and linked worktree share the same common directory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(rooted).toBe(item.expected.value);
            // ```
            assert_eq!(
                Value::from(rooted),
                *expected_value(item),
                "{}",
                case_name(item)
            );
        }
        Err(error) => {
            // What: `expected_error` borrows the captured refusal object.
            // Why:
            //  The error name and sentence are compared.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const expectedError = expectedObject.error;
            // ```
            let expected_error: &Value = expected_object
                .get("error")
                .expect("captured Git refusal has an error object");
            // What: `expected_name` borrows the recorded refusal class name.
            // Why:
            //  The port uses NativeGateError.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const expectedName = expectedError.name;
            // ```
            let expected_name: &str = string_field(expected_error, "name");
            // What: `expected_message` borrows the captured sentence.
            // Why:
            //  Git's status and last lines must match.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const expectedMessage = expectedError.message;
            // ```
            let expected_message: &str = string_field(expected_error, "message");
            // What: Check the produced refusal class.
            // Why:
            //  A failed Git query is a NativeGateError refusal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(error.name).toBe(expectedName);
            // ```
            assert_eq!(error.name(), expected_name, "{}", case_name(item));
            // What: `rooted` replaces the disposable root in the refusal.
            // Why:
            //  The captured message uses the fixture placeholder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const message = error.message.replaceAll(scratch, '<root>');
            // ```
            let root_text: std::borrow::Cow<'_, str> = scratch.to_string_lossy();
            let rooted_text: String = error.message().replace(root_text.as_ref(), "<root>");
            // What: Check the rooted message against the captured sentence.
            // Why:
            //  Git's status and last lines must match.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(rootedText).toBe(expectedMessage);
            // ```
            assert_eq!(
                normalize_git_not_a_repository_sentence(rooted_text.as_str()),
                normalize_git_not_a_repository_sentence(expected_message),
                "{}",
                case_name(item)
            );
        }
    }
}

/// What:
///  `captured_file_operation_cases_match_the_typescript_oracle` replays all file and Git cases.
/// Why:
///  The committed fixture must not contain an unreplayed operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const item of cases(loadFixture('file-operations.json'))) ...
/// ```
#[test]
fn captured_file_operation_cases_match_the_typescript_oracle() {
    // What: `fixture` parses the captured file-operations fixture.
    // Why:
    //  The loop covers read and Git operations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = loadFixture('file-operations.json');
    // ```
    let fixture: Value = load_fixture("file-operations.json");
    // What: `scratch` holds disposable Git repositories for the Git cases.
    // Why:
    //  Every repository path stays under the crate target folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = mkdtemp(join(targetDir, 'installation-git-common-'));
    // ```
    let scratch =
        tempfile::tempdir_in(disposable_fixture_parent()).expect("disposable Git root is created");
    // What: `git_root` gives the fixture repository the captured `git-fixture` parent name.
    // Why:
    //  The committed fixture records the path with that segment under `<root>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitRoot = join(scratch, 'git-fixture');
    // ```
    let git_root: PathBuf = scratch.path().join("git-fixture");
    // What: `repo`, `worktree`, `plain` and `environment` prepare the fixture Git repository.
    // Why:
    //  The captured Git cases ask about these three paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { repo, worktree, plain, environment } = prepareFixtureGit(gitRoot);
    // ```
    let (repo, worktree, plain, environment): (PathBuf, PathBuf, PathBuf, Vec<(String, String)>) =
        prepare_fixture_git(git_root.as_path());
    // What: `count` counts replayed cases.
    // Why:
    //  An empty fixture would make the replay vacuous.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let count = 0;
    // ```
    let mut count: usize = 0;
    // What: `for` visits every captured case.
    // Why:
    //  Each operation is replayed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const item of cases(fixture)) { ... }
    // ```
    for item in cases(&fixture) {
        // What: `which` names the captured operation.
        // Why:
        //  Dispatch selects the read or Git case.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const which = operation(item);
        // ```
        let which: &str = operation(item);
        // What: Run the read case when the operation is `read-or-empty`.
        // Why:
        //  File states are materialized under a disposable folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (which === 'read-or-empty') replayReadCase(item);
        // ```
        if which == "read-or-empty" {
            replay_read_case(item);
        } else if which == "git-common-directory" {
            // What: Run the Git query case against the disposable repository.
            // Why:
            //  The captured cases cover main, linked worktree and plain folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // replayGitCommonDirectoryCase(item, scratch, repo, worktree, plain, environment);
            // ```
            replay_git_common_directory_case(
                item,
                scratch.path(),
                repo.as_path(),
                worktree.as_path(),
                plain.as_path(),
                environment.as_slice(),
            );
        } else {
            // What: Panic on an unknown captured operation.
            // Why:
            //  A fixture edit must not silently stop being replayed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`unknown operation ${which}`);
            // ```
            panic!("compare the captured file operation {which}");
        }
        count += 1;
    }
    // What: Assert the fixture held cases.
    // Why:
    //  A zero-case fixture would pass silently otherwise.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(count).toBeGreaterThan(0);
    // ```
    assert!(count > 0);
}

/// What:
///  `reads_the_timing_record_beside_the_common_git_directory_which_a_linked_worktree_does_not_hold_itself`
///  checks the captured main and linked-worktree common directory answers.
/// Why:
///  This replaces the TypeScript linked-worktree timing record control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The linked worktree's common directory is the main repository's .git folder.
/// ```
#[test]
fn reads_the_timing_record_beside_the_common_git_directory_which_a_linked_worktree_does_not_hold_itself()
 {
    // What: `fixture` parses the captured file-operations fixture.
    // Why:
    //  It holds the two successful Git common-directory cases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = loadFixture('file-operations.json');
    // ```
    let fixture: Value = load_fixture("file-operations.json");
    // What: `scratch` holds the disposable Git repository.
    // Why:
    //  Both query cases use it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = mkdtemp(join(targetDir, 'installation-linked-worktree-'));
    // ```
    let scratch = tempfile::tempdir_in(disposable_fixture_parent())
        .expect("disposable linked-worktree root is created");
    // What: `git_root` gives the fixture repository the captured `git-fixture` parent name.
    // Why:
    //  The fixture path uses that segment under `<root>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitRoot = join(scratch, 'git-fixture');
    // ```
    let git_root: PathBuf = scratch.path().join("git-fixture");
    // What: Prepare the main repository, linked worktree and plain folder.
    // Why:
    //  The captured cases ask about them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixtureGit = prepareFixtureGit(gitRoot);
    // ```
    let (repo, worktree, plain, environment): (PathBuf, PathBuf, PathBuf, Vec<(String, String)>) =
        prepare_fixture_git(git_root.as_path());
    // What: `seen` counts the two successful repository cases.
    // Why:
    //  Both cases must run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let seen = 0;
    // ```
    let mut seen: usize = 0;
    // What: `for` visits the captured Git common-directory cases.
    // Why:
    //  The test checks only successful answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const item of cases(fixture)) { ... }
    // ```
    for item in cases(&fixture) {
        // What: Skip non-Git and rejected cases.
        // Why:
        //  This test covers successful main and linked-worktree answers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (operation(item) !== 'git-common-directory' || expected(item).error) continue;
        // ```
        if operation(item) != "git-common-directory" || expected(item).get("error").is_some() {
            continue;
        }
        // What: Replay the successful captured case.
        // Why:
        //  It compares the rooted common directory with the fixture.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // replayGitCommonDirectoryCase(item, scratch, repo, worktree, plain, environment);
        // ```
        replay_git_common_directory_case(
            item,
            scratch.path(),
            repo.as_path(),
            worktree.as_path(),
            plain.as_path(),
            environment.as_slice(),
        );
        seen += 1;
    }
    // What: Assert both captured successful cases ran.
    // Why:
    //  An empty loop would make the test vacuous.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(seen).toBe(2);
    // ```
    assert_eq!(seen, 2);
}
