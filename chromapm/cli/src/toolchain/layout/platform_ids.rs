//! What:
//! The host's platform id and OS family,
//! and whether a tool whose plan entry carries an `os` filter installs on one.
//! Why:
//! The lock's `artifacts` keys are platform ids,
//! and a plan entry's `os` filter is an OS family,
//! so both are named here once.
//! `platform_id` is pure,
//! so a test can ask for every combination of operating system,
//! CPU and C library the lock names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function platformId(os: string, arch: string, musl: boolean): string
//! export function currentPlatformId(): string
//! export function currentFamily(): OsFamily | undefined
//! export function appliesToFamily(os: OsFamily[] | undefined, family: OsFamily | undefined): boolean
//! ```
/// Imports the OS family type the plan's `os` filter is written in.
use super::super::model::OsFamily;

/// What:
/// The platform id the lock's `artifacts` keys use,
/// from the operating system,
/// the CPU and the C library:
///           `linux-x64`,
/// `linux-arm64-musl`,
/// `macos-arm64`,
/// `windows-x64`.
/// Why:
/// Pure so tests can ask for every combination;
/// `current_platform_id` supplies the running host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function platformId(os: string, arch: string, musl: boolean): string
/// ```
pub fn platform_id(
    os: &str,
    arch: &str,
    musl: bool,
) -> String {
    let cpu: &str = match arch {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    };
    let family: &str = match os {
        "linux" => "linux",
        "macos" => "macos",
        "windows" => "windows",
        other => other,
    };
    if family == "linux" && musl {
        return format!("linux-{cpu}-musl");
    }
    return format!("{family}-{cpu}");
}

/// The platform id of the running host (a musl build runs on a musl host,
/// so the build's C library is the host's).
pub fn current_platform_id() -> String {
    return platform_id(
        std::env::consts::OS,
        std::env::consts::ARCH,
        cfg!(target_env = "musl"),
    );
}

/// What:
/// The rustc target the lock's platform id names,
/// for the four ids,
/// or `None`.
/// Why:
/// A build made from a checkout is made for the target a platform id names,
/// and a target spelled from the id by string surgery would be a second naming rule that drifts from the
/// workflow's own matrix.
/// No sentence this tool prints names such a build today:
/// the refusal of a platform with no artifact row sends a `musl` reader to a release whose build job lists the target
/// (`src/toolchain/install_support/the_artifact_row_of_this_host.rs`),
/// so this table answers a caller that makes a build itself.
/// Only the ids this repository builds a program for are here:
/// a target is a claim about a toolchain,
/// not a spelling of an id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theRustTargetOf(platform: string): string | undefined
/// ```
pub fn the_rust_target_of(platform: &str) -> Option<&'static str> {
    // What: `match` on the id answers the triple the workflow's matrix names for it.
    // Why: the four ids and their triples are the workflow's own pair, and one table keeps a build and the matrix from
    //  naming different CPUs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { 'linux-arm64': 'aarch64-unknown-linux-gnu', 'linux-arm64-musl': 'aarch64-unknown-linux-musl',
    //          'linux-x64': 'x86_64-unknown-linux-gnu', 'linux-x64-musl': 'x86_64-unknown-linux-musl' }[platform];
    // ```
    return match platform {
        "linux-arm64" => Some("aarch64-unknown-linux-gnu"),
        "linux-arm64-musl" => Some("aarch64-unknown-linux-musl"),
        "linux-x64" => Some("x86_64-unknown-linux-gnu"),
        "linux-x64-musl" => Some("x86_64-unknown-linux-musl"),
        _ => None,
    };
}

/// The OS family of the running host,
/// or `None` for a family the plan cannot name.
pub fn current_family() -> Option<OsFamily> {
    return OsFamily::parse(std::env::consts::OS);
}

/// Whether a tool with this OS filter installs on `family` (no filter means every family).
pub fn applies_to_family(
    os: &Option<Vec<OsFamily>>,
    family: Option<OsFamily>,
) -> bool {
    let Some(allowed) = os else {
        return true;
    };
    let Some(current) = family else {
        return false;
    };
    return allowed.contains(&current);
}
