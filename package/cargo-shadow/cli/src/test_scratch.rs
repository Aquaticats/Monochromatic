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
/// never the system temporary
/// directory.
/// Why it is not private to this module:
/// `fixture_root_taking_any_name` asks this very directory whether it takes a name that is not UTF-8,
/// and mounts a tmpfs there when it does not (issue 6550).
pub(crate) fn scratch_root() -> PathBuf {
    let target: Option<PathBuf> = std::env::current_exe().ok().and_then(|executable| {
        return executable.ancestors().nth(3).map(Path::to_path_buf);
    });
    let root: PathBuf = target
        .unwrap_or_else(|| {
            return crate_folder().join("target");
        })
        .join("test-scratch");
    std::fs::create_dir_all(&root).expect("make the scratch root");
    return root;
}

/// One empty directory under the scratch root,
/// removed when the returned guard drops,
/// however the test ends.
pub(crate) fn scratch() -> tempfile::TempDir {
    return tempfile::tempdir_in(scratch_root()).expect("make a scratch directory");
}

/// The variable that lets a test whose schedule cannot be built on this host end as a printed skip instead of a failure.
pub(crate) const ALLOW_SKIPS: &str = "CARGO_SHADOW_ALLOW_SKIPS";

/// What:
/// `pub(crate) fn skip_or_fail(reason: &str)` ends a test whose schedule cannot be built on this host:
/// it fails the test,
/// unless
/// `CARGO_SHADOW_ALLOW_SKIPS` is set,
/// when it prints the skip.
/// Why:
/// A test that returns green without running its schedule is evidence of nothing (sixth pass);
/// a certification run therefore fails on
/// such a host instead of counting the test as passed,
/// and a host that cannot build the schedule says so explicitly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function skipOrFail(reason: string): void  // throws unless CARGO_SHADOW_ALLOW_SKIPS is set
/// ```
pub(crate) fn skip_or_fail(reason: &str) {
    assert!(
        std::env::var_os(ALLOW_SKIPS).is_some(),
        "this host cannot build the schedule ({reason}); set {ALLOW_SKIPS}=1 to skip the test"
    );
    eprintln!("skipped: {reason}");
}
