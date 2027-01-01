//! What:
//!  The mount evidence that prevents the wrapper from removing a staging folder.
//! Why:
//!  A row naming the folder proves it is mounted.
//!  A failed read leaves the same folder in place with a different explanation.
//!  Only a complete read with no covering row lets cleanup inspect its contents.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const refusal = stagingMountRefusal(mounts(), path);
//! ```

use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{
    MOUNTINFO_PATH,
    MountFacts,
};
use std::path::Path;

/// A refusal names the failed check and what the caller can do about it.
pub(super) fn staging_mount_refusal(
    table: std::io::Result<Vec<MountFacts>>,
    path: &Path,
) -> Option<(&'static str, String)> {
    let rows = match table {
        Ok(rows) => rows,
        Err(error) => {
            return Some((
                "mount-table",
                format!(
                    "could not check every mount in {MOUNTINFO_PATH} ({error}). Leave {} and its records in place until the mount table can be read and retry cancellation",
                    path.display()
                ),
            ));
        }
    };
    for facts in rows {
        if facts.mount_point == path {
            return Some((
                "mount",
                format!(
                    "a row of this process's mount table names {}, so the folder carries a mount and is kept and reported",
                    path.display()
                ),
            ));
        }
    }
    return None;
}
