//! What:
//!     Starts the built `wg-quicker-exempt` program the way a person or `wg-quick` does,
//!     then reads its exit status and its two output streams.
//! Why:
//!     The tests inside `src/` call the parsing and the scan as functions.
//!     Only a started program shows the status,
//!     the words and the list a person reads.
//!
//!     Nothing here may touch the machine, so every start goes through `bwrap` (bubblewrap),
//!     which runs a program in a view of the machine of its own:
//!     the whole file system read-only,
//!     an empty `/run` nobody may write to,
//!     an empty `/sys/fs/bpf`,
//!     sample folders in place of the cgroup tree and of `/proc`,
//!     no network and no capability (a capability is one of the rights root has, held one by one).
//!     What succeeds with rights (`attach`, `detach`, the watcher) is not started here:
//!     it loads a program into the kernel, which the crate's manual `test:functional` tasks cover.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('wg-quicker-exempt', () => { /* spawnSync('bwrap', [...seal, program, ...args]) */ });
//! ```

/// Import the file system calls.
/// What:
///     `std` is the library that ships with Rust,
///     and `fs` is its module of file system calls
///     (a module is a named group of items).
///     `::` steps from a group into what it holds.
/// Why:
///     The sample cgroup and process trees have to be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// Import the call that makes a symbolic link.
/// What:
///     `symlink` makes a file that points at another path;
///     it lives under `os::unix` because Windows has another one.
/// Why:
///     The kernel shows the program a process runs as a link named `exe`,
///     and the sample copies that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::symlink;

/// Import the type of a borrowed file system path.
/// What:
///     `Path` is a view of a path that someone else owns.
///     Its sibling `PathBuf` owns its text and can grow.
/// Why:
///     The sample trees are built below a folder that is only lent to the builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::Path;

/// Import the type of an owned file system path.
/// What:
///     `PathBuf` owns its text;
///     `Path` only views it.
/// Why:
///     A test keeps its own sample folder for as long as it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// Import the builder that starts another program.
/// What:
///     `Command` collects a program,
///     its arguments and its variables,
///     and then starts it.
///     Its sibling `Child` is a program that already runs.
/// Why:
///     The tests start the built program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the record of a finished program.
/// What:
///     `Output` holds the exit status and the bytes of both output streams.
///     Its sibling `ExitStatus` holds the status alone.
/// Why:
///     Every test reads all three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::Output;

/// What:
///     The sample user's app slice,
///     below the top of the cgroup tree.
///     A cgroup is a folder by which the kernel groups processes,
///     and a slice is one that holds other groups.
///     `&str` is borrowed text;
///     its sibling `String` owns its text.
/// Why:
///     The program looks for applications exactly here for user 1000.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const APP_SLICE = 'user.slice/user-1000.slice/user@1000.service/app.slice';
/// ```
const APP_SLICE: &str = "user.slice/user-1000.slice/user@1000.service/app.slice";

/// What:
///     The command forms the program prints when it is called wrongly.
///     A text that runs over several lines keeps its line breaks and its spaces.
/// Why:
///     A person who mistypes a command reads exactly these lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const USAGE = 'usage: ...\n';
/// ```
const USAGE: &str = "usage: wg-quicker-exempt attach <mark> <cgroup-dir>...
       wg-quicker-exempt detach <cgroup-dir>...
       wg-quicker-exempt list-targets <uid>
       wg-quicker-exempt watch-start <key> <mark> <uid>
       wg-quicker-exempt watch-stop <key>
";

/// What:
///     `fn sample_folder(name: &str) -> PathBuf` makes an empty folder under Cargo's scratch folder,
///     holding an empty `cgroup` tree and an empty `proc` tree,
///     and gives back its path.
///     `-> PathBuf` names the type that comes back.
/// Why:
///     Each test needs trees of its own to put in place of the machine's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sampleFolder(name: string): string;
/// ```
fn sample_folder(name: &str) -> PathBuf {
    // What:     `env!("CARGO_TARGET_TMPDIR")` is a macro (the `!` marks one) that pastes in,
    //           while the test is built, the scratch folder Cargo keeps under its build folder.
    //           `Path::new` reads that text as a path, `join` builds a path below it,
    //           `format!` builds an owned text with values in the braces,
    //           and `std::process::id()` is this process's number.
    // Why:      Two runs at once must not share a folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = join(buildScratch, `${name}-${process.pid}`);
    // ```
    let folder: PathBuf =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
    // What:     `for part in [..]` walks a two-element array.
    //           `create_dir_all` makes a folder with the ones above it,
    //           `folder.join(part)` is a path below it,
    //           and `.expect("...")` ends the test with this message when the call fails.
    // Why:      Both trees must exist to be put in place of the machine's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const part of ['cgroup', 'proc']) mkdirSync(join(folder, part), { recursive: true });
    // ```
    for part in ["cgroup", "proc"] {
        fs::create_dir_all(folder.join(part)).expect("make a sample tree");
    }
    // What:     `return folder;` hands the owned path to the caller.
    // Why:      The test fills the trees and names them to the program's view.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return folder;
    // ```
    return folder;
}

/// What:
///     `fn answer_to(sample: &Path, arguments: &[&str]) -> Output` starts the built program inside the sealed view,
///     with the sample's trees in place of the machine's,
///     waits for it and gives back what it did.
///     `&[&str]` lends a list of borrowed texts;
///     its sibling `Vec<String>` owns both.
/// Why:
///     Every test starts the program here,
///     so no start can reach the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerTo(sample: string, args: readonly string[]): SpawnSyncReturns<Buffer>;
/// ```
fn answer_to(
    sample: &Path,
    arguments: &[&str],
) -> Output {
    // What:     `Command::new` names the program to start, `.env_clear()` gives it no variable at all,
    //           `.args([..])` and `.arg(..)` add arguments one by one,
    //           `env!("CARGO_BIN_EXE_wg-quicker-exempt")` pastes in the path of the built program,
    //           `.output()` starts it, waits and collects both streams,
    //           and `.expect("...")` ends the test when it could not be started at all.
    // Why:      These arguments are the seal described at the top of this file.
    //           `--perms 0555` makes the empty `/run` one that not even its owner may write to,
    //           so the program's lock file cannot be made there, whoever runs the test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = spawnSync('/usr/bin/bwrap', [...seal, programPath, ...args], { env: {} });
    // ```
    let output: Output = Command::new("/usr/bin/bwrap")
        .env_clear()
        .args([
            "--unshare-user",
            "--unshare-net",
            "--cap-drop",
            "ALL",
            "--die-with-parent",
        ])
        .args(["--ro-bind", "/", "/"])
        .args([
            "--perms",
            "0555",
            "--tmpfs",
            "/run",
            "--tmpfs",
            "/sys/fs/bpf",
        ])
        .arg("--ro-bind")
        .arg(sample.join("cgroup"))
        .arg("/sys/fs/cgroup")
        .arg("--ro-bind")
        .arg(sample.join("proc"))
        .arg("/proc")
        .arg("--")
        .arg(env!("CARGO_BIN_EXE_wg-quicker-exempt"))
        .args(arguments)
        .output()
        .expect("start /usr/bin/bwrap, which these tests seal the program with");
    // What:     `assert!` ends the test unless the condition holds.
    //           `!` in front of the call negates it,
    //           and `starts_with(b"..")` compares bytes: `b".."` is text as bytes.
    //           `{}` in the message is filled with the text read from the bytes,
    //           and `&output.stderr` lends them.
    // Why:      A machine that cannot seal the program must say so, not look like a refusal of the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(!output.stderr.startsWith('bwrap:'), `could not seal: ${output.stderr}`);
    // ```
    assert!(
        !output.stderr.starts_with(b"bwrap:"),
        "bubblewrap could not seal the program from this machine: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    // What:     `return output;` hands the record to the caller.
    // Why:      The test reads status and streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return output;
    // ```
    return output;
}

/// What:
///     `fn assert_ended(output: &Output, status: i32, stdout: &str, stderr: &str)` compares all three.
///     `i32` is a whole number that may be negative;
///     `u32` and `i64` are its siblings.
/// Why:
///     `i32` is the type an exit status is reported in,
///     and a test that names all three misses nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertEnded(output: SpawnSyncReturns<Buffer>, status: number, stdout: string, stderr: string): void;
/// ```
fn assert_ended(
    output: &Output,
    status: i32,
    stdout: &str,
    stderr: &str,
) {
    // What:     `assert_eq!` ends the test unless both sides are equal and prints both when they are not.
    //           `String::from_utf8_lossy(&..)` reads bytes as text, replacing what is not UTF-8.
    // Why:      The words are compared first, so a failure shows what the program said.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(output.stderr.toString(), stderr);
    // ```
    assert_eq!(String::from_utf8_lossy(&output.stderr), stderr);
    // The list on standard output, compared the same way.
    assert_eq!(String::from_utf8_lossy(&output.stdout), stdout);
    // What:     `.code()` is the exit status, or nothing when a signal ended the program.
    //           `Some(status)` is "there is a value, and it is this one".
    // Why:      A script reads the status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(output.status, status);
    // ```
    assert_eq!(output.status.code(), Some(status));
}

/// What:
///     `#[test]` marks a function the test runner calls.
///     This one starts the program with no command and with an unknown one.
/// Why:
///     Both are the mistakes a person makes first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a call without a known command prints every command and exits 2', () => {});
/// ```
#[test]
fn a_call_without_a_known_command_prints_every_command_and_exits_2() {
    // An empty sample: the program never reaches the trees.
    let sample: PathBuf = sample_folder("usage");
    // What:     `&sample` lends the folder, `&[]` lends an empty list of arguments.
    // Why:      The program prints its forms and ends with status 2.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assertEnded(answerTo(sample, []), 2, '', USAGE);
    // ```
    assert_ended(&answer_to(&sample, &[]), 2, "", USAGE);
    // A word that is no command gets the same lines.
    assert_ended(&answer_to(&sample, &["frobnicate"]), 2, "", USAGE);
    // What:     `fs::remove_dir_all(&sample)` deletes the folder and all it holds; `&sample` lends the path,
    //           and `.expect("...")` ends the test with this message when it fails.
    // Why:      A passed test leaves no sample trees behind; a failed one leaves them to be looked at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(sample, { recursive: true });
    // ```
    fs::remove_dir_all(&sample).expect("remove the sample trees");
}

/// What:
///     This test gives the program a mark or a user number it cannot read.
///     A mark is the number the kernel puts on a connection so a routing rule can tell it apart.
/// Why:
///     Each refusal must name what was typed,
///     before anything is opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a mark or user id that cannot be read is named', () => {});
/// ```
#[test]
fn a_mark_or_user_id_that_cannot_be_read_is_named() {
    // An empty sample: the program stops while reading its arguments.
    let sample: PathBuf = sample_folder("refused-numbers");
    // A user id that is no number.
    assert_ended(
        &answer_to(&sample, &["list-targets", "somebody"]),
        1,
        "",
        "error: invalid UID somebody: invalid digit found in string\n",
    );
    // A mark of zero marks nothing; `attach` answers with status 2 for its own arguments.
    assert_ended(
        &answer_to(&sample, &["attach", "0", "/sys/fs/cgroup"]),
        2,
        "",
        "error: mark must be positive\n",
    );
    // A mark that is no number.
    assert_ended(
        &answer_to(&sample, &["attach", "many", "/sys/fs/cgroup"]),
        2,
        "",
        "error: invalid mark many: invalid digit found in string\n",
    );
    // The watcher reads its mark the same way and ends with status 1.
    assert_ended(
        &answer_to(&sample, &["watch-start", "wg0", "0", "1000"]),
        1,
        "",
        "error: mark must be positive\n",
    );
    // Nothing of the sample is left behind.
    fs::remove_dir_all(&sample).expect("remove the sample trees");
}

/// What:
///     This test starts each command that changes the machine,
///     without the rights it needs.
/// Why:
///     Each must end with a refusal and do nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('every command that changes the machine is refused without rights', () => {});
/// ```
#[test]
fn every_command_that_changes_the_machine_is_refused_without_rights() {
    // An empty sample: the lock is asked for before any tree is read.
    let sample: PathBuf = sample_folder("without-rights");
    // What:     `let commands: [&[&str]; 4]` is a list of exactly four argument lists.
    //           `&[..]` lends each inner list.
    // Why:      These are all the commands that take the program's lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commands: readonly (readonly string[])[] = [['attach', '100', '/sys/fs/cgroup'], /* ... */];
    // ```
    let commands: [&[&str]; 4] = [
        &["attach", "100", "/sys/fs/cgroup"],
        &["detach", "/sys/fs/cgroup"],
        &["watch-start", "wg0", "100", "1000"],
        &["watch-stop", "wg0"],
    ];
    // What:     `for arguments in commands` walks the list.
    // Why:      Each command is refused the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const args of commands) assertEnded(answerTo(sample, args), 1, '', refusal);
    // ```
    for arguments in commands {
        // What:     `13` is the number the system gives "Permission denied" (issue 7235 asks for more words).
        // Why:      The empty `/run` of the sealed view may not be written to, as `/run` may not without root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assertEnded(answerTo(sample, args), 1, '', 'error: Permission denied (os error 13)\n');
        // ```
        assert_ended(
            &answer_to(&sample, arguments),
            1,
            "",
            "error: Permission denied (os error 13)\n",
        );
    }
    // Nothing of the sample is left behind.
    fs::remove_dir_all(&sample).expect("remove the sample trees");
}

/// What:
///     This test puts a sample cgroup tree and a sample process tree where `list-targets` reads them,
///     and compares the printed list.
/// Why:
///     The list is what a person reads before letting the watcher mark those groups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('list-targets prints the cgroups it would mark', () => {});
/// ```
#[test]
fn list_targets_prints_the_cgroups_it_would_mark_and_names_the_one_it_does_not_believe() {
    // The sample holds four groups and two processes.
    let sample: PathBuf = sample_folder("list-targets");
    // The sample user's app slice in the sample tree.
    let app_slice: PathBuf = sample.join("cgroup").join(APP_SLICE);
    // What:     `r"..."` is a raw text, in which a backslash stands for itself.
    // Why:      The updates slice's name holds one, as systemd spells a dash inside a name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const group of groups) mkdirSync(join(appSlice, group), { recursive: true });
    // ```
    for group in [
        "pi-a.service",
        r"app-monochromatic\x2dupdates.slice",
        "app-firefox@a.service",
        "app-steam@a.service",
    ] {
        fs::create_dir_all(app_slice.join(group)).expect("make a sample group");
    }
    // What:     A list of triples: a process number, the program it runs and the group it is in.
    //           `for (number, program, group) in [..]` takes each triple apart into three names.
    // Why:      A Firefox group that runs Firefox is believed; a Steam group that runs `sleep` is not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [number, program, group] of processes) { /* write exe link and cgroup file */ }
    // ```
    for (number, program, group) in [
        ("4321", "/usr/lib/firefox/firefox", "app-firefox@a.service"),
        ("8765", "/usr/bin/sleep", "app-steam@a.service"),
    ] {
        // The folder the kernel would show for this process.
        let process: PathBuf = sample.join("proc").join(number);
        // Made before its two entries.
        fs::create_dir_all(&process).expect("make a sample process");
        // What:     `symlink(target, link)` makes `link` point at `target`, which need not exist here.
        // Why:      The scan reads where this link points to learn which program the process runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // symlinkSync(program, join(processFolder, 'exe'));
        // ```
        symlink(program, process.join("exe")).expect("link the sample program");
        // The one line the kernel writes about a process's group.
        fs::write(process.join("cgroup"), format!("0::/{APP_SLICE}/{group}\n"))
            .expect("write the sample group of a process");
    }
    // What:     `let list = format!(..)` builds the expected text; `{marked}` is filled from the name `marked`.
    //           `concat!` glues the pieces into one pattern while the test is built.
    // Why:      The program prints the marked groups in order, then each name it did not believe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const list = `${marked}/app-firefox@a.service\n...`;
    // ```
    let marked: String = format!("/sys/fs/cgroup/{APP_SLICE}");
    let list: String = format!(
        concat!(
            "{marked}/app-firefox@a.service\n",
            "{marked}/app-monochromatic\\x2dupdates.slice\n",
            "{marked}/pi-a.service\n",
            "not marked, no program of the application its name claims is in it: {marked}/app-steam@a.service\n",
        ),
        marked = marked
    );
    // What:     `&list` lends the expected text.
    // Why:      The list and status 0 are the whole answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assertEnded(answerTo(sample, ['list-targets', '1000']), 0, list, '');
    // ```
    assert_ended(&answer_to(&sample, &["list-targets", "1000"]), 0, &list, "");
    // Nothing of the sample is left behind.
    fs::remove_dir_all(&sample).expect("remove the sample trees");
}

/// What:
///     This test asks for a user who has no app slice.
/// Why:
///     The answer is a failure with the system's words,
///     not an empty list (issue 7236 asks for the path too).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a user id without an app slice fails', () => {});
/// ```
#[test]
fn a_user_id_without_an_app_slice_fails() {
    // Empty trees: no user has a slice in them.
    let sample: PathBuf = sample_folder("no-app-slice");
    // `2` is the number the system gives "No such file or directory".
    assert_ended(
        &answer_to(&sample, &["list-targets", "1000"]),
        1,
        "",
        "error: No such file or directory (os error 2)\n",
    );
    // Nothing of the sample is left behind.
    fs::remove_dir_all(&sample).expect("remove the sample trees");
}
