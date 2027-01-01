//! What:
//!  The read of one holder namespace's mount table from inside that namespace:
//!  the single-threaded child that enters it,
//!  the row it answers at the slot,
//!  and the seam a control states instead.
//! Why:
//!  `setns(CLONE_NEWNS)` from a thread of a multithreaded process is refused `EINVAL`,
//!  so the design forks one single-threaded child per holder namespace
//!  (`mount_namespace_child.rs`),
//!  and the child reads `/proc/self/mountinfo` where it stands.
//!  A control has no namespace to enter,
//!  so the read is a trait the release answers with that child and a control with a table it wrote.
//!  The handler's own namespace needs no child at all:
//!  it reads the same file where this process already stands,
//!  which is why the file's own name stands here once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const read = new TheChildThatEntersAHolderNamespace().theTableIn(holder, slot);
//! ```

use super::mount_namespace_child::{
    AWorkTheChildRuns,
    run_in_with_a_named_work,
};
use super::namespace_owner::open_a_namespace;
use super::receiver_closure::MountRow;
use super::the_mount_table_the_act_reads::{
    rows_of,
    topmost_at,
};
use super::the_namespace_listing::OUR_MOUNT_NAMESPACE;
use super::the_tasks_a_holder_namespace_has::{
    MOUNT_NAMESPACE_LINK,
    NAMESPACES_FOLDER,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    MOUNT_TABLE_LIMIT,
    read_plain_text_at,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    AHeldMount,
    AHolderTheScanNamed,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_childs_report::{
    ActOutcome,
    ActReport,
};
use std::path::{
    Path,
    PathBuf,
};

/// The file the kernel lists the mounts of the namespace a reader stands in.
/// Why:
///  The child that enters one holder namespace reads its own table there,
/// and the handler's own table is read from the same file,
///  so the two spellings of one path cannot drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOUNTINFO = '/proc/self/mountinfo';
/// ```
pub(crate) const MOUNTINFO_PATH: &str = "/proc/self/mountinfo";

/// What:
///  Why one holder namespace could not be read from inside,
///  and which call answered.
/// Why:
///  A namespace this build may not enter and a table that could not be read are
///  two different things for a person to look at,
///  and the kernel's own errno is what tells a blind spot (`EACCES` or `EPERM`)
///  from a namespace whose reach refused (the design,
///  "The preflight").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ARefusedNamespaceRead = { at: string; errno?: number; said: string };
/// ```
pub(crate) struct ARefusedNamespaceRead {
    /// The file or the call the read was made of,
    /// which the refusal's sentence names.
    pub(crate) at: String,
    /// The kernel's errno,
    /// when the kernel answered one.
    pub(crate) errno: Option<i32>,
    /// What the call answered.
    pub(crate) said: String,
}

/// What:
///  The read of one holder namespace's mount table from inside that namespace.
/// Why:
///  Entering a mount namespace needs a single-threaded child and a real namespace descriptor,
///  which no control has,
///  so the read is a seam the release answers with a forked child and a control with a table it wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheReadsInsideAHolderNamespace { theTableIn(holder, slot): [string, number?] }
/// ```
pub(crate) trait TheReadsInsideAHolderNamespace {
    /// What:
    ///  The kernel's whole mount table of one holder namespace,
    ///  read from inside it,
    ///  with the mount number of the topmost mount at the slot there.
    ///
    /// # Errors
    /// The namespace could not be opened or entered,
    /// or its table could not be read.
    fn the_table_in(
        &self,
        holder: &NamespaceHolder,
        slot: &Path,
    ) -> Result<(String, Option<u32>), ARefusedNamespaceRead>;
}

/// What:
///  The release's read:
///  one forked child per holder namespace,
///  which enters it and reads `/proc/self/mountinfo` there.
/// Why:
///  `setns(CLONE_NEWNS)` from a thread of a multithreaded process is refused `EINVAL`,
///  so the design forks one single-threaded child per namespace
///  (`mount_namespace_child.rs`),
///  and the child hands the table back in its report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inside = new TheChildThatEntersAHolderNamespace();
/// inside.theTableIn(holder, slot);
/// ```
pub(crate) struct TheChildThatEntersAHolderNamespace;

impl TheReadsInsideAHolderNamespace for TheChildThatEntersAHolderNamespace {
    fn the_table_in(
        &self,
        holder: &NamespaceHolder,
        slot: &Path,
    ) -> Result<(String, Option<u32>), ARefusedNamespaceRead> {
        let link: PathBuf = holder
            .task
            .join(NAMESPACES_FOLDER)
            .join(MOUNT_NAMESPACE_LINK);
        let namespace: std::fs::File = match open_a_namespace(link.as_path()) {
            Ok(namespace) => namespace,
            Err(refusal) => {
                return Err(ARefusedNamespaceRead {
                    at: link.display().to_string(),
                    errno: Some(refusal.errno),
                    said: refusal.what,
                });
            }
        };
        let wanted: PathBuf = slot.to_path_buf();
        let report: ActReport = match run_in_with_a_named_work(
            &namespace,
            TheTableAndTheRowForTheSlot {
                wanted,
            },
        ) {
            Ok(report) => report,
            Err(refusal) => {
                return Err(ARefusedNamespaceRead {
                    at: String::from("the child that entered the namespace"),
                    errno: refusal.errno,
                    said: format!("{}: {}", refusal.calling, refusal.said),
                });
            }
        };
        if report.outcome != ActOutcome::Done {
            return Err(ARefusedNamespaceRead {
                at: String::from("the namespace's own mount table"),
                errno: report.errno,
                said: report.detail,
            });
        }
        let at_the_slot: Option<u32> = match report.detail.parse::<u32>() {
            Ok(mount) if mount > 0 => Some(mount),
            _ => None,
        };
        return Ok((report.table, at_the_slot));
    }
}

/// What:
///  Read the table of the namespace this child entered,
///  with the mount number of the topmost mount at the slot.
/// Why:
///  The child's report carries the table as it stands,
///  and the number it names is the row the kernel printed last for that path there,
///  which is the mount a later read compares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = readText('/proc/self/mountinfo', LIMIT);
/// const at = topmostAt(rowsOf(table), slot)?.mountId ?? 0;
/// return ActReport.done(String(at), table);
/// ```
fn the_table_and_the_row(slot: &Path) -> ActReport {
    let table: String = match read_plain_text_at(Path::new(MOUNTINFO_PATH), MOUNT_TABLE_LIMIT) {
        Ok(table) => table,
        Err(error) => {
            let errno: i32 = error.raw_os_error().unwrap_or(0);
            return ActReport::failed(
                format!("{MOUNTINFO_PATH} could not be read ({error})"),
                errno,
                String::new(),
            );
        }
    };
    let rows: Vec<MountRow> = rows_of(table.as_str());
    let at_the_slot: u32 = match topmost_at(rows.as_slice(), slot) {
        Some(row) => row.mount_id,
        None => 0,
    };
    return ActReport::done(at_the_slot.to_string(), table);
}

/// What:
///  The readers' own mount namespace as the kernel spells it,
///  or nothing when it could not be read.
/// Why:
///  The scan tells its own namespace's mounts from the ones another namespace holds by this identity,
///  and a read that answers nothing reports every namespace as a holder rather
///  than missing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const own = readlink('/proc/self/ns/mnt');
/// ```
pub(super) fn the_readers_own_namespace() -> Option<String> {
    let target: PathBuf = match std::fs::read_link(Path::new(OUR_MOUNT_NAMESPACE)) {
        Ok(target) => target,
        Err(_) => return None,
    };
    return Some(target.to_string_lossy().into_owned());
}

/// What:
///  The table and slot row one child reads for one slot path.
/// Why:
///  The path is the only state the child's work needs,
///  and this name lets `run_in` take the work without a closure.
struct TheTableAndTheRowForTheSlot {
    /// The slot path to read.
    wanted: PathBuf,
}

impl AWorkTheChildRuns for TheTableAndTheRowForTheSlot {
    fn run(&self) -> ActReport {
        return the_table_and_the_row(&self.wanted);
    }
}

/// What:
///  One holder namespace as the scan wrote it,
///  in the shape the weighing asks about.
/// Why:
///  The weighing reads the tasks of a namespace and checks each against the namespace the scan named,
///  so the mounts it holds and the task whose table was read travel with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = { at: `namespace ${namespace} holds it at ${points}`, namespace, mounts, task };
/// ```
pub(super) fn the_holder_the_scan_named(holder: &NamespaceHolder) -> AHolderTheScanNamed {
    let mut mounts: Vec<AHeldMount> = Vec::with_capacity(holder.mounts.len());
    let mut points: Vec<String> = Vec::with_capacity(holder.mounts.len());
    for mount in &holder.mounts {
        mounts.push(AHeldMount {
            mount_id: mount.mount_id,
            mount_point: mount.mount_point.clone(),
        });
        points.push(mount.mount_point.display().to_string());
    }
    return AHolderTheScanNamed {
        at: format!(
            "namespace {} holds it at {}",
            holder.namespace,
            points.join(", ")
        ),
        namespace: holder.namespace.clone(),
        mounts,
        task: holder.task.clone(),
    };
}
