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

/// Runs the caller restoration when the temporary identity leaves scope,
/// including early returns and unwinding.
/// The callback lets the tests observe each transition without changing any Linux identity.
#[cfg(target_os = "linux")]
struct RestoreTheSudoCaller<Restore: Fn()> {
    restore: Restore,
}

/// What:
/// Rust calls `drop` when the guard leaves scope.
/// Why:
/// An error during setup or package installation can take any return path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { install(); } finally { restore(); }
/// ```
#[cfg(target_os = "linux")]
impl<Restore: Fn()> Drop for RestoreTheSudoCaller<Restore> {
    /// Restore the identity of the process that started the installation.
    fn drop(&mut self) {
        (self.restore)();
    }
}

/// Only the distribution command may run under the temporary identity.
/// The two fallible steps change the user and group IDs separately.
#[cfg(target_os = "linux")]
fn with_install_identity<T>(
    first: impl FnOnce() -> Result<(), String>,
    second: impl FnOnce() -> Result<(), String>,
    restore: impl Fn(),
    work: impl FnOnce() -> T,
) -> Result<T, String> {
    first()?;
    // Retain the ability to restore the original group even when the group change fails.
    // From the first successful change, every return path goes through the guard.
    let _guard = RestoreTheSudoCaller { restore };
    second()?;
    return Ok(work());
}

/// What:
/// Check both results before returning to the next tool.
/// Why:
/// After an incomplete restoration,
/// the account that would own new files is uncertain.
/// Every following install,
/// link and cleanup in this process relies on that identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (groupError || userError) throw new Error(describe(groupError, userError));
/// ```
#[cfg(target_os = "linux")]
fn check_restoration(
    group: rustix::io::Result<()>,
    user: rustix::io::Result<()>,
) -> Result<(), String> {
    // Keep both diagnoses if the operating system refused both changes.
    let mut failures: Vec<String> = Vec::new();
    if let Err(error) = group {
        failures.push(format!("group: {error}"));
    }
    if let Err(error) = user {
        failures.push(format!("user: {error}"));
    }
    if failures.is_empty() {
        return Ok(());
    }
    return Err(failures.join(", "));
}

/// Restore group IDs while the installer can still do so,
/// then restore user IDs.
/// Attempt both changes even if the first one fails.
#[cfg(target_os = "linux")]
fn restore_caller(caller: SudoCaller) {
    // The OS distinguishes group and user IDs even when their numbers match.
    use rustix::process::{
        Gid,
        Uid,
    };
    // Only the thread that entered the temporary identity needs to change back.
    use rustix::thread::{
        set_thread_res_gid,
        set_thread_res_uid,
    };
    let group = Gid::from_raw(caller.gid);
    let user = Uid::from_raw(caller.uid);
    let restored_group = set_thread_res_gid(group, group, Gid::ROOT);
    let restored_user = set_thread_res_uid(user, user, Uid::ROOT);
    if let Err(failure) = check_restoration(restored_group, restored_user) {
        crate::notices::say(&format!(
            "chromapm install: cannot restore the sudo caller (user {}, group {}): {failure}. Stopping before another tool or file is touched. Check the caller's account and retry the install from that account.",
            caller.uid, caller.gid
        ));
        // Match run_cli's failure status when the initial drop fails. A row error would allow more writes.
        std::process::exit(1);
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
/// function packageInstallUserIds(): [number, number, number]
/// ```
#[cfg(target_os = "linux")]
fn package_install_user_ids() -> (u32, u32, u32) {
    // What:
    // The real,
    // effective and saved user IDs are all root (0).
    // Why:
    // A package manager such as pacman reads the real ID as well as the effective one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [0, 0, 0];
    // ```
    return (0, 0, 0);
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
/// function packageInstallGroupIds(): [number, number, number]
/// ```
#[cfg(target_os = "linux")]
fn package_install_group_ids() -> (u32, u32, u32) {
    // What:
    // The real,
    // effective and saved group IDs are all root (0).
    // Why:
    // The package manager receives the same root identity in every group slot as in every user slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [0, 0, 0];
    // ```
    return (0, 0, 0);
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
    // const [realGid, effectiveGid, savedGid] = packageInstallGroupIds();
    // ```
    let (real_gid, effective_gid, saved_gid): (u32, u32, u32) = package_install_group_ids();
    // `Gid::from_raw` wraps a plain number as the type rustix requires;
    // `.map_err(...)` turns a refusal into the sentence the caller reads;
    // `?` returns that sentence early, and the closure builds it from the OS error.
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
    // const [realUid, effectiveUid, savedUid] = packageInstallUserIds();
    // ```
    let (real_uid, effective_uid, saved_uid): (u32, u32, u32) = package_install_user_ids();
    // Set the user first so the group can always be restored while the root user is active.
    return with_install_identity(
        || {
            return set_thread_res_uid(
                Uid::from_raw(real_uid),
                Uid::from_raw(effective_uid),
                Uid::from_raw(saved_uid),
            )
            .map_err(|error| {
                return format!("cannot set the root user for the distribution package install: {error}");
            });
        },
        || {
            return set_thread_res_gid(
                Gid::from_raw(real_gid),
                Gid::from_raw(effective_gid),
                Gid::from_raw(saved_gid),
            )
            .map_err(|error| {
                return format!("cannot set the root group for the distribution package install: {error}");
            });
        },
        || return restore_caller(caller),
        work,
    );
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
        assert_eq!(package_install_user_ids(), (0, 0, 0));
        assert_eq!(package_install_group_ids(), (0, 0, 0));
    }

    /// What:
    /// Record the transitions an install attempts without changing the account running the test.
    /// Why:
    /// An install that stops between identity changes still owes the caller its original identity.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const events: string[] = [];
    /// try { enter(); install(); } finally { restore(); }
    /// ```
    #[cfg(target_os = "linux")]
    #[test]
    fn a_refused_second_identity_change_still_restores_the_caller() {
        // RefCell permits each test callback to append to the same local event log.
        let steps = std::cell::RefCell::new(Vec::new());
        let result = with_install_identity(
            || {
                steps.borrow_mut().push("enter");
                return Ok(());
            },
            || {
                steps.borrow_mut().push("refusal");
                return Err("second change refused".to_owned());
            },
            || return steps.borrow_mut().push("restore"),
            || return steps.borrow_mut().push("installer"),
        );
        assert_eq!(result, Err("second change refused".to_owned()));
        assert_eq!(steps.into_inner(), ["enter", "refusal", "restore"]);
    }

    /// Each refusal names the affected identity,
    /// and simultaneous failures keep both causes.
    #[cfg(target_os = "linux")]
    #[test]
    fn neither_identity_can_be_skipped_when_returning_to_the_caller() {
        // The test passes ordinary return values and changes no process identity.
        use rustix::io::Errno;
        assert_eq!(check_restoration(Ok(()), Ok(())), Ok(()));
        let group = Err(Errno::PERM);
        let user = Err(Errno::INVAL);
        assert_eq!(
            check_restoration(group, Ok(())),
            Err(format!("group: {}", Errno::PERM))
        );
        assert_eq!(
            check_restoration(Ok(()), user),
            Err(format!("user: {}", Errno::INVAL))
        );
        assert_eq!(
            check_restoration(group, user),
            Err(format!("group: {}, user: {}", Errno::PERM, Errno::INVAL))
        );
    }

    /// A failed first change leaves the original identity intact and never runs the installer.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_refused_first_identity_change_never_runs_an_install() {
        let result = with_install_identity(
            || return Err("first change refused".to_owned()),
            || panic!("second change attempted"),
            || panic!("nothing changed"),
            || panic!("installer ran"),
        );
        assert_eq!(result, Err("first change refused".to_owned()));
    }

    /// Even when a package manager reports failure,
    /// its caller gets the outcome after restoration.
    #[cfg(target_os = "linux")]
    #[test]
    fn restoring_the_caller_precedes_returning_the_package_managers_outcome() {
        // A Cell lets the callbacks inspect a single flag without borrowing it exclusively.
        let restored = std::cell::Cell::new(false);
        let outcome = with_install_identity(
            || return Ok(()),
            || return Ok(()),
            || return restored.set(true),
            || {
                assert!(!restored.get());
                return "package unavailable";
            },
        );
        assert!(restored.get());
        assert_eq!(outcome, Ok("package unavailable"));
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
