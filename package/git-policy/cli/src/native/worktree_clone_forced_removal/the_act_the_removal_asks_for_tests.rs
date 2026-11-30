//! What:
//!  The control of the act's own caller that its own module can hold:
//!  a scan that could not read every namespace it meant to refuses the act
//!  before any signal.
//! Why:
//!  A namespace whose mounts are unknown is a state force has nothing to pass,
//!  so the act refuses it rather than ending what it happened to see,
//!  and the refusal says nothing was ended.
//!  No child is started here:
//!  the refusal is made before the weighing reads anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const made = TheForcedArmThisBuildHas.beforeTheRemovalActs({ ..., blind: ['table-unreadable in mnt:[1]'] });
//! expect(made.kind).toBe('refused');
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::{
    TheActToMake,
    TheHoldersAForceEnds,
    ThePlanToReread,
    TheRestOfTheAct,
    TheRestOfTheRemoval,
    WhereTheActWasMade,
};
use crate::test_support::fixture;
use crate::worktree_clone_forced_removal::the_holders_a_force_ends::TheForcedArmThisBuildHas;
use std::path::{
    Path,
    PathBuf,
};

/// The slot and dataset every control's sentence names.
const SLOT: &str = "fix-flaky-test";
const DATASET: &str = "tank/wt/fix-flaky-test";

/// A GUID a control states, which names no machine's clone.
const A_GUID: u64 = 18446744073709551615;

/// The rest of a removal a control states, which finishes without acting.
pub struct ARestThatFinishes;

impl TheRestOfTheRemoval for ARestThatFinishes {
    fn make_the_rest(&self) -> TheRestOfTheAct {
        return TheRestOfTheAct::Done;
    }
}

/// One rest a control hands the act.
static A_REST: ARestThatFinishes = ARestThatFinishes;

/// A reader that proves a plan a control planted.
fn a_plan_that_stands(_place: &ThePlanToReread<'_>) -> Result<(), String> {
    return Ok(());
}

/// The act a control asks, over a fixture folder.
fn the_act_to_make<'a>(
    common: &'a Path,
    blind: &'a [String],
) -> TheActToMake<'a> {
    return TheActToMake {
        slot: SLOT,
        dataset: DATASET,
        common_dir: common,
        dataset_guid: A_GUID,
        plan_path: common.join("a-plan"),
        holders: &[],
        blind,
        reread: &a_plan_that_stands,
        rest: &A_REST,
        records_root: Path::new("/proc"),
    };
}

/// What:
///  A scan that could not read a namespace it meant to refuses the act.
/// Why:
///  The act does not know what stands,
///  so force has nothing to pass and nothing may be ended.
#[test]
fn a_blind_read_refuses_the_act_before_any_signal() {
    let common: PathBuf = fixture("the-act-blind-read");
    let blind: Vec<String> = vec![String::from(
        "table-unreadable in mnt:[4026532001] through /proc/11/task/11: Permission denied",
    )];
    let made: WhereTheActWasMade = TheForcedArmThisBuildHas
        .before_the_removal_acts(&the_act_to_make(common.as_path(), blind.as_slice()));
    let WhereTheActWasMade::Refused {
        said,
    } = made
    else {
        panic!("a blind read refuses the act, not {made:?}");
    };
    for part in [
        "could not read every namespace it meant to",
        "table-unreadable in mnt:[4026532001]",
        "nothing was ended",
    ] {
        assert!(said.contains(part), "the sentence says {part}: {said}");
    }
}
