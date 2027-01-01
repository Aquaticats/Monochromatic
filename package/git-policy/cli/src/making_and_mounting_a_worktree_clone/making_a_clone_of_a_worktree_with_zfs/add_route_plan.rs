//! What:
//!  The names one add's route chooses before anything is mutated:
//!  the slot's record name,
//!  the add's nonce,
//!  the origin snapshot and the clone dataset,
//!  the request the add was given,
//!  and the test-only switch that ends the add
//!  after a named step for the guest arms.
//! Why:
//!  The design writes the proposed clone and snapshot names in the binding before any ZFS object exists,
//!  so a resume can find what the add made
//!  (`doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  A2 and "The binding").
//!  The request is recorded because a resumed add proves it is the same request
//!  (`T21a` of the design's tests),
//!  and it is read from the person's own words rather than guessed from what Git later did.
//!  The stop switch is the seam the guest arms kill the add at:
//!  a name from a closed list makes the add send itself `SIGKILL` at that step's boundary,
//!  which is the shape the step 8 adoption arm already uses for a killed
//!  writer (`binary_zfs_adoption_guest_tests.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const plan = planTheAdd(facts, args); // { nonce, snapshot, cloneDataset, request }
//! stops.after('clone');                // a control run dies here
//! ```

use super::add_route_gate::RouteFacts;
use super::add_route_stop_after_variable::STOP_AFTER_VARIABLE;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::Request;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::RequestForm;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
/// Import the one reading of the words after `add`.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::worktree_add_arguments::{
    AddRequest,
    read_add_request,
};
use std::ffi::{
    OsStr,
    OsString,
};
use std::os::unix::ffi::OsStrExt;
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// The word an origin snapshot's name begins with,
/// before the nonce.
pub const ORIGIN_SNAPSHOT_PREFIX: &str = "git-worktree-clone-origin-";

/// The variable naming the steps a control add holds at until a file stands,
/// separated by commas when it names more than one.
pub const HOLD_STEP_VARIABLE: &str = "CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP";

/// The variable naming the file whose appearance releases a held control add.
pub const HOLD_UNTIL_VARIABLE: &str = "CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL";

/// The variable that makes a held control add remove its release file as it leaves each hold,
/// so a control that writes on every attempt can release each attempt's hold in turn.
pub(crate) const HOLD_CONSUME_VARIABLE: &str = "CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_CONSUME";

/// The bound on one control's hold,
/// so a test that dies before releasing it ends the add rather than the suite.
pub const HOLD_BOUND: std::time::Duration = std::time::Duration::from_secs(120);

/// Every step the stop switch knows,
/// in the add's order.
///
/// Why:
///  A closed list refuses a typo instead of running a kill arm that silently killed nothing,
///  which the plan's guest arms would report as a pass.
pub const STOP_STEPS: &[&str] = &[
    "claim",
    "binding",
    "slot",
    "slot-identity",
    "git-add",
    "registered",
    "snapshot",
    "snapshot-taken",
    "origin-inventory",
    "clone-made",
    "origin-snapshot-mount-request",
    "origin-snapshot-mounted",
    "capture-half-written",
    "clone",
    "clone-inventory",
    "way-back-clone-destroyed",
    "way-back-clone-forgotten",
    "way-back-snapshot-destroyed",
    "way-back-snapshot-forgotten",
    "retry-clone-forgotten",
    "leaving-clone-settling",
    "leaving-clone-set-aside",
    "leaving-clone-checked-out",
    "fallback-before-checkout",
    "fallback-checked-out",
    "mount-intent",
    "mount",
    "proof",
    "leave-outs",
    "index",
    "restore",
    "trash-entry",
    "publish",
    "exchange",
    "capture-removed",
    "filled",
];

/// What:
///  The names and request one add chose before its first ZFS write.
/// Why:
///  The binding's first write records all of them,
///  and every later step reads them from there instead of choosing again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AddNames = { nonce: RequestNonce; originSnapshot: string; cloneDataset: string; request: Request };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AddNames {
    /// The random number the lock's sentence and the record's names are recomputed from.
    pub nonce: RequestNonce,
    /// The origin snapshot's whole name,
    /// `dataset@git-worktree-clone-origin-<nonce>`.
    pub origin_snapshot: String,
    /// The clone's dataset name.
    pub clone_dataset: String,
    /// How the person asked for the worktree.
    pub request: Request,
}

/// What:
///  The names one add chooses,
///  from the facts its gate proved and the words the person typed.
/// Why:
///  Nothing here mutates or reads the pool,
///  so a control covers every request form and both name forms on any machine.
///
/// # Errors
/// The random source failed,
/// or the person's words are not a form the add's plan read.
pub fn name_the_add(
    facts: &RouteFacts,
    plan: &AddPlan,
    arguments: &[OsString],
) -> Result<AddNames, String> {
    let nonce: RequestNonce = match RequestNonce::fresh() {
        Ok(nonce) => nonce,
        Err(refusal) => {
            return Err(format!(
                "the add cannot take a random number for its lock and records ({refusal:?}), so nothing was changed"
            ));
        }
    };
    let origin_snapshot: String = format!(
        "{}@{ORIGIN_SNAPSHOT_PREFIX}{}",
        facts.checkout_dataset,
        nonce.as_str()
    );
    let request: Request = request_of(plan, arguments)?;
    return Ok(AddNames {
        nonce,
        origin_snapshot,
        clone_dataset: facts.clone_dataset(),
        request,
    });
}

/// What:
///  How the person's words asked for the worktree,
///  in the record's three forms.
/// Why:
///  The recorded request must survive a resume unchanged,
///  so it is read from the words alone:
///  a detached add carries its commit-ish or none,
///  a named new branch carries its name,
///  and an add with neither carries the target it named or the slot's own name,
///  which is the branch Git derives from the destination.
///
/// # Errors
/// Git would refuse the words after `add`,
/// as for a `-b` or `-B` with no value.
pub fn request_of(
    plan: &AddPlan,
    arguments: &[OsString],
) -> Result<Request, String> {
    // What: `arguments.get(plan.insert_at..)` is the words after `add`, or nothing when the index is outside the list.
    // Why: the plan's insertion point is where those words begin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const region = args.slice(plan.insertAt);
    // ```
    let region: &[OsString] = arguments.get(plan.insert_at..).unwrap_or_default();
    // What: `let Some(AddRequest::Create(words)) = .. else` takes the record out of the reading, or leaves with an error.
    // Why: the same reading serves the plan, so `--det`, `-fd` and `--no-detach` mean here what they meant there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (read === 'help' || !read) throw new Error('...');
    // ```
    let Some(AddRequest::Create(words)) = read_add_request(region) else {
        return Err(String::from(
            "the add's words cannot be read (a `-b` or `-B` that names no branch is one way), so its request cannot be recorded",
        ));
    };
    let detached: bool = words.detach;
    let new_branch: Option<Vec<u8>> = words.new_branch.map(<[u8]>::to_vec);
    if detached {
        return Ok(match plan.target.as_deref() {
            Some(target) => Request::with_argument(RequestForm::Detach, target.as_bytes()),
            None => Request::detached(),
        });
    }
    if let Some(branch) = new_branch {
        return Ok(Request::with_argument(
            RequestForm::Branch,
            branch.as_slice(),
        ));
    }
    return Ok(match plan.target.as_deref() {
        Some(target) => Request::with_argument(RequestForm::Commit, target.as_bytes()),
        None => Request::with_argument(
            RequestForm::Branch,
            OsStr::new(plan.destination.file_name().unwrap_or_default()).as_bytes(),
        ),
    });
}

/// What:
///  The step names a control add stops after,
///  read once.
/// Why:
///  A release build reads the variable too and finds nothing,
///  so the switch is one optional word and never a mode a shipped add enters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Stops = { after?: string };
/// ```
/// Whether one service process has already used the hold switches of the command that started it.
/// Why:
///  A service inherits its environment from the command that woke it,
///  and those switches belong to that command's own ask,
///  not to every later ask another command makes.
static SERVICE_USED_ITS_HOLD_SWITCHES: AtomicBool = AtomicBool::new(false);

/// The hold switches this process's environment arms,
/// and names no stop step.
/// Why:
///  A service try reads only the hold switches a control armed,
///  and never a stop step a control armed on an add command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdSwitchesFromEnvironment(): Stops;
/// ```
fn hold_switches_from_environment() -> Stops {
    // The hold switches a control of the add arms, which a release build never reads.
    let hold_step: Option<String> = match crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::value(HOLD_STEP_VARIABLE) {
        Some(value) => value.into_string().ok(),
        None => None,
    };
    let hold_until: Option<std::path::PathBuf> =
        crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::value(HOLD_UNTIL_VARIABLE)
            .map(std::path::PathBuf::from);
    let hold_consume: bool =
        crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::value(HOLD_CONSUME_VARIABLE)
            .is_some();
    return Stops {
        step: None,
        hold_step,
        hold_until,
        hold_consume,
    };
}

/// What:
///  The switches one service try uses,
///  with the hold switches given to the first try only.
/// Why:
///  A control hold belongs to the ask of the command that started the service;
///  a later ask of another command must not be held by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const used = aServiceUsesItsHoldSwitchesOnce(consumed, switches);
/// ```
fn a_service_uses_its_hold_switches_once(
    consumed: &AtomicBool,
    switches: Stops,
) -> Stops {
    if consumed.swap(true, Ordering::SeqCst) {
        return Stops::none();
    }
    return switches;
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Stops {
    /// The step whose boundary kills this run,
    /// when the variable named one.
    step: Option<String>,
    /// The step this run waits at,
    /// when a control named one.
    hold_step: Option<String>,
    /// The file whose appearance releases the wait.
    hold_until: Option<std::path::PathBuf>,
    /// Whether leaving a hold removes its release file for the next hold.
    hold_consume: bool,
}

impl Stops {
    /// The switch this process's environment sets,
    /// or no switch.
    ///
    /// # Errors
    /// The variable names a step the add does not know.
    pub fn from_environment() -> Result<Stops, String> {
        // The stop switch is read alone, so a control build that also arms a hold does not read the
        // hold switches as it stops after a step.
        if let Some(value) =
            crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::value(STOP_AFTER_VARIABLE)
        {
            let text: String = match value.into_string() {
                Ok(text) => text,
                Err(_raw) => {
                    return Err(format!("{STOP_AFTER_VARIABLE} is not text"));
                }
            };
            return Stops::named(text.as_str());
        }
        return Ok(hold_switches_from_environment());
    }

    /// What:
    ///  The switches one commit service try reads from the service's environment.
    /// Why:
    ///  A service inherits the switches of the command that started it,
    ///  and they describe that command's own held ask:
    ///  only the first try uses them,
    ///  so a stale service left by an earlier control cannot hold a later command's try.
    ///
    /// # Errors
    /// The variable names a step the add does not know.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const stops = Stops.forAServiceTry();
    /// ```
    pub(crate) fn for_a_service_try() -> Result<Stops, String> {
        let switches: Stops = hold_switches_from_environment();
        if switches.hold_step.is_none() && switches.hold_until.is_none() && !switches.hold_consume {
            return Ok(switches);
        }
        return Ok(a_service_uses_its_hold_switches_once(
            &SERVICE_USED_ITS_HOLD_SWITCHES,
            switches,
        ));
    }

    /// A switch that stops after `step`.
    ///
    /// # Errors
    /// The name is not one of the add's steps.
    pub fn named(step: &str) -> Result<Stops, String> {
        if !STOP_STEPS.contains(&step) {
            return Err(format!(
                "{STOP_AFTER_VARIABLE} names `{step}`, and the add's steps are {}",
                STOP_STEPS.join(", ")
            ));
        }
        return Ok(Stops {
            step: Some(String::from(step)),
            hold_step: None,
            hold_until: None,
            hold_consume: false,
        });
    }

    /// No switch at all.
    pub fn none() -> Stops {
        return Stops {
            step: None,
            hold_step: None,
            hold_until: None,
            hold_consume: false,
        };
    }

    /// What:
    ///  Hold one step of a control add until `until` stands.
    /// Why:
    ///  A control inside the process arms the hold without changing the process environment,
    ///  and the add waits at that step until the control releases it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const stops = Stops.holding('restore', releasePath);
    /// ```
    #[cfg(test)]
    pub(crate) fn holding(
        step: &str,
        until: &std::path::Path,
    ) -> Stops {
        return Stops {
            step: None,
            hold_step: Some(String::from(step)),
            hold_until: Some(until.to_path_buf()),
            hold_consume: false,
        };
    }

    /// What:
    ///  Wait at `step` until the control's release file stands,
    ///  when a control named this step.
    /// Why:
    ///  The full-pool arm has to fill the pool between the capture and the snapshot,
    ///  and the holder arm has to start a process in a mount namespace of its own
    ///  after the first mount and before the proof and its settle,
    ///  where no other state can tell it the moment arrived;
    ///  the wait is bounded so a dead test ends the add.
    ///  The pause holds the add's own thread,
    ///  which runs no task,
    ///  so no worker of the runtime waits here;
    ///  the guard's exception list names it beside the mount's wait of the same route.
    ///
    /// # Errors
    /// The bound passed with no release file,
    /// or the waiting marker cannot be written.
    pub fn hold(
        &self,
        step: &str,
    ) -> Result<(), String> {
        let mut named: bool = false;
        if let Some(steps) = self.hold_step.as_deref() {
            for word in steps.split(',') {
                if word == step {
                    named = true;
                    break;
                }
            }
        }
        if !named {
            return Ok(());
        }
        let Some(until) = self.hold_until.as_ref() else {
            return Ok(());
        };
        let waiting: std::path::PathBuf = until.with_extension("waiting");
        let began: String = crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso_never_the_same_twice();
        if let Err(error) =
            std::fs::write(waiting.as_path(), format!("waiting {began}\n").as_bytes())
        {
            return Err(format!(
                "the control's waiting marker {} cannot be written ({error})",
                waiting.display()
            ));
        }
        let started: std::time::Instant = std::time::Instant::now();
        while !until.exists() {
            // `?` returns the refusal at once: a try that holds here lets go when a removal asks.
            super::unfinished_add_attempt_record::give_way_if_asked()?;
            if started.elapsed() > HOLD_BOUND {
                return Err(format!(
                    "the control never released the add at `{step}` ({} did not appear), so it stopped before the step it was meant to measure",
                    until.display()
                ));
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        if self.hold_consume {
            let _removed: std::io::Result<()> = std::fs::remove_file(until.as_path());
        }
        return Ok(());
    }

    /// End this process by `SIGKILL` when the switch names `step`,
    /// exactly as a kill from outside would.
    pub fn after(
        &self,
        step: &str,
    ) {
        if self.step.as_deref() != Some(step) {
            return;
        }
        // SAFETY: the call sends this process a signal and touches nothing else.
        unsafe { libc::raise(libc::SIGKILL) };
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_route_plan_tests.rs"]
mod tests;
