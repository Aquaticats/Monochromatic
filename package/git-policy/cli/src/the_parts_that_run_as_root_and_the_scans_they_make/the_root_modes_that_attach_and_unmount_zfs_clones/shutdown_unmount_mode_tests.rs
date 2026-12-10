//! What:
//!  Controls of the shutdown mode:
//!  a pass that answers lines is the mode's whole answer,
//!  a pass that refuses is the mode's whole refusal,
//!  and a boot whose readiness record is not there unmounts nothing and says
//!  so.
//!  One control runs the same body under a mask of 022 and of 002,
//!  because the fixture writes the configuration's mode itself.
//!  A fixture that left it to the shell is refused under the second.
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
/// The writer every fixture of this crate hands its configuration to,
/// so the mode comes from the fixture rather than from the shell's mask.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::a_fixture_configuration_only_this_account_may_write::write_a_fixture_configuration_only_this_account_may_write;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::per_slot_root_claim::SlotClaimDirectory;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_readiness_file::ReadinessFile;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::ShutdownUnmountPlaces;
/// The permission bits of a file's own record,
/// which `mode` reads and `Permissions::permissions` hands back.
use std::os::unix::fs::PermissionsExt;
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
///  claim and configuration files beside it,
///  where the configuration is written with the mode the reader requires,
///  and not with the one the shell's mask gives.
/// Why:
///  The mode's release path reads the installed places,
///  and every place it reads here is a fixture's,
///  so a control reads no `/run`,
///  writes no readiness record of this machine
///  and opens no store or device of it.
fn fixture_places(name: &str) -> ShutdownUnmountPlaces {
    let root: PathBuf = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture(
        format!("shutdown-unmount-mode-{name}").as_str(),
    );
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
    write_a_fixture_configuration_only_this_account_may_write(
        places.configuration.as_path(),
        format!(
            "{{ \"cloneMounts\": {{ \"parent\": \"{CONTAINER}\", \"checkout\": \"{}\", \"checkoutDataset\": \"{CHECKOUT_DATASET}\" }} }}\n",
            checkout.display()
        )
        .as_str(),
    );
    return places;
}

/// What:
///  One fixture's configuration carried the mode the reader requires,
///  and the live pass read it and answered its summary line.
/// Why:
///  A fixture that leaves the mode to the shell writes 0664 under a mask of 002,
///  and the reader refuses that,
///  so the pass answers a refusal where the control meant to read a summary:
///  the control fails in the reader's own words,
///  naming the mode,
///  rather than in a claim of its own.
/// Gotcha:
///  This body runs in a child of this test binary under the mask its caller chose,
///  so everything it needs is made inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const places = fixturePlaces(name);
/// const answer = runOver(places, TheLivePass);          // throws the reader's refusal at 002
/// expect(modeOf(places.configuration) & 0o022).toBe(0); // no write bit for another account
/// expect(answer).toStartWith(`shutdown-unmount in boot ${BOOT}: `);
/// ```
fn the_fixture_configuration_a_pass_reads(name: &str) {
    let places: ShutdownUnmountPlaces = fixture_places(name);
    // What: `run_over` hands these places to the live pass, which reads the configuration through
    //  `read_file_only_root_may_write` before it looks at the readiness record.
    // Why: the refusal a fixture's own mode causes is this control's subject, so it is asserted before the mode
    //  itself and the reader's `${mode:04o}` reaches the log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let answer: string;
    // try { answer = runOver(places, TheLivePass); }
    // catch (refusal) { throw new Error(`the live pass refused it: ${refusal}`); }
    // ```
    let answer: String = match run_over(&places, &TheLivePass) {
        Ok(answer) => answer,
        Err(refusal) => panic!(
            "the live pass reads the configuration this fixture wrote, and it refused it: {refusal}"
        ),
    };
    // What: `metadata` is the file's own record, `permissions` the `Permissions` value it holds, and `mode` the
    //  permission bits inside it, which `& 0o7777` keeps to the twelve bits a person sets.
    // Why: the reader refuses a group or other write bit, so the control states the fixture's own mode rather than
    //  the mask its shell happened to carry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bits = statSync(places.configuration).mode & 0o7777;
    // ```
    let bits: u32 = std::fs::metadata(places.configuration.as_path())
        .expect("the fixture configuration is there")
        .permissions()
        .mode()
        & 0o7777;
    assert_eq!(
        bits & 0o022,
        0,
        "the fixture configuration carries no write bit for another account, and its mode is {bits:04o}"
    );
    // What: `starts_with` answers whether the pass's first line is its summary, which opens with the boot's own
    //  name, and the mask a control ran under changes nothing about it.
    // Why: a pass that answered a refusal of any other kind would be a control that proved nothing about the mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(answer.startsWith(`shutdown-unmount in boot ${BOOT}: `)).toBe(true);
    // ```
    assert!(
        answer.starts_with(format!("shutdown-unmount in boot {BOOT}: ").as_str()),
        "the pass answers its summary line for this boot, and this one is {answer}"
    );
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
    write_a_fixture_configuration_only_this_account_may_write(
        places.configuration.as_path(),
        "{ \"cloneMounts\": ",
    );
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

/// What:
///  A fixture's configuration written under the usual mask of 022 is read by the pass.
/// Why:
///  This is the arm a runner's own shell gives,
///  and it is the mask every other control of this file has run under.
#[test]
fn a_fixture_configuration_under_the_usual_mask_is_read_by_the_pass() {
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::umask_child_test_support::run_the_body_under_umask(
        module_path!(),
        "a_fixture_configuration_under_the_usual_mask_is_read_by_the_pass",
        0o022,
        || {
            the_fixture_configuration_a_pass_reads("usual-mask");
        },
    );
}

/// What:
///  The same fixture under a mask of 002 is read by the pass as well,
///  because the fixture writes the configuration's mode itself.
/// Why:
///  A fresh shell on a rented machine carries 002,
///  so a fixture whose mode came from the mask would make this control red with nothing planted,
///  and it fails the mode's own term rather than the fault it was written for
///  (`package/git-policy/cli/doc/the-zfs-routes-fourteen-controls-each-shown-red-once-and-doctors-two-arms-pinned.md`).
#[test]
fn a_fixture_configuration_under_a_group_write_mask_is_read_by_the_pass() {
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::umask_child_test_support::run_the_body_under_umask(
        module_path!(),
        "a_fixture_configuration_under_a_group_write_mask_is_read_by_the_pass",
        0o002,
        || {
            the_fixture_configuration_a_pass_reads("group-write-mask");
        },
    );
}
