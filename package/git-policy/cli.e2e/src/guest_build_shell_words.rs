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
///  The sidecar tests of the words at a small and at a large guest.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see guest_build_shell_words_tests.rs
/// ```
#[cfg(test)]
#[path = "guest_build_shell_words_tests.rs"]
mod tests;
