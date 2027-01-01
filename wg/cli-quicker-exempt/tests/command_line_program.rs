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

use monochromatic_empty_home as _;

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
/// What:
///     Describes one program inside the sealed view of the machine:
///     the whole file system read-only,
///     an empty `/run` nobody may write to,
///     an empty `/sys/fs/bpf`,
///     and the sample folders in place of the cgroup tree and of `/proc`.
///     `program` is the built program or another program to start in its place.
/// Why:
///     The tests and the speed test start their programs through the same seal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sealedCommand(sample: string, program: string, args: readonly string[]): Command;
/// ```
fn sealed_command(
    sample: &Path,
    program: &str,
    arguments: &[&str],
) -> Command {
    // What:     `Command::new` names the program to start, `.env_clear()` gives it no variable at all,
    //           `.args([..])` and `.arg(..)` add arguments one by one.
    // Why:      These arguments are the seal described at the top of this file.
    //           `--perms 0555` makes the empty `/run` one that not even its owner may write to,
    //           so the program's lock file cannot be made there, whoever runs the test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return spawnBuilder('/usr/bin/bwrap', [...seal, program, ...args], { env: {} });
    // ```
    let mut command = Command::new("/usr/bin/bwrap");
    command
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
        .arg(program)
        .args(arguments);
    // What:     `command` is the built command the caller starts.
    // Why:      The calls above lend the command, so the owned value is returned here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command;
    // ```
    return command;
}

/// What:
///     `fn answer_to(sample: &Path, arguments: &[&str]) -> Output` starts the built program inside the sealed view,
///     waits for it and gives back what it did.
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
    // What:     `.output()` starts the program, waits and collects both streams,
    //           and `.expect("...")` ends the test when it could not be started at all.
    // Why:      Every test above needs the status and both streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = sealedCommand(sample, programPath, args).spawnSync();
    // ```
    let output: Output = sealed_command(sample, env!("CARGO_BIN_EXE_wg-quicker-exempt"), arguments)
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
///     Makes the sample trees whose cgroup and process lists one `list-targets` run reads:
///     four groups in the sample user's app slice and two processes,
///     one of them running the program its group's name claims and one not.
/// Why:
///     The printed-list test and the speed test judge the same trees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listTargetsSample(name: string): string;
/// ```
fn list_targets_sample(name: &str) -> PathBuf {
    // The sample holds four groups and two processes.
    let sample: PathBuf = sample_folder(name);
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
    // The path of the finished sample trees.
    return sample;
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
    let sample: PathBuf = list_targets_sample("list-targets");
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
///     The speed test of `list-targets`,
///     in a module of its own so the helpers it shares need no names of the tests above.
/// Why:
///     `list-targets` is what a person runs before letting the watcher mark the groups,
///     and it answers by scanning the process and cgroup trees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describe('listing targets is fast', () => {});
/// ```
#[cfg(target_os = "linux")]
mod how_fast_listing_targets_is {
    /// Import the comparison of two programs that take turns.
    /// What:
    ///     `compare_two_programs` runs a subject and a control that the shared crate
    ///     `package/speed-comparison-in-turns/core-rust` turns against each other,
    /// and judges the ratio.
    /// Why:
    ///     A busy computer slows both sides,
    /// so the ratio says what the program costs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { compareTwoPrograms } from '@monochromatic-dev/speed-comparison-in-turns';
    /// ```
    use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
        Rounds,
        Side,
        TimeASide,
        compare_two_programs,
    };
    /// Import what the subject is held to.
    /// What:
    ///     `Bounds` holds the figure compared,
    /// the most times allowed and how far the control may differ from itself,
    ///     `Figure` picks the fastest or the middle turn.
    /// Why:
    ///     The limits of this test are its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import type { Bounds, Figure } from '@monochromatic-dev/speed-comparison-in-turns';
    /// ```
    use monochromatic_speed_comparison_in_turns::judging_the_turns::{
        Bounds,
        Figure,
    };
    /// Import the file system calls.
    /// What:
    ///     `fs` is the part of the standard library that removes the sample trees.
    /// Why:
    ///     The speed test leaves no sample folder behind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { rmSync } from 'node:fs';
    /// ```
    use std::fs;
    /// Import the type of a borrowed file system path.
    /// What:
    ///     `Path` views a path someone else owns;
    /// its sibling `PathBuf` owns its text.
    /// Why:
    ///     The timing helper only reads the sample folder it is given.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in: a path is a plain string.
    /// ```
    use std::path::Path;
    /// Import the type of an owned file system path.
    /// What:
    ///     `PathBuf` owns its text,
    /// where `Path` only views one.
    /// Why:
    ///     The record of the two sides keeps the sample folder for the whole comparison.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in: a path is a plain string.
    /// ```
    use std::path::PathBuf;
    /// Import where a started program's streams go.
    /// What:
    ///     `Stdio` says for each stream whether it is the parent's,
    /// nothing,
    /// a pipe or a file.
    /// Why:
    ///     What the timed programs print is thrown away.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in: the `stdio` option of spawnSync.
    /// ```
    use std::process::Stdio;
    /// Import a span of time.
    /// What:
    ///     `Duration` is an amount of time with its unit in the type;
    /// its sibling `Instant` is a moment on a clock.
    /// Why:
    ///     The comparison asks a turn for one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in: a number of milliseconds.
    /// ```
    use std::time::Duration;

    /// Import the shared helpers of the tests above.
    /// What:
    ///     `answer_to` runs the built program in the seal,
    ///     `list_targets_sample` makes the sample trees,
    /// and `sealed_command` builds the seal's command.
    /// Why:
    ///     The speed test starts the same program in the same kind of sample trees.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { answerTo, listTargetsSample, sealedCommand } from './command_line_program';
    /// ```
    use super::{
        APP_SLICE,
        answer_to,
        list_targets_sample,
        sealed_command,
        symlink,
    };

    /// What:
    ///     The program that does nothing,
    ///     which the subject is compared with.
    /// Why:
    ///     It starts inside the same seal,
    ///     so both turns pay the sandbox's own cost.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const TRUE_PROGRAM = '/usr/bin/true';
    /// ```
    const TRUE_PROGRAM: &str = "/usr/bin/true";

    /// What:
    ///     How many extra processes the speed test puts in the sample's process tree,
    ///     all of them Firefox in the same Firefox group.
    /// Why:
    ///     A scan of two processes costs less than the sandbox's own start;
    ///     a few thousand make the scan the larger part of the turn,
    ///     and they all land in one group the program prints once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const EXTRA_PROCESSES = 3000;
    /// ```
    const EXTRA_PROCESSES: usize = 3000;

    /// What:
    ///     Counted rounds of each side before the first verdict.
    /// Why:
    ///     Thirty turns settle the fastest turn of a scan;
    ///     `usize` counts them,
    ///     its siblings being `u32` and `u64`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const TURNS = 30;
    /// ```
    const TURNS: usize = 30;

    /// What:
    ///     Counted rounds of each side before a failing verdict.
    /// Why:
    ///     One busy moment of the computer costs more turns and not a false failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const TURNS_AT_MOST = 90;
    /// ```
    const TURNS_AT_MOST: usize = 90;

    /// What:
    ///     How far the two arms of `true` may differ before the run says nothing.
    /// Why:
    ///     A turn near the fastest is compared,
    ///     which a busy moment barely moves.
    ///     Measured 2026-12-25 (rented Google Cloud machine,
    ///     4 processors,
    ///     with nothing else to do):
    ///     the two arms differed by 0.0 to 1.9 percent over five runs.
    ///     A quarter is about thirteen times the most of those.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const MOST_SPREAD_OF_TRUE = 1.25;
    /// ```
    const MOST_SPREAD_OF_TRUE: f64 = 1.25;

    /// What:
    ///     Most processor time listing the targets may take,
    ///     as a multiple of what `true` takes in the seal.
    /// Why:
    ///     One and a half times the highest ratio measured on unchanged code,
    ///     rounded up to a hundredth.
    ///     Measured 2026-12-25 on GitHub's machines,
    ///     where this test runs:
    ///     16.083 in run 51843381525.
    ///     A rented Google Cloud machine with 4 processors and nothing else to do gave 9.206 to 9.535 over five runs,
    ///     so the machine alone moves this ratio by more than half.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const MOST_TIMES_DOING_NOTHING = 24.13;
    /// ```
    const MOST_TIMES_DOING_NOTHING: f64 = 24.13;

    /// What:
    ///     Starts one program in the seal with both streams thrown away,
    ///     waits for it to end and answers the processor time it and its waited-for children used.
    /// Why:
    ///     `bwrap` starts the program as its own child and waits for it,
    ///     so `wait4` on `bwrap` reports the sandbox's and the program's processor time together.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function processorTimeOfASealedTurn(sample: string, program: string, arguments: string[]): number
    /// ```
    fn processor_time_of_a_sealed_turn(
        sample: &Path,
        program: &str,
        arguments: &[&str],
    ) -> Duration {
        // What:     `.stdout(Stdio::null())` and `.stderr(Stdio::null())` throw both streams away,
        //           and `.spawn()` starts the program and answers a handle to it.
        // Why:      The answer is not read here; the status says whether it worked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = sealedCommand(sample, program, arguments).stdio('ignore').spawn();
        // ```
        let mut child = sealed_command(sample, program, arguments)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("start /usr/bin/bwrap, which these tests seal the program with");
        // What:     `i32::try_from(child.id())` narrows the process number to the signed 32-bit number `wait4` takes;
        //           `i32` is signed, its siblings being the unsigned `u32` and the wider `i64`.
        // Why:      `wait4` takes the number as a C integer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pid = child.pid;
        // ```
        let pid: i32 = i32::try_from(child.id()).expect("the process number fits a C integer");
        // What:     `status` receives the exit status and `usage` the resource usage;
        //           `unsafe { std::mem::zeroed() }` fills the C record with zero bytes before the call.
        // Why:      `wait4` writes both through pointers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = new Int32Array(1); const usage = {};
        // ```
        let mut status: libc::c_int = 0;
        let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
        // What:     `libc::wait4(pid, &mut status, 0, &mut usage)` waits for the process to end,
        //           reaps it and fills in its resource usage; `unsafe` marks the call writing through both pointers.
        // Why:      One call both waits and reports the processor time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const waited = wait4(pid, status, 0, usage);
        // ```
        let waited = unsafe { libc::wait4(pid, &mut status, 0, &mut usage) };
        // `assert_eq!` stops the test unless `wait4` answered the very process number it waited on.
        assert_eq!(
            waited,
            pid,
            "wait4 failed: {}",
            std::io::Error::last_os_error()
        );
        // What:     `libc::WIFEXITED(status)` asks whether the program ended normally and
        //           `libc::WEXITSTATUS(status)` reads its exit code, which must be zero.
        // Why:      A program that failed at once would look fast.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!exitedWithZero(status)) throw new Error(`ended with ${status}`);
        // ```
        let succeeded = libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0;
        // `assert!` ends the test with the program's name when it did not succeed.
        assert!(succeeded, "{program} ended with status {status}");
        // What:     `child.wait()` tells the standard library the program was reaped; `wait4` already reaped it.
        // Why:      A spawned child dropped unwaited is the `zombie_processes` lint.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // child.wait();
        // ```
        let _ = child.wait();
        // What:     `ru_utime` and `ru_stime` are the user and kernel processor time as seconds and microseconds;
        //           the casts read them as the unsigned 64-bit `u64` of `Duration`, its narrower sibling being `u32`.
        // Why:      The comparison takes a `Duration`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const seconds = usage.ru_utime.tv_sec + usage.ru_stime.tv_sec;
        // ```
        let seconds: u64 = usage.ru_utime.tv_sec as u64 + usage.ru_stime.tv_sec as u64;
        // The microseconds of both halves, added.
        let microseconds = usage.ru_utime.tv_usec + usage.ru_stime.tv_usec;
        // What:     `u32::try_from(microseconds * 1_000)` turns the sum into nanoseconds,
        //           `u32` being the unsigned 32-bit whole number `Duration` takes for nanoseconds.
        // Why:      `Duration` counts small parts in nanoseconds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const nanoseconds = microseconds * 1000;
        // ```
        let nanoseconds: u32 =
            u32::try_from(microseconds * 1_000).expect("microseconds fit in a u32 of nanoseconds");
        // What:     `Duration::new(seconds, nanoseconds)` builds the span; the tail expression returns it.
        // Why:      It is the turn's time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return seconds * 1e9 + nanoseconds;
        // ```
        return Duration::new(seconds, nanoseconds);
    }

    /// What:
    ///     The two sides that take turns:
    ///     `list-targets` and `true` in the same seal.
    /// Why:
    ///     Both turns need the same sample trees.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type AListingAndTrue = { sample: string };
    /// ```
    struct AListingAndTrue {
        /// The sample trees the sealed view puts in place of the machine's.
        sample: PathBuf,
    }

    /// What:
    ///     `impl TimeASide for AListingAndTrue` gives the comparison the method it asks for.
    /// Why:
    ///     The subject lists the sample targets and the control does nothing in the same seal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// class AListingAndTrue { time(side: 'subject' | 'control'): number }
    /// ```
    impl TimeASide for AListingAndTrue {
        fn time(
            &mut self,
            side: Side,
        ) -> Duration {
            // What:     `side == Side::Subject` asks whether this turn is the program under test.
            // Why:      The two sides are different programs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (side === 'subject') { ... }
            // ```
            if side == Side::Subject {
                // What:     `env!("CARGO_BIN_EXE_wg-quicker-exempt")` is the path of the program Cargo built for this run.
                // Why:      The test times the built program, not an installed one.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return processorTimeOfASealedTurn(this.sample, builtProgram, ['list-targets', '1000']);
                // ```
                return processor_time_of_a_sealed_turn(
                    &self.sample,
                    env!("CARGO_BIN_EXE_wg-quicker-exempt"),
                    &["list-targets", "1000"],
                );
            }
            // `true` takes no arguments and reads no sample trees, but pays the same seal.
            return processor_time_of_a_sealed_turn(&self.sample, TRUE_PROGRAM, &[]);
        }
    }

    /// What:
    ///     `#[test]` registers this function as a test;
    ///     it fails when `list-targets` takes
    ///     more processor time than the bound allows beside `true` in the same seal.
    /// Why:
    ///     A slower scan is a slower answer for the person who runs `list-targets`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// test('listing the targets costs little beside a program that does nothing', () => {});
    /// ```
    #[test]
    fn listing_the_targets_costs_little_beside_a_program_that_does_nothing() {
        // The sample trees the sealed view shows in place of the machine's.
        let sample: PathBuf = list_targets_sample("list-targets-speed");
        // What:     `for number in 0..EXTRA_PROCESSES` counts the extra processes,
        //           `format!("{}", 10_000 + number)` names each process folder,
        //           and `fs::create_dir_all`, `symlink` and `fs::write` build its `exe` link and `cgroup` file.
        // Why:      The scan reads every process in the tree, so a large tree makes the scan's work the larger part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let number = 0; number < EXTRA_PROCESSES; number += 1) {
        //   const process = join(sample, 'proc', String(10000 + number));
        //   mkdirSync(process, { recursive: true }); symlinkSync('/usr/lib/firefox/firefox', join(process, 'exe'));
        //   writeFileSync(join(process, 'cgroup'), `0::/${APP_SLICE}/app-firefox@a.service\n`);
        // }
        // ```
        for number in 0..EXTRA_PROCESSES {
            // The folder the kernel would show for this extra process.
            let process = sample.join("proc").join(format!("{}", 10_000 + number));
            // Made before its two entries.
            fs::create_dir_all(&process).expect("make an extra sample process");
            // What:     `symlink` makes the `exe` entry point at the Firefox program.
            // Why:      The scan reads where this link points to learn which program the process runs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // symlinkSync('/usr/lib/firefox/firefox', join(process, 'exe'));
            // ```
            symlink("/usr/lib/firefox/firefox", process.join("exe"))
                .expect("link the extra sample program");
            // The one line the kernel writes about the process's group: the Firefox group of the sample.
            fs::write(
                process.join("cgroup"),
                format!("0::/{APP_SLICE}/app-firefox@a.service\n"),
            )
            .expect("write the group of an extra process");
        }
        // What:     `answer_to` runs the built program once in the seal; `.status.code()` is its exit code.
        // Why:      A test must prove the program does its work before timing it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const once = answerTo(sample, ['list-targets', '1000']);
        // ```
        let once = answer_to(&sample, &["list-targets", "1000"]);
        // `assert_eq!` stops the test with the program's message unless it ended with status 0.
        assert_eq!(
            once.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&once.stderr)
        );
        // What:     `AListingAndTrue { sample }` fills the record with the owned path.
        // Why:      The comparison asks it for turns until the test ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const programs = { sample };
        // ```
        let mut programs = AListingAndTrue {
            sample,
        };
        // What:     `compare_two_programs` takes the turns and answers a judgement;
        //           `.expect_within` prints its numbers and stops the test unless within the bound.
        // Why:      Every run leaves the ratio it was judged on in the log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // compareTwoPrograms(programs, rounds, bounds).expectWithin('listing targets against true');
        // ```
        compare_two_programs(
            &mut programs,
            Rounds {
                warm_up: 0,
                at_least: TURNS,
                at_most: TURNS_AT_MOST,
            },
            Bounds {
                figure: Figure::NearFastest,
                most_times: MOST_TIMES_DOING_NOTHING,
                most_control_spread: MOST_SPREAD_OF_TRUE,
            },
        )
        .expect_within("speed: listing targets against true, processor time");
        // Nothing of the sample is left behind.
        fs::remove_dir_all(&programs.sample).expect("remove the sample trees");
    }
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
