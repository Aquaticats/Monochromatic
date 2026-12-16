//! What:
//!  The controls of the checkout's covered entry as the gather reads it:
//!  an entry the boot would accept,
//!  each of the four findings its verdict answers,
//!  a filesystem that reports no immutable attribute,
//!  a read the kernel refuses,
//!  and one control that hands the release's own read of a real folder.
//! Why:
//!  `doctor`'s `boot-protection` line answered `unknown` on every machine,
//!  because the gather handed the check a constant instead of a reading,
//!  and the line the records promise a person is the underlay entry's own verdict (`package/git-policy/cli/SPEC.md`,
//!  "The ZFS route's checks").
//!  Every control drives the gather `doctor` calls,
//!  `the_machines_route_facts`,
//!  with a fixture's places,
//!  a scripted pool and a stated entry,
//!  and reads the line out of the section `the_route_section` prints,
//!  so a control judges the words a person reads rather than the facts a check was handed.
//!  A control states a machine that hangs together:
//!  an entry that is the underlay's own sits on its parent's device,
//!  so the mount table it hands names no mount at the checkout path,
//!  and the one control whose entry is a mount hands the fixture's own table.
//!  No control here reads this machine's mounts,
//!  `/etc` or `/dev/zfs`,
//!  and none sets the immutable flag:
//!  the one control that reads a real path reads a folder of the fixture's own,
//!  which needs no root and carries no flag.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const line = theBootProtectionLine(theGatherOf(fixture, aStatedEntry(theUnderlaysOwn(account))));
//! expect(line).toContain('zfs: boot-protection: pass: ');
//! ```

/// The pool a control scripts,
/// whose every answer this file states rather than reads.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::a_scripted_pool_for_each_control::AScriptedPool;
/// One fixture of the whole route,
/// the table a control hands a machine with no mount at the checkout path,
/// the facts of an underlay entry,
/// and the entry reader a control states.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::one_fixtures_places_and_readers::{
    AStatedEntry,
    TheFixturesReaders,
    a_table_naming_no_checkout_dataset,
    the_underlays_own,
};
/// The gather `doctor` drives,
/// the value it answers,
/// and the reads a control hands in.
use crate::extra_working_folders_for_one_project::printing_the_zfs_route_section_from_one_gather_of_facts::the_machines_route_facts::{
    MachineRouteFacts,
    TheMachinesReads,
    the_machines_route_facts,
};
/// The section a person reads,
/// whose boot-protection line is this file's subject.
use crate::extra_working_folders_for_one_project::printing_the_zfs_route_section_from_one_gather_of_facts::the_route_section::the_route_section;
/// The store folder a control opened,
/// and the refusal of one that could not be.
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::{
    SlotIdentityStore,
    StoreRefusal,
};
/// A mount table whose text a control wrote,
/// which is the reader the layout takes in place of this machine's own.
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_table::ScriptedMountTable;
/// The kernel's facts about the entry,
/// why a read of it was refused,
/// the read the release makes,
/// and the one read every gather takes.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_dataset_the_checkout_sits_on::underlay_entry_read::{
    CoveredEntryFacts,
    EntryReadRefusal,
    EntryReader,
    LiveEntryReader,
};
/// The account this process runs as,
/// which a fixture's folders belong to.
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_grants::this_account;
/// The owner bits a folder's own facts carry,
/// which is how this file reads the account the folder above the checkout is on.
use std::os::unix::fs::MetadataExt;
/// The fixture's checkout path,
/// which a refusal states,
/// and the folder above it.
use std::path::{
    Path,
    PathBuf,
};

/// What follows a check's name on every line of the route's section,
/// which is how a control finds the one line it judges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LINE = 'zfs: boot-protection: ';
/// ```
const THE_LINE: &str = "zfs: boot-protection: ";

/// What:
///  The machine's route facts,
///  gathered from one fixture's places,
///  one scripted pool,
///  one mount table and one stated entry.
/// Why:
///  The entry's line is answered from the value this call returns,
///  and a control states the parts the release reads of this machine so no read of it lands on this machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = theGathered(fixture, pool, mounts, entry);
/// ```
fn the_gathered(
    fixture: &TheFixturesReaders,
    pool: &AScriptedPool,
    mounts: &ScriptedMountTable,
    entry: &dyn EntryReader,
) -> MachineRouteFacts {
    // What:     the fixture's own store folder, opened the way a control reads one.
    // Why:      The route opens the live store under root control, and a fixture's folder belongs to this account.
    let store: Result<SlotIdentityStore, StoreRefusal> = fixture.store();
    // What:     the reads the gather takes: the fixture's places and readers beside the scripted pool and the stated
    //           entry.
    // Why:      One value states every seam, so no read of these controls reaches this machine's pool, store or mounts.
    let common: PathBuf = fixture.common();
    let reads: TheMachinesReads<'_> = TheMachinesReads {
        places: &fixture.places,
        common: common.as_path(),
        pool,
        mounts,
        entry,
        store: store.as_ref(),
        readiness: &fixture.readiness,
        receipts: &fixture.receipts,
    };
    // What:     the machine's facts, which the fixture's configuration names a layout for.
    // Why:      A control drives the same entry `doctor` drives, so a fact read two ways shows here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return theMachinesRouteFacts(reads);
    // ```
    return the_machines_route_facts(reads).expect("the fixture names the route's layout");
}

/// What:
///  The one line of the section that answers the boot protection.
/// Why:
///  A person reads this line,
///  and a control that read the check's answer directly would judge words nobody prints.
///  A failed read's unknown stands where the check's own line would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = theLine(facts); // 'zfs: boot-protection: pass: …'
/// ```
fn the_line(facts: &MachineRouteFacts) -> String {
    // What:     the whole section the gather answers, which the line is taken from.
    // Why:      The line borrows the text, and a temporary would be freed before this control reads it.
    let section: String = the_route_section(facts);
    // What:     the first line of the section that answers this check, found by its own name.
    // Why:      The section prints one line per check, and this control judges this one.
    let line: Option<&str> = section.lines().find(|one| return one.starts_with(THE_LINE));
    return String::from(line.unwrap_or("<the section printed no boot-protection line>"));
}

/// What:
///  The account the folder above the fixture's checkout is on,
///  read from the kernel rather than from the release's own probe.
/// Why:
///  The entry is compared with this account,
///  and a control that asked the release's own reader would compare the reader with itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const account = theAccountAbove(fixture.checkout); // fs.statSync(path.dirname(checkout)).uid
/// ```
fn the_account_above(checkout: &Path) -> u32 {
    // What:     the folder holding the checkout, which is the account the route requires the entry to belong to.
    // Why:      The covered entry's design fixes the account of the folder above it, not the reading process's.
    let holder: &Path = checkout
        .parent()
        .expect("a fixture's checkout has a folder above it");
    // What:     the kernel's facts about that folder, whose owner this reads.
    // Why:      A second `stat` of the folder is what proves the account the line compared with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return fs.statSync(holder).uid;
    // ```
    let facts: std::fs::Metadata = std::fs::metadata(holder).expect("the folder above reads");
    return facts.uid();
}

/// What:
///  A machine whose covered entry is the underlay's own,
///  belongs to the account the folder above the checkout is on,
///  and carries the immutable attribute,
///  answers the pass that names what it read.
/// Why:
///  This is the state the boot admits an attach on,
///  and the account it names must be the folder above the checkout's rather than this process's,
///  or a report of a correctly owned entry reads wrong on a root-run `doctor`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theLine(theGathered(fixture, pool, mounts, AStatedEntry.stating(accepted)))).toContain('zfs: boot-protection: pass: ');
/// ```
#[test]
fn an_entry_carrying_the_flag_on_its_parent_s_device_passes() {
    let fixture: TheFixturesReaders = TheFixturesReaders::made("covered-entry-protected");
    let pool: AScriptedPool = AScriptedPool::a_healthy_machine();
    // What:     a table with no row at the checkout path, which a machine whose entry is the underlay's own has.
    // Why:      An entry on its parent's device is not mounted over, and a table naming a mount there would state a
    //           machine that disagrees with itself.
    let mounts: ScriptedMountTable = a_table_naming_no_checkout_dataset();
    // What:     the account the folder above the checkout is on, which the verdict compares the entry with.
    // Why:      A pass at this account is what proves the line compares the account the design fixes.
    let account: u32 = the_account_above(fixture.checkout.as_path());
    // What:     the entry the boot accepts: a folder on its parent's device, this account's, carrying the flag.
    // Why:      Each field is one the verdict reads, and this value states all of them at once.
    let accepted: CoveredEntryFacts = CoveredEntryFacts {
        immutable: true,
        ..the_underlays_own(account)
    };
    // What:     the reader the gather asks, which answers the facts above.
    // Why:      The release's own read needs a real flagged folder, and a control states the shape instead.
    let entry: AStatedEntry = AStatedEntry::stating(accepted);
    let facts: MachineRouteFacts = the_gathered(&fixture, &pool, &mounts, &entry);
    let line: String = the_line(&facts);
    assert!(line.starts_with("zfs: boot-protection: pass: "), "{line}");
    // What:     the two comparisons the pass names, read from the line a person reads.
    // Why:      A pass that named neither would leave a reader to guess what was proved.
    assert!(line.contains("immutable true"), "{line}");
    assert!(line.contains("same-device-as-parent true"), "{line}");
    assert!(
        line.contains(format!("owner {account}").as_str()),
        "the line names the account the folder above the checkout is on: {line}"
    );
    // What:     the account the gathered value would compare an entry with.
    // Why:      The line answers from these facts, so the value itself must name the folder above's account and not
    //           this process's.
    assert_eq!(facts.route.boot_protection.wanted_owner, account);
}

/// What:
///  A machine whose checkout path holds a file rather than the covered folder answers a finding about the entry.
/// Why:
///  A file at the path is the first state the verdict refuses,
///  and a reader needs the field a person repairs rather than a flag nobody could read there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theLine(...)).toContain('zfs: boot-protection: finding: entry: ');
/// ```
#[test]
fn an_entry_that_is_no_directory_is_a_finding_about_the_entry() {
    let fixture: TheFixturesReaders = TheFixturesReaders::made("covered-entry-not-a-directory");
    let pool: AScriptedPool = AScriptedPool::a_healthy_machine();
    let mounts: ScriptedMountTable = a_table_naming_no_checkout_dataset();
    // What:     an entry that is a file rather than the covered folder.
    // Why:      A file at the checkout path is the first state the verdict refuses, and it says nothing about a mount.
    let a_file: CoveredEntryFacts = CoveredEntryFacts {
        directory: false,
        ..the_underlays_own(the_account_above(fixture.checkout.as_path()))
    };
    let entry: AStatedEntry = AStatedEntry::stating(a_file);
    let line: String = the_line(&the_gathered(&fixture, &pool, &mounts, &entry));
    assert!(
        line.starts_with("zfs: boot-protection: finding: entry: "),
        "{line}"
    );
    assert!(line.contains("is not a directory"), "{line}");
}

/// What:
///  A machine whose checkout dataset is mounted at the checkout path answers a finding about the mount.
/// Why:
///  `SPEC.md` decides that a mount standing at the path only reports,
///  and a person must learn that the flag is read while the checkout is unmounted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theLine(...)).toContain('zfs: boot-protection: finding: mount: ');
/// ```
#[test]
fn a_mount_standing_at_the_checkout_path_is_a_finding_about_the_mount() {
    let fixture: TheFixturesReaders = TheFixturesReaders::made("covered-entry-mount");
    let pool: AScriptedPool = AScriptedPool::a_healthy_machine();
    // What:     the fixture's own table, which names the checkout dataset mounted at the checkout path.
    // Why:      The entry this control states sits on another device than its parent, and a machine that hangs together
    //           is one whose table mounts the dataset there.
    let mounts: ScriptedMountTable = fixture.the_table_it_wrote();
    // What:     the entry a mounted checkout gives: the dataset's own root, on another device than the folder above.
    // Why:      This is the reading `SPEC.md` says a mount at the path only reports.
    let mounted: CoveredEntryFacts = CoveredEntryFacts {
        same_device_as_parent: false,
        ..the_underlays_own(the_account_above(fixture.checkout.as_path()))
    };
    let entry: AStatedEntry = AStatedEntry::stating(mounted);
    let line: String = the_line(&the_gathered(&fixture, &pool, &mounts, &entry));
    assert!(
        line.starts_with("zfs: boot-protection: finding: mount: "),
        "{line}"
    );
    assert!(
        line.contains("verify the entry while the checkout is unmounted"),
        "{line}"
    );
    assert!(line.contains("another Git repository on ZFS"), "{line}");
    assert!(line.contains("lsattr -d"), "{line}");
    assert!(!line.contains("findmnt"), "{line}");
    assert!(!line.contains("what the boot does"), "{line}");
}

/// What:
///  A machine whose underlay entry lost the immutable attribute answers a finding about the flag.
/// Why:
///  This is the state a rollback to a snapshot taken before the flag leaves behind,
///  and the line must send a person to the setup's protection step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theLine(...)).toContain('zfs: boot-protection: finding: immutable: ');
/// ```
#[test]
fn an_entry_whose_flag_is_clear_is_a_finding_about_the_immutable_attribute() {
    let fixture: TheFixturesReaders = TheFixturesReaders::made("covered-entry-flag-clear");
    let pool: AScriptedPool = AScriptedPool::a_healthy_machine();
    let mounts: ScriptedMountTable = a_table_naming_no_checkout_dataset();
    // What:     the underlay's own entry with its flag clear, which is the state the setup's protection step settles.
    // Why:      This is the finding a rollback to a snapshot taken before the flag leaves behind.
    let clear: CoveredEntryFacts = the_underlays_own(the_account_above(fixture.checkout.as_path()));
    let entry: AStatedEntry = AStatedEntry::stating(clear);
    let line: String = the_line(&the_gathered(&fixture, &pool, &mounts, &entry));
    assert!(
        line.starts_with("zfs: boot-protection: finding: immutable: "),
        "{line}"
    );
    assert!(
        line.contains("does not carry the immutable attribute"),
        "{line}"
    );
    assert!(line.contains("verify again after"), "{line}");
    assert!(!line.contains("the check runs after"), "{line}");
}

/// What:
///  An entry that carries the flag and belongs to another account answers a finding about the owner,
///  naming both accounts.
/// Why:
///  The owner is compared last,
///  so the flag has to be set for this finding to be the one the line prints,
///  and a reader needs the account the route requires to restore it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theLine(...)).toContain('zfs: boot-protection: finding: owner: ');
/// ```
#[test]
fn an_entry_another_account_owns_is_a_finding_about_the_owner() {
    let fixture: TheFixturesReaders = TheFixturesReaders::made("covered-entry-owner");
    let pool: AScriptedPool = AScriptedPool::a_healthy_machine();
    let mounts: ScriptedMountTable = a_table_naming_no_checkout_dataset();
    // What:     the account the folder above the checkout is on, which the route requires the entry to belong to.
    // Why:      The finding is about a different account, so the control needs the required one to name the other.
    let account: u32 = the_account_above(fixture.checkout.as_path());
    // What:     an entry that carries the flag and belongs to the next account up.
    // Why:      The owner is compared last, so the flag must be set for this finding to be the one answered.
    let another: CoveredEntryFacts = CoveredEntryFacts {
        immutable: true,
        owner: account.wrapping_add(1),
        ..the_underlays_own(account)
    };
    let entry: AStatedEntry = AStatedEntry::stating(another);
    let line: String = the_line(&the_gathered(&fixture, &pool, &mounts, &entry));
    assert!(
        line.starts_with("zfs: boot-protection: finding: owner: "),
        "{line}"
    );
    assert!(
        line.contains(format!("owned by user {}", account.wrapping_add(1)).as_str()),
        "{line}"
    );
    assert!(
        line.contains(format!("requires user {account}").as_str()),
        "the line names the account the folder above the checkout is on: {line}"
    );
    assert!(line.contains("migration backup"), "{line}");
    assert!(
        line.contains(&format!("chown --no-dereference {account} \"$checkout\"")),
        "{line}"
    );
    assert!(line.contains("preserve the group"), "{line}");
    assert!(!line.contains(&format!("{account}: {account}")), "{line}");
}

/// What:
///  A filesystem that reports no immutable attribute at all answers unknown,
///  in the verdict's own sentence.
/// Why:
///  A mask without the bit is not a clear flag,
///  so neither a pass nor a finding would be true of that machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theLine(...)).toContain('zfs: boot-protection: unknown: ');
/// ```
#[test]
fn a_filesystem_that_reports_no_attribute_answers_unknown() {
    let fixture: TheFixturesReaders = TheFixturesReaders::made("covered-entry-no-attributes");
    let pool: AScriptedPool = AScriptedPool::a_healthy_machine();
    let mounts: ScriptedMountTable = a_table_naming_no_checkout_dataset();
    // What:     an entry whose filesystem answers no immutable attribute at all.
    // Why:      A mask without the bit is not a clear flag, and the verdict refuses to call it either.
    let unreported: CoveredEntryFacts = CoveredEntryFacts {
        attributes_reported: false,
        ..the_underlays_own(the_account_above(fixture.checkout.as_path()))
    };
    let entry: AStatedEntry = AStatedEntry::stating(unreported);
    let line: String = the_line(&the_gathered(&fixture, &pool, &mounts, &entry));
    assert!(
        line.starts_with("zfs: boot-protection: unknown: "),
        "{line}"
    );
    assert!(line.contains("reports no immutable attribute"), "{line}");
}

/// What:
///  A read the kernel refuses answers unknown in that read's own words,
///  naming the path it could not read.
/// Why:
///  A path that is gone is not an unprotected entry,
///  and the refusal is taken from the release's own read rather than typed by this control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theLine(...)).toContain(theRefusal.reason);
/// ```
#[test]
fn a_read_the_kernel_refuses_answers_unknown_in_the_read_s_own_words() {
    let fixture: TheFixturesReaders = TheFixturesReaders::made("covered-entry-refused");
    let pool: AScriptedPool = AScriptedPool::a_healthy_machine();
    let mounts: ScriptedMountTable = a_table_naming_no_checkout_dataset();
    // What:     a path that is not there, which the release's own read refuses.
    // Why:      The refusal's words are copied from the producer rather than typed, so this control states the words a
    //           real read answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absent = path.join(fixture.checkout, 'not-there');
    // const refusal = new LiveEntryReader().read(absent).refusal;
    // ```
    let absent: PathBuf = fixture.checkout.join("not-there");
    let refusal: EntryReadRefusal = LiveEntryReader
        .read(absent.as_path())
        .expect_err("a path that is not there is refused");
    // What:     the refusal's own reason, which is what the line must carry.
    // Why:      A control that typed the words would prove them about no program.
    let EntryReadRefusal::Call {
        reason,
        ..
    } = &refusal
    else {
        panic!("a missing path answers the call's refusal: {refusal:?}");
    };
    // What:     the same refusal, stated for the fixture's own checkout path.
    // Why:      The line is about the checkout path, and this control states the kernel's answer about it.
    let stated: AStatedEntry = AStatedEntry::refusing(EntryReadRefusal::Call {
        what: "the entry",
        path: fixture.checkout.clone(),
        reason: reason.clone(),
    });
    let line: String = the_line(&the_gathered(&fixture, &pool, &mounts, &stated));
    assert!(
        line.starts_with("zfs: boot-protection: unknown: "),
        "{line}"
    );
    assert!(line.contains("was not read"), "{line}");
    assert!(
        line.contains(reason.as_str()),
        "the read's own words: {line}"
    );
    assert!(
        line.contains(fixture.checkout.display().to_string().as_str()),
        "the line names the path it could not read: {line}"
    );
}

/// What:
///  The release's own `statx(2)` read of the fixture's checkout folder is the entry the line answers,
///  and its line is the finding a clear flag makes.
/// Why:
///  This is the one control that proves the line comes from a real read,
///  with no root,
///  no mount and no flag set,
///  and the inode it prints is the kernel's answer for that path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theLine(theGathered(fixture, pool, mounts, new LiveEntryReader()))).toContain('finding: immutable: ');
/// ```
#[test]
fn the_live_read_of_the_fixture_s_checkout_is_the_entry_the_line_answers() {
    let fixture: TheFixturesReaders = TheFixturesReaders::made("covered-entry-live");
    let pool: AScriptedPool = AScriptedPool::a_healthy_machine();
    // What:     a table with no row at the checkout path, which the fixture's folder is: an entry on its parent's device.
    // Why:      This control hangs together as a machine whose entry is the underlay's own, which is a folder no table
    //           mounts over.
    let mounts: ScriptedMountTable = a_table_naming_no_checkout_dataset();
    // What:     the kernel's own answer about the fixture's checkout folder, read by the release's live read.
    // Why:      This control is the one proof the line comes from a real `statx(2)` read with no root and no flag set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = new LiveEntryReader().read(fixture.checkout);
    // ```
    let read: CoveredEntryFacts = LiveEntryReader
        .read(fixture.checkout.as_path())
        .expect("the fixture's checkout reads");
    let line: String = the_line(&the_gathered(&fixture, &pool, &mounts, &LiveEntryReader));
    // What:     the account the fixture's folder is on, which the read's owner must be for this machine to be the
    //           account's own.
    // Why:      A folder this account owns is what makes the read one that needs no root.
    let account: u32 = this_account();
    assert_eq!(
        read.owner, account,
        "the fixture's folder is this account's"
    );
    assert!(read.directory, "a fixture's checkout is a folder");
    assert!(
        read.same_device_as_parent,
        "a fixture's checkout is no mount of its own"
    );
    assert!(!read.immutable, "no control here sets the immutable flag");
    // What:     the answer a filesystem that reports no immutable attribute makes the line give.
    // Why:      A machine whose filesystem cannot carry the flag proves neither state, and a control that asserted a
    //           finding there would be asserting past what the machine answered.
    if !read.attributes_reported {
        println!(
            "the fixture's filesystem reports no immutable attribute, so this control states the line and asserts nothing past it: {line}"
        );
        return;
    }
    assert!(
        line.starts_with("zfs: boot-protection: finding: immutable: "),
        "{line}"
    );
    assert!(line.contains("immutable false"), "{line}");
    // What:     the inode the kernel answered for the fixture's checkout, which the line must carry.
    // Why:      It is how a reader learns the line came from a read of that path rather than of another.
    assert!(
        line.contains(format!("inode {}", read.inode).as_str()),
        "the line carries the inode the kernel answered for the fixture's checkout: {line}"
    );
}
