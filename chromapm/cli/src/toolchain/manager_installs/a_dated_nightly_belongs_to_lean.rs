//! What:
//! Whether a rustup channel names a dated nightly,
//! whose retirement belongs to `cargo-shadow lean`.
//! Why:
//! `lean run` already retires dated nightly toolchains that no checkout pins,
//! and its test is stricter than this crate's:
//! it also asks rustup's settings,
//! the process environments,
//! a seven-day age
//! and whether a process uses the toolchain
//! (`package/cargo-shadow/cli/README.md`,
//! "Beyond the build folders,
//! `lean run` also retires dated nightly toolchains that no checkout pins").
//! Two commands that both uninstalled a dated nightly could not agree about which one to keep,
//! so this crate leaves every dated nightly to that one,
//! and the predicate below accepts exactly the names
//! `dated_nightly_name` in `package/cargo-shadow/cli/src/lean_rustup_toolchains.rs` accepts.
//! A channel of another shape (`stable`,
//! a numbered release,
//! the bare `nightly`,
//! a custom name) is not a dated nightly,
//! so `lean` never comes for it and this crate's removal is the only one that ever would.
//! A caller imports from `manager_installs` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function isADatedNightly(channel: string): boolean;
//! ```

/// The prefix every dated nightly's name begins with.
const NIGHTLY_PREFIX: &str = "nightly-";

/// The number of characters a `YYYY-MM-DD` date takes,
/// which is also where the channel's host triple or suffix may begin.
const DATE_LENGTH: usize = 10;

/// What:
/// Whether `channel` is `nightly-YYYY-MM-DD`,
/// with nothing after the date or a `-` before a suffix or a host triple.
/// Why:
/// That is the shape `cargo-shadow lean` retires,
/// so it is the shape this crate must not uninstall;
/// the two arms of the test pin the names `dated_nightly_name` accepts and refuses in the other crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function isADatedNightly(channel: string): boolean
/// ```
pub fn is_a_dated_nightly(channel: &str) -> bool {
    let Some(rest) = channel.strip_prefix(NIGHTLY_PREFIX) else {
        return false;
    };
    let Some(date) = rest.get(..DATE_LENGTH) else {
        return false;
    };
    let bytes: &[u8] = date.as_bytes();
    let mut shaped: bool = bytes[4] == b'-' && bytes[7] == b'-';
    for (index, character) in date.chars().enumerate() {
        if index != 4 && index != 7 && !character.is_ascii_digit() {
            shaped = false;
        }
    }
    let after_date: &str = &rest[DATE_LENGTH..];
    return shaped && (after_date.is_empty() || after_date.starts_with('-'));
}
