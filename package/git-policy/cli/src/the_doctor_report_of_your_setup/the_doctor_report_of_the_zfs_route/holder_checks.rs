//! What:
//!  The namespaces that hold a clone,
//!  read from the all-namespace scan's result.
//! Why:
//!  "Unmounted" means absent in every mount namespace holding the clone's ZFS source,
//!  so a removal asks the root handler for the scan before each destructive step,
//!  and `doctor` names the holders the same result holds
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Mounts held by other namespaces";
//!  plan step 18,
//!  "the holders of a clone by namespace ID and representative PID,
//!  read from step 9's all-namespace scan result";
//!  `doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md`).
//!  A scan that could not read every task proves no absence,
//!  so incomplete coverage is unknown even when it found no holder,
//!  and a holder is a finding that names the namespace,
//!  the representative task and the path.
//!  The result is a value handed in,
//!  so a control writes the holders it chose.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = check_holders({ clone, holders, incomplete }); // pass | finding('holder') | unknown
//! ```

use super::check_outcome::{
    CheckOutcome,
    finding,
    pass,
    unknown,
};
use std::path::PathBuf;

/// What:
///  One native mount namespace and one task in it that holds the clone.
/// Why:
///  A namespace a person can name is the one place the mount lives,
///  and a task is what another run can look at,
///  so both travel with the matched source and path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamespaceHold = { namespace: string; representativePid: number; source: string; mountPoint: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NamespaceHold {
    /// The mount namespace's own identifier,
    /// as the kernel prints it (`mnt:[4026531840]`).
    pub namespace: String,
    /// One task in that namespace,
    /// which a person can look at.
    pub representative_pid: u32,
    /// The ZFS source the row names,
    /// which is the clone's dataset.
    pub source: String,
    /// Where the mount stands in that namespace.
    pub mount_point: PathBuf,
    /// The program,
    /// process number and start time of the process the scan read it through,
    /// in the words a person acts on.
    pub process_words: String,
}

/// What:
///  The scan's whole answer for one clone:
///  the holders it found and every read it could not complete.
/// Why:
///  A holder and an incomplete read are both answers,
///  and a report that dropped either would claim more than the scan showed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HolderFacts = { clone: string; holders: NamespaceHold[]; incomplete: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HolderFacts {
    /// The clone the scan asked about.
    pub clone: String,
    /// Every namespace the scan saw holding it.
    pub holders: Vec<NamespaceHold>,
    /// Every read the scan could not complete,
    /// in the scan's own words.
    pub incomplete: Vec<String>,
}

impl HolderFacts {
    /// A summary of links past the listing limit is a single entry for many failed reads.
    /// Count the entries and leave the number of unreadable links to the scan's summary.
    pub(super) fn incomplete_read_report(&self) -> String {
        let count = self.incomplete.len();
        let noun = if count == 1 { "entry" } else { "entries" };
        return format!(
            "Some reads could not be completed ({count} report {noun}) [{}]",
            self.incomplete.join("; ")
        );
    }
}

/// What:
///  Whether any namespace holds the clone,
///  and whether the scan could read every task.
/// Why:
///  A holder is what a removal must end or refuse on,
///  so the finding names each namespace and task,
///  and a scan that read nothing complete leaves the answer unknown rather
///  than passing for a clean one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = check_holders(facts); // pass | finding('holder') | unknown
/// ```
pub fn check_holders(facts: &HolderFacts) -> CheckOutcome {
    let clone: &str = facts.clone.as_str();
    if !facts.holders.is_empty() {
        let described: Vec<String> = facts
            .holders
            .iter()
            .map(|holder| {
                // What: one holder named by its namespace, source, path, and the process behind its task.
                // Why:  a namespace number and a task number alone leave a person without the program to act on,
                //  so the holder's process words name the program, its process number and when it started.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return `${holder.namespace} mounts ${holder.source} at ${holder.mountPoint}: ${holder.processWords}`;
                // ```
                return format!(
                    "{} mounts {} at {}: {}",
                    holder.namespace,
                    holder.source,
                    holder.mount_point.display(),
                    holder.process_words
                );
            })
            .collect();
        let mut detail: String = format!(
            "{} namespace(s) hold `{clone}`: {}",
            facts.holders.len(),
            described.join("; ")
        );
        if !facts.incomplete.is_empty() {
            detail.push_str(". ");
            detail.push_str(&facts.incomplete_read_report());
        }
        return finding("holder", detail);
    }
    if !facts.incomplete.is_empty() {
        // What: an unknown answer that names the reason the scan did not answer,
        //       without saying the scan found no holder.
        // Why:  a root scan file that is absent, unreadable or older is said as exactly that,
        //  and a person must not read it as a clear answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return unknown(`Whether any namespace holds ${clone} is unproved. ${incompleteReport(incomplete)}`);
        // ```
        return unknown(format!(
            "Whether any namespace holds `{clone}` is unproved. {}",
            facts.incomplete_read_report()
        ));
    }
    return pass(format!(
        "no namespace holds `{clone}`, and the scan completed every read"
    ));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "holder_checks_tests.rs"]
mod tests;
