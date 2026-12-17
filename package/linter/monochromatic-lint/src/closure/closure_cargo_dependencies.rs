//! What:
//!  The offline dependency probe of the closure check:
//!  whether the package's dependencies,
//!  for every platform in its lockfile,
//!  are already in the cargo cache.
//! Why:
//!  Dylint resolves every platform's dependencies and this program never fetches,
//!  so the probe is one cargo answer read three ways
//!  and it stands beside the other cargo processes without growing their file past its line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Dependencies = { kind: 'warm' } | { kind: 'cold'; reason: string } | { kind: 'unreadable'; reason: string };
//! function dependenciesMissing(cargo: Path, manifest: Path): Dependencies;
//! ```

/// Import the lockfile a git answer is measured against.
use crate::closure::closure_lockfile::{
    lockfile_at_or_above,
    pins_git_source,
    without_fragment,
};
/// Import what an offline answer says and the two messages it earns.
use crate::closure::closure_offline_answer::{
    OfflineCause,
    OfflineStop,
    cold_message,
    offline_stop,
    unreadable_message,
};
/// Import native paths and the process type the probe starts.
use std::{
    path::{
        Path,
        PathBuf,
    },
    process::{
        Command,
        Stdio,
    },
};

/// What:
///  The variable that keeps `rustup` from installing the toolchain a directory's file names.
/// Why:
///  `rustup` 1.28.1 and later install a missing active toolchain before answering,
///  for `show` and for every program a proxy starts (`CHANGELOG.md`,
///  1.28.1),
///  so every process the linter starts through `rustup`,
///  `cargo` or `rustc` carries `0` in this variable:
///  a toolchain the machine lacks is then a state the linter reports,
///  never a download it starts.
///  The variable stops more than a missing toolchain:
///  rustup also adds the components and targets that a toolchain file lists,
///  when the toolchain itself is installed,
///  and the `dylint` crate's `internal/src/rustup.rs` starts its own `rustup show active-toolchain` (line 39) and
///  `rustup which rustc` (line 63) below `cargo dylint`,
///  so those inherit it too.
///  A toolchain that lacks a listed component is therefore reported by the build and never completed.
///  Two releases differ from that sentence and the tests run on current releases only:
///  1.28.0 never installs from `show`
///  (`src/cli/rustup_mode.rs`,
/// `show_active_toolchain`,
///  whose 1.28.0 body reads the selection alone),
///  so the variable changes nothing there,
///  and 1.27.1 and older install from `show`,
///  through `find_or_install_override_toolchain_or_default`,
///  and read no such variable at all,
///  so on those releases this probe can install what it names.
///  The other spelling of the same choice,
///  `rustup set auto-install disable`,
///  writes the machine owner's settings file,
///  which this linter never does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUSTUP_INSTALLS_NOTHING = 'RUSTUP_AUTO_INSTALL';
/// ```
pub const RUSTUP_INSTALLS_NOTHING: &str = "RUSTUP_AUTO_INSTALL";

///  What the offline dependency probe found.
/// Why:
///  Three answers want three outcomes:
///  a warm cache lets the package run,
///  a cold cache is the one failure the package's own directory fills offline,
///  so it is a missing prerequisite and a skip with the fetch command,
///  and any other failure is a check that could not be made,
///  because filling a cache changes nothing about a manifest cargo cannot parse,
///  or about a lockfile it refuses to update.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Dependencies =
///   | { kind: 'warm' }
///   | { kind: 'cold'; reason: string }
///   | { kind: 'unreadable'; reason: string };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub enum Dependencies {
    /// Every dependency of every platform in the lockfile is in the cache.
    Warm,
    /// A crate,
    ///  an archive,
    ///  an index entry,
    ///  a git checkout or a version the offline copy lacks:
    ///  skip the package with the command that fills the copy.
    Cold(
        /// Why the package is skipped and what fills the cache.
        String,
    ),
    /// Cargo refused something a fetch changes nothing about
    ///  (the lockfile it may not write,
    ///  or a manifest it cannot read):
    ///  a check that could not be made.
    Unreadable(
        /// What cargo said and what to do about it.
        String,
    ),
}

/// What:
///  Check that the package's dependencies,
/// for every platform in its lockfile,
/// are already in the cargo cache.
/// Why:
///  Dylint resolves the dependencies of every platform,
/// and this program never fetches.
///  A cause the offline copy fills therefore skips the package with the command that fills it,
///  and a lockfile this command may not write,
///  a manifest cargo cannot read,
///  or any other failure is the check that could not be made instead,
///  as `closure_offline_answer` reads it from the whole of cargo's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dependenciesMissing(cargo: Path, manifest: Path): Dependencies;
/// ```
pub fn dependencies_missing(
    cargo: &Path,
    manifest: &Path,
) -> Dependencies {
    let output = match Command::new(cargo)
        .args([
            "metadata",
            "--offline",
            "--locked",
            "--format-version",
            "1",
            "--manifest-path",
        ])
        .arg(manifest)
        .env(RUSTUP_INSTALLS_NOTHING, "0")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .output()
    {
        Ok(done) => done,
        Err(error) => {
            return Dependencies::Unreadable(format!("cargo does not run ({error})"));
        }
    };
    if output.status.success() {
        return Dependencies::Warm;
    }
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    let stop: OfflineStop = offline_stop(stderr.as_str());
    let directory: String = manifest.parent().map_or_else(String::new, directory_text);
    // What: the answer with a git cause turned into a lockfile state, when the lockfile pins no revision.
    // Why: cargo answers a git checkout the same way whether or not its lockfile pins the revision,
    // and only the first of those is a gap a fetch fills.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decided = measuredAgainstLock(stop, directory);
    // ```
    let decided: OfflineStop = measured_against_lock(stop, &directory);
    return match decided.cause {
        OfflineCause::Missing | OfflineCause::NoVersionMatches => {
            Dependencies::Cold(cold_message(&decided, directory.as_str()))
        }
        OfflineCause::LockFileAbsent
        | OfflineCause::LockFileStale
        | OfflineCause::GitSourceUnpinned
        | OfflineCause::GitLockFileAbsent
        | OfflineCause::Other => Dependencies::Unreadable(unreadable_message(
            &decided,
            directory.as_str(),
            output.status.to_string().as_str(),
            stderr.as_str(),
        )),
    };
}

/// What:
///  The offline answer,
///  with a git cause decided by the package's lockfile.
/// Why:
///  A git checkout the offline copy lacks is a gap `cargo fetch --locked` fills
///  only when the lockfile already pins the revision the manifest names;
///  otherwise cargo resolves before it fetches and `--locked` refuses to write the lock,
///  so the same command ends in `cannot update the lock file` and the package was never checked.
///  An answer that names no git source is returned as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function measuredAgainstLock(stop: OfflineStop, directory: string): OfflineStop;
/// ```
fn measured_against_lock(
    stop: OfflineStop,
    directory: &str,
) -> OfflineStop {
    let Some(url) = stop.git_source.as_deref() else {
        return stop;
    };
    // What: the lockfile cargo resolves this package's manifest with, when one is there.
    // Why: a package with none has no revision to pin, and cargo would have to write one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lockfile = lockfileAtOrAbove(directory);
    // ```
    let lockfile: Option<PathBuf> = lockfile_at_or_above(Path::new(directory));
    let Some(path) = lockfile else {
        return OfflineStop {
            cause: OfflineCause::GitLockFileAbsent,
            line: stop.line,
            git_source: stop.git_source,
        };
    };
    // What: the lockfile's text, or nothing when it cannot be read.
    // Why: a file this process may not read cannot say that the revision is pinned,
    // so it leaves the state a check that could not be made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(path, 'utf8');
    // ```
    let Ok(text) = std::fs::read_to_string(path) else {
        return OfflineStop {
            cause: OfflineCause::GitSourceUnpinned,
            line: stop.line,
            git_source: stop.git_source,
        };
    };
    if pins_git_source(text.as_str(), without_fragment(url)) {
        return stop;
    }
    return OfflineStop {
        cause: OfflineCause::GitSourceUnpinned,
        line: stop.line,
        git_source: stop.git_source,
    };
}

/// What:
///  Render a directory path as text for a message.
/// Why:
///  A named function is the mapping that `Option::map_or_else` takes without a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function directoryText(directory: Path): string;
/// ```
fn directory_text(directory: &Path) -> String {
    return directory.to_string_lossy().into_owned();
}
