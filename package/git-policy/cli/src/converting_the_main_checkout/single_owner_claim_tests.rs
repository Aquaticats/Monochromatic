//! Controls for the claim:
//! the first claim,
//! a live owner,
//! a released claim,
//! an owner that died,
//! an owner whose PID was reused,
//! several claimants at once,
//! the removal of older generations,
//! and records that are not claims.

use super::*;
use crate::converting_the_main_checkout::single_owner_claim_liveness::{
    forced_act_since_of,
    own_record_for_a_process_that_makes_a_commands_own_removal,
    own_record_of_a_forced_acts_child,
};
use crate::converting_the_main_checkout::single_owner_claim_record::ClaimPurpose;
use crate::converting_the_main_checkout::single_owner_claim_record::ClaimRecord;
use crate::converting_the_main_checkout::single_owner_claim_record::decode;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::current_birth_identity;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::ffi::OsStr;

/// The prefix the controls use.
const PREFIX_TEXT: &str = "item.owner";

/// The prefix the controls use,
/// as the claim functions take it.
fn prefix() -> &'static OsStr {
    return OsStr::new(PREFIX_TEXT);
}

/// The generation of the first claim on an item.
const FIRST: u64 = 1;

/// The birth identity of a process that never ran.
const NO_SUCH_BIRTH: &str = "linux:not-a-birth";

/// The held claim of an outcome.
fn held(outcome: Result<ClaimOutcome, MigrateError>) -> OwnerClaim {
    return match outcome.expect("no failure") {
        ClaimOutcome::Held(claim) => claim,
        ClaimOutcome::Busy(owner) => panic!("expected a held claim, found the owner {owner:?}"),
    };
}

/// The live owner of an outcome.
fn busy(outcome: Result<ClaimOutcome, MigrateError>) -> BusyOwner {
    return match outcome.expect("no failure") {
        ClaimOutcome::Busy(owner) => owner,
        ClaimOutcome::Held(claim) => panic!("expected a live owner, took {claim:?}"),
    };
}

/// The generations of the controls' item in a directory.
fn present(directory: &Path) -> Vec<u64> {
    return generations(directory, prefix()).expect("listing");
}

/// The first claim is generation one,
/// and it names this process.
#[test]
fn the_first_claim_is_generation_one() {
    let directory: PathBuf = fixture("claim-first");
    let claim: OwnerClaim = held(take_claim(directory.as_path(), prefix()));
    assert_eq!(present(directory.as_path()), vec![FIRST]);
    let text: String = std::fs::read_to_string(&claim.path).expect("claim file");
    assert!(
        text.contains(format!("pid={}\n", std::process::id()).as_str()),
        "{text}"
    );
    remove(directory.as_path());
}

/// A live owner stops the next claimant,
/// which is told the owner's process id and file,
/// creates nothing and does not wait.
#[test]
fn a_live_owner_stops_the_next_claimant() {
    let directory: PathBuf = fixture("claim-live");
    let first: OwnerClaim = held(take_claim(directory.as_path(), prefix()));
    let owner: BusyOwner = busy(take_claim(directory.as_path(), prefix()));
    assert_eq!(
        owner,
        BusyOwner {
            pid: i64::from(std::process::id()),
            path: first.path.clone(),
            forced_act_since: None
        }
    );
    assert_eq!(
        present(directory.as_path()),
        vec![FIRST],
        "the refused claimant created nothing"
    );
    remove(directory.as_path());
}

/// A released claim,
/// by `release` or by dropping,
/// is taken by the next claimant as the next generation,
/// and the older generation is removed.
#[test]
fn a_released_claim_is_replaced_by_the_next_generation() {
    let directory: PathBuf = fixture("claim-released");
    let mut first: OwnerClaim = held(take_claim(directory.as_path(), prefix()));
    first.release().expect("released");
    let second: OwnerClaim = held(take_claim(directory.as_path(), prefix()));
    assert_eq!(
        present(directory.as_path()),
        vec![FIRST + 1],
        "the older generation is gone"
    );
    drop(second);
    let third: OwnerClaim = held(take_claim(directory.as_path(), prefix()));
    assert_eq!(present(directory.as_path()), vec![FIRST + 2]);
    drop(third);
    assert_eq!(
        present(directory.as_path()),
        vec![FIRST + 2],
        "the newest generation is never removed, even when released"
    );
    remove(directory.as_path());
}

/// The path of the note beside a claim that names what the claim is for.
fn the_purpose_note_path(claim_path: &Path) -> PathBuf {
    let mut name: std::ffi::OsString = claim_path.as_os_str().to_os_string();
    name.push(".purpose");
    return PathBuf::from(name);
}

/// A note beside a claim goes with the claim:
/// it leaves when the claim is released,
/// and it leaves with an older generation the next take removes.
#[test]
fn a_note_beside_a_claim_goes_when_the_claim_is_released_or_replaced() {
    let directory: PathBuf = fixture("claim-purpose-note-goes");
    let mut first: OwnerClaim = held(take_claim(directory.as_path(), prefix()));
    let first_note: PathBuf = the_purpose_note_path(first.path.as_path());
    std::fs::write(first_note.as_path(), b"purpose note\n").expect("a note beside the claim");
    first.release().expect("released");
    assert!(
        !first_note.exists(),
        "the note goes when the claim is released"
    );
    let second: OwnerClaim = held(take_claim(directory.as_path(), prefix()));
    let second_note: PathBuf = the_purpose_note_path(second.path.as_path());
    drop(second);
    std::fs::write(second_note.as_path(), b"purpose note\n")
        .expect("a note beside the older claim");
    let third: OwnerClaim = held(take_claim(directory.as_path(), prefix()));
    assert!(
        !second_note.exists(),
        "the note goes with the older generation the take removes"
    );
    drop(third);
    remove(directory.as_path());
}

/// What:
///  A note left beside a released claim by a kill,
///  between the claim's rewrite and the note's removal,
///  is cleared by the next taker,
///  which takes the next generation.
/// Why:
///  The note names an owner that no longer holds the claim,
///  which readers already disregard,
///  and the next take removes the older generation's claim and note together.
#[test]
fn a_note_left_when_a_claim_is_released_is_removed_by_the_next_taker() {
    let directory: PathBuf = fixture("claim-note-left-after-release");
    let mut first: OwnerClaim = held(take_claim_with_purpose(
        directory.as_path(),
        prefix(),
        ClaimPurpose::Removal,
    ));
    let first_claim: PathBuf = path_of(directory.as_path(), prefix(), FIRST);
    let first_note: PathBuf = the_purpose_note_path(first_claim.as_path());
    assert!(
        first_note.exists(),
        "the take wrote the note beside its claim"
    );
    std::fs::write(first_claim.as_path(), encode(&ClaimRecord::Released))
        .expect("a released claim whose note a kill left");
    first.hand_over();
    drop(first);
    assert!(
        first_note.exists(),
        "the note a kill left between the two writes still stands"
    );
    let second: OwnerClaim = held(take_claim_with_purpose(
        directory.as_path(),
        prefix(),
        ClaimPurpose::Removal,
    ));
    assert_eq!(present(directory.as_path()), vec![FIRST + 1]);
    assert!(
        !first_note.exists(),
        "the next taker clears the released claim's note"
    );
    drop(second);
    remove(directory.as_path());
}

/// An owner that was killed leaves its claim file;
/// the next claimant sees that no process has that id and takes over.
#[test]
fn an_owner_that_died_is_replaced() {
    let directory: PathBuf = fixture("claim-died");
    plant_claim_for_tests(
        directory.as_path(),
        prefix(),
        FIRST,
        unused_pid_for_tests(),
        NO_SUCH_BIRTH,
    );
    let claim: OwnerClaim = held(take_claim(directory.as_path(), prefix()));
    assert_eq!(present(directory.as_path()), vec![FIRST + 1]);
    drop(claim);
    remove(directory.as_path());
}

/// A claim whose process id names a live process with another birth (the id was reused) is a dead owner.
#[test]
fn an_owner_whose_process_id_was_reused_is_replaced() {
    let directory: PathBuf = fixture("claim-reused");
    plant_claim_for_tests(
        directory.as_path(),
        prefix(),
        FIRST,
        i64::from(std::process::id()),
        NO_SUCH_BIRTH,
    );
    let claim: OwnerClaim = held(take_claim(directory.as_path(), prefix()));
    assert_eq!(present(directory.as_path()), vec![FIRST + 1]);
    drop(claim);
    remove(directory.as_path());
}

/// Claimants that arrive together:
/// exactly one takes the claim,
/// and every other is told that it is busy.
#[test]
fn only_one_of_many_simultaneous_claimants_holds_the_item() {
    let directory: PathBuf = fixture("claim-simultaneous");
    plant_claim_for_tests(
        directory.as_path(),
        prefix(),
        FIRST,
        unused_pid_for_tests(),
        NO_SUCH_BIRTH,
    );
    let claimants: usize = std::thread::available_parallelism().map_or(2, std::num::NonZero::get);
    // What: `Rendezvous` is a point every one of `claimants` threads must reach, and an arrival gives up after its own
    //       patience and says it did, where `std::sync::Barrier` has no bound and a serial run would hang.
    // Why: the claimants must arrive together for the claim to be contended, and a run where one never arrives has to
    //      fail this control instead of holding it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gate = new Rendezvous(claimants);
    // ```
    let gate: std::sync::Arc<monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::Rendezvous> =
        std::sync::Arc::new(monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::Rendezvous::new(
            claimants,
        ));
    let handles: Vec<std::thread::JoinHandle<Option<OwnerClaim>>> = (0..claimants)
        .map(|_index: usize| {
            let (claimant_directory, claimant_gate) =
                (directory.clone(), std::sync::Arc::clone(&gate));
            return std::thread::spawn(move || {
                assert!(
                    claimant_gate.arrive(),
                    "every claimant must arrive at the gate inside its patience"
                );
                return match take_claim(claimant_directory.as_path(), prefix()).expect("no failure")
                {
                    ClaimOutcome::Held(claim) => Some(claim),
                    ClaimOutcome::Busy(_owner) => None,
                };
            });
        })
        .collect();
    let winners: Vec<OwnerClaim> = handles
        .into_iter()
        .filter_map(|handle: std::thread::JoinHandle<Option<OwnerClaim>>| {
            return handle.join().expect("claimant");
        })
        .collect();
    assert_eq!(winners.len(), 1, "exactly one claimant holds the item");
    remove(directory.as_path());
}

/// Claims of other items and files that only resemble a claim are not read as this item's generations.
#[test]
fn only_this_items_numbered_files_are_generations() {
    let directory: PathBuf = fixture("claim-names");
    for name in [
        "item.owner",
        "item.owner.",
        "item.owner.x",
        "item.owner.1.x",
        "item.owner.-1",
        "other.owner.9",
        "xitem.owner.5",
    ] {
        std::fs::write(directory.join(name), b"unrelated").expect("file");
    }
    let claim: OwnerClaim = held(take_claim(directory.as_path(), prefix()));
    assert_eq!(present(directory.as_path()), vec![FIRST]);
    drop(claim);
    remove(directory.as_path());
}

/// A newest generation that is not a claim cannot be judged:
/// the claimant stops with the file named and changes nothing.
#[test]
fn a_file_that_is_not_a_claim_stops_the_claimant_untouched() {
    let directory: PathBuf = fixture("claim-garbage");
    std::fs::write(
        path_of(directory.as_path(), prefix(), FIRST),
        b"somebody else's text",
    )
    .expect("file");
    let message: String = take_claim(directory.as_path(), prefix())
        .expect_err("cannot be judged")
        .to_string();
    assert!(
        message.contains("is not a claim file")
            && message.contains(format!("{}.{FIRST}", PREFIX_TEXT).as_str()),
        "{message}"
    );
    assert_eq!(
        std::fs::read(path_of(directory.as_path(), prefix(), FIRST)).expect("file"),
        b"somebody else's text"
    );
    assert_eq!(present(directory.as_path()), vec![FIRST]);
    remove(directory.as_path());
}

/// Found by the audit of the names the rename changed:
/// a claim file an earlier release wrote starts with its own spelling of the first line,
/// and the files are named as before (`cli-git-convert.owner.N`),
/// so a released or dead claim of the earlier release must be replaced like any other,
/// and a live one must still stop the claimant.
/// Writing stays in the current spelling.
#[test]
fn a_claim_an_earlier_release_wrote_is_read_as_a_claim() {
    let earlier = |text: String| -> String {
        return text.replacen("monochromatic-git-policy-cli ", "cli-git ", 1);
    };
    let released: String = earlier(encode(&ClaimRecord::Released));
    assert!(
        released.starts_with("cli-git owner-claim v1\n"),
        "{released}"
    );
    assert_eq!(decode(released.as_str()), Some(ClaimRecord::Released));
    let owned: ClaimRecord = ClaimRecord::Owned {
        pid: i64::from(std::process::id()),
        birth: String::from("linux:42"),
        namespace: None,
        forced_act_since: None,
    };
    assert_eq!(decode(earlier(encode(&owned)).as_str()), Some(owned));
    assert!(
        encode(&ClaimRecord::Released).starts_with("monochromatic-git-policy-cli owner-claim v1\n"),
        "new claims are written in the current spelling"
    );
    let directory: PathBuf = fixture("claim-earlier-release");
    std::fs::write(path_of(directory.as_path(), prefix(), FIRST), released)
        .expect("an earlier release's released claim");
    let claim: OwnerClaim = held(take_claim(directory.as_path(), prefix()));
    assert_eq!(
        present(directory.as_path()),
        vec![FIRST + 1],
        "it is replaced by the next generation"
    );
    drop(claim);
    remove(directory.as_path());
}

/// A claim from a PID namespace this process is not in counts as alive while its file is young.
#[test]
fn an_owner_in_another_pid_namespace_is_alive_while_its_claim_is_young() {
    let directory: PathBuf = fixture("claim-foreign");
    let record: ClaimRecord = ClaimRecord::Owned {
        pid: unused_pid_for_tests(),
        birth: String::from(NO_SUCH_BIRTH),
        namespace: Some(String::from("pid:[not-this-namespace]")),
        forced_act_since: None,
    };
    std::fs::write(
        path_of(directory.as_path(), prefix(), FIRST),
        encode(&record),
    )
    .expect("planted claim");
    let owner: BusyOwner = busy(take_claim(directory.as_path(), prefix()));
    assert_eq!(owner.pid, unused_pid_for_tests());
    remove(directory.as_path());
}

/// The text of every kind of claim record decodes to the record,
/// and text that is not a claim decodes to nothing.
#[test]
fn the_text_of_a_claim_round_trips() {
    for record in [
        ClaimRecord::Released,
        ClaimRecord::Owned {
            pid: i64::from(std::process::id()),
            birth: String::from("linux:42"),
            namespace: None,
            forced_act_since: None,
        },
        ClaimRecord::Owned {
            pid: i64::from(std::process::id()),
            birth: String::from("linux:43"),
            namespace: Some(String::from("pid:[1]")),
            forced_act_since: None,
        },
    ] {
        assert_eq!(decode(encode(&record).as_str()), Some(record));
    }
    for text in [
        "",
        "monochromatic-git-policy-cli owner-claim v2\nreleased\n",
        "monochromatic-git-policy-cli owner-claim v1\npid=0\nbirth=x\nnamespace=-\n",
        "monochromatic-git-policy-cli owner-claim v1\npid=1\nbirth=\nnamespace=-\n",
    ] {
        assert_eq!(decode(text), None, "{text:?}");
    }
}

/// A claimant whose listing went stale,
/// because another command took a newer generation before this one published,
/// withdraws what it published and reports the live owner instead of holding the item beside it.
#[test]
fn a_claimant_with_a_stale_listing_withdraws_when_a_newer_generation_exists() {
    let directory: PathBuf = fixture("claim-stale-listing");
    let newer: u64 = FIRST + 2;
    let mut acted: bool = false;
    let outcome = take_claim_seamed(directory.as_path(), prefix(), &mut || {
        if !acted {
            acted = true;
            plant_claim_for_tests(
                directory.as_path(),
                prefix(),
                newer,
                i64::from(std::process::id()),
                current_birth_identity().expect("identity").as_str(),
            );
        }
    });
    assert_eq!(
        busy(outcome).path,
        path_of(directory.as_path(), prefix(), newer)
    );
    assert_eq!(
        present(directory.as_path()),
        vec![newer],
        "the stale claimant left nothing of its own"
    );
    remove(directory.as_path());
}

/// A claim of another PID namespace whose file time is later than this reader's clock has no age:
/// it is refused with the claim's name and the `rm` instead of reading as a live owner's for ever
/// (audit of 2026-11-09,
/// finding 2).
/// Before the fix the claim answered "a process is migrating this checkout,
/// wait for it to finish" about a process that no longer exists,
/// with no age and no `rm`.
#[test]
fn a_claim_of_another_namespace_whose_time_is_ahead_is_refused_and_named_and_nothing_changes() {
    let directory: PathBuf = fixture("claim-foreign-ahead");
    let record: ClaimRecord = ClaimRecord::Owned {
        pid: unused_pid_for_tests(),
        birth: String::from(NO_SUCH_BIRTH),
        namespace: Some(String::from("pid:[not-this-namespace]")),
        forced_act_since: None,
    };
    let claim: PathBuf = path_of(directory.as_path(), prefix(), FIRST);
    std::fs::write(&claim, encode(&record)).expect("planted claim");
    std::fs::File::options()
        .write(true)
        .open(&claim)
        .expect("open")
        .set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(7200))
        .expect("move the time ahead");
    let refused = take_claim(directory.as_path(), prefix());
    let Err(MigrateError::Journal(text)) = refused else {
        panic!(
            "a claim whose age cannot be measured is refused, not taken for a live owner's: {refused:?}"
        )
    };
    assert!(
        text.contains(claim.to_string_lossy().as_ref())
            && text.contains("pid:[not-this-namespace]")
            && text.contains(unused_pid_for_tests().to_string().as_str()),
        "{text}"
    );
    assert!(
        text.contains("later than this reader's clock")
            && text.contains("another container")
            && text.contains("rm -- ")
            && text.contains("left running"),
        "{text}"
    );
    assert_eq!(
        present(directory.as_path()),
        vec![FIRST],
        "no newer generation was made and the claim stays"
    );
    remove(directory.as_path());
}

/// A claim of another PID namespace older than the patience is neither alive nor dead (owner,
/// 2026-11-04,
/// "Refuse and name it
/// (Recommended)"):
/// taking the claim stops with an error that names the claim file,
/// the owner and its namespace,
/// its age and the `rm`,
/// and the claim is left as it was,
/// with no newer generation made.
#[test]
fn a_claim_of_another_namespace_older_than_the_patience_is_refused_and_named_and_nothing_changes() {
    let directory: PathBuf = fixture("claim-foreign-expired");
    let record: ClaimRecord = ClaimRecord::Owned {
        pid: unused_pid_for_tests(),
        birth: String::from(NO_SUCH_BIRTH),
        namespace: Some(String::from("pid:[not-this-namespace]")),
        forced_act_since: None,
    };
    let claim: PathBuf = path_of(directory.as_path(), prefix(), FIRST);
    std::fs::write(&claim, encode(&record)).expect("planted claim");
    std::fs::File::options()
        .write(true)
        .open(&claim)
        .expect("open")
        .set_modified(
            std::time::SystemTime::now()
                - crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::process_numbers_in_other_containers::FOREIGN_OWNER_PATIENCE
                - std::time::Duration::from_secs(300),
        )
        .expect("age");
    let refused = take_claim(directory.as_path(), prefix());
    let Err(MigrateError::Journal(text)) = refused else {
        panic!("an expired foreign claim is refused: {refused:?}")
    };
    assert!(
        text.contains(claim.to_string_lossy().as_ref())
            && text.contains("pid:[not-this-namespace]")
            && text.contains(unused_pid_for_tests().to_string().as_str()),
        "{text}"
    );
    assert!(
        text.contains("minutes old")
            && text.contains("another container")
            && text.contains("rm -- ")
            && text.contains("left running"),
        "{text}"
    );
    assert_eq!(
        present(directory.as_path()),
        vec![FIRST],
        "no newer generation was made and the claim stays"
    );
    remove(directory.as_path());
}

/// What:
///  Whether the claim's own writes asked the shared step to flush,
///  and which answer it gave.
/// Why:
///   A regular file reads back from the page cache whether or not its flush ran,
/// so the claim's two filesystem commits (the record and the directory that holds its name)
///  show only through the step's own count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// syncCounts.take(); const claim = takeClaim(dir); return syncCounts.take();
/// ```
fn syncs_of(
    work: impl FnOnce()
) -> crate::converting_the_main_checkout::subvolume_file_write_steps::sync_counts::SyncCounts {
    let _taken = crate::converting_the_main_checkout::subvolume_file_write_steps::sync_counts::take_sync_counts();
    work();
    return crate::converting_the_main_checkout::subvolume_file_write_steps::sync_counts::take_sync_counts();
}

/// A claim taken and given back on a thread that keeps its writes in memory makes no filesystem commit,
/// and asks the shared step for both of them.
/// The negative control below is what says the count can move.
/// The count is the whole process's,
/// so this control runs its body in a child of its own
/// and never takes another control's syncs
/// (`process_wide_state_child_test_support.rs`,
/// issue 6496).
#[test]
fn a_claim_kept_in_memory_flushes_nothing_and_asks_the_shared_step_twice() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_claim_kept_in_memory_flushes_nothing_and_asks_the_shared_step_twice",
        || {
            let directory: PathBuf = fixture("claim-kept-in-memory");
            let counts = syncs_of(|| {
                let _kept =
                    crate::converting_the_main_checkout::subvolume_file_write_steps::WritesKeptInMemory::for_this_thread();
                let mut claim: OwnerClaim = held(take_claim(directory.as_path(), prefix()));
                claim.release().expect("released");
            });
            assert_eq!(counts.made, 0, "no flush reached the kernel: {counts:?}");
            assert!(
                counts.skipped >= 4,
                "the record and the directory of the take and of the release each asked the step: {counts:?}"
            );
            remove(directory.as_path());
        },
    );
}

/// The same claim on a thread that flushes makes both commits,
/// so the count above is a measurement and not a constant.
#[test]
fn a_claim_on_a_flushing_thread_flushes_its_record_and_its_directory() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_claim_on_a_flushing_thread_flushes_its_record_and_its_directory",
        || {
            let directory: PathBuf = fixture("claim-flushing");
            let counts = syncs_of(|| {
                let mut claim: OwnerClaim = held(take_claim(directory.as_path(), prefix()));
                claim.release().expect("released");
            });
            assert!(
                counts.made >= 4,
                "the record and the directory of the take and of the release each reached the disk: {counts:?}"
            );
            assert_eq!(
                counts.skipped, 0,
                "nothing was skipped where the thread flushes: {counts:?}"
            );
            remove(directory.as_path());
        },
    );
}

/// What:
///  A purpose note a power cut left empty,
///  torn or absent,
///  lets the next taker go on,
///  and writing the note asks the shared flush step nothing.
/// Why:
///  The note is worthless after a power loss because its owner is gone,
///  so its flushes guard nothing another command needs,
///  and a reader that meets an empty or torn note treats it as no purpose and goes on.
#[test]
fn a_claim_purpose_note_kept_empty_torn_or_absent_lets_the_next_taker_go_on_without_a_flush() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_claim_purpose_note_kept_empty_torn_or_absent_lets_the_next_taker_go_on_without_a_flush",
        || {
            for (case, left_by_a_power_cut) in [
                ("absent", None),
                ("empty", Some("")),
                (
                    "torn",
                    Some("monochromatic-git-policy-cli owner-claim-purpose v1\npid="),
                ),
            ] {
                let directory: PathBuf = fixture(format!("claim-note-power-cut-{case}").as_str());
                plant_claim_for_tests(
                    directory.as_path(),
                    prefix(),
                    FIRST,
                    unused_pid_for_tests(),
                    NO_SUCH_BIRTH,
                );
                let note: PathBuf =
                    the_purpose_note_path(path_of(directory.as_path(), prefix(), FIRST).as_path());
                if let Some(text) = left_by_a_power_cut {
                    std::fs::write(note.as_path(), text).expect("the note a power cut left");
                }
                let next: OwnerClaim =
                    held(take_claim_with_purpose(directory.as_path(), prefix(), ClaimPurpose::Removal));
                assert_eq!(
                    present(directory.as_path()),
                    vec![FIRST + 1],
                    "the next taker goes on after a {case} note"
                );
                assert!(
                    !note.exists(),
                    "the next taker clears the note a power cut left ({case})"
                );
                drop(next);
                remove(directory.as_path());
            }
            let directory: PathBuf = fixture("claim-purpose-note-no-flush");
            let counts = syncs_of(|| {
                let _kept =
                    crate::converting_the_main_checkout::subvolume_file_write_steps::WritesKeptInMemory::for_this_thread();
                let mut claim: OwnerClaim = held(take_claim_with_purpose(
                    directory.as_path(),
                    prefix(),
                    ClaimPurpose::Removal,
                ));
                claim.release().expect("released");
            });
            assert_eq!(
                counts.skipped, 4,
                "the claim's own record and directory of the take and of the release are the only flush steps: {counts:?}"
            );
            remove(directory.as_path());
        },
    );
}

/// What:
///  A claim a forced removal's detached child holds says so,
///  and says when it began,
///  so a second command on the slot is told a forced act is in flight rather than that another
///  command of the wrapper is working there.
/// Why:
///  The refusal a person reads is built from this record alone,
///  and the sentence about another command's own removal sends them looking for a command that
///  has already gone (the alpha.58 read's finding 4).
#[test]
fn a_claim_a_forced_acts_child_holds_names_the_act_and_the_moment_it_began() {
    let directory: PathBuf = fixture("claim-forced-act-record");
    let moment: &str = "2026-11-30T05:41:07-05:00";
    let record: ClaimRecord =
        own_record_of_a_forced_acts_child(moment).expect("this process's own identity");
    let written: String = encode(&record);
    assert!(
        written.ends_with(&format!("\nact=forced-act\nsince={moment}\n")),
        "the record carries the act and its moment after the three owner lines: {written:?}"
    );
    assert_eq!(
        decode(written.as_str()),
        Some(record.clone()),
        "the record reads back as the one that was written"
    );
    assert_eq!(
        forced_act_since_of(&record),
        Some(moment),
        "the moment is the one the reader answers with"
    );
    // A command's own claim writes neither line, so its text is the one the earlier grammar wrote.
    let commands: ClaimRecord =
        own_record_for_a_process_that_makes_a_commands_own_removal().expect("this process");
    assert!(
        !encode(&commands).contains("act="),
        "a command's own claim writes no act line"
    );
    assert_eq!(forced_act_since_of(&commands), None);
    remove(directory.as_path());
}

/// What:
///  A claim that names the act and no moment,
///  or a moment and no act,
///  is not a text this command wrote.
/// Why:
///  A person acts on the moment,
///  and a record that carried one beside no act would name a wait nothing describes.
#[test]
fn a_claim_that_names_an_act_without_its_moment_is_not_one_this_command_wrote() {
    let header: &str = "monochromatic-git-policy-cli owner-claim v1";
    for text in [
        format!("{header}\npid=42\nbirth=linux:42\nnamespace=-\nact=forced-act\n"),
        format!("{header}\npid=42\nbirth=linux:42\nnamespace=-\nsince=2026-11-30T05:41:07-05:00\n"),
        format!("{header}\npid=42\nbirth=linux:42\nnamespace=-\nact=forced-act\nsince=\n"),
        format!("{header}\npid=42\nbirth=linux:42\nnamespace=-\nact=something-else\n"),
    ] {
        assert_eq!(
            decode(text.as_str()),
            None,
            "this text is refused: {text:?}"
        );
    }
}

/// What:
///  The claim a child takes over names the child,
///  and a second command's attempt meets a live forced act with the moment it began.
/// Why:
///  The command that forked the child ends before the act does,
///  so a claim that still named it would say the slot is free while the child destroys,
///  and a second removal of that slot would write the same plan and destroy the same clone.
#[test]
fn a_claim_a_child_took_over_names_the_child_and_stops_the_next_command() {
    let directory: PathBuf = fixture("claim-taken-over");
    let mut held_claim: OwnerClaim = held(take_claim(directory.as_path(), prefix()));
    let file: PathBuf = held_claim.path().to_path_buf();
    // The moment a child would write, which is a value of the control's own.
    let moment: &str = "2026-11-30T05:41:07-05:00";
    // The child's own record, written over the one the command held, as the child writes it.
    let childs: ClaimRecord =
        own_record_of_a_forced_acts_child(moment).expect("this process's own identity");
    crate::converting_the_main_checkout::single_owner_claim_files::rewrite_as_owned(
        directory.as_path(),
        file.as_path(),
        &childs,
    )
    .expect("the claim file takes the child's record");
    // The command's own hold gives the file back as if it had been released, which it must not do
    //  over a record a child wrote.
    held_claim.hand_over();
    drop(held_claim);
    assert_eq!(
        read_record(file.as_path()).expect("the file reads"),
        Some(childs),
        "the file still names the child after the command's own hold ended"
    );
    let owner: BusyOwner = busy(take_claim(directory.as_path(), prefix()));
    assert_eq!(
        owner.forced_act_since,
        Some(String::from(moment)),
        "the refusal names the moment the forced act began"
    );
    assert_eq!(
        owner.pid,
        i64::from(std::process::id()),
        "and the process that holds it"
    );
    remove(directory.as_path());
}

/// What:
///  A child that finds another command's claim on the slot after the fork stops instead of acting.
/// Why:
///  Two writers of one clone are the state the design forbids,
///  and the newer generation is the command that took the slot,
///  so the child must not write over it nor act beside it.
#[test]
fn a_child_whose_claim_went_to_another_command_does_not_take_it_over() {
    let directory: PathBuf = fixture("claim-taken-by-another");
    let held_claim: OwnerClaim = held(take_claim(directory.as_path(), prefix()));
    let file: PathBuf = held_claim.path().to_path_buf();
    // Another command's claim on the same slot, published as a newer generation.
    let other: ClaimRecord = ClaimRecord::Owned {
        pid: unused_pid_for_tests(),
        birth: String::from(NO_SUCH_BIRTH),
        namespace: None,
        forced_act_since: None,
    };
    crate::converting_the_main_checkout::single_owner_claim_files::publish_new(
        directory.as_path(),
        crate::converting_the_main_checkout::single_owner_claim_files::path_of(
            directory.as_path(),
            prefix(),
            FIRST + 1,
        )
        .as_path(),
        &other,
    )
    .expect("another command's claim");
    let refused: MigrateError = take_claim_over(
        directory.as_path(),
        prefix(),
        file.as_path(),
        "2026-11-30T05:41:07-05:00",
    )
    .expect_err("the claim is no longer the newest generation");
    assert!(
        format!("{refused}").contains("another command took the claim"),
        "the refusal says which command took the slot: {refused}"
    );
    assert_eq!(
        read_record(file.as_path()).expect("the file reads"),
        Some(ClaimRecord::Owned {
            pid: i64::from(std::process::id()),
            birth: current_birth_identity().expect("this process's birth"),
            namespace: current_pid_namespace(),
            forced_act_since: None,
        }),
        "the claim the command held was not rewritten"
    );
    drop(held_claim);
    remove(directory.as_path());
}
