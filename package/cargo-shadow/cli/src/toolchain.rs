//! What:
//! The rustup toolchain the repository pins in its toolchain lock
//! (`chromapm.lock.json`,
//! or `toolchain.lock.json`,
//! the name an install older than the tool's rename left),
//! and the choice between it and an inherited
//! `RUSTUP_TOOLCHAIN`.
//! Why:
//! The update passes `-Zunstable-options`,
//! which only nightly cargo accepts,
//! and every lockfile the catalog tools write
//! should come from one cargo so the format never flips.
//! A systemd user manager on the development host exports
//! `RUSTUP_TOOLCHAIN=1.98.1`,
//! which once made the first real run use stable cargo,
//! so the repository's pin wins over an
//! inherited value;
//! the inherited value applies only when the repository pins none.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // toolchain.ts
//! export function rustToolchainFromLock(text: string): string
//! export async function cargoToolchain({ root, explicit }): Promise<string>
//! ```

/// What:
/// `use std::fs;` imports `fs` from the standard library so this file can name it unqualified.
/// Why:
/// `fs` is used by `pinned_toolchain`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fs } from 'std';
/// ```
use std::fs;
/// What:
/// `use std::io;` imports `io` from the standard library so this file can name it unqualified.
/// Why:
/// `io` is used by `pinned_toolchain`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { io } from 'std';
/// ```
use std::io;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// `Path` is the folder a lock is read from,
/// and `PathBuf` is the lock's own path,
/// which the error messages name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `use crate::adapt::text_of;` imports `text_of` from another module of this crate so this file can name it unqualified.
/// Why:
/// `text_of` is used by `rust_toolchain_from_lock`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { text_of } from 'crate/adapt';
/// ```
use crate::adapt::text_of;
/// What:
/// `use crate::constants::TOOLCHAIN_LOCK_NAMES;` imports the names the toolchain lock is read under.
/// Why:
/// `TOOLCHAIN_LOCK_NAMES` is used by `pinned_toolchain`,
/// which reads them in the order the constant lists them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TOOLCHAIN_LOCK_NAMES } from 'crate/constants';
/// ```
use crate::constants::TOOLCHAIN_LOCK_NAMES;

/// What:
/// `pub fn rust_toolchain_from_lock(text: &str) -> Result<String, String>` reads `.tools.rust.version`.
/// Why:
/// An absent entry is the empty string,
/// which callers read as "the repository pins nothing".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function rustToolchainFromLock(text: string): string  // throws SyntaxError
/// ```
pub fn rust_toolchain_from_lock(text: &str) -> Result<String, String> {
    let parsed: serde_json::Value = serde_json::from_str(text).map_err(text_of)?;
    let version = parsed.pointer("/tools/rust/version");
    return match version.and_then(serde_json::Value::as_str) {
        Some(found) => Ok(found.to_string()),
        None => Ok(String::new()),
    };
}

/// What:
/// `pub fn pinned_toolchain(root: &Path) -> Result<(String, Option<&'static str>), String>` is the toolchain the lock in `root`
/// pins,
/// with the name of the file that named it,
/// or the empty string and no file name when the folder holds the lock under neither name.
/// Why:
/// The lock has two names while the tool is renamed
/// (`TOOLCHAIN_LOCK_NAMES`),
/// and an ordinary operation takes the current name first:
/// a folder that holds both is answered by `chromapm.lock.json`,
/// and a folder that holds only the name an older install left is still read,
/// so a checkout nobody has re-installed keeps the toolchain it builds with.
/// A lock that is there and cannot be read is refused rather than passed over,
/// with its path and the reason in the message,
/// because reading the other name instead would answer from a state this run could not see.
/// The file name comes back beside the toolchain so the warning that overrides the environment names the file it read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pinnedToolchain(root: string): { toolchain: string; file?: string }  // throws
/// ```
pub fn pinned_toolchain(root: &Path) -> Result<(String, Option<&'static str>), String> {
    // What: `for name in TOOLCHAIN_LOCK_NAMES` walks the current name and then the name an older install left.
    // Why: the order is the constant's, so the current file is the one an ordinary operation reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of TOOLCHAIN_LOCK_NAMES) { ... }
    // ```
    for name in TOOLCHAIN_LOCK_NAMES {
        // What: `root.join(name)` is the lock's own path inside the folder.
        let path: PathBuf = root.join(name);
        let text: String = match fs::read_to_string(&path) {
            Ok(found) => found,
            // What: the `NotFound` arm goes on to the next name, and every other failure is this run's refusal.
            // Why: only the operating system's own `NotFound` is a file that is not there.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // catch (error) { if (error.code === 'ENOENT') continue; throw new Error(`${path} is not readable: ${error}`); }
            // ```
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!(
                    "the toolchain lock {} is not readable: {error}",
                    path.display()
                ));
            }
        };
        let toolchain: String = match rust_toolchain_from_lock(&text) {
            Ok(found) => found,
            Err(why) => {
                // What: a file whose text is not the JSON the lock is read as is a refusal of the same kind.
                // Why: a lock this run cannot read may pin a toolchain, so the file's path is in the message a person reads.
                return Err(format!(
                    "the toolchain lock {} is not readable as JSON: {why}",
                    path.display()
                ));
            }
        };
        return Ok((toolchain, Some(name)));
    }
    return Ok((String::new(), None));
}

/// What:
/// `pub fn cargo_toolchain(root: &Path, explicit: &str) -> Result<(String, Option<String>), String>` picks the toolchain the
/// catalog commands run cargo under,
/// and a warning when it overrides the environment.
/// Why:
/// The pin wins;
/// with no pin an explicit `RUSTUP_TOOLCHAIN` is used;
/// with neither,
/// rustup's default applies (empty string).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function cargoToolchain({ root, explicit }): Promise<{ toolchain: string; warning?: string }>
/// ```
pub fn cargo_toolchain(
    root: &Path,
    explicit: &str,
) -> Result<(String, Option<String>), String> {
    // What: `pinned_toolchain` answers the toolchain and the name of the lock file that pinned it.
    // Why: the warning below names the file a person can open, and either of the lock's two names may be the one read.
    let (pinned, lock): (String, Option<&'static str>) = pinned_toolchain(root)?;
    if !pinned.is_empty() {
        if !explicit.is_empty() && explicit != pinned {
            // What: `unwrap_or_default()` takes the file name out of its `Option`, or the empty text when there is none.
            // Why: a pin always comes from a file, so this is the lock's name and never empty.
            let named: &str = lock.unwrap_or_default();
            let warning: String = format!(
                "ignoring RUSTUP_TOOLCHAIN={explicit} from the environment; {named} pins {pinned}"
            );
            return Ok((pinned, Some(warning)));
        }
        return Ok((pinned, None));
    }
    if !explicit.is_empty() {
        return Ok((explicit.to_string(), None));
    }
    let warning: String = format!(
        "{} pins no Rust toolchain and RUSTUP_TOOLCHAIN is unset; cargo runs under rustup's default",
        root.display()
    );
    return Ok((String::new(), Some(warning)));
}

/// What:
/// `#[cfg(test)] mod toolchain_tests;` declares the tests in `src/toolchain_tests.rs`;
/// the attribute compiles it only for test builds (a TS test file that production code never imports).
/// Why:
/// Its header says:
/// "The unit tests of the toolchain choice,"
/// so the behavior of `toolchain` is pinned where a change shows up as a red test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // toolchain_tests.test.ts, run by the test runner only
/// ```
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "toolchain_tests.rs"]
mod toolchain_tests;
