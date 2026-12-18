//! What:
//!  Why a run attaches nothing,
//!  one cause per finding:
//!  the record is unreadable,
//!  names another boot,
//!  blocks the route,
//!  or the checkout's protected entry a run may not serve a clone under,
//!  and the words each cause answers with.
//! Why:
//!  Each cause is one finding a person repairs,
//!  and one sentence names what was read and every way forward,
//!  so the causes and their words are one file.
//!  The covered entry's two causes stand beside the record's,
//!  because every one of these sentences reaches a person through one mode,
//!  and one journal line.
//!  The record's own rule is the start probe's passage of `package/git-policy/cli/SPEC.md`.
//!  The tail after each sentence names what the run did and when it runs again,
//!  so a person reads one answer rather than a cause and a second account of it.
//!  One file holds them,
//!  so what a run knows of the pool and the checkout stays short enough to read whole.
//!  (rule `MXL`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const words = refusal.message(); // the cause, then the tail the sweep adds
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    READINESS_DIRECTORY,
    ReadyState,
};
use std::path::PathBuf;

/// The kernel file that names this boot.
pub const BOOT_ID_PATH: &str = "/proc/sys/kernel/random/boot_id";

/// What:
///  Why a run attaches nothing:
///  the record is unreadable,
///  names another boot,
///  blocks the route,
///  or the checkout's protected entry a run may not serve a clone under.
/// Why:
///  A person has to tell "the probe never wrote a record here" from "the probe ran and its `fsmount` arm failed",
///  because the first is a boot unit that did not run and the second is a kernel the route cannot attach on.
///  The covered entry's own two causes are here beside them,
///  because every one of these sentences reaches a person through the same mode and the same journal line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProbeRefusal = { kind: 'missing' | 'unreadable' | 'another-boot' | 'blocked' | 'boot-id'; ... };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProbeRefusal {
    /// The boot identifier could not be read.
    BootId {
        /// What the read answered.
        reason: String,
    },
    /// The record is not there.
    Missing {
        /// The path that was read.
        path: PathBuf,
    },
    /// The record could not be read.
    Unreadable {
        /// The path that was read.
        path: PathBuf,
        /// What the read answered.
        reason: String,
    },
    /// The record holds no line this route reads,
    /// or names another boot.
    AnotherBoot {
        /// The path that was read.
        path: PathBuf,
        /// The boot the record names,
        /// where it names one.
        named: Option<String>,
        /// This boot's identifier.
        boot: String,
    },
    /// This machine's own kernel release or boot identity could not be read,
    /// so no record can be judged against it.
    Running {
        /// What the read answered.
        reason: String,
    },
    /// The record's verdict does not enable a managed attach.
    Blocked {
        /// The path that was read.
        path: PathBuf,
        /// The verdict word.
        verdict: String,
        /// The step the verdict names,
        /// or the earliest step the record says did not run,
        /// or nothing where the record names no step at all.
        step: String,
        /// The reason word the record gives for a step that did not run,
        /// where the record gives one this build reads.
        reason: Option<&'static str>,
    },
    /// A deadline stopped the worker before a failure could name a step.
    TimedOut {
        /// The record that describes this boot's probe.
        path: PathBuf,
        /// What was still running when the deadline passed,
        /// if known.
        in_flight: Option<String>,
        /// What the worker last finished reporting,
        /// if known.
        last_finished: Option<String>,
    },
    /// The record is no `v1` `probe-result` of this build's shape.
    NotARecord {
        /// The path that was read.
        path: PathBuf,
        /// What about the record is not the expected shape.
        said: String,
    },
    /// One fingerprint line names another value than the running one,
    /// so the record is stale.
    Stale {
        /// The path that was read.
        path: PathBuf,
        /// The line that differs.
        line: &'static str,
        /// The value the record holds.
        named: String,
        /// The value the running kernel or module reports.
        running: String,
    },
    /// The pool is not ready.
    PoolNotReady {
        /// The pool's name.
        pool: String,
        /// The state the read answered.
        state: ReadyState,
    },
    /// The checkout is not ready.
    CheckoutNotReady {
        /// The checkout's path.
        checkout: PathBuf,
        /// The state the walk answered.
        state: ReadyState,
        /// What the walk answered,
        /// where it refused.
        said: String,
    },
    /// The checkout's covered entry does not carry the protection an automated attach needs.
    TheCoveredEntryIs {
        /// The verdict's own sentence,
        /// word for word,
        /// or the read's sentence where no verdict was made.
        sentence: String,
    },
    /// The account the checkout's covered entry must belong to could not be read.
    TheAccountHoldingTheCheckout {
        /// The checkout's own path,
        /// whose folder holds the entry.
        checkout: PathBuf,
        /// What the read answered,
        /// or that nothing holds the path.
        reason: String,
    },
}

/// What:
///  What settles the reason word a record gives for a step that did not run.
/// Why:
///  A person who reads `several-mounted-checkouts` has to know that a second mounted
///  instance is the thing to take away,
///  and the probe's own words for each word are the ones that fit
///  (`the_root_start_probe/probe_configuration_refusal.rs`),
///  so this repeats them rather than naming the sweep's `cloneMounts` keys,
///  which the probe never reads.
///  A word this build has no words for keeps the refusal's own advice,
///  because no sentence here may claim a cause the record never reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const remedy = blockedRemedy('checkout-root', 'several-mounted-checkouts');
/// ```
fn blocked_remedy(
    step: &str,
    reason: Option<&str>,
) -> &'static str {
    return match (step, reason) {
        (_, Some("mount-table-unreadable")) => {
            "run the probe from a process that can read `/proc/self/mountinfo`, or write `startProbe.checkout` naming the checkout path"
        }
        ("checkout-root", Some("several-mounted-checkouts")) => {
            "leave one mounted instance of the checkout dataset and run the probe again, or write `startProbe.checkout` naming the checkout path"
        }
        ("read-source-name", Some("no-mounted-checkout")) => {
            "write `startProbe.dataset` naming the probe dataset, or mount the checkout dataset so the route can find the pool"
        }
        ("checkout-root", Some("no-mounted-checkout")) => {
            "mount the checkout dataset `monochromatic-git-checkout`, or write `startProbe.checkout` naming the checkout path"
        }
        _ => "load the pool's key and mount the checkout",
    };
}

impl ProbeRefusal {
    /// The refusal in words,
    /// naming the file,
    /// the verdict and every way forward.
    pub fn message(&self) -> String {
        let cause: String = match self {
            ProbeRefusal::BootId {
                reason,
            } => format!("this boot's identifier could not be read from {BOOT_ID_PATH} ({reason})"),
            ProbeRefusal::Missing {
                path,
            } => format!(
                "the start probe's record {path:?} is not there, and a boot whose probe never wrote one attaches nothing"
            ),
            ProbeRefusal::Unreadable {
                path,
                reason,
            } => format!("the start probe's record {path:?} could not be read ({reason})"),
            ProbeRefusal::AnotherBoot {
                path,
                named,
                boot,
            } => format!(
                "the start probe's record {path:?} names the boot {} and this boot is {boot}, so the record is another boot's",
                named.as_deref().unwrap_or("no boot at all")
            ),
            ProbeRefusal::TimedOut {
                path,
                in_flight,
                last_finished,
            } => {
                let progress: String = match in_flight.as_ref() {
                    Some(step) => format!("the step in progress was `{step}`"),
                    None => String::from("no step in progress was recorded"),
                };
                let completed: String = match last_finished.as_ref() {
                    Some(step) => format!("the last completed step was `{step}`"),
                    None => String::from("no completed step was recorded"),
                };
                format!(
                    "the start probe's record {path:?} carries the verdict `timed-out`. At the deadline {progress} and {completed}. The managed route is blocked for this boot"
                )
            }
            ProbeRefusal::Blocked {
                path,
                verdict,
                step,
                reason,
            } => {
                let named: String = match (step.is_empty(), reason) {
                    (true, _) => String::from("names no step"),
                    (false, Some(explanation)) => {
                        format!(
                            "says the step `{step}` did not run, with the reason `{explanation}`"
                        )
                    }
                    (false, None) => format!("names the step `{step}`"),
                };
                format!(
                    "the start probe's record {path:?} carries the verdict `{verdict}` and {named}, so the managed route is blocked for this boot"
                )
            }
            ProbeRefusal::Running {
                reason,
            } => format!(
                "this machine's own kernel release or boot identity could not be read ({reason}), so no probe record can be judged current"
            ),
            ProbeRefusal::NotARecord {
                path,
                said,
            } => format!("the start probe's record {path:?} is no record this route reads: {said}"),
            ProbeRefusal::Stale {
                path,
                line,
                named,
                running,
            } => format!(
                "the start probe's record {path:?} names `{line} {named}` and this machine reports `{line} {running}`, so the record is stale: it judged another kernel, module or boot"
            ),
            ProbeRefusal::PoolNotReady {
                pool,
                state,
            } => format!(
                "the pool `{pool}` is `{}` and only a ready pool admits an attach",
                state.word()
            ),
            ProbeRefusal::CheckoutNotReady {
                checkout,
                state,
                said,
            } => format!(
                "the checkout {} is `{}` and only a ready checkout admits an attach: {said}",
                checkout.display(),
                state.word()
            ),
            ProbeRefusal::TheCoveredEntryIs {
                sentence,
            } => sentence.clone(),
            ProbeRefusal::TheAccountHoldingTheCheckout {
                checkout,
                reason,
            } => format!(
                "the account the checkout's covered entry must belong to could not be read from the folder holding {} ({reason}), so whether the entry is protected is unknown",
                checkout.display()
            ),
        };
        // An unsuccessful checkout walk already gives the remedy for that checkout.
        // Keep the probe and key advice for failures before the checkout check.
        let (separator, tail): (&str, String) = match self {
            ProbeRefusal::TheCoveredEntryIs {
                ..
            } => (
                " ",
                String::from(
                    "The sweep read no clone's mount intent, so nothing was enumerated, attached, unmounted or recorded, and every clone's mount intent stands untouched; the sweep runs again on a ZED event, the checkout provider's post-key-load hook, or a caller's sweep nudge.",
                ),
            ),
            ProbeRefusal::CheckoutNotReady {
                ..
            }
            | ProbeRefusal::TheAccountHoldingTheCheckout {
                ..
            } => (
                if cause.ends_with('.') { " " } else { ". " },
                String::from(
                    "Nothing was enumerated, attached, unmounted or recorded, and every clone's mount intent stands untouched; the sweep runs again on a ZED event, the checkout provider's post-key-load hook, or a caller's sweep nudge.",
                ),
            ),
            ProbeRefusal::Blocked {
                step,
                reason,
                ..
            } => (
                ". ",
                format!(
                    "Nothing was enumerated, attached, unmounted or recorded, and every clone's mount intent stands untouched. Ways forward: run `monochromatic-git-policy-cli zfs-root start-probe` as root and read the record it writes, {}, or read {READINESS_DIRECTORY} and the handler's journal; the sweep runs again on a ZED event, the checkout provider's post-key-load hook, or a caller's sweep nudge.",
                    blocked_remedy(step, *reason)
                ),
            ),
            _ => (
                ". ",
                format!(
                    "Nothing was enumerated, attached, unmounted or recorded, and every clone's mount intent stands untouched. Ways forward: run `monochromatic-git-policy-cli zfs-root start-probe` as root and read the record it writes, load the pool's key and mount the checkout, or read {READINESS_DIRECTORY} and the handler's journal; the sweep runs again on a ZED event, the checkout provider's post-key-load hook, or a caller's sweep nudge."
                ),
            ),
        };
        return format!("{cause}{separator}{tail}");
    }
}
