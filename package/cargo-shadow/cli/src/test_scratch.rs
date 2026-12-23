//! Scratch directories for the unit tests,
//! placed beside the build output so no test writes under `/tmp`.
//! It also holds the one walk a guard reads this crate's sources through,
//! `source_tree_files`,
//! because the crate root's code lines are at their limit (`rust/max-lines`,
//! 300):
//! a module declared in `src/lib.rs` would put the root over it,
//! which is the same reason `fixture_root_taking_any_name` lives here.

/// What:
/// `mod source_tree_files;` declares the one walk a guard reads this crate's sources through:
/// every regular file below a folder,
/// each once,
/// and never through a symbolic link.
/// Why:
/// The guards of this crate read the sources with it,
/// and `AGENTS.md` rules `LYD`,
/// `LYL` and `LYF` put a `uses/` folder of links in a crate's source folders,
/// so a walk that followed a link would read one file once per chain of links above it
/// (measured for the wrapper package on 2026-11-27,
/// issue 6580:
/// 165,978 entries and 163,498 `.rs` names where the tree holds 4,234 entries and 3,905 Rust sources).
/// It sits under this module because the crate root is at its code-line limit,
/// and it is a test's support rather than a tool the binary runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-scratch/source-tree-files.ts, imported by the guards that read the sources
/// ```
pub(crate) mod source_tree_files;
/// What:
/// `mod source_tree_files_tests;` declares the control of that walk:
/// a folder link is never entered,
/// a file link is never read as a file of its own,
/// and a folder this user may not read is an error.
/// Why:
/// This crate's `src` holds no link on 2026-11-27,
/// so the control is what holds the rule for the guards that read the sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-scratch/source-tree-files.unit.test.ts
/// ```
mod source_tree_files_tests;

/// What:
/// `mod probe_test_in_a_child;` declares the re-run that reads a log line the way a person does:
/// one test of this binary started again with its standard error captured.
/// Why:
/// The crate says several things on the process's own standard error,
/// and a test cannot read that from inside the process that wrote it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-scratch/probe-test-in-a-child, imported by the tests that check a log line
/// ```
pub(crate) mod probe_test_in_a_child;

/// What:
/// `mod fixture_root_taking_any_name;` declares the question whether this fixture root takes a name that is not UTF-8,
/// and the re-execution that mounts a tmpfs there when it does not.
/// Why:
/// A control that makes such a name cannot run where the file system refuses it,
/// as this host's build dataset does under `utf8only=on` (issue 6550),
/// and a control that quietly skipped there would pass a run in which it never ran.
/// It is a submodule of this one because the folder it asks about is this module's own,
/// and because the crate root's code lines are at their limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-scratch/fixture-root-taking-any-name.test-support.ts, imported by the tests that make such a name
/// ```
pub(crate) mod fixture_root_taking_any_name;

/// What:
/// `mod in_a_private_mount_namespace;` declares the re-execution that puts one control inside a user and mount namespace of
/// its own,
/// where a mount it makes is seen by no other namespace.
/// Why:
/// Three controls of this crate mount something,
/// and no control may mount anything in the namespace this machine's other work sees:
/// the one that makes a name the fixture root's file system refuses,
/// the one that binds a folder of the same file system below a claimed tree (issue 6891),
/// and the one whose fixture folder has to sit on a mount that records reads (issue 6738).
/// They differ only in what they mount and why,
/// so the re-execution stands here once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-scratch/in-a-private-mount-namespace.test-support.ts, imported by the controls that mount something
/// ```
pub(crate) mod in_a_private_mount_namespace;

/// What:
/// `mod a_folder_whose_mount_records_reads;` declares the question whether a fixture folder's mount records that a file
/// was read,
/// and the re-execution that mounts a tmpfs at that folder when it does not.
/// Why:
/// The age rule judges an access time only on a mount that records one,
/// so a control of its branches cannot run where the host's mount records none,
/// as this machine's home dataset does not (issue 6738);
/// a control that quietly passed there would prove nothing about the rule.
/// It is a submodule of this one because the folder it asks about is this module's own,
/// and because the crate root's code lines are at their limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-scratch/a-folder-whose-mount-records-reads.test-support.ts, imported by the age pass's controls
/// ```
pub(crate) mod a_folder_whose_mount_records_reads;

/// What:
/// `mod fixture_root_taking_a_huge_sparse_length;` declares the question whether this fixture root's file system takes
/// a sparse file of `i64::MAX` bytes,
/// and the re-execution that mounts a tmpfs there when it does not.
/// Why:
/// The kept-files overflow control needs three entries of that length;
/// ext4's `ext4_max_size` (`fs/ext4/super.c`) is 16 TiB less one block with 4 KiB blocks,
/// while tmpfs's maximum is `MAX_LFS_FILESIZE` (`include/linux/fs.h:1325`,
/// `LLONG_MAX` on 64-bit).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-scratch/fixture-root-taking-a-huge-sparse-length.test-support.ts
/// ```
pub(crate) mod fixture_root_taking_a_huge_sparse_length;

/// What:
/// `mod stated_state_directory;` declares the state directory a test states for its own process,
/// and the guard that refuses a test which lets the tool resolve it from the environment.
/// Why:
/// Every test that reads or writes one of this tool's records needs a directory of its own,
/// and a test that never states one is the read of the account's own directory this crate's controls must not make
/// (issue 6854).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-scratch/stated-state-directory.ts, imported by the tests that read or write this tool's records
/// ```
pub(crate) mod stated_state_directory;

/// Imports `Path`,
/// `PathBuf` from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the text this package prints before a test that could not run on this host,
/// which the `test` task reads to leave that test out of its totals.
use crate::cgroup_test_support::NOT_RUN_PREFIX;

/// What:
/// `crate_folder()` locates the package whose source and tasks the tests should read.
/// Why:
/// Nextest supplies the remapped checkout when running an archive on a different machine.
/// A test executable run directly can still use the path Cargo recorded when building it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crateFolder = (): string => process.env.CARGO_MANIFEST_DIR ?? directoryAtBuildTime;
/// ```
pub(crate) fn crate_folder() -> PathBuf {
    return std::env::var_os("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| return PathBuf::from(env!("CARGO_MANIFEST_DIR")));
}

/// The directory test scratch is created in:
/// `test-scratch` in the build directory of the running test executable
/// (three levels above it,
/// the package's build directory in the current Cargo layout),
/// never the system temporary directory.
/// Why it is not private to this module:
/// `fixture_root_taking_any_name` asks this very directory whether it takes a name that is not UTF-8,
/// and mounts a tmpfs there when it does not (issue 6550).
pub(crate) fn scratch_root() -> PathBuf {
    let target: Option<PathBuf> = std::env::current_exe().ok().and_then(|executable| {
        return executable.ancestors().nth(3).map(Path::to_path_buf);
    });
    let candidate: PathBuf = target
        .unwrap_or_else(|| {
            return crate_folder().join("target");
        })
        .join("test-scratch");
    // What: whether an ancestor of the candidate holds this repository's catalog marker.
    // Why: a build directory inside a catalog repository would put every fixture below the repository's own Cargo workspace
    //      and catalog marker, which the workspace and outside-catalog controls must not see.
    let inside_catalog: bool = candidate.ancestors().any(|directory| {
        return directory.join(crate::constants::CATALOG_MARKER).is_file();
    });
    let root: PathBuf = if inside_catalog {
        // The build directory's device, so the fallback stays on the same file system for hard links.
        let build_device: u64 = candidate
            .ancestors()
            .find_map(|directory| {
                return std::fs::metadata(directory)
                    .ok()
                    .map(|metadata| return std::os::unix::fs::MetadataExt::dev(&metadata));
            })
            .unwrap_or(0);
        scratch_root_outside_every_catalog(build_device)
    } else {
        candidate
    };
    std::fs::create_dir_all(&root).expect("make the scratch root");
    return root;
}

/// What:
/// `fn scratch_root_outside_every_catalog(build_device: u64) -> PathBuf` answers a writable directory outside every
/// catalog repository.
/// Why:
/// The GitHub-hosted runner has no build directory outside its checkout,
/// while the workspace and outside-catalog tests need fixtures with no repository manifest or catalog marker above them,
/// and hard links of the running test executable require the same file system.
fn scratch_root_outside_every_catalog(build_device: u64) -> PathBuf {
    let mut fallback: Option<PathBuf> = None;
    let name: String = format!(
        "cargo-shadow-test-scratch-{}",
        rustix::process::geteuid().as_raw()
    );
    for parent in ["/var/tmp", "/dev/shm"] {
        let candidate: PathBuf = Path::new(parent).join(&name);
        if std::fs::create_dir_all(&candidate).is_err() {
            continue;
        }
        let same_device: bool = std::fs::metadata(parent)
            .map(|metadata| {
                return std::os::unix::fs::MetadataExt::dev(&metadata) == build_device;
            })
            .unwrap_or(false);
        if same_device {
            return candidate;
        }
        if fallback.is_none() {
            fallback = Some(candidate);
        }
    }
    if let Some(candidate) = fallback {
        return candidate;
    }
    panic!(
        "this host has no writable directory outside every catalog repository, and the build directory lies inside one"
    );
}

/// One empty directory under the scratch root,
/// removed when the returned guard drops,
/// however the test ends.
pub(crate) fn scratch() -> tempfile::TempDir {
    return tempfile::tempdir_in(scratch_root()).expect("make a scratch directory");
}

/// What:
/// `pub(crate) fn skip_or_fail(reason: &str) -> !` ends a test whose schedule cannot be built on this host:
/// it fails the test with the line the package's `test` task reads as a test that did not run,
/// naming the test and what the host lacks.
/// Why:
/// A runner counts a test that returns early as passed,
/// so the reason has to be the test's own failure;
/// the task reads those lines and leaves the tests out of its totals,
/// counting them skipped for the stated reason (issue 7132).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function skipOrFail(reason: string): never  // throws `cargo-shadow tests: not run [<test>]: <reason>`
/// ```
pub(crate) fn skip_or_fail(reason: &str) -> ! {
    // What: the test's own name is the name the runner gave its thread.
    // Why: the task leaves a test out of its run by that name,
    //      and no caller repeats its own name by hand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const test = currentThreadName()
    // throw new Error(`cargo-shadow tests: not run [${test}]: this host cannot build the schedule (${reason})`)
    // ```
    let test: String = std::thread::current()
        .name()
        .map(str::to_string)
        .unwrap_or_else(|| {
            return "<a test the runner did not name>".to_string();
        });
    panic!(
        "{NOT_RUN_PREFIX}{test}]: this host cannot build the schedule ({reason})"
    );
}

/// What:
/// C source for a fixture program that prints its arguments separated by spaces and ends with a newline.
/// Why:
/// The hosted runner's coreutils programs are one multi-call binary that refuses to run under another name,
/// so a copied `echo` is not a stand-in for a compiled program that ignores its name.
const ECHO_PROGRAM_SOURCE: &str = r#"#include <stdio.h>
int main(int argc, char **argv) {
  for (int index = 1; index < argc; index += 1) {
    if (index > 1) { putchar(' '); }
    fputs(argv[index], stdout);
  }
  putchar('\n');
  return 0;
}
"#;

/// What:
/// C source for a fixture program that sleeps for its first argument or 120 seconds.
/// Why:
/// A process-scan fixture needs a real sleeping program whose copied name does not change its behaviour.
const SLEEP_PROGRAM_SOURCE: &str = r#"#include <stdlib.h>
#include <unistd.h>
int main(int argc, char **argv) {
  unsigned seconds = 120;
  if (argc > 1) { seconds = (unsigned) strtoul(argv[1], 0, 10); }
  sleep(seconds);
  return 0;
}
"#;

/// What:
/// C source for a fixture program that does nothing and succeeds.
/// Why:
/// A launcher or real-tool fixture needs a program whose copied name cannot change whether it succeeds.
const TRUE_PROGRAM_SOURCE: &str = r#"int main(void) { return 0; }
"#;

/// What:
/// `pub(crate) fn compile_fixture_program(source: &str, target: &Path) -> PathBuf` compiles one C fixture at `target`.
/// Why:
/// It gives a copied-name fixture a real compiled program independent of the names the system coreutils multi-call
/// binary accepts,
/// and every target folder is made first.
fn compile_fixture_program(
    source: &str,
    target: &Path,
) -> PathBuf {
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).expect("make the fixture program's folder");
    }
    let source_path: PathBuf = target.with_extension("c");
    std::fs::write(&source_path, source).expect("write the fixture program's source");
    // What: `cc -o target source` compiles the fixture, and `status()` waits for it.
    // Why: The compiler is the system's own; the tests already require `cc` for other fixtures.
    let status = std::process::Command::new("cc")
        .arg("-o")
        .arg(target)
        .arg(&source_path)
        .status()
        .expect("a C compiler named cc must be on PATH: the tests compile small fixture programs");
    assert!(status.success(), "the C fixture did not compile");
    // What: `target` is the compiled program's path, returned as owned.
    // Why: The caller starts it by that path.
    return target.to_path_buf();
}

/// What:
/// `pub(crate) fn compile_echo_program(target: &Path) -> PathBuf` compiles the argument-printing fixture at `target`.
/// Why:
/// The shadow tests need a compiled program that prints the arguments a start gave it.
pub(crate) fn compile_echo_program(target: &Path) -> PathBuf {
    return compile_fixture_program(ECHO_PROGRAM_SOURCE, target);
}

/// What:
/// `pub(crate) fn compile_sleep_program(target: &Path) -> PathBuf` compiles the sleeping fixture at `target`.
/// Why:
/// The process-scan controls need a compiled program that holds its tree while it sleeps.
pub(crate) fn compile_sleep_program(target: &Path) -> PathBuf {
    return compile_fixture_program(SLEEP_PROGRAM_SOURCE, target);
}

/// What:
/// `pub(crate) fn compile_true_program(target: &Path) -> PathBuf` compiles the no-op fixture at `target`.
/// Why:
/// The launcher and real-tool controls need a compiled program that succeeds under any copied name.
pub(crate) fn compile_true_program(target: &Path) -> PathBuf {
    return compile_fixture_program(TRUE_PROGRAM_SOURCE, target);
}
