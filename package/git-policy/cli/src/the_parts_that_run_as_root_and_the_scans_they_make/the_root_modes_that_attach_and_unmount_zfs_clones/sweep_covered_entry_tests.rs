//! What:
//!  Controls of the covered entry's check at the head of a sweep:
//!  which verdict answers admit an attach,
//!  which refuse it,
//!  the sentence a refusal carries,
//!  and the account the entry must belong to.
//! Why:
//!  the project's answers make the immutable flag a prerequisite of automated attach
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 19,
//!  "verified before automated attach and after reimport or rollback"),
//!  so a sweep reads the verdict before it reads any clone's intent,
//!  and refuses the answers that prove the entry unprotected.
//!  The verdict is driven as a value here,
//!  which is why no control needs a root-owned flag or this machine's checkout:
//!  a fixture folder gives the account,
//!  and the facts give the kernel's answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(whyTheEntryRefusesAnAttach(verify(clear, account), clear)?.message).toContain('immutable');
//! ```

use super::{
    the_required_owner,
    the_sweep_checks_the_covered_entry,
    why_the_entry_refuses_an_attach,
};
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_dataset_the_checkout_sits_on::underlay_entry_read::{
    CoveredEntryFacts,
    EntryReadRefusal,
    EntryReader,
};
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_dataset_the_checkout_sits_on::underlay_entry_verdict::{
    UnderlayVerdict,
    UnprotectedReason,
    UnprovenReason,
    verify,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_probe_refusals::ProbeRefusal;
use std::cell::RefCell;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};

/// The account the route requires the covered entry to belong to,
/// which is the account of the home folder a checkout sits in.
const THE_ACCOUNT: u32 = 1_000;

/// An account the route does not serve the checkout from.
const ANOTHER_ACCOUNT: u32 = 1_001;

/// The device number a fixture's facts name.
const THE_DEVICE: u64 = 1;

/// The inode number a fixture's facts name.
const THE_INODE: u64 = 2;

/// The mode of a directory no account but its owner may write,
/// which is what the entry at a checkout path has.
const A_DIRECTORYS_MODE: u32 = 0o040755;

/// One reading of a protected entry:
/// a directory,
/// immutable,
/// on its parent's device,
/// owned by the account the route requires.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = { device: 1, inode: 2, owner: 1000, mode: 0o040755, directory: true, immutable: true, attributesReported: true, sameDeviceAsParent: true };
/// ```
fn a_protected_entry() -> CoveredEntryFacts {
    return CoveredEntryFacts {
        device: THE_DEVICE,
        inode: THE_INODE,
        owner: THE_ACCOUNT,
        mode: A_DIRECTORYS_MODE,
        directory: true,
        immutable: true,
        attributes_reported: true,
        same_device_as_parent: true,
    };
}

/// One reading of the entry at a path the account may rename while unmounted:
/// the same directory with the flag clear.
fn an_entry_with_the_flag_clear() -> CoveredEntryFacts {
    return CoveredEntryFacts {
        immutable: false,
        ..a_protected_entry()
    };
}

/// One scripted read of the covered entry,
/// which answers the facts it was handed,
/// and records the path it was asked about.
struct ScriptedEntry {
    /// What the read answers.
    answer: Result<CoveredEntryFacts, EntryReadRefusal>,
    /// The path the read was asked about,
    /// which a control asserts is the checkout's.
    asked: RefCell<Option<PathBuf>>,
}

impl ScriptedEntry {
    /// A read that answers these facts.
    fn answering(facts: CoveredEntryFacts) -> Self {
        return ScriptedEntry {
            answer: Ok(facts),
            asked: RefCell::new(None),
        };
    }

    /// A read the kernel refuses.
    fn refusing(refusal: EntryReadRefusal) -> Self {
        return ScriptedEntry {
            answer: Err(refusal),
            asked: RefCell::new(None),
        };
    }
}

impl EntryReader for ScriptedEntry {
    fn read(
        &self,
        path: &Path,
    ) -> Result<CoveredEntryFacts, EntryReadRefusal> {
        *self.asked.borrow_mut() = Some(path.to_path_buf());
        return self.answer.clone();
    }
}

/// One fixture folder holding a checkout path,
/// removed however the control ends.
fn a_fixture_holding_a_checkout(name: &str) -> PathBuf {
    let root: PathBuf = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture(
        format!("sweep-covered-entry-{name}").as_str(),
    );
    let checkout: PathBuf = root.join("home").join("checkout");
    std::fs::create_dir_all(checkout.as_path()).expect("the checkout path is made");
    return checkout;
}

/// What:
///  An entry the account can rename while it is unmounted refuses the attach,
///  with the verdict's own sentence and nothing added to it.
/// Why:
///  The flag is the decided protection,
///  and a refusal that added words of its own would be a second account of the same reading.
#[test]
fn an_entry_the_account_can_rename_refuses_with_the_verdicts_own_sentence() {
    let facts: CoveredEntryFacts = an_entry_with_the_flag_clear();
    let verdict: UnderlayVerdict = verify(&facts, THE_ACCOUNT);
    assert_eq!(
        verdict,
        UnderlayVerdict::Unprotected(UnprotectedReason::ImmutableClear),
        "a clear flag is the flag's own reason"
    );
    let refusal: ProbeRefusal =
        why_the_entry_refuses_an_attach(&verdict, &facts).expect("a clear flag admits no attach");
    assert!(
        refusal
            .message()
            .starts_with(verdict.message(&facts).as_str()),
        "the refusal begins with the verdict's sentence, word for word: {}",
        refusal.message()
    );
    assert!(
        refusal
            .message()
            .contains("does not carry the immutable attribute"),
        "the refusal names the clear flag: {}",
        refusal.message()
    );
    assert!(
        refusal
            .message()
            .contains("Nothing was attached or changed"),
        "the refusal says nothing acted: {}",
        refusal.message()
    );
}

/// What:
///  A mount standing at the checkout path only reports,
///  and the sweep goes on.
/// Why:
///  A mount holds the path,
///  so the account cannot rename or remove it while it is covered,
///  and the verdict itself says the flag is read while the checkout is unmounted.
///  The sweep walks the mounted checkout to reach its slots,
///  so refusing this answer would refuse every attach the route exists for.
#[test]
fn a_mount_at_the_checkout_path_reports_and_admits_the_attach() {
    // The guest arm's own mounted reading: another device than the parent's, and the flag the dataset root reports.
    let facts: CoveredEntryFacts = CoveredEntryFacts {
        immutable: false,
        same_device_as_parent: false,
        ..a_protected_entry()
    };
    let verdict: UnderlayVerdict = verify(&facts, THE_ACCOUNT);
    assert_eq!(
        verdict,
        UnderlayVerdict::Unprotected(UnprotectedReason::MountedOver),
        "a mount at the path is answered before the flag is read"
    );
    assert!(
        verdict.message(&facts).contains("is a mount of its own"),
        "the sentence a person meets names the mount: {}",
        verdict.message(&facts)
    );
    assert_eq!(
        why_the_entry_refuses_an_attach(&verdict, &facts),
        None,
        "a covered path admits the attach and only reports the reading"
    );
}

/// What:
///  A filesystem that reports no immutable attribute refuses the attach,
///  because the protection is unproved rather than absent.
/// Why:
///  `unknown` admits nothing on this route,
///  which is what the pool's and the checkout's own three states do.
#[test]
fn an_entry_whose_attribute_the_filesystem_does_not_report_refuses() {
    let facts: CoveredEntryFacts = CoveredEntryFacts {
        immutable: false,
        attributes_reported: false,
        ..a_protected_entry()
    };
    let verdict: UnderlayVerdict = verify(&facts, THE_ACCOUNT);
    assert_eq!(
        verdict,
        UnderlayVerdict::Unproven(UnprovenReason::AttributesNotReported),
        "a filesystem without the attribute proves neither answer"
    );
    let refusal: ProbeRefusal = why_the_entry_refuses_an_attach(&verdict, &facts)
        .expect("an unproved protection admits no attach");
    assert!(
        refusal
            .message()
            .starts_with(verdict.message(&facts).as_str()),
        "the refusal begins with the verdict's sentence: {}",
        refusal.message()
    );
    assert!(
        refusal.message().contains("is unknown here"),
        "the refusal says the answer is unknown: {}",
        refusal.message()
    );
}

/// What:
///  An entry owned by another account refuses the attach,
///  and the sentence names both accounts.
/// Why:
///  A person repairs the owner,
///  and a sentence that named one account would leave them guessing which.
#[test]
fn an_entry_another_account_owns_refuses_and_names_both_accounts() {
    let facts: CoveredEntryFacts = CoveredEntryFacts {
        owner: ANOTHER_ACCOUNT,
        ..a_protected_entry()
    };
    let verdict: UnderlayVerdict = verify(&facts, THE_ACCOUNT);
    let refusal: ProbeRefusal = why_the_entry_refuses_an_attach(&verdict, &facts)
        .expect("an entry another account owns admits no attach");
    assert!(
        refusal
            .message()
            .contains(format!("owned by user {ANOTHER_ACCOUNT}").as_str()),
        "the refusal names the owner the kernel reports: {}",
        refusal.message()
    );
    assert!(
        refusal
            .message()
            .contains(format!("requires user {THE_ACCOUNT}").as_str()),
        "the refusal names the owner the route requires: {}",
        refusal.message()
    );
}

/// What:
///  A checkout path that is no directory refuses the attach.
/// Why:
///  There is no covered folder to protect,
///  so nothing about the flag can be proved either.
#[test]
fn an_entry_that_is_no_directory_refuses() {
    let facts: CoveredEntryFacts = CoveredEntryFacts {
        directory: false,
        ..a_protected_entry()
    };
    let verdict: UnderlayVerdict = verify(&facts, THE_ACCOUNT);
    assert_eq!(
        verdict,
        UnderlayVerdict::Unprotected(UnprotectedReason::NotADirectory)
    );
    assert!(
        why_the_entry_refuses_an_attach(&verdict, &facts).is_some(),
        "an entry that is no directory admits no attach"
    );
}

/// What:
///  A protected entry admits the attach.
/// Why:
///  This is the answer the route's whole attach rests on,
///  and a check that refused it would stop every managed attach.
#[test]
fn a_protected_entry_admits_the_attach() {
    let facts: CoveredEntryFacts = a_protected_entry();
    let verdict: UnderlayVerdict = verify(&facts, THE_ACCOUNT);
    assert!(verdict.is_protected());
    assert_eq!(
        why_the_entry_refuses_an_attach(&verdict, &facts),
        None,
        "a protected entry admits the attach"
    );
    assert!(
        verdict.message(&facts).contains("is protected"),
        "the sentence a report meets says so: {}",
        verdict.message(&facts)
    );
}

/// What:
///  The account the entry must belong to is the folder that holds the checkout,
///  which is the account of the home the path sits in.
/// Why:
///  The design's condition is that every folder above the entry's parent,
///  up to the home dataset's root,
///  is one the account cannot write,
///  and the entry itself is the account's.
///  A fixture folder answers the same question without a ZFS dataset.
#[test]
fn the_required_owner_is_the_folder_that_holds_the_checkout() {
    let checkout: PathBuf = a_fixture_holding_a_checkout("owner");
    let holder: PathBuf = checkout
        .parent()
        .expect("the fixture path has a folder around it")
        .to_path_buf();
    let held: u32 = std::fs::metadata(holder.as_path())
        .expect("the folder holding the fixture checkout reads")
        .uid();
    assert_eq!(
        the_required_owner(checkout.as_path()).expect("the account is read"),
        held,
        "the entry must belong to the account whose folder holds the checkout"
    );
}

/// What:
///  A checkout path with no folder holding it refuses,
///  naming the path.
/// Why:
///  No account can be read from a filesystem root,
///  and a check that guessed one would compare the owner with a guess.
#[test]
fn a_checkout_with_no_folder_around_it_refuses() {
    let refusal: ProbeRefusal =
        the_required_owner(Path::new("/")).expect_err("a filesystem root has no folder holding it");
    assert!(
        refusal.message().contains("no folder holding it"),
        "the refusal says what is missing: {}",
        refusal.message()
    );
    assert!(
        refusal
            .message()
            .contains("Nothing was enumerated, attached, unmounted or recorded"),
        "the refusal says nothing acted: {}",
        refusal.message()
    );
}

/// What:
///  The check at a sweep's head reads the checkout path it was given,
///  and judges what the read answered.
/// Why:
///  The read and the judgement are one decision a caller takes once,
///  and a path it did not name would judge another folder.
#[test]
fn the_sweep_reads_the_checkout_path_it_was_given_and_admits_a_protected_entry() {
    let checkout: PathBuf = a_fixture_holding_a_checkout("protected");
    let owner: u32 = the_required_owner(checkout.as_path()).expect("the account is read");
    let entry: ScriptedEntry = ScriptedEntry::answering(CoveredEntryFacts {
        owner,
        ..a_protected_entry()
    });
    the_sweep_checks_the_covered_entry(checkout.as_path(), &entry)
        .expect("a protected entry admits the attach");
    assert_eq!(
        entry.asked.borrow().as_deref(),
        Some(checkout.as_path()),
        "the read was asked about the checkout path"
    );
}

/// What:
///  A clear flag at the path the sweep was given refuses,
///  with the verdict's own sentence.
/// Why:
///  This is the read the sweep makes before it reads any clone's intent,
///  and the facts come from the read rather than from the caller.
#[test]
fn the_sweep_refuses_a_clear_flag_with_the_verdicts_own_sentence() {
    let checkout: PathBuf = a_fixture_holding_a_checkout("clear");
    let owner: u32 = the_required_owner(checkout.as_path()).expect("the account is read");
    let facts: CoveredEntryFacts = CoveredEntryFacts {
        owner,
        ..an_entry_with_the_flag_clear()
    };
    let entry: ScriptedEntry = ScriptedEntry::answering(facts.clone());
    let refusal: ProbeRefusal = the_sweep_checks_the_covered_entry(checkout.as_path(), &entry)
        .expect_err("a clear flag admits no attach");
    assert!(
        refusal
            .message()
            .starts_with(verify(&facts, owner).message(&facts).as_str()),
        "the refusal begins with the verdict's sentence, word for word: {}",
        refusal.message()
    );
}

/// What:
///  A path the kernel refuses refuses the attach with the read's own sentence.
/// Why:
///  A read that answered made-up facts would turn an unreadable path into a verdict,
///  and the read's sentence already says what a person inspects.
#[test]
fn a_path_the_kernel_refuses_refuses_with_the_reads_own_sentence() {
    let checkout: PathBuf = a_fixture_holding_a_checkout("unreadable");
    let read_refusal: EntryReadRefusal = EntryReadRefusal::Call {
        what: "the entry",
        path: checkout.clone(),
        reason: String::from("Permission denied"),
    };
    let entry: ScriptedEntry = ScriptedEntry::refusing(read_refusal.clone());
    let refusal: ProbeRefusal = the_sweep_checks_the_covered_entry(checkout.as_path(), &entry)
        .expect_err("an entry nobody read admits no attach");
    assert!(
        refusal
            .message()
            .starts_with(read_refusal.message().as_str()),
        "the refusal begins with the read's sentence, word for word: {}",
        refusal.message()
    );
}
