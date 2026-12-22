//! What:
//!  Where one gate container's control group lives in the control-group hierarchy.
//! Why:
//!  Podman names the container's scope after the ID its client wrote and the account
//!  whose user manager started it,
//!  so the reader finds the scope without asking a service manager.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! containerCgroupPathOf({ containerId, root = '/sys/fs/cgroup', userId = process.getuid?.() ?? 0 });
//! ```

/// Import the real account number for the default user slice.
use rustix::process::getuid;
/// Import path types for the hierarchy root and result.
use std::path::{
    Path,
    PathBuf,
};

/// Import the shared hierarchy root constant.
use crate::gate_measurements_types::CGROUP_ROOT;

/// The absolute path of one gate container's own control-group scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(root, 'user.slice', `user-${userId}.slice`, `user@${userId}.service`, 'user.slice', `libpod-${containerId}.scope`)
/// ```
pub fn container_cgroup_path_of(
    container_id: &str,
    root: Option<&Path>,
    user_id: Option<u32>,
) -> PathBuf {
    let hierarchy_root: &Path = match root {
        Some(found) => found,
        None => Path::new(CGROUP_ROOT),
    };
    let account: u32 = match user_id {
        Some(found) => found,
        None => getuid().as_raw(),
    };
    let user_slice: String = format!("user-{account}.slice");
    let user_service: String = format!("user@{account}.service");
    let scope_name: String = format!("libpod-{container_id}.scope");
    return hierarchy_root
        .join("user.slice")
        .join(user_slice)
        .join(user_service)
        .join("user.slice")
        .join(scope_name);
}
