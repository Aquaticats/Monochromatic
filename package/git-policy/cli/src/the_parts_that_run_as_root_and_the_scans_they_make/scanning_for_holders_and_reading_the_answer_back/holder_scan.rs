//! What:
//!  The root handler's all-namespace holder scan:
//!  group the live threads by mount namespace,
//!  read one mount table per distinct namespace,
//!  match the ZFS filesystem type and the exact dataset source,
//!  and answer every holder and every read it could not complete,
//!  bound to the dataset's GUID and to a nonce of its own.
//! Why:
//!  "Unmounted" means absent in every mount namespace holding the clone's ZFS
//!  source,
//!  including binds and staging,
//!  so the scan groups by the kernel's own namespace identity and matches the
//!  source rather than a slot's spelling or a working directory
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Mounts held by other namespaces";
//!  `doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 9).
//!  The scan never unmounts,
//!  mounts or records anything:
//!  it reads `/proc` and answers a value,
//!  and the steps that act on holders are later ones.
//!  It sets nothing aside:
//!  the managed attach at a slot is a holder like any other while it stands,
//!  which is what the staging design asks ("the removal refuses because that
//!  mount is present,
//!  not because a new attach appeared"),
//!  and the exclusion of a new managed attach is the attaching sweep's
//!  refusal under a standing `unmount` intent,
//!  not a rule here.
//!  The grouping,
//!  the one table per namespace and the source match are
//!  `crate::mount_namespace_scan`'s,
//!  which the start probe's arm reads as well,
//!  so the two cannot disagree about what a mount of one dataset is.
//!  A clear answer is never a proof:
//!  a namespace held open by a handle and no thread is in no file the scan
//!  reads,
//!  a mount detached while a working directory pins it is in no table,
//!  and a thread that mounts the clone after the scan is not in it either,
//!  which is the residual the project's destroy-anyway decision accepts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const scan = scanHolders({ procRoot: '/proc', source: clone, ownNamespace: 'mnt:[…]', dataset, nonce, time });
//! scan.holders; scan.incomplete; scan.isClear();
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::held_mounts::HeldMount;
/// Import the count of the findings this scan may still list,
///  which its reading spends and whose own file holds it.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::holder_scan_detail_budget::DetailBudget;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::incomplete_reads::IncompleteRead;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_other_mount_namespaces::mount_namespace_tasks::{
    NamespaceListing,
    NamespaceRoot,
    RootIdentity,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_other_mount_namespaces::{
    ListingRequest,
    MountNamespaceTasks,
    TaskTableAttempt,
    mounts_of_source,
    read_one_namespace,
    threads_by_mount_namespace,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::path::{
    Path,
    PathBuf,
};

/// How many mount namespaces one scan reads before it stops.
/// Why:
///  The scan's cost follows the namespaces,
///  not the tasks,
///  and a machine that kept making namespaces would otherwise decide how long
///  one root scan runs.
///  The number is adopted with the project's veto open and is far above the
///  measurements this round took in its guest
///  (`package/git-policy/cli/doc/holder-scan-across-mount-namespaces-2026-11-22.md`).
///  A scan that stops here is not clear:
///  the namespaces it did not read are one incomplete read.
///  An account can make more namespaces than this at will,
///  which the
///  integration pass measured (1,112 live namespaces from 1,100 processes),
///  and the incomplete read it causes is the destroy-anyway decision's own
///  residual.
pub const MAXIMUM_MOUNT_NAMESPACES: usize = 1024;

/// How many findings one result lists before the scan stops listing and
/// reading.
/// Why:
///  Every finding is one line of the result's text,
///  and the parse's bound is derived from this number,
///  so a host that holds the clone ten thousand times cannot write a result
///  its own reader refuses.
///  A scan that stops here is not clear either,
///  and it says so as one more incomplete read.
///  The findings this bounds are the ones read from a namespace's mount table,
///  one per namespace cause and one per mount of the clone,
///  and never a thread's refused namespace link:
///  those are counted and listed under `MAXIMUM_REFUSED_LINKS_LISTED`,
///  because a machine refuses thousands of them,
///  and they say nothing about the namespaces the scan may read.
pub const MAXIMUM_DETAIL_LINES: usize = 1024;

/// How many refused thread links one result lists.
/// Why:
///  A refused link is a thread whose namespace is unknown,
///  and a machine refuses more of them than this at rest:
///  on 2026-11-30 this machine's account was refused 1,182 of them,
///  675 of them kernel threads,
///  counted by the command `package/git-policy/cli/doc/release-pass-findings-2026-11-27.md`
///  records under "The holder scan's refused links of 2026-11-30".
///  The number of threads the kernel refuses is therefore never bounded,
///  while the lines that name them are,
///  because a result that named every kernel thread would decide its own size
///  with a fact that says nothing about who holds the clone.
///  A scan that passes this bound counts every refused link,
///  and it adds one `RefusedLinksPastTheBound`,
///  which says how many are named and how many are not;
///  the count of them is never cut.
pub const MAXIMUM_REFUSED_LINKS_LISTED: usize = 1024;

/// How many mounts of one dataset one report lists for one namespace.
/// Why:
///  A namespace that holds the clone many times over is listed as far as a
///  person can act on it,
///  and the rest is one incomplete read,
///  because a line naming every bind a machine ever made would decide the
///  result's size and the reader's bound with it.
pub const MAXIMUM_MOUNTS_PER_NAMESPACE: usize = 8;

/// The most bytes of a read failure's own text one finding carries.
/// Why:
///  A reason is the kernel's sentence about one path,
///  so it is short here;
///  the bound is what keeps one peculiar path from deciding the result's size,
///  and a longer reason is cut with the cut said.
pub const MAXIMUM_REASON_BYTES: usize = 256;

/// What:
///  The one dataset a scan reports on,
///  where it reads,
///  which namespace and root are the reader's own,
///  and the nonce the answer is bound to.
/// Why:
///  The dataset is named by its GUID and by the source a mount table carries,
///  the reader's own namespace and root are what say which rows are its own,
///  and the nonce travels with the answer,
///  so a result cannot be read as another dataset's or another request's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HolderScanRequest = { procRoot; source; ownNamespace?; readersRoot?; dataset; nonce; time };
/// ```
pub struct HolderScanRequest<'a> {
    /// The `/proc` root to read,
    /// which a control points at a fixture tree.
    pub proc_root: &'a Path,
    /// The exact dataset name a mount table's source must equal.
    pub source: &'a str,
    /// The reader's own namespace identity,
    /// or nothing when it could not be read,
    /// which reports every namespace as a holder.
    pub own_namespace: Option<&'a str>,
    /// The reader's own root,
    /// or nothing when it could not be read,
    /// which stops the scan preferring a thread at that root.
    pub readers_root: Option<RootIdentity>,
    /// The dataset's GUID.
    pub dataset: DatasetGuid,
    /// The nonce this scan answers under.
    pub nonce: &'a RequestNonce,
    /// When the scan ran,
    /// as ISO 8601 with offset.
    pub time: String,
}

/// What:
///  What one scan found:
///  its own namespace's mounts,
///  the namespaces that hold the dataset,
///  and every read it could not complete,
///  under the dataset's GUID and the scan's own nonce.
/// Why:
///  A reader decides from this value alone:
///  `is_clear` is the removal-ready report,
///  and a caller that must act on holders reads the holders and the incomplete
///  reads separately,
///  because an incomplete read does not block by itself while a mismatched or
///  missing unmount does
///  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
///  "Mounts held by other namespaces").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HolderScan = { dataset; nonce; source; ownNamespace; namespacesScanned; ownMounts; holders; incomplete; time };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HolderScan {
    /// The dataset's GUID.
    pub dataset: DatasetGuid,
    /// The exact dataset name the mounts were matched against.
    pub source: String,
    /// The nonce this scan answers under.
    pub nonce: RequestNonce,
    /// The reader's own namespace identity,
    /// or nothing when it could not be read.
    pub own_namespace: Option<String>,
    /// How many namespaces the scan listed and tried to read a table of,
    /// whether or not one of their threads answered.
    pub namespaces_scanned: usize,
    /// The mounts of the dataset in the reader's own namespace,
    /// which is what a local unmount is about.
    pub own_mounts: Vec<HeldMount>,
    /// The namespaces other than the reader's own that hold the dataset.
    pub holders: Vec<NamespaceHolder>,
    /// Every read the scan could not complete.
    pub incomplete: Vec<IncompleteRead>,
    /// When the scan ran,
    /// as ISO 8601 with offset.
    pub time: String,
}

impl HolderScan {
    /// Whether the scan found the dataset in no namespace and read everything
    /// it meant to.
    /// Why:
    ///  This is the "removal-ready unmount" the design asks for,
    ///  and it is deliberately the strict answer:
    ///  one incomplete read makes it false,
    ///  even though such a read does not refuse a removal by itself.
    pub fn is_clear(&self) -> bool {
        return self.own_mounts.is_empty() && self.holders.is_empty() && self.incomplete.is_empty();
    }

    /// How many namespaces other than the reader's own hold the dataset.
    pub fn holder_namespaces(&self) -> usize {
        return self.holders.len();
    }

    /// How many mounts of the dataset those namespaces hold between them.
    pub fn holder_mounts(&self) -> usize {
        return self
            .holders
            .iter()
            .map(|holder| return holder.mount_count())
            .sum();
    }

    /// How many reads the scan could not complete,
    /// counting every thread link the kernel refused,
    /// including the ones its report names by no line.
    /// Why:
    ///  A person and a refusal read this number as how much of the machine was not read,
    ///  so it counts reads rather than the lines one result may spend on them:
    ///  the line a passed bound adds stands for every link the kernel refused,
    ///  and the links it lists are those same links.
    ///  A scan writes either the listed links alone or those links with one line that counts them all,
    ///  so the larger of the two numbers is the count in both shapes,
    ///  and a value a control built with more of each reads as the larger count.
    pub fn incomplete_reads(&self) -> usize {
        let mut listed_links: usize = 0;
        let mut counted_links: usize = 0;
        let mut others: usize = 0;
        for read in &self.incomplete {
            match read {
                IncompleteRead::NamespaceLinkUnreadable {
                    ..
                } => listed_links += 1,
                IncompleteRead::RefusedLinksPastTheBound {
                    counted,
                    ..
                } => counted_links = counted_links.max(*counted),
                _ => others += 1,
            }
        }
        return counted_links.max(listed_links) + others;
    }
}

/// What:
///  One read failure's own text,
///  cut to the bound with the cut said.
/// Why:
///  The bound keeps one path from deciding the result's size,
///  and a person reading the result has to know the sentence was cut.
pub(super) fn bounded_reason(reason: &str) -> String {
    if reason.len() <= MAXIMUM_REASON_BYTES {
        return String::from(reason);
    }
    let mut kept: String = String::with_capacity(MAXIMUM_REASON_BYTES + 24);
    for character in reason.chars() {
        if kept.len() + character.len_utf8() > MAXIMUM_REASON_BYTES {
            break;
        }
        kept.push(character);
    }
    kept.push_str(" (the rest of this reason was cut)");
    return kept;
}

/// What:
///  The identity of this machine's own root,
///  which every table of a scan of the live machine is rendered from.
/// Why:
///  A scan tells a namespace whose threads stand at this root from one whose
///  threads disagree,
///  and the root is the kernel's own pair of device and inode rather than a
///  path a caller could spell differently,
///  so the one place that answers it stands beside the scan that asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = theMachinesOwnRoot();   // { device, inode } of '/'
/// ```
pub(crate) fn the_machines_own_root() -> Option<RootIdentity> {
    return RootIdentity::of(Path::new("/"));
}

/// What:
///  Read every namespace of one `/proc` root,
///  and answer the dataset's holders and every read that could not be
///  completed.
/// Why:
///  One value answers the whole question a removal asks,
///  so a caller cannot read the holders of one scan with the incompletes of
///  another,
///  and the nonce says which request it answers.
///  A `/proc` root that cannot be listed is one incomplete read and an empty
///  result,
///  never a refusal to answer:
///  the caller still learns that nothing was read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scan = scanHolders(request);
/// ```
pub fn scan_holders(request: &HolderScanRequest<'_>) -> HolderScan {
    let mut scan: HolderScan = HolderScan {
        dataset: request.dataset,
        source: String::from(request.source),
        nonce: request.nonce.clone(),
        own_namespace: request.own_namespace.map(String::from),
        namespaces_scanned: 0,
        own_mounts: Vec::new(),
        holders: Vec::new(),
        incomplete: Vec::new(),
        time: request.time.clone(),
    };
    let listing: NamespaceListing = match threads_by_mount_namespace(&ListingRequest {
        proc_root: request.proc_root,
        readers_root: request.readers_root,
    }) {
        Ok(listing) => listing,
        Err(refusal) => {
            scan.incomplete.push(IncompleteRead::Listing {
                proc_root: refusal.path,
                reason: bounded_reason(refusal.reason.as_str()),
            });
            return scan;
        }
    };
    let mut budget: DetailBudget = DetailBudget::new(MAXIMUM_DETAIL_LINES);
    // What: the budget the refused links' own lines come from, and the count of them.
    // Why:  a refused link is a thread whose namespace is unknown and not a namespace, so it must not spend the budget
    //  that reads and names namespaces, and the number of them is counted whatever the number of lines they get.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let listed: DetailBudget = new DetailBudget(MAXIMUM_REFUSED_LINKS_LISTED);
    // let refused: number = 0;
    // ```
    let mut listed: DetailBudget = DetailBudget::new(MAXIMUM_REFUSED_LINKS_LISTED);
    let mut refused: usize = 0;
    for link in &listing.unreadable {
        refused += 1;
        if !listed.take() {
            continue;
        }
        scan.incomplete
            .push(IncompleteRead::NamespaceLinkUnreadable {
                thread: link.thread.clone(),
                reason: bounded_reason(link.reason.as_str()),
            });
    }
    if listed.exceeded {
        scan.incomplete
            .push(IncompleteRead::RefusedLinksPastTheBound {
                counted: refused,
                bound: MAXIMUM_REFUSED_LINKS_LISTED,
            });
    }
    let more_namespaces_than_the_bound: bool = listing.namespaces.len() > MAXIMUM_MOUNT_NAMESPACES;
    for group in listing.namespaces.iter().take(MAXIMUM_MOUNT_NAMESPACES) {
        scan.namespaces_scanned += 1;
        if scan_one_namespace(&mut scan, group, request, &mut budget) {
            break;
        }
    }
    if more_namespaces_than_the_bound {
        scan.incomplete
            .push(IncompleteRead::NamespacesPastTheBound {
                bound: MAXIMUM_MOUNT_NAMESPACES,
            });
    }
    if budget.exceeded {
        scan.incomplete.push(IncompleteRead::DetailsPastTheBound {
            bound: MAXIMUM_DETAIL_LINES,
        });
    }
    return scan;
}

/// What:
///  Add one namespace's holders and causes to a scan.
/// Why:
///  The namespace's own rules are four:
///  a namespace whose threads all ended is unknown,
///  a table it could not open is unknown,
///  a namespace whose tasks disagree about their root cannot be shown clear,
///  and up to the mount bound of its mounts are reported.
///  A budget that runs out mid-listing keeps the mounts it already read,
///  because a holder found before the budget ended is still a holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// scanOneNamespace(scan, group, request, budget);
/// ```
fn scan_one_namespace(
    scan: &mut HolderScan,
    group: &MountNamespaceTasks,
    request: &HolderScanRequest<'_>,
    budget: &mut DetailBudget,
) -> bool {
    let read = read_one_namespace(group, request.readers_root);
    let namespace: String = read.namespace.clone();
    for cause in causes_of(&read, namespace.as_str()) {
        if !budget.take() {
            return true;
        }
        scan.incomplete.push(cause);
    }
    let Some((thread_path, mounts)) = read.table() else {
        return false;
    };
    if group.namespace_root(request.readers_root) == NamespaceRoot::Unknown {
        if !budget.take() {
            return true;
        }
        scan.incomplete
            .push(IncompleteRead::NoTaskAtTheNamespaceRoot {
                namespace: namespace.clone(),
            });
    }
    let mut kept: Vec<HeldMount> = Vec::new();
    let mut stopped: bool = false;
    for (listed, facts) in mounts_of_source(mounts, request.source)
        .into_iter()
        .enumerate()
    {
        if listed == MAXIMUM_MOUNTS_PER_NAMESPACE {
            scan.incomplete.push(IncompleteRead::MountsPastTheBound {
                namespace: namespace.clone(),
                bound: MAXIMUM_MOUNTS_PER_NAMESPACE,
            });
            break;
        }
        if !budget.take() {
            stopped = true;
            break;
        }
        kept.push(HeldMount::of(facts));
    }
    let task_path: PathBuf = PathBuf::from(thread_path);
    let is_own: bool = request.own_namespace == Some(namespace.as_str());
    if is_own {
        scan.own_mounts.extend(kept);
    } else if !kept.is_empty() {
        scan.holders.push(NamespaceHolder {
            namespace,
            task: task_path,
            mounts: kept,
        });
    }
    return stopped;
}

/// What:
///  The reads one namespace's attempt left incomplete.
/// Why:
///  A namespace that answered a table names every thread that ended or could not
///  be read before the answering one,
///  because that churn is what a report shows.
///  A namespace that answered no table names one cause rather than two:
///  the tables it may not read when there were any,
///  and otherwise a single "no live member" entry,
///  so a reader never counts one namespace as two unknowns.
fn causes_of(
    read: &crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_other_mount_namespaces::NamespaceTableRead,
    namespace: &str,
) -> Vec<IncompleteRead> {
    let mut causes: Vec<IncompleteRead> = Vec::with_capacity(read.attempts.len());
    let unreadable: Vec<&TaskTableAttempt> = read
        .attempts
        .iter()
        .filter(|attempt| return matches!(attempt, TaskTableAttempt::Unreadable { .. }))
        .collect();
    if read.table().is_none() {
        if !unreadable.is_empty() {
            for attempt in unreadable {
                causes.extend(cause_of(attempt, namespace));
            }
            return causes;
        }
        let reason: &str = read
            .attempts
            .last()
            .and_then(|attempt| return attempt.reason())
            .unwrap_or("no thread of it was tried");
        causes.push(IncompleteRead::NoLiveMember {
            namespace: String::from(namespace),
            tasks_tried: read.attempts.len(),
            reason: bounded_reason(reason),
        });
        return causes;
    }
    for attempt in &read.attempts {
        causes.extend(cause_of(attempt, namespace));
    }
    return causes;
}

/// What:
///  One failed attempt as the cause it names,
///  or nothing when the attempt answered a table.
fn cause_of(
    attempt: &TaskTableAttempt,
    namespace: &str,
) -> Option<IncompleteRead> {
    return match attempt {
        TaskTableAttempt::Read {
            ..
        } => None,
        TaskTableAttempt::Ended {
            thread,
            reason,
        } => Some(IncompleteRead::TaskEnded {
            namespace: String::from(namespace),
            task: thread.clone(),
            reason: bounded_reason(reason),
        }),
        TaskTableAttempt::Unreadable {
            thread,
            reason,
        } => Some(IncompleteRead::TableUnreadable {
            namespace: String::from(namespace),
            task: thread.clone(),
            reason: bounded_reason(reason),
        }),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "holder_scan_tests.rs"]
mod tests;
