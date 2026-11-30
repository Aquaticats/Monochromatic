//! What:
//!  The controls of the one line a command prints when its removal went on in a child:
//!  what the child is,
//!  what this command had already changed,
//!  and the status it ends with.
//! Why:
//!  A person reads this line instead of a removal's report,
//!  and a line that said the command changed nothing was false of a slot whose clone was already
//!  unmounted and whose plan already stood
//!  (the alpha.58 read's Finding 10).
//!  The line is built from values alone,
//!  so no child,
//!  no removal and no plan is started here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = theLineNamingAChild(request, child, receipt);
//! expect(said).toContain('had already unmounted the clone');
//! ```

use super::the_line_naming_a_child;
use crate::foundation::the_holders_a_forced_removal_hands_over::TheClaimTheChildTakesOver;
use crate::foundation::the_holders_a_forced_removal_hands_over::TheForcedActsTrace;
use crate::foundation::the_holders_a_forced_removal_hands_over::{
    ThePlanToReread,
    TheRestOfTheAct,
    TheRestOfTheRemoval,
};
use crate::worktree_clone_forced_removal::the_acts_shapes_and_endings::TheActTheArmMakes;
use crate::worktree_clone_forced_removal::the_line_the_child_says_its_session_in::TheDetachedChild;
use std::path::{
    Path,
    PathBuf,
};

/// The slot the line names.
const SLOT: &str = "fix-flaky-test";
/// The clone the line names.
const DATASET: &str = "tank/wt/fix-flaky-test";

/// A rest of a removal a control states,
/// which finishes without acting.
struct ARestThatFinishes;

impl TheRestOfTheRemoval for ARestThatFinishes {
    fn make_the_rest(&self) -> TheRestOfTheAct {
        return TheRestOfTheAct::Done;
    }
}

/// One rest a control hands the line.
static A_REST: ARestThatFinishes = ARestThatFinishes;

/// A reader of the plan the line's child would reread,
/// which no control of this module reaches.
fn a_plan_that_stands(_place: &ThePlanToReread<'_>) -> Result<(), String> {
    return Ok(());
}

/// What:
///  A namespace read a control states,
///  which the controls of this file never ask.
/// Why:
///  The lines of this module are made from holders a control built itself,
///  so no read of a namespace happens here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namespaces = { processes: [], holds: [], cgroupLine: '', locked: false };
/// ```
struct ANamespaceReadThisModuleNeverAsks;

impl crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::AHolderNamespacesTasks
    for ANamespaceReadThisModuleNeverAsks
{
    fn the_processes_of(
        &self,
        _namespace: &str,
    ) -> Result<Vec<std::path::PathBuf>, String> {
        return Err(String::from("this file's controls never weigh a holder"));
    }

    fn why_this_task_holds(
        &self,
        _task: &Path,
        _mount_points: &[std::path::PathBuf],
    ) -> crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::TaskHolds {
        return crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::TaskHolds::DoesNotHold;
    }

    fn the_namespace_of(
        &self,
        _task: &Path,
    ) -> Result<String, String> {
        return Err(String::from("this file's controls never weigh a holder"));
    }

    fn the_control_group_line_of(
        &self,
        _task: &Path,
    ) -> Result<String, String> {
        return Err(String::from("this file's controls never weigh a holder"));
    }

    fn is_locked(
        &self,
        _task: &Path,
    ) -> bool {
        return false;
    }
}

/// One read a control hands the act.
static A_NAMESPACE_READ_THIS_MODULE_NEVER_ASKS: ANamespaceReadThisModuleNeverAsks =
    ANamespaceReadThisModuleNeverAsks;

/// The act one line is made for,
/// over the slot and the clone this module states.
fn the_act() -> TheActTheArmMakes<'static> {
    return TheActTheArmMakes {
        slot: SLOT,
        dataset: DATASET,
        common_dir: Path::new("/repo/.git"),
        dataset_guid: 7,
        holders: &[],
        blind: &[],
        namespaces: &A_NAMESPACE_READ_THIS_MODULE_NEVER_ASKS,
        reread: &a_plan_that_stands,
        rest: &A_REST,
        records_root: Path::new("/proc"),
        detached: false,
        claim: TheClaimTheChildTakesOver {
            file: PathBuf::from(
                "/repo/.git/monochromatic-git-policy-cli/worktree-clones/v1/a-slot.claim.1",
            ),
            prefix: std::ffi::OsString::from("a-slot.claim"),
        },
        trace: TheForcedActsTrace {
            receipt: Path::new(
                "/repo/.git/monochromatic-git-policy-cli/worktree-clones/v1/forced-acts/7.forced-act-receipt",
            ),
            lines: Path::new(
                "/repo/.git/monochromatic-git-policy-cli/worktree-clones/v1/forced-acts/7.forced-act-lines",
            ),
            nonce: "00112233445566778899aabbccddeeff",
        },
    };
}

/// The child one line names.
fn the_child() -> TheDetachedChild {
    return TheDetachedChild {
        number: 4242,
        session: 4242,
        group: 4242,
        directory: PathBuf::from("/"),
    };
}

/// What:
///  The line says what this command already changed,
///  what the child does,
///  and the status the command ends with.
/// Why:
///  A stranger reading it has to know that the clone is already unmounted and the plan already stands,
///  because "changed nothing else" was false of that slot and named no record to read next.
#[test]
fn the_line_says_what_this_command_already_did_and_where_the_act_goes_on() {
    let receipt: PathBuf = PathBuf::from("/run/git-worktree-clone-mount-results/0000000000000007");
    let act: TheActTheArmMakes<'_> = the_act();
    let said: String = the_line_naming_a_child(&act, &the_child(), receipt.as_path());
    for expected in [
        "went on in a child of its own session",
        "process 4242",
        "had already unmounted the clone from its slot and written the destruction plan",
        "that plan stands",
        "files its own answer in the receipts folder at /run/git-worktree-clone-mount-results/0000000000000007",
        "ends here with status 0",
        "`git worktree remove fix-flaky-test` adopts the plan",
    ] {
        assert!(
            said.contains(expected),
            "the line says {expected:?}: {said}"
        );
    }
    assert!(
        !said.contains("changed nothing else"),
        "the line claims nothing else was changed, which is false of a slot whose clone was already \
         unmounted: {said}"
    );
}

/// What:
///  The line names the slot and the clone a person typed about,
///  and not another removal's.
/// Why:
///  One line is made per removal,
///  and a line naming another slot would send a person to a folder this command never touched.
#[test]
fn the_line_names_the_slot_and_the_clone_it_was_made_for() {
    let receipt: PathBuf = PathBuf::from("/run/git-worktree-clone-mount-results/0000000000000007");
    let act: TheActTheArmMakes<'_> = the_act();
    let said: String = the_line_naming_a_child(&act, &the_child(), receipt.as_path());
    assert!(said.contains(SLOT), "the line names the slot: {said}");
    assert!(said.contains(DATASET), "the line names the clone: {said}");
}
