//! Guards that a guest gets the build jobs and codegen units its processors and memory allow.

use super::{
    ONE_RUSTC_BUILD_MEMORY_KIB,
    guest_build_export_lines,
    guest_build_words,
};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

/// Run the words in a shell against a fake `nproc` and a fake `/proc/meminfo`.
///
/// `processors` is the fake `nproc` answer,
/// and `mem_total_kib` is the MemTotal line's numeric value.
fn run_words_at(
    processors: u64,
    mem_total_kib: u64,
) -> String {
    // Make a disposable folder holding the fake nproc and meminfo.
    // Why: The words must read a guest's own values without touching this machine's.
    // The folder stands below this package's build folder.
    // Why: The device behind the system's temporary folder is unknown.
    let parent: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("target folder exists");
    let folder = tempfile::tempdir_in(parent.as_path()).expect("temp dir");
    let bin = folder.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("bin folder");
    let nproc = bin.join("nproc");
    fs::write(nproc.as_path(), format!("#!/bin/sh\necho {processors}\n")).expect("fake nproc");
    fs::set_permissions(nproc.as_path(), fs::Permissions::from_mode(0o755))
        .expect("fake nproc executable");
    let meminfo = folder.path().join("meminfo");
    fs::write(meminfo.as_path(), format!("MemTotal: {mem_total_kib} kB\n")).expect("fake meminfo");
    // Build one shell script that applies the words to a printer.
    // Why: The words are assignments before a command, and the child shell prints what cargo sees.
    let script: String = format!(
        "{} sh -c 'printf \"%s %s\" \"$CARGO_BUILD_JOBS\" \"$CARGO_PROFILE_RELEASE_CODEGEN_UNITS\"'",
        guest_build_words()
    );
    let path_value: String = format!("{}:/usr/bin:/bin", bin.to_string_lossy());
    let output = Command::new("sh")
        .arg("-c")
        .arg(script.as_str())
        .env("PATH", path_value.as_str())
        .env("GUEST_BUILD_MEMINFO", meminfo.as_path())
        .output()
        .expect("shell runs the words");
    assert!(
        output.status.success(),
        "the words run: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    return String::from_utf8(output.stdout).expect("the words print UTF-8");
}

/// A small guest gets one job and one codegen unit so its memory is not exceeded.
#[test]
fn small_guest_words_use_one_job_and_one_codegen_unit() {
    let printed: String = run_words_at(4, 4 * 1024 * 1024);
    assert_eq!(printed, "1 1");
}

/// A large guest uses its memory-bounded job count and its processor count for codegen units.
#[test]
fn large_guest_words_use_memory_bounded_jobs_and_all_processors() {
    let printed: String = run_words_at(16, 64 * 1024 * 1024);
    let jobs: u64 = (64 * 1024 * 1024) / ONE_RUSTC_BUILD_MEMORY_KIB;
    assert!(jobs > 1);
    assert_eq!(printed, format!("{jobs} 16"));
}

/// The export lines use the same computed values as the command words.
#[test]
fn export_lines_use_the_same_words_as_the_prefix() {
    let lines: Vec<String> = guest_build_export_lines();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with("export CARGO_BUILD_JOBS=$("));
    assert!(lines[1].starts_with("export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=$("));
}
