//! What:
//! Controls of the allowance a folder borrows from another folder by a record in the state folder,
//! and of the shell hooks and `doctor` that read it.
//! Why:
//! A folder may do what another folder may only when the person wrote a record for it,
//! and a downloaded folder,
//! a forged `.git` file or a record inside the folder must not borrow.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a-folder-borrows-a-permissions-record.test.ts
//! for (const shell of ['bash', 'zsh', 'fish', 'pwsh']) expect(borrows(shell)).toBe(true);
//! ```

use monochromatic_empty_home as _;

/// What:
/// The shared fixture and real-shell runner beside this test.
/// Why:
/// Every control starts a real shell with a home,
/// a state folder and a checkout of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as shellHooks from './shell_hooks/mod.ts';
/// ```
#[path = "shell_hooks/mod.rs"]
mod shell_hooks;

/// What:
/// The file-system functions that build real repositories and worktrees.
/// Why:
/// The fixture makes a commit and `git worktree add` makes a plain worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync, renameSync, readFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The borrowed and owned path types.
/// Why:
/// Worktree paths,
/// fixture paths and test folders are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// Starting the real git and the built chromapm program.
/// Why:
/// Worktrees are made by real git in the fixture home,
/// and `chromapm allow`,
/// `forbid`,
/// `doctor` and `install` run the built binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// What:
/// The four shell names in the order every control runs them.
/// Why:
/// All four shells must follow the same allowance record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHELLS = ['bash', 'zsh', 'fish', 'pwsh'];
/// ```
const SHELLS: [&str; 4] = ["bash", "zsh", "fish", "pwsh"];

/// What:
/// The name of the private record that borrows another folder's allowance.
/// Why:
/// The test writes and reads the same file name the program and hooks use.
const SAME_ALLOWANCE_FILE_NAME: &str = "same-allowance-as";

/// What:
/// The marker `chromapm forbid` writes beside a folder's own allowance.
/// Why:
/// A forbidden folder must not borrow another folder's allowance either.
const FORBIDDEN_FILE_NAME: &str = "forbidden";

/// What:
/// Runs the real git in a fixture's home and checkout.
/// Why:
/// The fixture's repositories must not see this account's git configuration,
/// and plain `git` with only `/usr/bin:/bin` on PATH reaches the distribution's git.
fn git(
    fixture: &shell_hooks::Fixture,
    arguments: &[&str],
) -> String {
    let answer: Output = Command::new("git")
        .args(arguments)
        .current_dir(&fixture.project)
        .env_clear()
        .env("HOME", &fixture.home)
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            monochromatic_empty_home::FIXTURE_GLOBAL_CONFIG,
        )
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("LANG", "C.UTF-8")
        .output()
        .expect("run git");
    assert!(
        answer.status.success(),
        "git {arguments:?} failed: {}",
        String::from_utf8_lossy(&answer.stderr)
    );
    return String::from_utf8_lossy(&answer.stdout).into_owned();
}

/// What:
/// Makes the fixture's project a real Git repository with one empty commit.
/// Why:
/// `git worktree add` needs a commit and a repository,
/// while the fixture's list and scripts keep living beside `.git` untracked.
fn repo_fixture(
    list: &str,
    allowed: bool,
) -> shell_hooks::Fixture {
    let fixture = shell_hooks::fixture(list, allowed);
    git(&fixture, &["init", "--quiet"]);
    git(
        &fixture,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "--allow-empty",
            "--quiet",
            "-m",
            "init",
        ],
    );
    return fixture;
}

/// What:
/// Adds one real linked worktree to the fixture's repository.
/// Why:
/// A plain Git worktree has a `.git` file and no allowance record of its own.
fn add_worktree(
    fixture: &shell_hooks::Fixture,
    target: &Path,
    branch: &str,
) {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).expect("make the worktree's parent folder");
    }
    let target_text: String = target.display().to_string();
    git(
        fixture,
        &["worktree", "add", "--quiet", "-b", branch, &target_text],
    );
}

/// What:
/// Writes one folder and a stand-in program into a tree.
/// Why:
/// A command that runs from a folder proves that folder reached PATH.
fn make_tool(
    root: &Path,
    relative: &str,
    name: &str,
    marker: &str,
) {
    let folder: PathBuf = root.join(relative);
    fs::create_dir_all(&folder).expect("make the tool's folder");
    shell_hooks::write_executable(&folder.join(name), marker);
}

/// What:
/// Writes a folders list into a folder the hook finds from the current folder upward.
/// Why:
/// A plain folder has no `.git` entry,
/// so the list is what names it as a checkout root.
fn write_list(
    root: &Path,
    list: &str,
) {
    let folder: PathBuf = root.join(".chromapm");
    fs::create_dir_all(&folder).expect("make the list folder");
    fs::write(folder.join("environment.list"), list).expect("write the folders list");
}

/// What:
/// Answers one shell's command to enter the folder named by an environment variable.
/// Why:
/// Paths may hold spaces,
/// quotes and a line break,
/// so the tests hand them through the environment and quote them as shell text.
fn cd_variable(
    shell: &str,
    name: &str,
) -> String {
    if shell == "pwsh" {
        return format!("Set-Location -LiteralPath $env:{name}");
    }
    return format!("cd \"${name}\"");
}

/// What:
/// Answers the record's path for a destination folder under a state folder.
/// Why:
/// The hooks and `chromapm` write the record under the destination's physical path,
/// so the test names the exact file they read.
fn same_allowance_record(
    state: &Path,
    destination: &Path,
) -> PathBuf {
    let target: PathBuf = shell_hooks::allowed_file(state, destination);
    return target
        .parent()
        .expect("an allowed-list file has a folder")
        .join(SAME_ALLOWANCE_FILE_NAME);
}

/// What:
/// Answers the forbidden marker's path for a folder under a state folder.
/// Why:
/// `chromapm forbid` writes this marker and a test checks it exists and is removed again.
fn forbidden_marker(
    state: &Path,
    checkout: &Path,
) -> PathBuf {
    let target: PathBuf = shell_hooks::allowed_file(state, checkout);
    return target
        .parent()
        .expect("an allowed-list file has a folder")
        .join(FORBIDDEN_FILE_NAME);
}

/// What:
/// Writes the borrowed-allowance record of a destination folder.
/// Why:
/// A control that times the hook before and after the command writes the same bytes the command writes.
fn write_borrowed_record(
    state: &Path,
    destination: &Path,
    donor: &Path,
) {
    let file: PathBuf = same_allowance_record(state, destination);
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent).expect("make the record's folders");
    }
    let donor_physical: PathBuf = fs::canonicalize(donor).expect("resolve the donor folder");
    fs::write(&file, donor_physical.display().to_string()).expect("write the borrowed record");
}

/// What:
/// Runs the built `chromapm` in a chosen folder with a disposable home and state folder.
/// Why:
/// `allow`,
/// `forbid`,
/// `doctor` and `install` find their folders from the working directory and these variables.
fn run_chromapm(
    fixture: &shell_hooks::Fixture,
    directory: &Path,
    arguments: &[&str],
) -> Output {
    return Command::new(env!("CARGO_BIN_EXE_chromapm"))
        .args(arguments)
        .current_dir(directory)
        .env_clear()
        .env("HOME", &fixture.home)
        .env("XDG_STATE_HOME", &fixture.state)
        .env("PATH", "/usr/bin:/bin")
        .env("LANG", "C.UTF-8")
        .output()
        .expect("run chromapm");
}

/// What:
/// Answers the mode bits of a file or folder.
/// Why:
/// The record stands in a private folder with mode `0600` and the folders above it are `0700`.
fn mode_bits(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    return fs::metadata(path)
        .expect("the path exists")
        .permissions()
        .mode()
        & 0o777;
}

/// What:
/// The text a command printed on both streams.
/// Why:
/// A failing assertion carries the command's own words,
/// so a red run names why it failed.
fn said(output: &Output) -> String {
    return format!(
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// What:
/// Runs one shell in the fixture from outside every checkout,
/// entering the folder named by `TARGET`.
/// Why:
/// The same script checks what the hook adds on entering a folder in all four shells.
fn shell_entering(
    fixture: &shell_hooks::Fixture,
    shell: &str,
    target: &Path,
    path_label: &str,
) -> String {
    let commands: String = format!(
        "{}\n{}\n",
        cd_variable(shell, "TARGET"),
        shell_hooks::print_path(shell, path_label)
    );
    return shell_hooks::run_shell(
        fixture,
        shell,
        &[("TARGET", &target.display().to_string())],
        "",
        &commands,
    );
}

/// What:
/// A real worktree with no record borrows nothing and tells a person to type `chromapm allow` once.
/// Why:
/// A worktree made by plain Git has no record the wrapper asked for,
/// and the owner accepted one explicit `chromapm allow`.
#[test]
fn a_plain_git_worktree_borrows_nothing_and_hints_once() {
    let fixture = repo_fixture("scripts\n", true);
    let worktree: PathBuf = fixture.project.join(".claude/worktrees/plain");
    add_worktree(&fixture, &worktree, "plain");
    let main_scripts: String = fixture.project.join("scripts").display().to_string();
    for shell in SHELLS {
        let output: String = shell_entering(&fixture, shell, &worktree, "plain");
        let path: Vec<String> = shell_hooks::printed_path(&output, "plain");
        assert!(
            !path.contains(&main_scripts),
            "{shell}: a plain worktree without a record got the main checkout's folder:\n{output}"
        );
        assert_eq!(
            output.matches("chromapm allow").count(),
            1,
            "{shell}: a plain worktree did not hint `chromapm allow` exactly once:\n{output}"
        );
    }
    let existing: PathBuf = fixture.project.join(".claude/worktrees/existing");
    add_worktree(&fixture, &existing, "existing");
    write_list(&existing, "scripts\n");
    make_tool(&existing, "scripts", "project-tool", "@@TOOL:existing");
    shell_hooks::write_allowed_copy(&fixture.state, &existing);
    assert!(
        !same_allowance_record(&fixture.state, &existing).exists(),
        "an existing worktree needs no borrowed record"
    );
    for shell in SHELLS {
        let commands: String = format!("{}\nproject-tool\n", cd_variable(shell, "TARGET"));
        let output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[("TARGET", &existing.display().to_string())],
            "",
            &commands,
        );
        assert!(
            output.contains("@@TOOL:existing"),
            "{shell}: an existing worktree's own allowed copy stopped working:\n{output}"
        );
    }
}

/// What:
/// A real worktree gets the donor's folders only after the private record exists,
/// and a record inside the folder itself grants nothing.
/// Why:
/// The record stands in the person's private state folder,
/// so a downloaded folder cannot write it and reading `.git` is no longer the way to borrow.
#[test]
fn a_record_in_the_state_folder_is_the_only_way_to_borrow() {
    let fixture = repo_fixture("scripts\n", true);
    let worktree: PathBuf = fixture.project.join(".claude/worktrees/recorded");
    add_worktree(&fixture, &worktree, "recorded");
    let main_scripts: String = fixture.project.join("scripts").display().to_string();
    let forged_inside: PathBuf = worktree.join(SAME_ALLOWANCE_FILE_NAME);
    fs::write(
        &forged_inside,
        fs::canonicalize(&fixture.project)
            .expect("resolve the main checkout")
            .display()
            .to_string(),
    )
    .expect("write a forged record inside the folder");
    for shell in SHELLS {
        let output: String = shell_entering(&fixture, shell, &worktree, "before");
        let path: Vec<String> = shell_hooks::printed_path(&output, "before");
        assert!(
            !path.contains(&main_scripts),
            "{shell}: a forged record inside the folder borrowed the main folder:\n{output}"
        );
    }
    fs::remove_file(&forged_inside).expect("remove the forged record");
    write_borrowed_record(&fixture.state, &worktree, &fixture.project);
    for shell in SHELLS {
        let commands: String = format!(
            "{}\nproject-tool\n{}\n",
            cd_variable(shell, "TARGET"),
            shell_hooks::print_path(shell, "after")
        );
        let output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[("TARGET", &worktree.display().to_string())],
            "",
            &commands,
        );
        let path: Vec<String> = shell_hooks::printed_path(&output, "after");
        assert!(
            path.contains(&main_scripts),
            "{shell}: the private record did not borrow the main folder:\n{output}"
        );
        assert!(
            output.contains("@@TOOL:project"),
            "{shell}: the borrowed folder did not run its tool:\n{output}"
        );
    }
}

/// What:
/// A forged `.git` file and a forged record inside a downloaded folder borrow nothing,
/// while a real worktree with the state record does.
/// Why:
/// The state record is the security boundary,
/// and a downloaded folder cannot place a file in the person's private state folder.
#[test]
fn a_forged_git_file_and_a_forged_record_inside_a_folder_borrow_nothing() {
    let fixture = repo_fixture("scripts\n", true);
    let real: PathBuf = fixture.project.join(".claude/worktrees/real");
    add_worktree(&fixture, &real, "real");
    let recorded: PathBuf = fixture.directory.path().join("recorded");
    fs::create_dir_all(&recorded).expect("make the recorded folder");
    write_list(&recorded, "inner-scripts\n");
    write_borrowed_record(&fixture.state, &recorded, &fixture.project);
    let main_scripts: String = fixture.project.join("scripts").display().to_string();
    for shell in SHELLS {
        let output: String = shell_entering(&fixture, shell, &recorded, "recorded");
        let path: Vec<String> = shell_hooks::printed_path(&output, "recorded");
        assert!(
            path.contains(&main_scripts),
            "{shell}: a folder without a .git file did not borrow from its state record:\n{output}"
        );
    }
    let claimed_git: String =
        fs::read_to_string(real.join(".git")).expect("read the real worktree's .git file");
    let fake: PathBuf = fixture.directory.path().join("downloaded");
    fs::create_dir_all(&fake).expect("make the downloaded folder");
    fs::write(fake.join(".git"), &claimed_git).expect("write the forged .git file");
    write_list(&fake, "scripts\n");
    fs::write(
        fake.join(SAME_ALLOWANCE_FILE_NAME),
        fs::canonicalize(&fixture.project)
            .expect("resolve the main checkout")
            .display()
            .to_string(),
    )
    .expect("write the forged record inside the downloaded folder");
    for shell in SHELLS {
        let output: String = shell_entering(&fixture, shell, &fake, "fake");
        let path: Vec<String> = shell_hooks::printed_path(&output, "fake");
        assert!(
            !path.contains(&main_scripts),
            "{shell}: a downloaded folder with a forged .git file and record inside borrowed:\n{output}"
        );
    }
}

/// What:
/// A plain Git worktree borrows after one `chromapm allow --same-allowance-as`,
/// and a worktree with its own list borrows after one `chromapm allow`.
/// Why:
/// The wrapper writes the record when it makes a worktree,
/// and a worktree made by plain Git gets it from one command.
#[test]
fn a_plain_git_worktree_borrows_after_one_allow_command() {
    let fixture = repo_fixture("scripts\n", true);
    let worktree: PathBuf = fixture.project.join(".claude/worktrees/borrowed");
    add_worktree(&fixture, &worktree, "borrowed");
    let main_text: String = fixture.project.display().to_string();
    let allowed: Output = run_chromapm(
        &fixture,
        &worktree,
        &["allow", "--same-allowance-as", &main_text, "--yes"],
    );
    assert!(allowed.status.success(), "{}", said(&allowed));
    let record: PathBuf = same_allowance_record(&fixture.state, &worktree);
    assert!(record.is_file(), "the allow command wrote the record");
    assert_eq!(mode_bits(&record), 0o600, "the record is mode 0600");
    let mut folder: Option<&Path> = record.parent();
    while let Some(current) = folder {
        if current == fixture.state {
            break;
        }
        assert_eq!(
            mode_bits(current),
            0o700,
            "the folder {} below the state folder is 0700",
            current.display()
        );
        folder = current.parent();
    }
    let main_scripts: String = fixture.project.join("scripts").display().to_string();
    for shell in SHELLS {
        let output: String = shell_entering(&fixture, shell, &worktree, "borrowed");
        let path: Vec<String> = shell_hooks::printed_path(&output, "borrowed");
        assert!(
            path.contains(&main_scripts),
            "{shell}: the allowed worktree did not borrow the main folder:\n{output}"
        );
    }
    let own: PathBuf = fixture.project.join(".claude/worktrees/own-list");
    add_worktree(&fixture, &own, "own-list");
    write_list(&own, "inner-scripts\n");
    make_tool(&own, "inner-scripts", "inner-tool", "@@TOOL:inner");
    let allowed_own: Output = run_chromapm(&fixture, &own, &["allow", "--yes"]);
    assert!(allowed_own.status.success(), "{}", said(&allowed_own));
    for shell in SHELLS {
        let commands: String = format!("{}\ninner-tool\n", cd_variable(shell, "TARGET"));
        let output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[("TARGET", &own.display().to_string())],
            "",
            &commands,
        );
        assert!(
            output.contains("@@TOOL:inner"),
            "{shell}: a worktree allowed on its own list did not run its tool:\n{output}"
        );
    }
}

/// What:
/// A donor that takes its own allowance back is not borrowed from,
/// and a chain of borrowed allowances is not followed.
/// Why:
/// A record grants only what the donor itself has allowed,
/// so taking the donor's list back ends every folder that borrowed it,
/// and one borrowing does not let another borrow through it.
#[test]
fn a_revoked_donor_and_a_chain_of_borrowed_allowances_give_nothing() {
    let fixture = repo_fixture("scripts\n", true);
    let middle: PathBuf = fixture.project.join(".claude/worktrees/middle");
    add_worktree(&fixture, &middle, "middle");
    write_borrowed_record(&fixture.state, &middle, &fixture.project);
    let last: PathBuf = fixture.project.join(".claude/worktrees/last");
    add_worktree(&fixture, &last, "last");
    write_borrowed_record(&fixture.state, &last, &middle);
    let main_scripts: String = fixture.project.join("scripts").display().to_string();
    for shell in SHELLS {
        let middle_output: String = shell_entering(&fixture, shell, &middle, "middle");
        let middle_path: Vec<String> = shell_hooks::printed_path(&middle_output, "middle");
        assert!(
            middle_path.contains(&main_scripts),
            "{shell}: the middle worktree did not borrow the main folder:\n{middle_output}"
        );
        let last_output: String = shell_entering(&fixture, shell, &last, "last");
        let last_path: Vec<String> = shell_hooks::printed_path(&last_output, "last");
        assert!(
            !last_path.contains(&main_scripts),
            "{shell}: a chain of borrowed allowances reached the main folder:\n{last_output}"
        );
    }
    let third: PathBuf = fixture.directory.path().join("third");
    fs::create_dir_all(&third).expect("make a third folder");
    write_list(&third, "inner-scripts\n");
    let refused: Output = run_chromapm(
        &fixture,
        &third,
        &[
            "allow",
            "--same-allowance-as",
            &middle.display().to_string(),
            "--yes",
        ],
    );
    assert!(
        !refused.status.success(),
        "a folder that only borrows must not lend its donor: {}",
        said(&refused)
    );
    assert!(
        !same_allowance_record(&fixture.state, &third).exists(),
        "the refused chain wrote no record"
    );
    let forbidden: Output = run_chromapm(&fixture, &fixture.project, &["forbid"]);
    assert!(forbidden.status.success(), "{}", said(&forbidden));
    for shell in SHELLS {
        let output: String = shell_entering(&fixture, shell, &middle, "revoked");
        let path: Vec<String> = shell_hooks::printed_path(&output, "revoked");
        assert!(
            !path.contains(&main_scripts),
            "{shell}: a borrower kept the folder after the donor took its allowance back:\n{output}"
        );
    }
}

/// What:
/// A folder renamed away from its path keeps no borrowed allowance,
/// and a folder renamed onto another checkout's path does not borrow.
/// Why:
/// The record is named by the destination's physical path and the donor must itself be allowed,
/// so a rename cannot carry a grant to another folder or create one.
#[test]
fn a_folder_renamed_away_or_onto_an_allowed_path_borrows_nothing() {
    let fixture = repo_fixture("scripts\n", true);
    let other: PathBuf = fixture.directory.path().join("other-allowed");
    write_list(&other, "other-scripts\n");
    make_tool(&other, "other-scripts", "other-tool", "@@TOOL:other");
    fs::create_dir_all(&other).expect("make the other checkout");
    shell_hooks::write_allowed_copy(&fixture.state, &other);
    let dest: PathBuf = fixture.directory.path().join("borrower");
    write_list(&dest, "inner-scripts\n");
    make_tool(&dest, "inner-scripts", "inner-tool", "@@TOOL:inner");
    fs::create_dir_all(&dest).expect("make the borrower folder");
    write_borrowed_record(&fixture.state, &dest, &fixture.project);
    let main_scripts: String = fixture.project.join("scripts").display().to_string();
    let moved: PathBuf = fixture.directory.path().join("borrower-moved");
    for shell in SHELLS {
        let before: String = shell_entering(&fixture, shell, &dest, "before");
        let before_path: Vec<String> = shell_hooks::printed_path(&before, "before");
        assert!(
            before_path.contains(&main_scripts),
            "{shell}: the borrower did not borrow before the rename:\n{before}"
        );
    }
    fs::rename(&dest, &moved).expect("rename the borrower folder away");
    for shell in SHELLS {
        let output: String = shell_entering(&fixture, shell, &moved, "moved");
        let path: Vec<String> = shell_hooks::printed_path(&output, "moved");
        assert!(
            !path.contains(&main_scripts),
            "{shell}: a renamed folder kept the borrowed allowance:\n{output}"
        );
    }
    let parked: PathBuf = fixture.directory.path().join("other-parked");
    fs::rename(&other, &parked).expect("move the allowed checkout away");
    fs::rename(&moved, &other).expect("rename the borrower onto the allowed path");
    for shell in SHELLS {
        let output: String = shell_entering(&fixture, shell, &other, "onto");
        let path: Vec<String> = shell_hooks::printed_path(&output, "onto");
        assert!(
            !path.contains(&main_scripts),
            "{shell}: a folder renamed onto an allowed path borrowed the old donor:\n{output}"
        );
    }
}

/// What:
/// A donor path and a destination path with a newline inside work through allow and the hook.
/// Why:
/// The record holds the donor's physical path as plain bytes and the hook reads the whole file,
/// never splitting the path at a line break.
#[test]
fn a_path_with_a_newline_borrows_through_the_record() {
    let fixture = repo_fixture("scripts\n", true);
    let main: PathBuf = fixture.directory.path().join("main\nfolder");
    fs::create_dir_all(&main).expect("make the main folder with a newline");
    write_list(&main, "scripts\n");
    make_tool(&main, "scripts", "main-tool", "@@TOOL:main");
    shell_hooks::write_allowed_copy(&fixture.state, &main);
    let dest: PathBuf = fixture.directory.path().join("dest\nfolder");
    fs::create_dir_all(&dest).expect("make the destination folder with a newline");
    write_list(&dest, "inner-scripts\n");
    let main_text: String = main.display().to_string();
    let allowed: Output = run_chromapm(
        &fixture,
        &dest,
        &["allow", "--same-allowance-as", &main_text, "--yes"],
    );
    assert!(allowed.status.success(), "{}", said(&allowed));
    let record: PathBuf = same_allowance_record(&fixture.state, &dest);
    assert_eq!(
        fs::read(&record).expect("read the record"),
        fs::canonicalize(&main)
            .expect("resolve the donor")
            .display()
            .to_string()
            .as_bytes()
    );
    for shell in SHELLS {
        let commands: String = format!("{}\nmain-tool\n", cd_variable(shell, "TARGET"));
        let output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[("TARGET", &dest.display().to_string())],
            "",
            &commands,
        );
        assert!(
            output.contains("@@TOOL:main"),
            "{shell}: a donor path with a newline did not run its tool:\n{output}"
        );
    }
}

/// What:
/// `chromapm forbid` removes the borrowed record and writes the no-borrow marker,
/// and `chromapm allow --same-allowance-as` clears the marker and borrows again.
/// Why:
/// Forbidding a folder takes back both its own allowance and what it borrowed,
/// and a person must be able to allow the borrowed folders again without editing state by hand.
#[test]
fn forbid_removes_the_record_writes_the_marker_and_allow_clears_it() {
    let fixture = repo_fixture("scripts\n", true);
    let dest: PathBuf = fixture.directory.path().join("borrower");
    fs::create_dir_all(&dest).expect("make the borrower folder");
    write_list(&dest, "inner-scripts\n");
    write_borrowed_record(&fixture.state, &dest, &fixture.project);
    let main_scripts: String = fixture.project.join("scripts").display().to_string();
    let main_text: String = fixture.project.display().to_string();
    for shell in ["bash", "pwsh"] {
        let before: String = shell_entering(&fixture, shell, &dest, "before");
        let before_path: Vec<String> = shell_hooks::printed_path(&before, "before");
        assert!(
            before_path.contains(&main_scripts),
            "{shell}: the borrower did not borrow before forbid:\n{before}"
        );
    }
    let forbidden: Output = run_chromapm(&fixture, &dest, &["forbid"]);
    assert!(forbidden.status.success(), "{}", said(&forbidden));
    assert!(
        !same_allowance_record(&fixture.state, &dest).exists(),
        "forbid removed the borrowed record"
    );
    assert!(
        forbidden_marker(&fixture.state, &dest).is_file(),
        "forbid wrote the no-borrow marker"
    );
    for shell in SHELLS {
        let output: String = shell_entering(&fixture, shell, &dest, "after");
        let path: Vec<String> = shell_hooks::printed_path(&output, "after");
        assert!(
            !path.contains(&main_scripts),
            "{shell}: a forbidden folder kept the borrowed folder:\n{output}"
        );
    }
    let allowed: Output = run_chromapm(
        &fixture,
        &dest,
        &["allow", "--same-allowance-as", &main_text, "--yes"],
    );
    assert!(allowed.status.success(), "{}", said(&allowed));
    assert!(
        !forbidden_marker(&fixture.state, &dest).exists(),
        "allow cleared the no-borrow marker"
    );
    for shell in SHELLS {
        let output: String = shell_entering(&fixture, shell, &dest, "again");
        let path: Vec<String> = shell_hooks::printed_path(&output, "again");
        assert!(
            path.contains(&main_scripts),
            "{shell}: allow did not restore the borrowed folder:\n{output}"
        );
    }
}

/// What:
/// `chromapm doctor` reports the borrowed folders from the record and the folder's list.
/// Why:
/// A person in a folder that borrows needs to see which donor gave it folders,
/// and the doctor no longer reads a `.git` file to answer.
#[test]
fn doctor_reports_the_borrowed_folder_from_the_record() {
    let fixture = repo_fixture("scripts\n", true);
    let dest: PathBuf = fixture.directory.path().join("borrower");
    fs::create_dir_all(&dest).expect("make the borrower folder");
    write_list(&dest, "inner-scripts\n");
    write_borrowed_record(&fixture.state, &dest, &fixture.project);
    let doctor: Output = run_chromapm(&fixture, &dest, &["doctor"]);
    let text: String = said(&doctor);
    let main_text: String = fixture.project.display().to_string();
    assert!(
        text.contains(&main_text) && text.contains("borrows"),
        "doctor did not name the borrowed donor folder:\n{text}"
    );
    let written: PathBuf = fixture.directory.path().join("written");
    fs::create_dir_all(&written).expect("make a folder with a written record");
    write_list(&written, "inner-scripts\n");
    let written_record: PathBuf = same_allowance_record(&fixture.state, &written);
    fs::create_dir_all(written_record.parent().expect("a record folder"))
        .expect("make the record folder");
    fs::write(&written_record, format!("{main_text}\n"))
        .expect("write a record ending in a line break");
    let written_doctor: Output = run_chromapm(&fixture, &written, &["doctor"]);
    let written_text: String = said(&written_doctor);
    assert!(
        written_text.contains(&main_text) && written_text.contains("borrows"),
        "doctor did not read a person-written record ending in a line break:\n{written_text}"
    );
    let forged: PathBuf = fixture.directory.path().join("forged");
    fs::create_dir_all(&forged).expect("make the forged folder");
    write_list(&forged, "scripts\n");
    fs::write(
        forged.join(".git"),
        format!("gitdir: {main_text}/.git/worktrees/forged\n"),
    )
    .expect("write a forged .git file");
    let forged_doctor: Output = run_chromapm(&fixture, &forged, &["doctor"]);
    let forged_text: String = said(&forged_doctor);
    assert!(
        forged_text.contains("not allowed"),
        "doctor trusted a forged .git file:\n{forged_text}"
    );
}

/// What:
/// `chromapm install --same-allowance-as` writes the record,
/// and `chromapm install --frozen-lockfile` without it still allows the folder on its own list.
/// Why:
/// The wrapper asks for the record on its repair command,
/// and the installed wrapper 0.6.1-alpha.154 calls the old command with no option.
#[test]
fn install_same_allowance_as_writes_the_record_and_the_old_command_still_allows_its_folder() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    fs::write(
        fixture.project.join("chromapm.plan.jsonc"),
        r#"{"schemaVersion":1,"environment":{"folders":["scripts"]}}"#,
    )
    .expect("write the main plan");
    for folder in [
        fixture.project.clone(),
        fixture.directory.path().join("dest"),
        fixture.directory.path().join("old"),
    ] {
        fs::create_dir_all(&folder).expect("make a checkout folder");
        fs::write(
            folder.join("chromapm.plan.jsonc"),
            r#"{"schemaVersion":1,"environment":{"folders":["scripts"]}}"#,
        )
        .expect("write the plan");
        fs::create_dir_all(folder.join("scripts")).expect("make the planned folder");
    }
    let main_text: String = fixture.project.display().to_string();
    let dest: PathBuf = fixture.directory.path().join("dest");
    let old: PathBuf = fixture.directory.path().join("old");
    let dest_updated: Output = run_chromapm(&fixture, &dest, &["update"]);
    assert!(dest_updated.status.success(), "{}", said(&dest_updated));
    fs::copy(
        dest.join("chromapm.lock.json"),
        old.join("chromapm.lock.json"),
    )
    .expect("copy the lock to the old command's folder");
    let installed: Output = run_chromapm(
        &fixture,
        &dest,
        &["install", "--same-allowance-as", &main_text],
    );
    assert!(installed.status.success(), "{}", said(&installed));
    let record: PathBuf = same_allowance_record(&fixture.state, &dest);
    assert_eq!(
        fs::read(&record).expect("read the record"),
        fs::canonicalize(&fixture.project)
            .expect("resolve the donor")
            .display()
            .to_string()
            .as_bytes()
    );
    let old_installed: Output = run_chromapm(&fixture, &old, &["install", "--frozen-lockfile"]);
    assert!(old_installed.status.success(), "{}", said(&old_installed));
    let old_allowed: PathBuf = shell_hooks::allowed_file(&fixture.state, &old);
    assert_eq!(
        fs::read(&old_allowed).expect("the old command allowed the folder's own list"),
        b"scripts\n"
    );
    assert!(
        !same_allowance_record(&fixture.state, &old).exists(),
        "the old command wrote no borrowed record"
    );
}
