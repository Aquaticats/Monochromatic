//! What:
//!  Arm 7's scan:
//!  every mount namespace of this PID namespace that lists the probe's exact ZFS source,
//!  and the two comparisons the design makes with it.
//! Why:
//!  The exclusive create proved no superblock existed when the probe attached,
//!  so a further namespace that mentions the source is either a mount the probe
//!  leaked or another root process's mount made during the run,
//!  and both are that arm's failure
//!  (`doc/planning/cli-git-zfs-start-probe-design.md`,
//!  "The arms").
//!  A process-visible scan is not proof of absence,
//!  which the record and the design keep saying.
//!  The grouping and the source match are the ones the root handler's holder scan reads too
//!  (`crate::mount_namespace_scan`),
//!  so the two scans cannot disagree about which mounts a dataset;
//!  what stays this folder's own is the arm's policy:
//!  a table this process may not read refuses the arm,
//!  and a namespace no live task holds is not compared.
//!  The scan reads a `/proc` root the caller names,
//!  so a control reads a fixture tree and never this machine's tasks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const mentioned = scanNamespaces('/proc', source); // ['mnt:[4026531840]', 'mnt:[4026532001]']
//! expectExactly(['mnt:[4026531840]', 'mnt:[4026532001]'], mentioned);
//! ```

use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_other_mount_namespaces::{
    MOUNT_TABLE_FILE,
    TaskTableAttempt,
    is_of_source,
    mount_namespace_tasks::threads_for_the_probe,
    namespace_table_reads::read_for_probe,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Why the scan could not say which namespaces mention the source.
/// Why:
///  A scan that read no table has proved nothing,
///  so the arm fails rather than reporting a clear result,
///  and each cause names what could not be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScanRefusal = { kind: 'proc' | 'table'; path: string; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ScanRefusal {
    /// The `/proc` root could not be listed.
    Proc {
        /// The directory.
        path: PathBuf,
        /// What the call answered.
        reason: String,
    },
    /// A representative mount table could not be read.
    Table {
        /// The file.
        path: PathBuf,
        /// What the read answered.
        reason: String,
    },
}

impl ScanRefusal {
    /// The refusal in words,
    /// naming the file and what to change.
    pub fn message(&self) -> String {
        return match self {
            ScanRefusal::Proc {
                path,
                reason,
            } => format!(
                "the probe could not list {} ({reason}), so it cannot say which mount namespaces hold the source it attached. The namespace arm failed rather than reporting a clear result.",
                path.display()
            ),
            ScanRefusal::Table {
                path,
                reason,
            } => format!(
                "the probe could not read {} ({reason}), so the namespace it belongs to cannot be compared. The namespace arm failed rather than reporting a clear result.",
                path.display()
            ),
        };
    }
}

/// What:
///  One mount namespace the scan found,
///  with the representative table it read.
/// Why:
///   The identity is the kernel's own `mnt:[...]` text from the task's `ns/mnt` link,
///  and the table is one live task's,
///  so the comparison names namespaces rather than pids.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamespaceTable = { namespace: string; mounts: MountFacts[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NamespaceTable {
    /// The mount-namespace identity,
    /// such as `mnt:[4026531840]`.
    pub namespace: String,
    /// One live task's mount table in that namespace.
    pub mounts: Vec<MountFacts>,
}

impl NamespaceTable {
    /// Whether this namespace lists the exact ZFS source.
    pub fn mentions(
        &self,
        source: &str,
    ) -> bool {
        for facts in &self.mounts {
            if is_of_source(facts, source) {
                return true;
            }
        }
        return false;
    }
}

/// What:
///  Why the namespaces that mention the source are not the ones the pass expects.
/// Why:
///   The design's first pass expects exactly the worker's and the holder's,
///  and its later passes expect the worker's alone or none,
///  so a namespace left over or missing is a named difference rather than a count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScanDifference = { kind: 'unexpected' | 'missing'; namespace: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ScanDifference {
    /// A namespace that mentions the source is not one the pass expects.
    Unexpected {
        /// The namespace.
        namespace: String,
    },
    /// A namespace the pass expects does not mention the source.
    Missing {
        /// The namespace.
        namespace: String,
    },
}

impl ScanDifference {
    /// The difference in words.
    pub fn message(&self) -> String {
        return match self {
            ScanDifference::Unexpected {
                namespace,
            } => format!(
                "mount namespace {namespace} lists the probe's source, and it is not one the probe made: either the probe leaked its mount or another root process mounted the same source during the run."
            ),
            ScanDifference::Missing {
                namespace,
            } => {
                format!(
                    "mount namespace {namespace} was expected to list the probe's source, and the scan found it nowhere, so the mount the probe made is not visible where it must be."
                )
            }
        };
    }
}

/// What:
///  Read every live task's mount-namespace identity under one `/proc` root,
///  read one live task's mount table per identity,
///  and answer the identities that list the source.
/// Why:
///   Grouping by the kernel's own namespace link before reading a table keeps
///  the scan to one table per namespace however many tasks it holds,
///  and the caller compares the answer with the namespaces the probe made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mentioned = namespaces_mentioning(source, scanNamespaces('/proc'));
/// ```
///
/// # Errors
/// The `/proc` root could not be listed or a representative table could not be read.
pub fn scan_namespaces(
    proc_root: &Path,
    source: &str,
) -> Result<Vec<String>, ScanRefusal> {
    let namespaces: Vec<NamespaceTable> = namespaces_outside(proc_root)?;
    let mut mentioned: Vec<String> = Vec::new();
    for namespace in namespaces {
        if namespace.mentions(source) {
            mentioned.push(namespace.namespace);
        }
    }
    return Ok(mentioned);
}

/// What:
///  One representative table per live mount namespace.
/// Why:
///   A thread that ends between the listing and the read answers `ENOENT`,
///  `ESRCH` or `EINVAL` for its table,
///  and the scan then tries the namespace's next thread,
///  which answers the same mounts.
/// A namespace whose every task ended is skipped whole,
///  because a namespace no live task holds is invisible,
///  which the design states as the scan's own limit.
/// A read error that no task's ending explains still refuses,
///  so a table this process may not read is never reported as clear.
///
/// # Errors
/// The listing could not be read,
///  or a live thread's table answered an error other than its own ending.
///  A link the probe may not read refuses its arm for the same reason:
///  the namespace that thread is in is unknown,
///  and an arm that compared a set it could not read would compare nothing.
pub fn namespaces_outside(proc_root: &Path) -> Result<Vec<NamespaceTable>, ScanRefusal> {
    let listing = match threads_for_the_probe(proc_root) {
        Ok(listing) => listing,
        Err(refusal) => {
            return Err(ScanRefusal::Proc {
                path: refusal.path,
                reason: refusal.reason,
            });
        }
    };
    if let Some(link) = listing.unreadable.first() {
        return Err(ScanRefusal::Table {
            path: link.thread.clone(),
            reason: link.reason.clone(),
        });
    }
    let proc = match listing.directory.fd() {
        Ok(proc) => proc,
        Err(error) => {
            return Err(ScanRefusal::Proc {
                path: proc_root.to_path_buf(),
                reason: error.to_string(),
            });
        }
    };
    let mut tables = Vec::with_capacity(listing.namespaces.len());
    for (namespace, threads) in listing.namespaces {
        let read = read_for_probe(proc, proc_root, namespace, &threads);
        for attempt in &read.attempts {
            if let TaskTableAttempt::Unreadable {
                thread,
                reason,
            } = attempt
            {
                return Err(ScanRefusal::Table {
                    path: thread.join(MOUNT_TABLE_FILE),
                    reason: reason.clone(),
                });
            }
        }
        if let Some((_thread, mounts)) = read.table() {
            let copied: Vec<MountFacts> = mounts.to_vec();
            tables.push(NamespaceTable {
                namespace: read.namespace,
                mounts: copied,
            });
        }
    }
    return Ok(tables);
}

/// What:
///  Whether the namespaces that mention the source are exactly the ones a pass expects,
///  and the first difference when they are not.
/// Why:
///   The expected set is a list the caller owns,
///  and comparing both directions is what makes a leaked mount and a missing one separate findings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const difference = compare(mentioned, expected);
/// ```
pub fn compare_namespaces(
    mentioned: &[String],
    expected: &[&str],
) -> Option<ScanDifference> {
    for namespace in mentioned {
        if !expected.contains(&namespace.as_str()) {
            return Some(ScanDifference::Unexpected {
                namespace: namespace.clone(),
            });
        }
    }
    for namespace in expected {
        let mut found: bool = false;
        for candidate in mentioned {
            if candidate.as_str() == *namespace {
                found = true;
                break;
            }
        }
        if !found {
            return Some(ScanDifference::Missing {
                namespace: String::from(*namespace),
            });
        }
    }
    return None;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "probe_namespace_scan_tests.rs"]
mod tests;
