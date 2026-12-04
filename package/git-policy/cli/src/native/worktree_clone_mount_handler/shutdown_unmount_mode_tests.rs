//! What:
//!  Controls of the shutdown mode:
//!  a pass that answers lines is the mode's whole answer,
//!  a pass that refuses is the mode's whole refusal,
//!  and a boot whose readiness record is not there unmounts nothing and says
//!  so.
//! Why:
//!  The mode's whole work is the pass built beside it in `crate::worktree_clone_shutdown_unmount_pass`,
//!  so what a control of this file proves is that the mode reaches that pass,
//!  adds no sentence of its own,
//!  and hands the pass the places it is given
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 19,
//!  whose `ExecStopPost` runs `zfs-root shutdown-unmount`).
//!  The pass's own controls decide what it does with a mount;
//!  these hand in fixture places and a pass a control states,
//!  so nothing here reads or writes `/run`,
//!  `/etc`,
//!  `/dev/zfs` or a mount
//!  (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
//!  "Nothing a test changes may be process-wide").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(runOver(fixturePlaces, statedPass)).toBe(statedLines.join('\n'));
//! ```

use super::{
    TheLivePass,
    ThePassThatUnmounts,
    run_over,
};
use crate::worktree_clone_mount_handler::per_slot_root_claim::SlotClaimDirectory;
use crate::worktree_clone_mount_protocol::clone_mount_readiness_file::ReadinessFile;
use crate::worktree_clone_shutdown_unmount_pass::ShutdownUnmountPlaces;
use std::path::PathBuf;

/// The boot every control runs in.
///
/// This value is made up:
/// the pass reads a boot identifier the kernel writes,
/// and these controls need only a name that is not empty,
/// so no identifier of any machine stands here.
const BOOT: &str = "the-boot-this-control-states";

/// The container every control's configuration names.
const CONTAINER: &str = "zpcachyos/nosnap/git-worktree-clones";

/// The checkout dataset every control's configuration names.
const CHECKOUT_DATASET: &str = "zpcachyos/nosnap/git-worktree-checkout";

/// The two lines a control states as a pass's answer.
///
/// These are stand-ins that claim nothing about a real pass:
/// the shape is `shutdown_unmount_answer::PassOutcome::lines`'s,
/// a summary line and then one per mount,
/// and the pass's own controls decide the words of both.
const STATED_LINES: &[&str] = &[
    "shutdown-unmount in boot the-boot-this-control-states: this boot had published no readiness record; 0 mount(s) of this boot's clone container stood at a slot, 0 unmounted, 0 held, 0 left, and no durable intent was changed",
    "shutdown-unmount: unmounted slot `one` at /fixture/checkout/.claude/worktrees/one of `zpcachyos/nosnap/git-worktree-clones/one`, which was mount 41",
];

/// The refusal a control states as a pass's answer.
///
/// This is a stand-in that claims nothing about a real pass:
/// the pass reaches this shape when this boot's readiness record cannot be withdrawn,
/// and its own controls decide the words.
const STATED_REFUSAL: &str = "this boot's readiness record could not be withdrawn, so nothing was unmounted and no durable intent was changed";

/// This account's own number.
fn this_uid() -> u32 {
    // SAFETY: `getuid` takes no argument and changes nothing.
    return unsafe { libc::getuid() };
}

/// What:
///  The places one control hands the mode:
///  a checkout inside the control's own fixture,
///  this boot's identifier,
///  and the record,
///  claim and configuration files beside it.
/// Why:
///  The mode's release path reads the installed places,
///  and every place it reads here is a fixture's,
///  so a control reads no `/run`,
///  writes no readiness record of this machine
///  and opens no store or device of it.
fn fixture_places(name: &str) -> ShutdownUnmountPlaces {
    let root: PathBuf =
        crate::test_support::fixture(format!("shutdown-unmount-mode-{name}").as_str());
    let checkout: PathBuf = root.join("checkout");
    std::fs::create_dir_all(checkout.as_path()).expect("the fixture checkout is made");
    let places: ShutdownUnmountPlaces = ShutdownUnmountPlaces {
        readiness: ReadinessFile::at(root.join("readiness"), this_uid()),
        configuration: root.join("git-worktree-clone-mounts.jsonc"),
        claims: SlotClaimDirectory::at(root.join("claims"), this_uid()),
        store: root.join("store"),
        boot_identity: root.join("boot_id"),
        proc_root: root.join("proc"),
        self_task: root.join("proc").join("self"),
    };
    std::fs::write(places.boot_identity.as_path(), format!("{BOOT}\n"))
        .expect("the fixture boot identifier is written");
    std::fs::write(
        places.configuration.as_path(),
        format!(
            "{{ \"cloneMounts\": {{ \"parent\": \"{CONTAINER}\", \"checkout\": \"{}\", \"checkoutDataset\": \"{CHECKOUT_DATASET}\" }} }}\n",
            checkout.display()
        ),
    )
    .expect("the fixture configuration is written");
    return places;
}

/// A pass a control states:
/// the lines it answers,
/// or the refusal it answers instead.
struct AStatedPass {
    /// What this pass answers.
    answer: Result<Vec<String>, String>,
}

impl ThePassThatUnmounts for AStatedPass {
    fn run(
        &self,
        _places: &ShutdownUnmountPlaces,
    ) -> Result<Vec<String>, String> {
        return match &self.answer {
            Ok(lines) => Ok(lines.clone()),
            Err(said) => Err(said.clone()),
        };
    }
}

/// A pass that answers two lines is the mode's whole answer,
/// in the order the pass gave them.
///
/// Why:
///  A shutdown journal reads this mode's answer as the pass's,
///  so a sentence of the mode's own between them would be a second voice about one pass.
#[test]
fn the_mode_answers_the_lines_the_pass_gives_it() {
    let places: ShutdownUnmountPlaces = fixture_places("report");
    let pass: AStatedPass = AStatedPass {
        answer: Ok(STATED_LINES
            .iter()
            .map(|line| return String::from(*line))
            .collect()),
    };
    let answer: String =
        run_over(&places, &pass).expect("a pass that answers lines is the mode's answer");
    assert_eq!(answer, STATED_LINES.join("\n"));
}

/// A pass that refuses is the mode's whole refusal,
/// and the mode adds no sentence of its own to it.
///
/// Why:
///  The refusal names what the pass read and what a person does next,
///  and a mode that wrapped it would bury that under a word the pass never says.
#[test]
fn the_mode_answers_the_refusal_the_pass_gives_it() {
    let places: ShutdownUnmountPlaces = fixture_places("refusal");
    let pass: AStatedPass = AStatedPass {
        answer: Err(String::from(STATED_REFUSAL)),
    };
    let refusal: String =
        run_over(&places, &pass).expect_err("a refusing pass is the mode's refusal");
    assert_eq!(refusal, STATED_REFUSAL);
}

/// What:
///  A boot that published no readiness record unmounts nothing,
///  and the mode answers the pass's own sentence for it.
/// Why:
///  `ExecStopPost` runs after a failed or interrupted start too
///  (`systemd.service(5)`),
///  so this is a shutdown of a boot whose handler published nothing;
///  the pass's own control decides the sentence,
///  and this one proves the mode carries it rather than a list of nothing.
#[test]
fn a_boot_with_no_readiness_record_unmounts_nothing_and_says_why() {
    let places: ShutdownUnmountPlaces = fixture_places("no-record");
    let answer: String = run_over(&places, &TheLivePass).expect("a boot with no record is a pass");
    assert!(
        answer.starts_with("shutdown-unmount in boot "),
        "the answer is the pass's summary line, and this one is {answer}"
    );
    assert!(
        answer.contains("published no readiness record"),
        "the summary says what was missing, and this one is {answer}"
    );
    assert!(
        answer.contains("no mount was unmounted and no durable intent was changed"),
        "and it says what that cost, and this one is {answer}"
    );
    assert!(
        !places.store.exists(),
        "a pass with nothing to unmount opened no store: {}",
        places.store.display()
    );
}

/// What:
///  A configuration the boot pass could not have used stops the pass,
///  and the mode answers that refusal rather than a report.
/// Why:
///  The stop line's answer is the pass's whole account of the shutdown,
///  so a refusal the pass made must reach the journal as a refusal:
///  the dispatch writes it on standard error and ends with the refusal status.
#[test]
fn a_configuration_that_cannot_be_used_is_the_modes_refusal() {
    let places: ShutdownUnmountPlaces = fixture_places("bad-configuration");
    std::fs::write(places.configuration.as_path(), "{ \"cloneMounts\": ")
        .expect("the broken configuration is written");
    let refusal: String =
        run_over(&places, &TheLivePass).expect_err("a broken document stops the pass");
    assert!(
        refusal.contains("no mount was unmounted and no durable intent was changed"),
        "the refusal says what it cost, and this one is {refusal}"
    );
    assert!(
        !refusal.contains("is not built yet"),
        "the mode has the pass, so nothing says a step is missing: {refusal}"
    );
}
