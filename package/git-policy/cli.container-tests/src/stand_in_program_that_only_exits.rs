//! What:
//!  Writes a program that does nothing and ends with one exit status,
//!  under the name of the program a test must not start.
//! Why:
//!  A link from `node` or `podman` to the system's `true` or `false` works only while those are programs of their own.
//!  Where one program serves every coreutils name,
//!  as on GitHub's Ubuntu machines since December 2026,
//!  it refuses a name it does not know and prints a line of its own,
//!  so the test reads words its subject never wrote.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function writeAProgramThatOnlyExits(path: string, status: number): void
//! ```

/// What:
///  Imports the file system functions of the standard library.
///  `fs` holds `write`,
///  which makes a file with its whole content,
///  and `set_permissions`,
///  which changes who may run it.
/// Why:
///  The stand-in is one small file that must be allowed to run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///  Imports the trait that makes permissions from the familiar octal number.
///  A trait's functions are callable only where the trait is imported.
/// Why:
///  `0o755` says in one word that everybody may read and run the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: chmodSync(path, 0o755) takes the number.
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
///  Imports the borrowed path type.
///  Its owned sibling is `PathBuf`.
/// Why:
///  The caller keeps its path and only lends it here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// What:
///  The permissions of the stand-in:
///  its owner may write it and everybody may read and run it.
///  `u32` is the unsigned 32-bit integer the system call takes
///  (siblings `u16` and `i32`).
/// Why:
///  A file without the run bit is passed over by the search along `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTABLE_MODE = 0o755;
/// ```
const EXECUTABLE_MODE: u32 = 0o755;

/// What:
///  `write_a_program_that_only_exits` writes a shell script at `path` that ends with `status` and prints nothing.
///  `u8` is an exit status,
///  0 to 255
///  (sibling `i32`,
///  which could name a status no program can end with).
/// Why:
///  The script carries its own answer,
///  so it does not depend on how the machine's own programs read their name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(path, `#!/bin/sh\nexit ${status}\n`); chmodSync(path, EXECUTABLE_MODE);
/// ```
///
/// # Panics
/// When the file cannot be written or made executable,
/// because a test without its stand-in would start the real program.
pub fn write_a_program_that_only_exits(
    path: &Path,
    status: u8,
) {
    // `expect` stops the test with this text when the write failed; TypeScript's function would throw by itself.
    fs::write(path, format!("#!/bin/sh\nexit {status}\n")).expect("the stand-in program is written");
    // A new permissions value from the number, handed over by value because nobody needs it afterwards.
    fs::set_permissions(path, fs::Permissions::from_mode(EXECUTABLE_MODE))
        .expect("the stand-in program may run");
}

/// What:
///  The tests of this file,
///  compiled only for a test build.
/// Why:
///  A stand-in that printed or ended otherwise would make other tests lie.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describe('writeAProgramThatOnlyExits', () => {});
/// ```
#[cfg(test)]
mod tests {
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
            assert!(output.stdout.is_empty() && output.stderr.is_empty(), "{name}");
        }
    }
}
