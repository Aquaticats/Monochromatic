//! What:
//!  Where one check scope's control group lives in the control-group hierarchy.
//! Why:
//!  The runner starts every check with a named slice,
//!  so its counters are read from a path known without asking a service manager.
//!  The slice is named in the path and on the start so the two agree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! checkScopeCgroupPath({ name, root, userId })
//! ```

/// Import filesystem reading for the process's account number.
use std::fs;
/// Import path types for the hierarchy root and the result.
use std::path::{
    Path,
    PathBuf,
};

/// The slice every check's scope is started in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkScopeSlice = 'app.slice';
/// ```
pub const CHECK_SCOPE_SLICE: &str = "app.slice";
/// Root of this host's control-group hierarchy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cgroupRoot = '/sys/fs/cgroup';
/// ```
pub const CGROUP_ROOT: &str = "/sys/fs/cgroup";

/// The inputs naming one check scope's control group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckScopeCgroupPathInput = { name: string; root?: string; userId?: number }
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CheckScopeCgroupPathInput<'name> {
    /// The scope's name without its `.scope` suffix.
    pub name: &'name str,
    /// The hierarchy root,
    /// or the host root when absent.
    pub root: Option<&'name Path>,
    /// The account whose user manager runs the check,
    /// or this process's account when absent.
    pub user_id: Option<u32>,
}

/// The account this process runs as,
/// read from the real user id of `/proc/self/status` and falling back to zero when unreadable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentUserId(): number { return process.getuid?.() ?? 0; }
/// ```
fn current_user_id() -> u32 {
    let status_text: String = match fs::read_to_string("/proc/self/status") {
        Ok(text) => text,
        Err(_) => return 0,
    };
    for line in status_text.lines() {
        let rest: &str = match line.strip_prefix("Uid:") {
            Some(found) => found,
            None => continue,
        };
        let mut fields = rest.split_whitespace();
        let real_field: &str = match fields.next() {
            Some(found) => found,
            None => return 0,
        };
        let parsed: u32 = match real_field.parse::<u32>() {
            Ok(number) => number,
            Err(_) => return 0,
        };
        return parsed;
    }
    return 0;
}

/// The absolute path of one check scope's control group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkScopeCgroupPath({ name, root = '/sys/fs/cgroup', userId = process.getuid?.() ?? 0 }): string
/// ```
pub fn check_scope_cgroup_path(input: CheckScopeCgroupPathInput<'_>) -> PathBuf {
    let root: &Path = match input.root {
        Some(path) => path,
        None => Path::new(CGROUP_ROOT),
    };
    let user_id: u32 = match input.user_id {
        Some(number) => number,
        None => current_user_id(),
    };
    let user_slice: String = format!("user-{user_id}.slice");
    let user_service: String = format!("user@{user_id}.service");
    let scope_file: String = format!("{}.scope", input.name);
    return root
        .join("user.slice")
        .join(user_slice)
        .join(user_service)
        .join(CHECK_SCOPE_SLICE)
        .join(scope_file);
}
