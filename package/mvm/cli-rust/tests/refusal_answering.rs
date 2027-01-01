//! What:
//!     Real invocations of the built Rust `mvm` for wrong calls it must refuse itself,
//!     and for calls it must still hand over.
//! Why:
//!     A wrong call must be refused by the Rust program with clap's own message on standard error and status one,
//!     without starting Node;
//!     a call today's program accepts must still reach Node.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // refusal_answering.test.ts: run each wrong call with a trap `node` and check its refusal.
//! ```

// What:     `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:      the trap script and these tests use Unix executable bits and `/bin/sh`.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform === 'win32') process.exit(0);
// ```
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the filesystem calls that build the trap,
/// the empty hosts file and read its marker.
/// What:
///     `std::fs` writes files and folders,
/// sets permissions and checks whether a path exists.
///     Its sibling `std::path` names paths without touching disk.
/// Why:
///     The trap `node` script writes a marker when a call is handed over,
/// and its absence proves the call was refused without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import `PermissionsExt`,
/// the Unix permission mode helper.
/// What:
///     `PermissionsExt::from_mode(0o700)` builds the executable permission bits of a script.
///     Its sibling `fs::set_permissions` alone takes an existing `Permissions` value.
/// Why:
///     The trap script must be executable so the hand-over can start it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // chmodSync(path, 0o700)
/// ```
use std::os::unix::fs::PermissionsExt as _;

/// Import the owned path type.
/// What:
///     `PathBuf` owns a filesystem path.
///     Its sibling `&Path` borrows one and `String` cannot join path segments.
/// Why:
///     The test names the trap folder,
/// the empty hosts file and the marker path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import the process builder that starts the built binary.
/// What:
///     `Command` describes a program,
/// arguments and environment,
/// and `Output` holds what a finished child wrote.
///     Their sibling `Child` is a still-running process.
/// Why:
///     Each case runs the built `mvm` with a trap `node` on PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// Import the disposable folder builder.
/// What:
///     `Builder` makes a uniquely named folder inside `CARGO_TARGET_TMPDIR` and removes it on drop.
///     Its sibling `tempfile::tempdir` creates one under the system temporary folder.
/// Why:
///     The trap script and marker stay out of the system temporary folder and are removed with the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BIN = process.env.CARGO_BIN_EXE_mvm;
/// ```
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// The exit status a handed-over call ends with through the trap program.
/// What:
///     `77` is a value no refusal uses,
/// so only the trap can have produced it.
///     Its siblings are `0` (success) and `1` (a refusal).
/// Why:
///     A call that reached Node must be distinguishable from one refused by this program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRAP_EXIT_STATUS = 77;
/// ```
const TRAP_EXIT_STATUS: i32 = 77;

/// One wrong call in the refusal table.
/// What:
///     `args` are the words after `mvm`,
///     and `expected` is the wrong word or the missing name its message must mention.
/// Why:
///     Each case checks that clap's or our backend message names what was wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrongCall = { args: readonly string[]; expected: string };
/// ```
struct WrongCall {
    /// The words after the program name.
    args: &'static [&'static str],
    /// A substring the refusal must hold,
    /// naming the wrong word or the missing one.
    expected: &'static str,
}

/// A trap folder holding one executable `node` script and its marker path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Trap = { root: TempDir; marker: string; bin: string; hosts: string };
/// ```
struct Trap {
    /// The disposable root that removes the trap,
    /// marker and hosts file.
    /// The field is held so the folder lives until the trap is dropped,
    /// and its leading underscore says nothing reads it directly.
    _root: TempDir,
    /// The file the trap writes when it runs.
    marker: PathBuf,
    /// The only folder on a checked child's PATH.
    bin: PathBuf,
    /// The empty hosts file handed to both programs.
    hosts: PathBuf,
}

/// Build a folder holding an executable `node` that marks its start and exits 77,
/// and an empty hosts file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeTrap(): Trap { ... }
/// ```
fn make_trap() -> Trap {
    // What: create the parent folder Cargo names for this test binary.
    // Why:  `tempdir_in` needs it to exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.mkdirSync(env.CARGO_TARGET_TMPDIR, { recursive: true });
    // ```
    fs::create_dir_all(env!("CARGO_TARGET_TMPDIR",))
        .expect("Cargo's test temporary folder must be creatable");
    // What: make one disposable root and take its own path.
    // Why:  the trap folder and marker are joined beneath it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = mkdtempSync(join(CARGO_TARGET_TMPDIR, 'mvm-refusal-trap-'));
    // ```
    let root: TempDir = Builder::new()
        .prefix("mvm-refusal-trap-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR",))
        .expect("the trap root must be creatable");
    let bin: PathBuf = root.path().join("bin");
    let marker: PathBuf = root.path().join("node-started");
    let hosts: PathBuf = root.path().join("hosts.json");
    fs::create_dir_all(bin.as_path()).expect("the trap folder must be creatable");
    fs::write(hosts.as_path(), "{}").expect("the empty hosts file must be writable");
    let script: PathBuf = bin.join("node");
    // What: write a shell script that touches the marker and exits 77.
    // Why:  its marker proves a hand-over started it, and its status differs from a refusal's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.writeFileSync(script, '#!/bin/sh\n: > "$MARKER"\nexit 77\n');
    // ```
    fs::write(script.as_path(), "#!/bin/sh\n: > \"$MARKER\"\nexit 77\n")
        .expect("the trap script must be writable");
    fs::set_permissions(script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the trap script must be executable");
    return Trap {
        _root: root,
        marker,
        bin,
        hosts,
    };
}

/// Remove a marker left by one case before the next case runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearMarker(marker: string): void { if (fs.existsSync(marker)) fs.rmSync(marker); }
/// ```
fn clear_marker(trap: &Trap) {
    if trap.marker.exists() {
        fs::remove_file(trap.marker.as_path()).expect("the old marker must be removable");
    }
}

/// Run the built program with only the trap on PATH and no backend variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runRust(args: readonly string[], trap: Trap): Output { ... }
/// ```
fn run_rust(
    args: &[&str],
    trap: &Trap,
) -> Output {
    // What: build a child command with a cleared environment.
    // Why:  no inherited backend or PATH variable can change the answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command(BIN);
    // ```
    let mut command = Command::new(BIN);
    command.args(args);
    command.env_clear();
    command.env("PATH", trap.bin.as_os_str());
    command.env("MARKER", trap.marker.as_os_str());
    command.env("MVM_HOSTS_FILE", trap.hosts.as_os_str());
    // What: run the program to completion and collect its streams.
    // Why:  each case checks its exit status and text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return spawnSync(command);
    // ```
    return command.output().expect("the built mvm must start");
}

/// Every wrong call is refused by this program without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses every wrong call without starting node', () => { ... });
/// ```
#[test]
fn wrong_calls_are_refused_without_starting_node() {
    let trap = make_trap();
    // What: the table of wrong calls and the word each refusal must name.
    // Why:  every case must leave the trap unstarted, print nothing on stdout, and exit one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrongCalls: WrongCall[] = [...];
    // ```
    let wrong_calls: &[WrongCall] = &[
        WrongCall {
            args: &[],
            expected: "subcommand",
        },
        WrongCall {
            args: &["--verbose"],
            expected: "subcommand",
        },
        WrongCall {
            args: &["--"],
            expected: "subcommand",
        },
        WrongCall {
            args: &["--", "--help"],
            expected: "--help",
        },
        WrongCall {
            args: &["get"],
            expected: "get",
        },
        WrongCall {
            args: &["shel"],
            expected: "shel",
        },
        WrongCall {
            args: &["help"],
            expected: "help",
        },
        WrongCall {
            args: &["List"],
            expected: "List",
        },
        WrongCall {
            args: &["--bogus"],
            expected: "--bogus",
        },
        WrongCall {
            args: &["--bogus=x"],
            expected: "--bogus",
        },
        WrongCall {
            args: &["--bogus", "--help"],
            expected: "--bogus",
        },
        WrongCall {
            args: &["-h"],
            expected: "-h",
        },
        WrongCall {
            args: &["-xyz"],
            expected: "-x",
        },
        WrongCall {
            args: &["--version"],
            expected: "--version",
        },
        WrongCall {
            args: &["--prefix=x"],
            expected: "--prefix",
        },
        WrongCall {
            args: &["create", "vm", "--bogus"],
            expected: "--bogus",
        },
        WrongCall {
            args: &["create", "vm", "--bogus=x"],
            expected: "--bogus",
        },
        WrongCall {
            args: &["list", "--bogus"],
            expected: "--bogus",
        },
        WrongCall {
            args: &["create", "vm", "-x"],
            expected: "-x",
        },
        WrongCall {
            args: &["list", "--vcpus", "2"],
            expected: "--vcpus",
        },
        WrongCall {
            args: &["create"],
            expected: "NAME",
        },
        WrongCall {
            args: &["shell"],
            expected: "NAME",
        },
        WrongCall {
            args: &["screenshot", "vm"],
            expected: "FILE",
        },
        WrongCall {
            args: &["push", "a", "b"],
            expected: "PATH",
        },
        WrongCall {
            args: &["pull", "a", "b"],
            expected: "PATH",
        },
        WrongCall {
            args: &["exec"],
            expected: "NAME",
        },
        WrongCall {
            args: &["remove-template"],
            expected: "NAME",
        },
        WrongCall {
            args: &["create", "a", "b"],
            expected: "'b'",
        },
        WrongCall {
            args: &["list", "x"],
            expected: "'x'",
        },
        WrongCall {
            args: &["leftovers", "extra"],
            expected: "'extra'",
        },
        WrongCall {
            args: &["screenshot", "vm", "f", "extra"],
            expected: "'extra'",
        },
        WrongCall {
            args: &["push", "a", "b", "c", "d"],
            expected: "'d'",
        },
        WrongCall {
            args: &["create", "vm", "--", "extra"],
            expected: "'extra'",
        },
        WrongCall {
            args: &["list", "--prefix"],
            expected: "--prefix",
        },
        WrongCall {
            args: &["create", "vm", "--vcpus"],
            expected: "--vcpus",
        },
        WrongCall {
            args: &["create", "vm", "--network"],
            expected: "--network",
        },
        WrongCall {
            args: &["create", "vm", "--delete-after"],
            expected: "--delete-after",
        },
        WrongCall {
            args: &["destroy", "--by"],
            expected: "--by",
        },
        WrongCall {
            args: &["create", "vm", "--network", "bogus"],
            expected: "bogus",
        },
        WrongCall {
            args: &["create", "vm", "--network=bogus"],
            expected: "bogus",
        },
        WrongCall {
            args: &["create", "vm", "--screen", "bad"],
            expected: "bad",
        },
        WrongCall {
            args: &["create", "vm", "--needs-vm", "bad"],
            expected: "bad",
        },
        WrongCall {
            args: &["destroy", "--by", "bad", "vm"],
            expected: "bad",
        },
        WrongCall {
            args: &["destroy", "--by", "bad", "--all"],
            expected: "bad",
        },
        WrongCall {
            args: &["--backend", "libvirt", "destroy", "--by", "id", "vm"],
            expected: "no provider identifier",
        },
        WrongCall {
            args: &["bake-dev-tools-image", "--system", "bad"],
            expected: "bad",
        },
        WrongCall {
            args: &["create", "vm", "--vcpus", "0"],
            expected: "0",
        },
        WrongCall {
            args: &["create", "vm", "--vcpus", "abc"],
            expected: "abc",
        },
        WrongCall {
            args: &["create", "vm", "--vcpus", "-1"],
            expected: "-1",
        },
        WrongCall {
            args: &["create", "vm", "--vcpus", "1.5"],
            expected: "1.5",
        },
        WrongCall {
            args: &["create", "vm", "--memory", "0"],
            expected: "0",
        },
        WrongCall {
            args: &["create", "vm", "--quota-wait-seconds", "-1"],
            expected: "-1",
        },
        WrongCall {
            args: &["create", "vm", "--vcpus", "9007199254740992"],
            expected: "9007199254740992",
        },
        WrongCall {
            args: &["run", "--vcpus", "abc"],
            expected: "abc",
        },
        WrongCall {
            args: &["sizes", "--memory", "0"],
            expected: "0",
        },
        WrongCall {
            args: &["create", "vm", "--disk-gib", "0"],
            expected: "0",
        },
        WrongCall {
            args: &["create", "vm", "--disk-gib", "abc"],
            expected: "abc",
        },
        WrongCall {
            args: &["sizes", "--disk-gib", "1.5"],
            expected: "1.5",
        },
        WrongCall {
            args: &["run-commit", "--disk-gib", "0"],
            expected: "0",
        },
        WrongCall {
            args: &["run-commit", "--vcpus", "0"],
            expected: "0",
        },
        WrongCall {
            args: &["destroy", "--all=x", "vm"],
            expected: "--all",
        },
        WrongCall {
            args: &["create", "vm", "--from", "a", "--from", "b"],
            expected: "--from",
        },
        WrongCall {
            args: &["destroy", "--all", "--all"],
            expected: "--all",
        },
        WrongCall {
            args: &["destroy", "--by", "id", "--by", "name", "vm"],
            expected: "--by",
        },
        WrongCall {
            args: &["list", "--prefix=a", "--prefix=b"],
            expected: "--prefix",
        },
        WrongCall {
            args: &["create", "vm", "--needs-vm", "kvm", "--needs-vm", "bad"],
            expected: "bad",
        },
        WrongCall {
            args: &["destroy"],
            expected: "--all",
        },
        WrongCall {
            args: &["rm"],
            expected: "--all",
        },
        WrongCall {
            args: &["destroy", "--by", "id"],
            expected: "--all",
        },
        WrongCall {
            args: &["destroy", "a", "--all"],
            expected: "--all",
        },
        WrongCall {
            args: &["destroy", "--all", "a"],
            expected: "--all",
        },
        WrongCall {
            args: &["rm", "a", "--all"],
            expected: "--all",
        },
        WrongCall {
            args: &["list"],
            expected: "backend",
        },
        WrongCall {
            args: &["create", "vm"],
            expected: "backend",
        },
        WrongCall {
            args: &["create", "--", "-x"],
            expected: "backend",
        },
        WrongCall {
            args: &["exec", "vm", "--", "tool", "--help"],
            expected: "backend",
        },
        WrongCall {
            args: &["--backend", "bogus", "list"],
            expected: "bogus",
        },
        WrongCall {
            args: &["--backend=bogus", "list"],
            expected: "bogus",
        },
        WrongCall {
            args: &["--backend", "local-beam-gcloud", "list"],
            expected: "local-beam-gcloud",
        },
        WrongCall {
            args: &["--backend", "--help", "list"],
            expected: "--help",
        },
        WrongCall {
            args: &["destroy", "--by", "id", "--", "--all"],
            expected: "backend",
        },
        WrongCall {
            args: &["destroy", "--by", "id", "--all", "--by", "name"],
            expected: "--by",
        },
    ];
    for wrong_call in wrong_calls {
        clear_marker(&trap);
        let output: Output = run_rust(wrong_call.args, &trap);
        let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert!(
            !trap.marker.exists(),
            "mvm {:?} must be refused without starting Node: {stderr}",
            wrong_call.args,
        );
        assert_eq!(
            output.status.code(),
            Some(1),
            "mvm {:?} must exit one: {stderr}",
            wrong_call.args,
        );
        assert!(
            stdout.is_empty(),
            "mvm {:?} must write nothing on standard output: {stdout}",
            wrong_call.args,
        );
        assert!(
            stderr.contains(wrong_call.expected),
            "mvm {:?} must name {:?} in its refusal: {stderr}",
            wrong_call.args,
            wrong_call.expected,
        );
    }
}

/// Calls today's program accepts still reach it,
/// unchanged,
/// with the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands every right call over to todays program', () => { ... });
/// ```
#[test]
fn right_calls_still_reach_todays_program() {
    let trap = make_trap();
    // What: calls today's program accepts, including ones whose words look like a refusal.
    // Why:  a right call refused here is the worst outcome,
    //       so these must all reach Node unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rightCalls: string[][] = [...];
    // ```
    let right_calls: &[&[&str]] = &[
        &["--backend", "libvirt", "list"],
        &["--backend", "libvirt", "list", "--prefix", "x"],
        &["--backend", "libvirt", "ls", "--prefix", "x"],
        &[
            "--backend",
            "libvirt",
            "create",
            "vm",
            "--vcpus",
            "2",
            "--memory",
            "4",
        ],
        &["--backend", "libvirt", "create", "--from", "-x", "vm"],
        &["--backend", "libvirt", "list", "--prefix", "--bogus"],
        &["--backend", "libvirt", "create", "vm", "--image="],
        &["--backend", "libvirt", "create", "vm", "--network=none"],
        &["--backend", "libvirt", "destroy", "a"],
        &["--backend", "libvirt", "destroy", "--all", "--by", "id"],
        &[
            "--backend",
            "libvirt",
            "destroy",
            "--all",
            "--prefix",
            "yd-",
        ],
        &[
            "--backend",
            "libvirt",
            "destroy",
            "--all",
            "--no-enforce-one-round",
        ],
        &[
            "--backend",
            "libvirt",
            "run",
            "--vcpus",
            "1",
            "--",
            "echo",
            "-x",
        ],
        &["--backend", "libvirt", "exec", "vm", "foo", "bar"],
        &["--backend", "libvirt", "exec", "vm", "--", "tool", "--help"],
        &[
            "--backend",
            "libvirt",
            "run-commit",
            "--pull",
            "a",
            "--pull",
            "b",
            "--",
            "cmd",
        ],
        &[
            "--backend",
            "auto",
            "run-commit",
            "--again-when-taken-away",
            "--",
            "cmd",
        ],
        &[
            "--backend",
            "gcloud",
            "run-commit",
            "--keep-no-disk",
            "--",
            "cmd",
        ],
        &["--backend", "libvirt", "sizes", "--vcpus", "1"],
        &["--backend", "libvirt", "push", "vm", "a", "b"],
        &["--backend", "libvirt", "pull", "vm", "a", "b"],
        &["--backend", "libvirt", "screenshot", "vm", "f"],
        &["--backend", "libvirt", "remove-template", "n"],
        &[
            "--backend",
            "libvirt",
            "bake-dev-tools-image",
            "--system",
            "ubuntu",
        ],
        &["--backend", "libvirt", "bake-stored-image"],
        &["bake-windows-dev-tools"],
        &["--internal-iap-tunnel"],
        &["--verbose", "--backend", "libvirt", "list"],
        &["--backend=libvirt", "list"],
        &["list", "--backend", "libvirt"],
    ];
    for &args in right_calls {
        clear_marker(&trap);
        let output: Output = run_rust(args, &trap);
        assert!(
            trap.marker.exists(),
            "mvm {args:?} must be handed over to today's program: {}",
            String::from_utf8_lossy(output.stderr.as_slice()),
        );
        assert_eq!(
            output.status.code(),
            Some(TRAP_EXIT_STATUS),
            "mvm {args:?} must end with the trap program's status",
        );
    }
}

/// What:
///     The part of a refusal that lists every backend.
/// Why:
///     The words before it name the program and the wrong word,
///     and only the list is compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backendsNamedIn = (stderr: string) => stderr.split('Available backends: ')[1]?.trim();
/// ```
fn backends_named_in(output: &Output) -> String {
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let Some((_before, list)) = said.split_once("Available backends: ") else {
        panic!("the refusal must list the backends: {said}");
    };
    return list.trim().to_owned();
}

/// What:
///     Both programs list the same backends for an unknown one.
/// Why:
///     A backend added to today's program alone would be refused by this one before it reaches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('names the same backends as todays program', () => { ... });
/// ```
#[test]
fn both_programs_name_the_same_backends() {
    let trap = make_trap();
    let unknown: &[&str] = &["--backend", "bogus", "list"];
    let ours: Output = run_rust(unknown, &trap);
    let todays: Output = file_sink_off::with_file_sink_off(Command::new("node"))
        .arg(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
        .args(unknown)
        .output()
        .expect("today's program starts");
    assert_eq!(backends_named_in(&ours), backends_named_in(&todays));
}

/// What:
///     Both programs refuse a wrong branch scan with the same words and the same exit status.
/// Why:
///     The scan reads its words with a strict parser of its own,
///     so clap's refusals do not stand in for today's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a wrong branch scan as todays program does', () => { ... });
/// ```
#[test]
fn both_programs_refuse_a_wrong_branch_scan_with_the_same_words() {
    let trap = make_trap();
    let wrong_scans: &[&[&str]] = &[
        &["scan-a-branch", "--bogus"],
        &["scan-a-branch", "--base"],
        &["scan-a-branch", "--help", "junk"],
        &["scan-a-branch", "--base", "--help"],
        &["scan-a-branch", "--help=yes"],
        &["scan-a-branch", "-b"],
        &["scan-a-branch", "-"],
        &["scan-a-branch", "--", "junk"],
    ];
    for &args in wrong_scans {
        clear_marker(&trap);
        let ours: Output = run_rust(args, &trap);
        let todays: Output = file_sink_off::with_file_sink_off(Command::new("node"))
            .arg(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .args(args)
            .output()
            .expect("today's program starts");
        assert!(
            !trap.marker.exists(),
            "mvm {args:?} must be refused without starting Node",
        );
        assert_eq!(
            (
                ours.status.code(),
                String::from_utf8_lossy(ours.stderr.as_slice()),
                String::from_utf8_lossy(ours.stdout.as_slice()),
            ),
            (
                todays.status.code(),
                String::from_utf8_lossy(todays.stderr.as_slice()),
                String::from_utf8_lossy(todays.stdout.as_slice()),
            ),
            "mvm {args:?} must be refused as today's program refuses it",
        );
    }
}

/// Calls left to today's program on purpose still reach it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over the calls it leaves to todays own rules', () => { ... });
/// ```
#[test]
fn calls_left_to_todays_program_still_reach_node() {
    let trap = make_trap();
    // What: calls whose work or worker handling belongs to today's program.
    // Why:  a branch scan without a listing file must ask the providers,
    //       and each hidden worker word starts its own worker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leftCalls: string[][] = [...];
    // ```
    let left_calls: &[&[&str]] = &[
        &["scan-a-branch"],
        &["scan-a-branch", "--base", "HEAD~1"],
        &["--internal-gcloud-kept-disk-sweep"],
        &["--internal-gcloud-gone-run-sweep"],
        &["--internal-run-owned-machine-sweep", "gcloud"],
        &["--internal-aws-bake"],
    ];
    for &args in left_calls {
        clear_marker(&trap);
        let output: Output = run_rust(args, &trap);
        assert!(
            trap.marker.exists(),
            "mvm {args:?} must be handed over to today's program: {}",
            String::from_utf8_lossy(output.stderr.as_slice()),
        );
        assert_eq!(
            output.status.code(),
            Some(TRAP_EXIT_STATUS),
            "mvm {args:?} must end with the trap program's status",
        );
    }
}

/// `--no-spot` beside `--rental spot` is refused naming both words without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses --no-spot beside --rental spot naming both words', () => { ... });
/// ```
#[test]
fn no_spot_beside_spot_is_refused_naming_both_words() {
    let trap = make_trap();
    let conflicting: &[&[&str]] = &[
        &["create", "vm", "--no-spot", "--rental", "spot"],
        &["run", "--no-spot", "--rental", "spot", "--", "true"],
        &["run-commit", "--no-spot", "--rental", "spot", "--", "true"],
        &["sizes", "--no-spot", "--rental", "spot"],
    ];
    for &args in conflicting {
        clear_marker(&trap);
        let output: Output = run_rust(args, &trap);
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert!(
            !trap.marker.exists(),
            "mvm {args:?} must be refused without starting Node: {stderr}",
        );
        assert_eq!(output.status.code(), Some(1), "mvm {args:?} must exit one");
        assert!(
            stderr.contains("--no-spot") && stderr.contains("--rental spot"),
            "mvm {args:?} must name both words: {stderr}",
        );
    }
}
