//! What:
//! The identity a `sudo` launch records in `SUDO_UID` and `SUDO_GID`,
//! the privilege drop that keeps every file this command writes owned by that user,
//! and the temporary return to root that a distribution package install alone needs.
//! Why:
//! An install launched with `sudo` runs the distribution's package manager as root,
//! while its links,
//! caches,
//! records and lock file must stay the user's own.
//! A test hands the same variables in without root,
//! and then no credential change is attempted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // privileges.ts
//! export type SudoCaller = { readonly uid: number; readonly gid: number };
//! export function sudoCallerOf(environment: EnvMap): SudoCaller | undefined;
//! export function dropRootToSudoCaller(): void;
//! export function withLaunchedRoot<T>(work: () => T): T;
//! ```

/// Imports the environment map a parsed caller comes from.
use crate::toolchain::scope::EnvMap;
/// Imports the atomic flag that records a live privilege drop.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// The user who ran `sudo`,
/// as the two variables sudo writes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SudoCaller {
    /// `SUDO_UID`.
    pub uid: u32,
    /// `SUDO_GID`.
    pub gid: u32,
}

/// Whether this process dropped from root to a sudo caller and kept saved root.
static RETAINED_SUDO_ROOT: AtomicBool = AtomicBool::new(false);

/// Parses one decimal identifier id,
/// refusing signs,
/// spaces and overflow.
fn parse_id(text: &str) -> Option<u32> {
    if text.is_empty() || !text.bytes().all(|byte| return byte.is_ascii_digit()) {
        return None;
    }
    return text.parse::<u32>().ok();
}

/// The sudo caller two environment values name,
/// when both are decimal ids.
pub fn parse_sudo_caller(
    uid: Option<&str>,
    gid: Option<&str>,
) -> Option<SudoCaller> {
    return Some(SudoCaller {
        uid: parse_id(uid?)?,
        gid: parse_id(gid?)?,
    });
}

/// The sudo caller an injected environment names,
/// when it names both ids.
pub fn sudo_caller_of(env: &EnvMap) -> Option<SudoCaller> {
    return parse_sudo_caller(env.get("SUDO_UID"), env.get("SUDO_GID"));
}

/// The sudo caller this process's own environment names.
pub fn sudo_caller_from_process() -> Option<SudoCaller> {
    let uid: Option<String> = std::env::var("SUDO_UID").ok();
    let gid: Option<String> = std::env::var("SUDO_GID").ok();
    return parse_sudo_caller(uid.as_deref(), gid.as_deref());
}

/// What:
/// Drops a root process launched with `sudo` to the user that launched it,
/// keeping saved root for the package install alone.
/// Why:
/// Every link,
/// cache,
/// record and lock file this command writes must belong to the user,
/// not root,
/// while a missing distribution package is still installed as root.
/// A process already running as the user,
/// as a test with stand-in variables is,
/// is not changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function dropRootToSudoCaller(): string | undefined
/// ```
#[cfg(target_os = "linux")]
pub fn drop_root_to_sudo_caller() -> Result<(), String> {
    use rustix::process::{
        Gid,
        Uid,
        geteuid,
    };
    use rustix::thread::{
        set_thread_groups,
        set_thread_res_gid,
        set_thread_res_uid,
    };
    let Some(caller) = sudo_caller_from_process() else {
        return Ok(());
    };
    if geteuid().as_raw() != 0 {
        return Ok(());
    }
    let user_gid: Gid = Gid::from_raw(caller.gid);
    let user_uid: Uid = Uid::from_raw(caller.uid);
    set_thread_groups(&[user_gid]).map_err(|error| {
        return format!("cannot set the supplementary groups of the sudo caller: {error}");
    })?;
    set_thread_res_gid(user_gid, user_gid, Gid::ROOT).map_err(|error| {
        return format!("cannot drop the group of the sudo launch: {error}");
    })?;
    set_thread_res_uid(user_uid, user_uid, Uid::ROOT).map_err(|error| {
        return format!("cannot drop the user of the sudo launch: {error}");
    })?;
    RETAINED_SUDO_ROOT.store(true, Ordering::SeqCst);
    return Ok(());
}

/// Non-Linux hosts change no credentials for a sudo launch.
#[cfg(not(target_os = "linux"))]
pub fn drop_root_to_sudo_caller() -> Result<(), String> {
    return Ok(());
}

/// The home folder `/etc/passwd` records for `uid`.
#[cfg(target_os = "linux")]
fn passwd_home(uid: u32) -> Option<String> {
    let text: String = std::fs::read_to_string("/etc/passwd").ok()?;
    for line in text.lines() {
        let fields: Vec<&str> = line.split(':').collect();
        if fields.len() < 6 {
            continue;
        }
        if parse_id(fields[2]) == Some(uid) && !fields[5].is_empty() {
            return Some(fields[5].to_string());
        }
    }
    return None;
}

/// What:
/// The home folder of the user a running-root sudo launch dropped to,
/// or `None` when this process did not drop from root.
/// Why:
/// `sudo` may hand the root process root's own `HOME`;
/// every path chromapm creates after the drop belongs under the caller's home.
/// A test with stand-in variables and no root keeps the `HOME` it injected.
pub fn dropped_sudo_caller_home() -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        if !RETAINED_SUDO_ROOT.load(Ordering::SeqCst) {
            return None;
        }
        let caller: SudoCaller = sudo_caller_from_process()?;
        return passwd_home(caller.uid);
    }
    #[cfg(not(target_os = "linux"))]
    return None;
}

/// Restores the ordinary user identity after a root package install.
#[cfg(target_os = "linux")]
struct RestoreTheSudoCaller {
    caller: SudoCaller,
}

/// Drops the temporary effective root back to the sudo caller.
#[cfg(target_os = "linux")]
impl Drop for RestoreTheSudoCaller {
    fn drop(&mut self) {
        use rustix::process::{
            Gid,
            Uid,
        };
        use rustix::thread::{
            set_thread_res_gid,
            set_thread_res_uid,
        };
        let _ = set_thread_res_gid(
            Gid::from_raw(self.caller.gid),
            Gid::from_raw(self.caller.gid),
            Gid::ROOT,
        );
        let _ = set_thread_res_uid(
            Uid::from_raw(self.caller.uid),
            Uid::from_raw(self.caller.uid),
            Uid::ROOT,
        );
    }
}

/// What:
/// The real,
/// effective and saved user IDs a distribution package install runs with.
/// Why:
/// Every one of the three is a separate value in Linux,
/// and a package manager reads the real ID as well as the effective one,
/// so the install names all three together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageInstallUserIds(caller: SudoCaller): [number, number, number]
/// ```
#[cfg(target_os = "linux")]
fn package_install_user_ids(caller: SudoCaller) -> (u32, u32, u32) {
    // What:
    // The real ID is the caller's,
    // and the effective and saved IDs are root (0).
    // Why:
    // The launch currently raises only the effective ID to root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [caller.uid, 0, 0];
    // ```
    return (caller.uid, 0, 0);
}

/// What:
/// The real,
/// effective and saved group IDs a distribution package install runs with.
/// Why:
/// A package manager can read the real group as well as the effective one,
/// so the install names all three together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageInstallGroupIds(caller: SudoCaller): [number, number, number]
/// ```
#[cfg(target_os = "linux")]
fn package_install_group_ids(caller: SudoCaller) -> (u32, u32, u32) {
    // What:
    // The real group is the caller's,
    // and the effective and saved groups are root (0).
    // Why:
    // The launch currently raises only the effective group to root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [caller.gid, 0, 0];
    // ```
    return (caller.gid, 0, 0);
}

/// What:
/// Runs `work` as root when this process dropped from a sudo launch,
/// and otherwise as the current identity.
/// Why:
/// The package manager alone needs root when chromapm was launched with `sudo`;
/// a test with stand-in variables and no root keeps its own identity and runs only its fake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function withLaunchedRoot<T>(work: () => T): Result<T, string>
/// ```
#[cfg(target_os = "linux")]
pub fn with_launched_root<T>(work: impl FnOnce() -> T) -> Result<T, String> {
    use rustix::process::{
        Gid,
        Uid,
    };
    use rustix::thread::{
        set_thread_res_gid,
        set_thread_res_uid,
    };
    if !RETAINED_SUDO_ROOT.load(Ordering::SeqCst) {
        return Ok(work());
    }
    let Some(caller) = sudo_caller_from_process() else {
        return Err("the sudo launch kept no caller identity to restore".to_string());
    };
    // What:
    // The three group IDs the package install runs with,
    // unpacked from one tuple.
    // Why:
    // Linux keeps the real,
    // effective and saved group IDs apart,
    // and the package manager receives all three.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [realGid, effectiveGid, savedGid] = packageInstallGroupIds(caller);
    // ```
    let (real_gid, effective_gid, saved_gid): (u32, u32, u32) =
        package_install_group_ids(caller);
    // `Gid::from_raw` wraps a plain number as the type rustix requires;
    // `.map_err(...)` turns a refusal into the sentence the caller reads;
    // `?` returns that sentence early, and the closure builds it from the OS error.
    set_thread_res_gid(
        Gid::from_raw(real_gid),
        Gid::from_raw(effective_gid),
        Gid::from_raw(saved_gid),
    )
    .map_err(|error| {
        return format!("cannot become root for the distribution package install: {error}");
    })?;
    // What:
    // The three user IDs the package install runs with,
    // unpacked from one tuple.
    // Why:
    // Linux keeps the real,
    // effective and saved user IDs apart,
    // and the package manager receives all three.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [realUid, effectiveUid, savedUid] = packageInstallUserIds(caller);
    // ```
    let (real_uid, effective_uid, saved_uid): (u32, u32, u32) =
        package_install_user_ids(caller);
    set_thread_res_uid(
        Uid::from_raw(real_uid),
        Uid::from_raw(effective_uid),
        Uid::from_raw(saved_uid),
    )
    .map_err(|error| {
        return format!("cannot become root for the distribution package install: {error}");
    })?;
    let _guard = RestoreTheSudoCaller {
        caller,
    };
    return Ok(work());
}

/// Non-Linux hosts keep their current identity.
#[cfg(not(target_os = "linux"))]
pub fn with_launched_root<T>(work: impl FnOnce() -> T) -> Result<T, String> {
    return Ok(work());
}

/// The unit tests of parsing the two sudo variables.
#[cfg(test)]
mod privileges_tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn a_package_install_launches_as_root_with_every_id() {
        let caller: SudoCaller = SudoCaller {
            uid: 1000,
            gid: 1001,
        };
        assert_eq!(package_install_user_ids(caller), (0, 0, 0));
        assert_eq!(package_install_group_ids(caller), (0, 0, 0));
    }

    #[test]
    fn a_sudo_caller_is_the_two_decimal_ids_together() {
        assert_eq!(
            parse_sudo_caller(Some("1000"), Some("1001")),
            Some(SudoCaller {
                uid: 1000,
                gid: 1001
            })
        );
        for (uid, gid) in [
            (None, Some("1")),
            (Some("1"), None),
            (Some("1e3"), Some("1")),
            (Some("1"), Some("")),
            (Some("-1"), Some("1")),
            (Some("4294967296"), Some("1")),
        ] {
            assert_eq!(parse_sudo_caller(uid, gid), None, "{uid:?} {gid:?}");
        }
    }
}
