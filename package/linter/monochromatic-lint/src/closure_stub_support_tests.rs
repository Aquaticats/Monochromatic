//! What:
//!  Controls of where the stand-in keeps the record of the calls the run made.
//! Why:
//!  The program finds its answers and its record by the path it was started through,
//!  so a control that links it into a subdirectory of a scenario reads that subdirectory,
//!  never the scenario's own `calls.log`.
//!  A closure-check control assumed the opposite and failed in every run (issue 6693).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a stand-in linked into a subdirectory records beside itself', () => expect(callsBeside(link)).toEqual([...]));
//! ```

/// Import the scenario type,
///  its constructor and the reader of a record beside a program.
use super::{
    Scenario,
    calls_beside,
    scenario,
};
/// Import native paths for the program directories and the process type that starts the stand-in.
use std::{
    path::PathBuf,
    process::{
        Command,
        Output,
    },
};

/// A stand-in started through a link in a subdirectory answers from that subdirectory
///  and keeps the record of its calls there,
///  and the scenario's own record holds no line of it.
#[test]
fn a_stub_started_through_a_link_in_a_subdirectory_records_beside_itself() {
    let stub: Scenario = scenario(&[]);
    // What: the subdirectory the link and its answers are written into,
    //  as `programs/` is in the closure check's `rustup` controls.
    // Why: the program reads and writes beside its own path, so this is the directory it uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programs = join(stub.directory, 'programs');
    // ```
    let programs: PathBuf = stub.directory.join("programs");
    std::fs::create_dir_all(&programs).expect("the program directory is created");
    // What: `programs/rustup` is a hard link to the scenario's stand-in.
    // Why: a link keeps the path it was started through, which is what the program reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const linked = join(programs, 'rustup');
    // await link(stub.cargo, linked);
    // ```
    let linked: PathBuf = programs.join("rustup");
    std::fs::hard_link(&stub.cargo, &linked).expect("the stand-in is linked into the subdirectory");
    std::fs::write(
        programs.join("dylint-version.stdout"),
        "cargo-dylint 6.3.0\n",
    )
    .expect("the answer file beside the link");
    // What: run the link with the arguments that select a subcommand of the stand-in.
    // Why: only a call produces a record line,
    // and the stand-in answers a call the linter would start only when
    // `RUSTUP_AUTO_INSTALL` is `0`,
    // because a proxy that is not told installs the toolchain a directory's file names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = spawnSync(linked, ['dylint', '--version'], { env: { RUSTUP_AUTO_INSTALL: '0' } });
    // ```
    let output: Output = Command::new(&linked)
        .args(["dylint", "--version"])
        .env("RUSTUP_AUTO_INSTALL", "0")
        .output()
        .expect("the linked stand-in runs");
    assert_eq!(output.status.code(), Some(0), "the stand-in answers");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "cargo-dylint 6.3.0\n",
        "the answer file is read beside the link"
    );
    assert!(
        stub.calls().is_empty(),
        "the scenario's own record holds no line of a program in a subdirectory: {:?}",
        stub.calls()
    );
    assert_eq!(
        calls_beside(&linked),
        vec![String::from(
            "dylint-version|dylint --version| RUSTUP_AUTO_INSTALL=0"
        )]
    );
}
