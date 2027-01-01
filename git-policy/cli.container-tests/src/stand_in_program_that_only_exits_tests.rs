//! What:
//!  Sidecar tests for the program that only exits.
//! Why:
//!  A stand-in that printed or ended otherwise would make other tests lie.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('writeAProgramThatOnlyExits', () => {});
//! ```

/// Import the stand-in writer this module tests.
///
/// What:
///     `write_a_program_that_only_exits` writes the exit-only shell script at one path and makes it runnable;
///     its sibling writing the file inline here would repeat the writer and drift from what other tests call.
/// Why:
///     the tests start the file through the same writer the e2e tests give their stand-in names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeAProgramThatOnlyExits } from './stand-in-program-that-only-exits.ts';
/// ```
use super::write_a_program_that_only_exits;
/// Import the file system functions used to make a scratch folder.
///
/// What:
///     `std::fs::create_dir_all` makes the `target` folder that holds the scratch folder;
///     its sibling `std::fs::create_dir` would fail when `target` is missing.
/// Why:
///     the scratch folder must sit inside the package's build folder so it is cleaned with the build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync } from 'node:fs';
/// ```
use std::fs;
/// Import the borrowed path type for the scratch folder and program paths.
///
/// What:
///     `Path` is a borrowed filesystem path whose owned sibling is `PathBuf`;
///     its sibling a `String` would keep the platform separator in the path text.
/// Why:
///     the test only lends the paths to the folder builder and the stand-in writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::Path;
/// Import the subprocess starter that runs the written stand-in.
///
/// What:
///     `Command` builds and starts one operating system process with its arguments;
///     its sibling `std::process::Output` is the result,
///     not the starter.
/// Why:
///     the test has to start the program under `node`,
///     `podman` and `systemctl` names and read its status and output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Start the stand-in under three program names and assert it exits with the status it was written with
/// and prints nothing on either stream.
/// Why:
/// a stand-in that printed or exited otherwise would make the tests that use it read words
/// or statuses the subject never wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ends with the status under any name and prints nothing', () => {
///   // for (const [name, status] of [['node', 0], ['podman', 1], ['systemctl', 7]]) { ... }
/// });
/// ```
#[test]
fn it_ends_with_the_status_under_any_name_and_prints_nothing() {
    let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("build folder");
    let folder = tempfile::tempdir_in(parent.as_path()).expect("scratch folder");
    for (name, status) in [("node", 0), ("podman", 1), ("systemctl", 7)] {
        let program = folder.path().join(name);
        write_a_program_that_only_exits(program.as_path(), status);
        let output = Command::new(program.as_path())
            .args(["create", "--name", "guest-a"])
            .output()
            .expect("the stand-in starts");
        assert_eq!(output.status.code(), Some(i32::from(status)), "{name}");
        assert!(
            output.stdout.is_empty() && output.stderr.is_empty(),
            "{name}"
        );
    }
}
