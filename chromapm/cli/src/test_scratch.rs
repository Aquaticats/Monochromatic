//! Scratch directories for the unit tests,
//! placed beside the build output so no test writes under `/tmp`.

/// Imports `Path`,
/// `PathBuf` from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// The directory test scratch is created in:
/// `test-scratch` in the build directory of the running test executable
///  (three levels above it,
/// the package's build directory in the current Cargo layout),
/// never the system temporary directory.
/// A shared tmpfs with a per-user quota fills up when failing tests leave directories behind (issue 1809).
fn scratch_root() -> PathBuf {
    let target: Option<PathBuf> = std::env::current_exe().ok().and_then(|executable| {
        return executable.ancestors().nth(3).map(Path::to_path_buf);
    });
    let root: PathBuf = target
        .unwrap_or_else(|| {
            return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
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

/// What:
///  The text a caught panic carries,
///  whether the panic was given a literal or a formatted message.
/// Why:
///  A test that proves a helper refused a missing child test reads the helper's words from its panic,
///  and the payload's debug form names no words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatAPanicSaid(error: unknown): string { return typeof error === 'string' ? error : String(error ?? ''); }
/// ```
pub(crate) fn what_a_panic_said(payload: Box<dyn std::any::Any + Send>) -> String {
    if let Some(literal) = payload.downcast_ref::<&str>() {
        return String::from(*literal);
    }
    if let Some(owned) = payload.downcast_ref::<String>() {
        return owned.clone();
    }
    return String::new();
}

/// What:
/// `pub(crate) mod stated_process_environment;` declares whether this process's test stated that the process environment is
/// its subject,
/// and the guard that refuses a test which lets this tool resolve one of the account's own folders from it.
/// Why:
/// Every folder this tool keeps records in is computed from the process environment,
/// and in a test process those variables name the person's own folders,
/// so a test that never stated one is the read of them this crate's controls must not make (issue 6873).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-scratch/stated-process-environment.ts, imported by the reader that computes this tool's folders
/// ```
pub(crate) mod stated_process_environment;

/// The unit test of the scratch directory's location.
#[cfg(test)]
#[path = "test_scratch_tests.rs"]
mod tests;
