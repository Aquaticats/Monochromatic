//! What:
//! End-to-end controls of the report a command prints on standard output:
//! what a caller receives when that stream refuses it,
//! what the command ends with,
//! and what the wait for a stream nobody reads costs a command that prints many lines.
//! Why:
//! Every control in `notices_tests.rs` hands the writer a stream of its own,
//! so none of them holds that the shipped `report` and `report_line` reach standard output at all,
//! nor which status a verb ends with when they do not:
//! the second-pass read of `0.2.7-alpha.22` showed `bin --json > /dev/full` exiting 0 with nothing
//! delivered and nothing said,
//! which a script reads as an empty plan.
//! The verbs here run the built binary with nothing changed but the stream,
//! which is the state a caller meets.

use monochromatic_empty_home as _;

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// Imports the safe descriptor calls the crate already uses,
/// so the stream a command meets is a real pipe another process left non-blocking,
/// and the call that says how much a pipe holds,
/// which an arm that leaves a chosen room free needs.
use rustix::fs::{
    OFlags,
    fcntl_setfl,
};
use rustix::pipe::{
    fcntl_getpipe_size,
    pipe,
};

/// Imports the status a verb ends with when its only product did not reach its stream.
use chromapm::constants::THE_REPORT_WAS_LOST_EXIT_CODE;
use chromapm::toolchain::lock::{
    parse_lock,
    render_lock,
};
/// Imports the lock reader and writer,
/// so an arm that needs a lock the program accepts writes it the way the program would.
use chromapm::toolchain::scope::ScopeKind;
/// Imports the plan and lock file names the root search reads.
use chromapm::toolchain::scope::{
    LOCK_FILE_NAME,
    PLAN_FILE_NAME,
};

/// What:
/// The variable that names the directory a run reads as this account's process table,
/// and the name of the folder inside the fixture that such a run reads.
/// Why:
/// The prune keeps every copy a process that hides what it runs may have opened,
/// so an arm that counts the lines of a toolchain prune's report hands the run a table it owns;
/// a named table that exists and holds nothing names no process and keeps nothing,
/// and the folder has to exist,
/// because one this run cannot list keeps every copy.
/// The variable's name is spelled here as well as in the crate because an integration test links the library
/// without its test-only items.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_TABLE_A_CONTROL_NAMES = 'CHROMAPM_TEST_PROCESS_TABLE';
/// const A_TABLE_THAT_NAMES_NO_PROCESS = 'a-table-that-names-no-process';
/// ```
const A_TABLE_A_CONTROL_NAMES: &str = "CHROMAPM_TEST_PROCESS_TABLE";

/// The name of the folder inside the fixture that stands for this account's process table.
const A_TABLE_THAT_NAMES_NO_PROCESS: &str = "a-table-that-names-no-process";

/// What:
/// The plan every arm reads:
/// one archive tool whose bin is `bin`,
/// and the `go` entry a `go:` request needs before it can be added.
/// Why:
/// `bin` and `list` need a plan and nothing else,
/// and the `install` arm adds a `go:` request,
/// which a plan may only add when its own `go` entry is there to install it.
const PLAN: &str = r#"{
  // The toolchain a `go:` request installs with, and one archive tool to report on.
  "schemaVersion": 1,
  "tools": {
    "go": { "request": "go:1.23.4", "route": "go-install", "bins": ["go"] },
    "bin": { "request": "github:marcosnils/bin@0.29.4", "route": "archive", "bins": ["bin"] },
  },
}
"#;

/// What:
/// The lock the fixture writes,
/// without the digest the current program puts on it,
/// the way the TypeScript tool wrote one.
/// Why:
/// An arm needs a lock the program accepts as a file,
/// and the `install --lockfile-only` arm needs one it refuses on its digest,
/// which is the refusal that shows the command reached its check after a report was refused.
const OLD_LOCK: &str = r#"{
  "schemaVersion": 1,
  "generatedFrom": "package/file-enforcer/core/src/toolchain/plan.ts",
  "tools": {
    "go": {
      "request": "go:1.23.4", "version": "1.23.4", "route": "go-install", "bins": ["go"], "env": {}, "options": {}, "artifacts": {}
    },
    "bin": {
      "request": "github:marcosnils/bin@0.29.4", "version": "0.29.4", "route": "archive", "bins": ["bin"], "env": {}, "options": {},
      "artifacts": { "linux-x64": { "url": "https://example.invalid/bin.tar.gz", "sha256": "439e9c438acdf6a6ffe47418da709153d66c4bed812e30a473faacb107dd2791" } }
    }
  }
}
"#;

/// What:
/// A throwaway tree a control runs a verb in:
/// a home,
/// a cargo home,
/// and a work tree holding the plan and the lock.
/// Why:
/// Every verb reads its scope from the directory it starts in and its cargo home from the environment,
/// so a disposable tree of both is what keeps the controls off this machine's real files.
struct Fixture {
    /// The one directory the whole tree lives under.
    directory: tempfile::TempDir,
}

impl Fixture {
    /// What:
    /// `fn new(stale_crates: usize) -> Fixture` makes the tree,
    /// with `stale_crates` cached crates of this repository's own that `prune` deletes.
    /// Why:
    /// The `prune` arms need report lines to lose,
    /// and the number of stale crates is what decides how many lines the command prints.
    fn new(stale_crates: usize) -> Fixture {
        let directory =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a fixture root");
        for under in [
            "home",
            "work/sub",
            "emptybin",
            "data",
            "config",
            A_TABLE_THAT_NAMES_NO_PROCESS,
        ] {
            fs::create_dir_all(directory.path().join(under)).expect("make the fixture's folders");
        }
        fs::write(directory.path().join("work").join(PLAN_FILE_NAME), PLAN)
            .expect("write the plan");
        fs::write(directory.path().join("work").join(LOCK_FILE_NAME), OLD_LOCK)
            .expect("write the lock");
        // What: the two folders cargo keeps a cached crate in, under the registry's index folder.
        // Why: `prune` lists the sources and the archives,
        //  and deletes the superseded version of each,
        //  so both hold one entry per crate and version the command reports on.
        let registry: PathBuf = directory.path().join("cargo/registry");
        let index: &str = "index.crates.io-0000000000000000";
        for number in 0..stale_crates {
            for version in ["0.1.0", "0.2.0"] {
                let name: String = format!("monochromatic-crate{number}-{version}");
                fs::create_dir_all(registry.join("src").join(index).join(&name))
                    .expect("make a cached crate's source folder");
                fs::create_dir_all(registry.join("cache").join(index))
                    .expect("make the cache folder");
                fs::write(
                    registry
                        .join("cache")
                        .join(index)
                        .join(format!("{name}.crate")),
                    b"x",
                )
                .expect("write a cached archive");
            }
        }
        return Fixture {
            directory,
        };
    }

    /// The work tree the verb starts in.
    fn work(&self) -> PathBuf {
        return self.directory.path().join("work").join("sub");
    }

    /// The cargo home the tree's registry is in.
    fn cargo(&self) -> PathBuf {
        return self.directory.path().join("cargo");
    }

    /// What:
    /// The directory a tool's version lives in under the toolchain root.
    /// Why:
    /// The observers of the archive and `go` routes read a version directory and its programs,
    /// so an arm that needs a tool in sync plants them here.
    fn version_directory(
        &self,
        tool: &str,
        version: &str,
    ) -> PathBuf {
        return self.toolchain().join(tool).join(version);
    }

    /// What:
    /// The toolchain root a repository scope installs into,
    /// which is `$XDG_DATA_HOME/monochromatic-dev/toolchain`.
    /// Why:
    /// `store prune` reads the versions under it,
    /// so an arm that plants a version no lock names plants it here.
    fn toolchain(&self) -> PathBuf {
        return self
            .directory
            .path()
            .join("data")
            .join("monochromatic-dev")
            .join("toolchain");
    }

    /// What:
    /// Makes the work tree a git repository.
    /// Why:
    /// `store prune` asks git for the repository's worktrees before it deletes anything,
    /// because another checkout's lock may name a version this one does not.
    fn git_init(&self) {
        let status = Command::new("git")
            .args(["init", "--quiet"])
            .current_dir(self.directory.path().join("work"))
            .env_clear()
            .env("HOME", self.directory.path().join("home"))
            .env("PATH", "/usr/bin:/bin")
            .status()
            .expect("start git init in the fixture's work tree");
        assert!(
            status.success(),
            "the fixture's work tree became a git repository"
        );
    }

    /// What:
    /// A command of the built binary in this tree,
    /// with nothing inherited from the caller.
    /// Why:
    /// The report goes to whatever standard output the caller gave it,
    /// which is the only thing these arms change,
    /// and the process table the run reads is the fixture's own empty one,
    /// so a copy a process of this account hides is no part of any count here.
    fn command(
        &self,
        arguments: &[&str],
    ) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_chromapm"));
        command
            .args(arguments)
            .current_dir(self.work())
            .env_clear()
            .env("HOME", self.directory.path().join("home"))
            .env("XDG_DATA_HOME", self.directory.path().join("data"))
            .env("XDG_CONFIG_HOME", self.directory.path().join("config"))
            .env("CARGO_HOME", self.cargo())
            .env("PATH", "/usr/bin:/bin")
            .env(
                A_TABLE_A_CONTROL_NAMES,
                self.directory.path().join(A_TABLE_THAT_NAMES_NO_PROCESS),
            );
        return command;
    }

    /// What:
    /// Rewrites the fixture's lock with the digest the program puts on one.
    /// Why:
    /// `list` needs a lock it can read as this program's own,
    /// and a lock without a digest is refused before any report is printed.
    fn sign_lock(&self) {
        let path: PathBuf = self.directory.path().join("work").join(LOCK_FILE_NAME);
        let text: String = fs::read_to_string(&path).expect("read the fixture's lock");
        let parsed = parse_lock(ScopeKind::Repo, &text, "the fixture's lock")
            .expect("the fixture's lock parses");
        fs::write(&path, render_lock(&parsed.lock)).expect("write the signed lock");
    }
}

/// What:
/// The stream `/dev/full`:
/// open for writing and refusing every byte with `ENOSPC`.
/// Why:
/// It is the one stream on this machine that refuses a write the way a full disk does,
/// and a full disk is the state the read measured `bin --json` exiting 0 in.
fn a_stream_that_refuses_every_byte() -> std::fs::File {
    return fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full is open for writing on this machine");
}

/// What:
/// A pipe nobody reads,
/// left non-blocking and filled to its capacity,
/// answering the read end a control must keep open and the write end a command can be given.
/// Why:
/// This is the state a reader that stopped reading leaves behind,
/// and the wait the writer makes for it is what the last control measures.
fn a_pipe_nobody_reads() -> (std::fs::File, std::fs::File) {
    let (reading, writing) = pipe().expect("make a pipe");
    fcntl_setfl(&writing, OFlags::NONBLOCK).expect("leave the writing end non-blocking");
    let mut the_write_end: std::fs::File = std::fs::File::from(writing);
    let chunk: [u8; 4096] = [b'f'; 4096];
    loop {
        match the_write_end.write(&chunk) {
            Ok(count) if count > 0 => continue,
            Ok(_) => panic!("the pipe took nothing and refused nothing part-way"),
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => break,
            Err(error) => panic!("the pipe refused the filler for good: {error}"),
        }
    }
    return (std::fs::File::from(reading), the_write_end);
}

/// What:
/// The report a file took arrives on standard output,
/// and the command ends 0.
/// Why:
/// This is the arm a reader of the other arms needs:
/// a change that made the report go to standard error,
/// or that dropped it,
/// leaves this one with nothing in the file.
#[test]
fn a_report_a_file_took_arrives_on_standard_output_and_the_command_ends_zero() {
    let fixture = Fixture::new(0);
    let taken: PathBuf = fixture.directory.path().join("report.txt");
    let file = fs::File::create(&taken).expect("make the file the report goes to");
    let output = fixture
        .command(&["bin"])
        .stdout(Stdio::from(file))
        .output()
        .expect("run chromapm bin");
    assert_eq!(
        output.status.code(),
        Some(0),
        "a stream that took the whole report leaves the command's own status: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let delivered: String = fs::read_to_string(&taken).expect("read the report the file took");
    assert!(
        delivered.ends_with('\n') && delivered.contains("chromapm-bin"),
        "the exposure directory arrives on standard output with its line end: {delivered:?}"
    );
    assert!(
        output.stderr.is_empty(),
        "nothing is said about a report the stream took: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// What:
/// A `bin` path standard output refused ends non-zero,
/// and standard error says which report did not arrive and what the stream answered.
/// Why:
/// The path is the whole product of `bin`,
/// so a caller that received none of it must not read a 0,
/// and the line on standard error is the only place it can learn why the file is empty.
#[test]
fn a_bin_path_a_refused_standard_output_did_not_take_ends_non_zero_and_is_named() {
    let fixture = Fixture::new(0);
    let output = fixture
        .command(&["bin"])
        .stdout(Stdio::from(a_stream_that_refuses_every_byte()))
        .output()
        .expect("run chromapm bin");
    assert_eq!(
        output.status.code(),
        Some(THE_REPORT_WAS_LOST_EXIT_CODE),
        "a verb whose only product is the report ends non-zero when the report did not arrive: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let said: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        said.contains("the report line on standard output did not reach it whole"),
        "standard error names the report that was lost: {said}"
    );
    assert!(
        said.contains("No space left on device"),
        "standard error names the error the stream answered: {said}"
    );
}

/// What:
/// A `bin --json` document standard output refused ends non-zero,
/// and standard error names it.
/// Why:
/// The read measured this verb exiting 0 with an empty file under `> /dev/full`,
/// which is the same loss for a caller as an empty plan.
#[test]
fn a_bin_json_document_a_refused_standard_output_did_not_take_ends_non_zero() {
    let fixture = Fixture::new(0);
    let output = fixture
        .command(&["bin", "--json"])
        .stdout(Stdio::from(a_stream_that_refuses_every_byte()))
        .output()
        .expect("run chromapm bin --json");
    assert_eq!(
        output.status.code(),
        Some(THE_REPORT_WAS_LOST_EXIT_CODE),
        "a verb whose only product is the JSON document ends non-zero when it did not arrive: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let said: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        said.contains("the report on standard output did not reach it whole"),
        "standard error names the report that was lost: {said}"
    );
}

/// What:
/// A `list` report standard output refused is named on standard error.
/// Why:
/// `list` answers drift with 1 anyway,
/// so the status alone cannot tell a caller that the report it reads was never written,
/// and the line on standard error is what says so.
#[test]
fn a_list_report_a_refused_standard_output_did_not_take_is_named_on_standard_error() {
    let fixture = Fixture::new(0);
    fixture.sign_lock();
    let output = fixture
        .command(&["list"])
        .stdout(Stdio::from(a_stream_that_refuses_every_byte()))
        .output()
        .expect("run chromapm list");
    let said: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        said.contains("the report on standard output did not reach it whole"),
        "standard error names the report that was lost: {said}"
    );
    assert_eq!(
        output.status.code(),
        Some(1),
        "the drift `list` found is its own status whichever way the report went: {said}"
    );
}

/// What:
/// A `prune` that deleted the stale crates keeps its own status when its report was refused.
/// Why:
/// The report of `prune` is the record of work it did,
/// and the work is the product:
/// a full disk must not turn a finished cleanup into a failure,
/// which is the rule the release note's first claim rests on.
#[test]
fn a_prune_that_deleted_the_stale_crates_keeps_its_own_status_when_its_report_is_refused() {
    let fixture = Fixture::new(1);
    let stale: PathBuf = fixture
        .cargo()
        .join("registry/src/index.crates.io-0000000000000000/monochromatic-crate0-0.1.0");
    assert!(
        stale.exists(),
        "the fixture holds a stale crate for the command to delete"
    );
    let output = fixture
        .command(&["cache", "delete"])
        .stdout(Stdio::from(a_stream_that_refuses_every_byte()))
        .output()
        .expect("run chromapm prune");
    assert_eq!(
        output.status.code(),
        Some(0),
        "a verb that did work keeps the status its work gave it: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        !stale.exists(),
        "the deletion the refused report was about happened anyway"
    );
    let said: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        said.contains("did not reach it whole"),
        "standard error names the report that was lost: {said}"
    );
}

/// What:
/// An `install <request>` whose two report lines were refused still reaches its lock check,
/// and its plan entry is written.
/// Why:
/// This is the release note's first claim,
/// at the boundary a caller meets it:
/// `install` prints the entries it added between the plan write and the sync,
/// so a report the stream refuses must not end the command in that gap.
/// The arm holds three things at once:
/// the plan entry was added,
/// the check's own refusal is the status and is on standard error,
/// and the two refused report lines are named there.
#[test]
fn an_install_whose_report_was_refused_still_reaches_its_lock_check() {
    let fixture = Fixture::new(0);
    let plan: PathBuf = fixture.directory.path().join("work").join(PLAN_FILE_NAME);
    let output = fixture
        .command(&[
            "install",
            "--frozen-lockfile",
            "go:example.com/cmd/fixgo@v1.0.0",
        ])
        .stdout(Stdio::from(a_stream_that_refuses_every_byte()))
        .output()
        .expect("run chromapm install");
    let said: String = String::from_utf8_lossy(&output.stderr).to_string();
    let written: String = fs::read_to_string(&plan).expect("read the plan the command wrote");
    assert!(
        written.contains("go:example.com/cmd/fixgo"),
        "the plan entry was added before the report that named it: {written}"
    );
    assert_eq!(
        output.status.code(),
        Some(1),
        "the lock check's own status is the command's, whatever the report met: {said}"
    );
    assert!(
        said.contains("the toolchain plan and lock disagree"),
        "the command reached its check after the refused report, and the check said so: {said}"
    );
    assert!(
        said.contains("did not reach it whole"),
        "the report's loss is named beside the check's refusal: {said}"
    );
    assert!(
        said.contains("the report line on standard output"),
        "the line names the report lines that did not arrive: {said}"
    );
}

/// What:
/// The report lines `prune` prints for `stale_crates` stale crates,
/// read from the arm that gives it a file.
/// Why:
/// The control below counts the writes a stream refuses,
/// so the count has to be the command's own answer and not a number typed here.
fn lines_a_prune_prints(stale_crates: usize) -> usize {
    let fixture = Fixture::new(stale_crates);
    let output = fixture
        .command(&["cache", "delete"])
        .output()
        .expect("run chromapm prune");
    assert_eq!(
        output.status.code(),
        Some(0),
        "prune ends 0 over the fixture's stale crates: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let printed: String = String::from_utf8_lossy(&output.stdout).to_string();
    return printed.lines().count();
}

/// What:
/// How long `prune` over `stale_crates` stale crates takes when standard output is a pipe nobody reads.
/// Why:
/// The state is the one a reader that stopped reading leaves,
/// and the time the command spends in it is what the wait costs.
fn seconds_of_prune_on_a_pipe_nobody_reads(stale_crates: usize) -> f64 {
    let fixture = Fixture::new(stale_crates);
    let (reading, writing) = a_pipe_nobody_reads();
    let started: Instant = Instant::now();
    let mut child = fixture
        .command(&["cache", "delete"])
        .stdout(Stdio::from(writing))
        .stderr(Stdio::piped())
        .spawn()
        .expect("start chromapm prune");
    let waited: Duration = {
        let _status: std::process::ExitStatus = child.wait().expect("wait for chromapm prune");
        started.elapsed()
    };
    assert!(
        reading.metadata().is_ok(),
        "the read end stays open, so every refused write answered \"not now\" rather than a broken pipe"
    );
    return waited.as_secs_f64();
}

/// What:
/// A stream nobody reads costs a command the wait once,
/// however many lines it prints.
/// Why:
/// The constant promises that "a reader that stops altogether costs the command this 1 s and no more",
/// and the released `0.2.7-alpha.22` counted the wait from each call's own first refusal,
/// so it took 2.0 s for two report lines and 6.1 s for six on this machine.
/// The arms are paired and their numbers come from each other:
/// six lines cost less than twice what two lines cost,
/// which no stream that waits once per line can be,
/// and no clock reading of this machine's is compared with a typed duration.
#[test]
fn a_stream_nobody_reads_costs_the_wait_once_however_many_lines_the_command_prints() {
    // What: the lines each arm's command really printed, which the arm that took them counts.
    // Why: the pairing means nothing if the two arms print the same number of lines.
    let few: usize = lines_a_prune_prints(1);
    let many: usize = lines_a_prune_prints(3);
    assert!(
        many > few,
        "the arm with more stale crates prints more report lines: {many} against {few}"
    );
    for round in 1..=2 {
        // What: the two arms' seconds, the smaller count first so the two are measured back to back.
        // Why: the machine's load moves under both arms, so a pair measured together is the finding.
        let slower_arm: f64 = seconds_of_prune_on_a_pipe_nobody_reads(3);
        let smaller_arm: f64 = seconds_of_prune_on_a_pipe_nobody_reads(1);
        assert!(
            slower_arm < smaller_arm * 2.0,
            "round {round}: {many} lines cost {slower_arm:.3} s and {few} lines cost {smaller_arm:.3} s, so the wait is paid once and not once per line"
        );
    }
}

/// What:
/// A `list` report standard output refused ends non-zero even when every tool is in sync.
/// Why:
/// The `list` arm above runs over a fixture that drifts,
/// so its status is 1 whether or not the report arrived and it cannot show the lost-report status
/// (the second-pass read of `0.2.7-alpha.23`,
/// L2).
/// Here both of the plan's tools are planted where their observers look,
/// so the only thing that can make the command end non-zero is the report that did not arrive.
#[test]
fn a_list_report_a_refused_standard_output_did_not_take_ends_non_zero_when_every_tool_is_in_sync() {
    let fixture = Fixture::new(0);
    fixture.sign_lock();
    let archive: PathBuf = fixture.version_directory("bin", "0.29.4");
    fs::create_dir_all(&archive).expect("plant the archive tool's version directory");
    let golang: PathBuf = fixture.version_directory("go", "1.23.4").join("bin");
    fs::create_dir_all(&golang).expect("plant the Go toolchain's bin folder");
    fs::write(golang.join("go"), b"#!/bin/sh\n").expect("write the go program");
    let mut permissions = fs::metadata(golang.join("go"))
        .expect("read the program")
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o755);
    fs::set_permissions(golang.join("go"), permissions).expect("make the program executable");
    let exposure: PathBuf = fixture.directory.path().join("work/.cache/chromapm-bin");
    fs::create_dir_all(&exposure).expect("make the exposure directory");
    for name in ["bin", "go"] {
        std::os::unix::fs::symlink(golang.join("go"), exposure.join(name))
            .expect("plant the exposure link where the link check looks");
    }
    let whole = fixture
        .command(&["list"])
        .output()
        .expect("run chromapm list");
    assert_eq!(
        whole.status.code(),
        Some(0),
        "the fixture is in sync, so `list` ends 0 when its report arrives: {}",
        String::from_utf8_lossy(&whole.stderr)
    );
    let output = fixture
        .command(&["list"])
        .stdout(Stdio::from(a_stream_that_refuses_every_byte()))
        .output()
        .expect("run chromapm list");
    assert_eq!(
        output.status.code(),
        Some(THE_REPORT_WAS_LOST_EXIT_CODE),
        "the only thing that changed is the stream, so the lost report is the status: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let said: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        said.contains("the report on standard output did not reach it whole"),
        "standard error names the report that was lost: {said}"
    );
}

/// What:
/// A non-blocking pipe filled until `room` bytes of it are free,
/// its read end kept by the control.
/// Why:
/// The arm below needs a stream that refuses one line and takes a later one,
/// which no blocking stream can do:
/// a write of a line larger than the room answers "not now" while a shorter line that follows fits.
fn a_pipe_with_room_for(room: usize) -> (std::fs::File, std::fs::File) {
    let (reading, writing) = pipe().expect("make a pipe");
    // What: the whole of what the pipe holds.
    // Why: the filler must leave `room` bytes free at the end of the ring,
    //  which is where the next write goes; a hole made by draining the full pipe does not,
    //  because the kernel then answers "not now" to a write that would fit in it (measured 2026-11-28
    //  on this machine's 64 KiB pipe: 275 bytes drained from a full pipe, and a 257-byte write refused).
    let capacity: usize = fcntl_getpipe_size(&writing).expect("ask the pipe how much it holds");
    assert!(
        room <= capacity,
        "the room this arm asks for is less than the pipe holds"
    );
    fcntl_setfl(&writing, OFlags::NONBLOCK).expect("leave the writing end non-blocking");
    let mut the_write_end: std::fs::File = std::fs::File::from(writing);
    let filler: Vec<u8> = vec![b'f'; capacity - room];
    let mut filled: usize = 0;
    while filled < filler.len() {
        match the_write_end.write(&filler[filled..]) {
            Ok(count) if count > 0 => filled += count,
            Ok(_) => panic!("the pipe took nothing and refused nothing part-way"),
            Err(error) => panic!("the pipe refused the filler it had room for: {error}"),
        }
    }
    return (std::fs::File::from(reading), the_write_end);
}

/// What:
/// The two version directories a toolchain-prune arm plants,
/// one under a long tool name and one under a short name,
/// and the lines the verb prints for them.
/// Why:
/// The lines have to differ in length,
/// so that a stream can refuse the first and take the last,
/// and the lengths come from the command's own output rather than from a number typed here.
fn two_version_directories_no_lock_names(fixture: &Fixture) -> Vec<String> {
    for (tool, version) in [
        ("monochromatic-tool-with-a-long-name", "0.1.0"),
        ("tool-b", "0.2.0"),
    ] {
        fs::create_dir_all(fixture.toolchain().join("cargo").join(tool).join(version))
            .expect("plant a version directory no lock names");
    }
    fixture.git_init();
    let output = fixture
        .command(&["store", "prune", "--dry-run"])
        .output()
        .expect("run chromapm store prune --dry-run");
    assert_eq!(
        output.status.code(),
        Some(0),
        "the dry run over two version directories no lock names ends 0: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let printed: String = String::from_utf8_lossy(&output.stdout).to_string();
    let lines: Vec<String> = printed.lines().map(str::to_string).collect();
    assert_eq!(lines.len(), 2, "one line per version directory: {printed}");
    assert!(
        lines[0].len() > lines[1].len(),
        "the first line is the longer one, so a stream can refuse it and take the last: {lines:?}"
    );
    return lines;
}

/// What:
/// A toolchain-prune dry run whose first line the stream refused,
/// and whose last line it took,
/// ends non-zero and names the line that did not arrive.
/// Why:
/// A dry run's whole result is its lines,
/// so a caller that received one of two must not read a 0:
/// the released `0.2.7-alpha.23` followed its last line's fate alone and ended 0 here
/// (the second-pass read of alpha.23,
/// M1).
/// The arms below differ only in the room the pipe has,
/// and every length comes from the command's own first report.
#[test]
fn a_toolchain_prune_dry_run_whose_first_line_was_lost_ends_non_zero() {
    let fixture = Fixture::new(0);
    let lines: Vec<String> = two_version_directories_no_lock_names(&fixture);
    // What: the room the pipe leaves free: the middle of the two line ends, counted from the command's own lines.
    // Why: the first line is longer than this and is refused whole, while the last one fits.
    let first_line_bytes: usize = lines[0].len() + 1;
    let last_line_bytes: usize = lines[1].len() + 1;
    assert!(
        last_line_bytes < first_line_bytes,
        "the last line is the shorter one, so a room between them refuses the first and takes the last"
    );
    let room: usize = (first_line_bytes + last_line_bytes) / 2;
    let (mut reading, writing) = a_pipe_with_room_for(room);
    let output = fixture
        .command(&["store", "prune", "--dry-run"])
        .stdout(Stdio::from(writing))
        .output()
        .expect("run chromapm store prune --dry-run");
    assert_eq!(
        output.status.code(),
        Some(THE_REPORT_WAS_LOST_EXIT_CODE),
        "a lost line makes the dry run's report not whole, so the verb ends non-zero: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let said: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        said.contains("the report line on standard output did not reach it whole"),
        "standard error names the line that was lost: {said}"
    );
    fcntl_setfl(&reading, OFlags::NONBLOCK).expect("read the pipe without waiting");
    let mut drained: Vec<u8> = Vec::new();
    let mut chunk: Vec<u8> = vec![0; 4096];
    loop {
        match std::io::Read::read(&mut reading, &mut chunk) {
            Ok(count) if count > 0 => drained.extend_from_slice(&chunk[..count]),
            _ => break,
        }
    }
    let text: String = String::from_utf8_lossy(&drained).to_string();
    let delivered: &str = match text.find("would delete ") {
        Some(start) => &text[start..],
        None => panic!("the last line reached the pipe: {text:?}"),
    };
    assert_eq!(
        delivered,
        format!("{}\n", lines[1]),
        "the line the stream had room for arrived whole and in order"
    );
    assert!(
        !delivered.contains(&lines[0]),
        "the line the stream refused is the one the failure names: {delivered:?}"
    );
}

/// What:
/// A toolchain-prune dry run whose lines all fit ends 0 with every line delivered,
/// and one whose lines all were refused ends non-zero.
/// Why:
/// The two ends of the same rule:
/// a change that made the status follow one line's fate would fail one of these,
/// and the arm above needs both as controls.
#[test]
fn a_toolchain_prune_dry_run_ends_on_the_fate_of_every_line() {
    let fixture = Fixture::new(0);
    let lines: Vec<String> = two_version_directories_no_lock_names(&fixture);
    let whole: usize = lines.iter().map(|line| return line.len() + 1).sum();
    let (mut reading, writing) = a_pipe_with_room_for(whole);
    let output = fixture
        .command(&["store", "prune", "--dry-run"])
        .stdout(Stdio::from(writing))
        .output()
        .expect("run chromapm store prune --dry-run");
    assert_eq!(
        output.status.code(),
        Some(0),
        "a dry run whose every line fits ends 0: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    // What: standard error, which carries this run's notices beside any word about the report.
    // Why: this arm is about the fate of the report's lines, and a notice about this run's own work is not a word
    //  about them: a prune that could not read a process of the account says one line here on a machine where one
    //  hides what it runs (`tests/toolchain.rs` holds that state), and the only loss this arm is about is a report
    //  that did not arrive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(said).not.toContain('did not reach it whole');
    // ```
    let said: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        !said.contains("did not reach it whole"),
        "nothing is said about a report the stream took: {said}"
    );
    fcntl_setfl(&reading, OFlags::NONBLOCK).expect("read the pipe without waiting");
    let mut drained: Vec<u8> = Vec::new();
    let mut chunk: Vec<u8> = vec![0; 4096];
    loop {
        match std::io::Read::read(&mut reading, &mut chunk) {
            Ok(count) if count > 0 => drained.extend_from_slice(&chunk[..count]),
            _ => break,
        }
    }
    let text: String = String::from_utf8_lossy(&drained).to_string();
    for line in &lines {
        assert!(
            text.contains(line.as_str()),
            "every line of the report reached the pipe: {line:?} in {text:?}"
        );
    }
    let (refused_reading, refused_writing) = a_pipe_with_room_for(0);
    let refused = fixture
        .command(&["store", "prune", "--dry-run"])
        .stdout(Stdio::from(refused_writing))
        .output()
        .expect("run chromapm store prune --dry-run");
    assert_eq!(
        refused.status.code(),
        Some(THE_REPORT_WAS_LOST_EXIT_CODE),
        "a dry run whose every line was lost ends non-zero: {}",
        String::from_utf8_lossy(&refused.stderr)
    );
    assert!(
        refused_reading.metadata().is_ok(),
        "the read end stayed open, so the refusals were \"not now\" rather than a broken pipe"
    );
}
