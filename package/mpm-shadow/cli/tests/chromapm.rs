//! The native package manager owns the same interface under every command name.
//! A launcher with a record is exercised separately by the launcher suite.

/// File operations for this test's private command directory.
use std::fs;
/// Install an alias without copying the compiled program.
use std::os::unix::fs::symlink;
/// Run the same executable a user would start.
use std::process::Command;

/// The fixture writer closes all write handles before another process starts the script.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

/// What:
/// Exercise the public command and a name left behind by an older checkout.
/// Why:
/// A fallback to the former package manager would run arbitrary arguments a second time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = run(alias, ['--no-color', '--version']);
/// expect(answer.status).toBe(2);
/// expect(existsSync(marker)).toBe(false);
/// ```
#[test]
fn even_an_old_command_link_never_forwards_to_meta_package_manager() {
    let root =
        tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("private command directory");
    let bin = root.path().join("other");
    fs::create_dir(&bin).expect("stand-in directory");
    let marker = root.path().join("called");
    through_a_child_process::write_program(
        &bin.join("mpm"),
        b"#!/bin/sh\necho called > \"$HOME/called\"\nexit 77\n",
    );
    for name in ["mpm", "mpm-shadow", "chromapm"] {
        let alias = root.path().join(name);
        symlink(env!("CARGO_BIN_EXE_chromapm"), &alias).expect("fixture command");
        let output = Command::new(&alias)
            .env_clear()
            .env("PATH", &bin)
            .env("HOME", root.path())
            .current_dir(root.path())
            .args(["--no-color", "--version"])
            .output()
            .expect("start the command");
        assert!(!marker.exists(), "the external mpm ran through {name}");
        assert_eq!(
            output.status.code(),
            Some(2),
            "unexpected status for {name}"
        );
        assert!(String::from_utf8_lossy(&output.stderr).contains("chromapm"));
    }
}
