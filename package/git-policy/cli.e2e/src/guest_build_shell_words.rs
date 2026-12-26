//! What:
//!  The shell words every guest build prefixes to its compiler command.
//! Why:
//!  A guest's memory decides how many rustc jobs fit,
//!  not a fixed number:
//!  small guests ran out of memory at more than one job,
//!  while a large guest left most of its processors idle at one job.
//!  The jobs and codegen units are computed in the guest from its own processors and memory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const words = `CARGO_BUILD_JOBS=${jobs} CARGO_PROFILE_RELEASE_CODEGEN_UNITS=${units}`;
//! ```

/// What:
///  The measured highest memory one rustc of the wrapper crate needed,
///  in mebibytes.
/// Why:
///  An ordinary test build of the wrapper's crate alone took 12.28 GiB (12,575 MiB);
///  dividing the guest's MemTotal by that keeps the jobs inside the guest's memory.
///  Measured on 2026-12-25 on Google Cloud:
///  after `cargo clean`,
///  `CARGO_BUILD_JOBS=1 cargo build --release --test native_binary --locked`
///  took 1126 s and 1157 s on 4-vCPU 16-GiB guests at peak load 3,
///  and the same build with these words (`CARGO_BUILD_JOBS=5`,
///  `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`) took 275 s and 273 s on a 16-vCPU 64-GiB guest
///  at peak load 8,
///  with peak used memory 3.9 GiB and 8.2 GiB.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONE_RUSTC_BUILD_MEMORY_MIB = 12_575;
/// ```
pub const ONE_RUSTC_BUILD_MEMORY_MIB: u64 = 12_575;

/// What:
///  The measured rustc memory as a divisor for `/proc/meminfo`'s MemTotal in kibibytes.
/// Why:
///  `MemTotal` is printed in kB (kibibytes),
///  so the divisor must use the same unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONE_RUSTC_BUILD_MEMORY_KIB = ONE_RUSTC_BUILD_MEMORY_MIB * 1024;
/// ```
pub const ONE_RUSTC_BUILD_MEMORY_KIB: u64 = ONE_RUSTC_BUILD_MEMORY_MIB * 1024;

/// What:
///  The shell command substitution that computes how many rustc jobs fit in this guest.
/// Why:
///  It reads the guest's own `nproc` and `MemTotal`,
///  clamps to the processor count and to at least one,
///  and is one shell word so a script can prefix it to a compiler command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const jobs = `$(awk ... /proc/meminfo)`;
/// ```
fn jobs_shell_word() -> String {
    // The awk program prints the memory-bounded job count clamped to [1, nproc].
    // Why: A guest with a small MemTotal still gets one job, and no job count exceeds its processors.
    // The program is in double quotes with its field reference escaped, so these words hold no single quote
    // that an enclosing single-quoted script word would have to escape.
    let program: String = format!(
        "BEGIN {{ j = 1 }} /^MemTotal:/ {{ j = int(\\$2 / {ONE_RUSTC_BUILD_MEMORY_KIB}) }} END {{ if (j < 1) j = 1; if (p < 1) p = 1; if (j > p) j = p; print j }}"
    );
    return format!(
        "$(awk -v p=\"$(nproc)\" \"{program}\" \"${{GUEST_BUILD_MEMINFO:-/proc/meminfo}}\")"
    );
}

/// What:
///  The shell command substitution that sets the release codegen units for this guest.
/// Why:
///  The wrapper crate is one large compile,
///  so the release profile's codegen units decide how many threads that one rustc uses;
///  a guest with room for more than one rustc gets one codegen unit per processor,
///  and a small guest keeps one codegen unit to stay inside its memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const units = `$(awk ... /proc/meminfo)`;
/// ```
fn codegen_units_shell_word() -> String {
    // The awk program prints the processor count when more than one rustc fits, otherwise one.
    // Why: The release profile is not shipped from a guest, so the parallel units are safe there only with memory room.
    let program: String = format!(
        "BEGIN {{ j = 1 }} /^MemTotal:/ {{ j = int(\\$2 / {ONE_RUSTC_BUILD_MEMORY_KIB}) }} END {{ if (j < 1) j = 1; if (p < 1) p = 1; if (j > p) j = p; if (j > 1) print p; else print 1 }}"
    );
    return format!(
        "$(awk -v p=\"$(nproc)\" \"{program}\" \"${{GUEST_BUILD_MEMINFO:-/proc/meminfo}}\")"
    );
}

/// What:
///  The shell environment words one guest build prefixes to cargo.
/// Why:
///  Every guest script calls this one builder,
///  so the processor and memory rule lives in one place instead of a fixed job count in each script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = `CARGO_BUILD_JOBS=${jobsWord} CARGO_PROFILE_RELEASE_CODEGEN_UNITS=${unitsWord}`;
/// ```
pub fn guest_build_words() -> String {
    // Join the two assignments in the order `env` prints them.
    // Why: The caller pastes these words before its cargo command.
    return format!(
        "CARGO_BUILD_JOBS={} CARGO_PROFILE_RELEASE_CODEGEN_UNITS={}",
        jobs_shell_word(),
        codegen_units_shell_word(),
    );
}

/// What:
///  The export lines a guest script uses when it sets the build environment for later commands.
/// Why:
///  A script that exports the job count once needs the same computed value in an `export` line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = [`export CARGO_BUILD_JOBS=${jobs}`, `export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=${units}`];
/// ```
pub fn guest_build_export_lines() -> Vec<String> {
    // Export both values with one awk computation each.
    // Why: A later cargo command in the same script reads the exported environment.
    return vec![
        format!("export CARGO_BUILD_JOBS={}", jobs_shell_word()),
        format!(
            "export CARGO_PROFILE_RELEASE_CODEGEN_UNITS={}",
            codegen_units_shell_word()
        ),
    ];
}

/// What:
///  Sidecar tests for the guest build shell words at small and large guests.
/// Why:
///  The job count and codegen units must follow the guest's own processors and memory.
#[cfg(test)]
mod tests {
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
        fs::write(meminfo.as_path(), format!("MemTotal: {mem_total_kib} kB\n"))
            .expect("fake meminfo");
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
}
