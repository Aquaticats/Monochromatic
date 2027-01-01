//! What:
//! What one check of a typed line does to the drive,
//! and whether it starts a program.
//! Why:
//! A shell starts this program at every Enter,
//! and the person waits for it.
//! A fast drive hides the disk work it does,
//! so the work is counted and never timed:
//! each rule file may be opened once,
//! looked at once and read whole once,
//! the folder that holds them may be listed once,
//! and nothing may be written or started.
//!
//! The counting is the repository's own,
//! in `package/test-harness/core`,
//! run here as a program because a Rust test cannot import it.
//! It needs Linux and `strace`.

// What:     `#![cfg(...)]` with a leading `!` keeps this whole file out of every other system's tests.
// Why:      `strace` is Linux's.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform !== 'linux') return;
// ```
#![cfg(target_os = "linux")]

use monochromatic_empty_home as _;

mod common;

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::process::Stdio;

/// The program that counts,
/// by its source.
const COUNTER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts"
);

/// The typed line of the counted check:
/// a rule of the fixtures rewrites it,
/// so the answer shows that the rules were read.
const TYPED_LINE: &str = "claude --yolo\n";

#[test]
fn a_check_reads_each_rule_file_once_and_starts_nothing() {
    let scratch = common::scratch();
    // What:     `canonicalize` follows every link in a path and gives the one name the system itself uses.
    // Why:      The counter names files as the system does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = realpathSync(scratch.path);
    // ```
    let home = fs::canonicalize(scratch.path()).expect("name the home as the system does");
    let rules = home.join("config/monochromatic-dev/before-enter");
    fs::create_dir_all(&rules).expect("make the rule folder");
    // What:     `Vec<PathBuf>` is a growable list of owned paths; `mut` lets it be pushed to.
    // Why:      The counter is told each rule file, so that a count that saw none of them fails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ruleFiles: string[] = [];
    // ```
    let mut rule_files: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/owner-rules"
    ))
    .expect("list the owner's rule files")
    {
        let file = entry.expect("read a rule file's entry");
        let copy = rules.join(file.file_name());
        fs::copy(file.path(), &copy).expect("copy a rule file");
        rule_files.push(copy);
    }
    let mut counter = Command::new("node");
    // What:     `.arg` adds one argument and `.args` a list of them; each gives the command back,
    //           so the calls chain.
    // Why:      The counter takes the folder to count, the files the check cannot do without,
    //           the state file that is not there until a mistake is told, and then the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = [COUNTER, '--what', 'one check of a typed line', '--folder', home];
    // ```
    counter
        .arg(COUNTER)
        .args(["--what", "one check of a typed line", "--folder"])
        .arg(&home)
        .arg("--may-miss")
        .arg(home.join("state/monochromatic-dev/before-enter/bash.state"));
    for rule_file in &rule_files {
        counter.arg("--must-open").arg(rule_file);
    }
    // What:     `env!("CARGO_BIN_EXE_before-enter")` is the path of the program Cargo built for these tests.
    // Why:      The check counted is the one this build ships.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // args.push('--', builtBinary, 'check', '--shell=bash');
    // ```
    counter
        .arg("--")
        .arg(env!("CARGO_BIN_EXE_before-enter"))
        .args(["check", "--shell=bash"])
        .env_clear()
        // What:     `var_os` reads a variable as the system holds it; `unwrap_or_default` gives an empty
        //           one when it is unset.
        // Why:      `node` and `strace` are found on the search path the tests run with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // env.PATH = process.env.PATH ?? '';
        // ```
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", &home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_STATE_HOME", home.join("state"))
        // A rule with `notify` would post here, where nothing listens, and not to the desktop of whoever runs this.
        .env(
            "DBUS_SESSION_BUS_ADDRESS",
            format!("unix:path={}", home.join("no-session-bus").display()),
        )
        .current_dir(&home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = counter.spawn().expect("start the counter");
    // What:     `take` moves the pipe out of the child, so it is closed when `pipe` goes out of use
    //           at the end of the block.
    // Why:      The check reads its typed line until the input ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.stdin.end(TYPED_LINE);
    // ```
    {
        let mut pipe = child.stdin.take().expect("open the typed line's pipe");
        pipe.write_all(TYPED_LINE.as_bytes())
            .expect("write the typed line");
    }
    let output = child.wait_with_output().expect("wait for the counter");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        common::stdout_text(&output).contains("--dangerously-skip-permissions"),
        "the counted check did not rewrite its line: {}",
        common::stdout_text(&output)
    );
}
