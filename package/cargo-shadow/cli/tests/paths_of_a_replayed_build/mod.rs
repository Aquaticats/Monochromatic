//! What:
//! The built `cargo-shadow` program and the folder test scratch is made in,
//! both read while the test runs rather than pasted in while it was built.
//! Why:
//! `env!("CARGO_BIN_EXE_cargo-shadow")` and `env!("CARGO_TARGET_TMPDIR")` hold the build machine's paths.
//! A nextest archive replayed on another machine extracts the program elsewhere,
//! and the build machine's folder may not exist there:
//! the scratch root failed with `Permission denied` when it did not.
//! Nextest exports the program it extracted at run time,
//! and it sets `CARGO_MANIFEST_DIR` to the remapped package,
//! so each test target asks for the two paths here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/paths-of-a-replayed-build/mod.ts
//! export const builtExecutable = () => process.env.NEXTEST_BIN_EXE_cargo_shadow ?? ...
//! export const scratchRoot = () => join(targetDirectory(currentExecutable()), 'tmp')
//! ```

/// Imports the borrowed path type,
/// which a resolved path is compared through,
/// and its owning sibling,
/// which is what every function here answers.
use std::path::{
    Path,
    PathBuf,
};

/// The names under which nextest and cargo export the built program while a test runs.
/// Why all three:
/// nextest sets the hyphen and the underscore spellings of its own name,
/// and a shell or debugger that drops a hyphenated name leaves the underscore spelling,
/// while cargo sets the hyphen spelling of its own.
const EXECUTABLE_VARIABLES: [&str; 3] = [
    "NEXTEST_BIN_EXE_cargo-shadow",
    "NEXTEST_BIN_EXE_cargo_shadow",
    "CARGO_BIN_EXE_cargo-shadow",
];

/// The built `cargo-shadow`,
/// as the running test program was told to find it.
/// Why the compiled-in value is last:
/// an archive keeps the build machine's path inside `env!`,
/// and only a run that was told nothing at all is still on the machine that built it.
pub(crate) fn built_executable() -> PathBuf {
    return EXECUTABLE_VARIABLES
        .iter()
        .copied()
        .filter_map(|variable| {
            return std::env::var_os(variable);
        })
        .find(|value| {
            return !value.is_empty();
        })
        .map_or_else(
            || {
                return PathBuf::from(env!("CARGO_BIN_EXE_cargo-shadow"));
            },
            PathBuf::from,
        );
}

/// The folder test scratch is made in:
/// `tmp` in the target directory of the running test program,
/// which is the directory Cargo names in `CARGO_TARGET_TMPDIR` when a build's build directory is its target directory.
/// This code never chooses the system temporary directory:
/// a shared tmpfs with a per-user quota fills up when tests leave fixtures behind (issue 1809).
/// Why it is derived at run time:
/// an archived test program is extracted under another target directory,
/// so the directory named at build time may not exist on this machine.
pub(crate) fn scratch_root() -> PathBuf {
    let candidate: PathBuf = test_binary_target_directory()
        .unwrap_or_else(|| {
            return manifest_target_directory();
        })
        .join("tmp");
    // What: whether an ancestor of the candidate holds this repository's catalog marker.
    // Why: a build directory inside a catalog repository would put every fixture below the repository's catalog marker,
    //      which the outside-catalog controls must not see.
    let inside_catalog: bool = candidate.ancestors().any(|directory| {
        return directory.join("rust-catalog.toml").is_file();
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

/// A writable directory outside every catalog repository,
/// on `build_device` when possible.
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

/// The target directory of the running test program:
/// three levels above a test executable,
/// which is `<target directory>/<profile>/deps/<test program>` in Cargo's layout.
fn test_binary_target_directory() -> Option<PathBuf> {
    return std::env::current_exe().ok().and_then(|executable| {
        return executable.ancestors().nth(3).map(Path::to_path_buf);
    });
}

/// The package's `target` directory,
/// used only when the running program's own path has too few ancestors to name its target directory.
fn manifest_target_directory() -> PathBuf {
    return manifest_directory().join("target");
}

/// The package's folder:
/// the remapped one when nextest replayed an archive,
/// and otherwise the one Cargo named while this program was compiled.
fn manifest_directory() -> PathBuf {
    return std::env::var_os("CARGO_MANIFEST_DIR").map_or_else(
        || {
            return PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        },
        PathBuf::from,
    );
}
