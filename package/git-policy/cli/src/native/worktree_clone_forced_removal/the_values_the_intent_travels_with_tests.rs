//! What:
//!  The controls of the two clone-local values one `unmount` intent travels with:
//!  the caller property names this process and the parent the kernel recorded for it,
//!  the force property carries the nonce alone,
//!  and neither is written when the process's own record or the boot file cannot be read.
//! Why:
//!  The handler proves the named process is alive before every signal and every unmount,
//!  and the force word is what reaches the forced act,
//!  so a value naming another process,
//!  or written under another nonce,
//!  authorizes nothing
//!  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  "The time between the scan and the ending").
//!  Every read here is pointed at a fixture process table and a fixture boot file,
//!  so no control reads this machine's own processes or its boot identifier.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theCallersPropertyReadUnder(A_NONCE, table, boot).get(CALLER_PROPERTY)).toBeDefined();
//! ```

use crate::worktree_clone_forced_removal::caller_property::{
    parse_caller_property,
    parse_force_property,
};
use crate::worktree_clone_forced_removal::forced_removal_words::{
    CALLER_PROPERTY,
    FORCE_PROPERTY,
};
use crate::worktree_clone_forced_removal::the_values_the_intent_travels_with::{
    the_callers_property_read_under,
    the_force_property,
};
use crate::worktree_clone_mount_protocol::request_nonce::RequestNonce;
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;
use std::path::{
    Path,
    PathBuf,
};

/// The nonce every control's request carries,
/// which is 32 lowercase hexadecimal digits and nothing else.
const A_NONCE: &str = "0123456789abcdef0123456789abcdef";

/// The boot identifier the fixture's boot file holds.
/// A made-up value of the kernel's own shape,
/// because no control reads this machine's boot identifier.
const A_BOOT: &str = "6f0f1a2b-3c4d-4e5f-8a9b-0c1d2e3f4a5b";

/// The process number the fixture table holds as this request's recorded parent.
const THE_PARENT: i32 = 4241;
/// The caller's start time in the fixture table,
/// which stands for the reading of this test process's own record.
const THE_CALLERS_STARTED: u64 = 900;
/// The parent's start time in the fixture table.
const THE_PARENTS_STARTED: u64 = 899;

/// What:
///  The places one request's values are read from,
///  as a fixture's own:
///  a folder of process records,
///  and a file holding one boot identifier.
/// Why:
///  The identity read is the only thing here that touches a machine,
///  so a control states both places and no control reads this host's `/proc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AFixtureWhere { root: string; table: string; boot: string; }
/// ```
struct AFixtureWhere {
    /// The fixture's own folder, which the control removes when it goes.
    root: PathBuf,
    /// The process table the identity read is pointed at.
    table: PathBuf,
    /// The file the boot identifier is read from.
    boot: PathBuf,
}

impl AFixtureWhere {
    /// What:
    ///  A fixture under one name,
    ///  holding this test process's own record and the one its record names as a parent.
    /// Why:
    ///  The value a release writes names the process that writes the intent,
    ///  so the fixture answers for this process's own number and for the parent the kernel recorded for it,
    ///  and a control asserts both against the value it read back.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function under(name: string): AFixtureWhere { hold(table, process.pid, THE_PARENT, THE_CALLERS_STARTED); }
    /// ```
    fn under(name: &str) -> AFixtureWhere {
        let root: PathBuf = crate::testing::test_support::fixture(name);
        let table: PathBuf = root.join("proc");
        std::fs::create_dir_all(table.as_path()).expect("the fixture's process table");
        hold(
            table.as_path(),
            this_process(),
            THE_PARENT,
            THE_CALLERS_STARTED,
        );
        hold(table.as_path(), THE_PARENT, 1, THE_PARENTS_STARTED);
        let boot: PathBuf = root.join("boot_id");
        std::fs::write(boot.as_path(), format!("{A_BOOT}\n")).expect("the fixture's boot file");
        return AFixtureWhere {
            root,
            table,
            boot,
        };
    }

    /// A fixture whose table holds the parent alone,
    /// so the record of the process that would write the value has gone.
    fn without_the_caller(name: &str) -> AFixtureWhere {
        let root: PathBuf = crate::testing::test_support::fixture(name);
        let table: PathBuf = root.join("proc");
        std::fs::create_dir_all(table.as_path()).expect("the fixture's process table");
        hold(table.as_path(), THE_PARENT, 1, THE_PARENTS_STARTED);
        let boot: PathBuf = root.join("boot_id");
        std::fs::write(boot.as_path(), format!("{A_BOOT}\n")).expect("the fixture's boot file");
        return AFixtureWhere {
            root,
            table,
            boot,
        };
    }

    /// The caller's value this fixture answers under the control's nonce.
    fn the_callers_value(&self) -> Result<NvList, String> {
        return the_callers_property_read_under(A_NONCE, self.table.as_path(), self.boot.as_path());
    }
}

/// This test process's own number,
/// which is the number a caller's value names.
fn this_process() -> i32 {
    return i32::try_from(std::process::id()).expect("a process number fits an i32");
}

/// Write one process's record into a fixture table,
/// in the kernel's own `stat` shape of the four fields this reader looks at and the start time.
fn hold(
    table: &Path,
    pid: i32,
    parent: i32,
    started: u64,
) {
    let entry: PathBuf = table.join(pid.to_string());
    std::fs::create_dir_all(entry.as_path()).expect("one process entry");
    let mut fields: Vec<String> = Vec::from([
        String::from("S"),
        parent.to_string(),
        pid.to_string(),
        pid.to_string(),
    ]);
    for _unused in 4..19 {
        fields.push(String::from("0"));
    }
    fields.push(started.to_string());
    std::fs::write(
        entry.join("stat"),
        format!("{pid} (a fixture) {}\n", fields.join(" ")),
    )
    .expect("the process's own record");
}

/// What:
///  The caller's value names this process and the parent the kernel recorded for it,
///  and carries the intent's own nonce and the boot the writing ran in.
/// Why:
///  The handler proves the number,
///  the start time and the recorded parent before it walks any chain,
///  so a value naming another process would have it prove the wrong one alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identity = parseCallerProperty(theCallersValue.get(CALLER_PROPERTY));
/// expect(identity.pid).toBe(process.pid); expect(identity.nonce).toBe(A_NONCE);
/// ```
#[test]
fn the_callers_value_names_this_process_and_the_parent_the_kernel_recorded() {
    let fixture: AFixtureWhere = AFixtureWhere::under("values-the-intent-caller-property");
    let values: NvList = fixture
        .the_callers_value()
        .expect("the fixture's own records answer");
    assert_eq!(
        values.iter().count(),
        1,
        "the caller's value is one property"
    );
    let caller: String = String::from(values.get_str(CALLER_PROPERTY).expect("the caller's value"));
    let identity = parse_caller_property(caller.as_str()).expect("the caller's value reads back");
    let nonce: RequestNonce = RequestNonce::parse(A_NONCE).expect("the control's nonce");
    assert_eq!(
        identity.nonce, nonce,
        "the caller's value carries the intent's own nonce"
    );
    assert_eq!(identity.pid, this_process(), "it names this process");
    assert_eq!(
        identity.started, THE_CALLERS_STARTED,
        "it names that process's start time"
    );
    assert_eq!(
        identity.parent, THE_PARENT,
        "it names the parent the kernel recorded for it"
    );
    assert_eq!(
        identity.parent_started, THE_PARENTS_STARTED,
        "it names that parent's start time"
    );
    assert_eq!(
        identity.boot, A_BOOT,
        "it names the boot the writing ran in"
    );
    assert_eq!(
        values.get_str(FORCE_PROPERTY),
        None,
        "the caller's value carries no force word"
    );
    std::fs::remove_dir_all(fixture.root.as_path()).expect("the fixture goes");
}

/// What:
///  The force property is the version word and the nonce alone,
///  under the name a handler reads it at.
/// Why:
///  The word says a force was given and carries nothing else,
///  so a handler that finds the three values agreeing knows they are one request's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theForceProperty(A_NONCE).get(FORCE_PROPERTY)).toBe(`v1:${A_NONCE}`);
/// ```
#[test]
fn the_force_value_is_the_version_word_and_the_nonce_alone() {
    let values: NvList = the_force_property(A_NONCE).expect("the control's nonce is the grammar's");
    assert_eq!(values.iter().count(), 1, "the force word is one property");
    let word: String = String::from(values.get_str(FORCE_PROPERTY).expect("the force word"));
    assert_eq!(
        word,
        format!("v1:{A_NONCE}"),
        "the force word is the version word and the nonce"
    );
    assert_eq!(
        parse_force_property(word.as_str()),
        Ok(RequestNonce::parse(A_NONCE).expect("the control's nonce")),
        "the force word reads back as the nonce it carries"
    );
    assert_eq!(
        values.get_str(CALLER_PROPERTY),
        None,
        "the force word carries no caller"
    );
}

/// What:
///  A caller whose own record has gone is a refusal,
///  and its sentence names the process and what the read found.
/// Why:
///  A value naming a process that has gone is worse than none:
///  the handler declines the force word and files `caller-gone`,
///  so a request whose identity cannot be read is a request to refuse rather than to send.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => fixtureWithoutTheCaller.theCallersValue()).toThrow(/has gone/);
/// ```
#[test]
fn a_caller_whose_record_has_gone_is_refused_and_the_sentence_names_it() {
    let fixture: AFixtureWhere = AFixtureWhere::without_the_caller("values-the-intent-caller-gone");
    let said: String = fixture
        .the_callers_value()
        .expect_err("a caller no record answers for writes nothing");
    assert!(
        said.contains("has gone"),
        "the refusal names what the read found: {said}"
    );
    assert!(
        said.contains(&this_process().to_string()),
        "the refusal names the process it could not read: {said}"
    );
    assert!(
        said.contains("could not be written"),
        "the refusal says what the value could not do: {said}"
    );
    std::fs::remove_dir_all(fixture.root.as_path()).expect("the fixture goes");
}

/// What:
///  The boot identifier a caller's value carries is read from the file the caller names,
///  so a boot file that cannot be read refuses and the sentence names the file.
/// Why:
///  A handler on another boot declines a request whose numbers mean other processes there,
///  so a value written without the boot it ran in proves nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => theCallersPropertyReadUnder(A_NONCE, table, '/no/such/boot')).toThrow(/no-such-boot-file/);
/// ```
#[test]
fn a_boot_identifier_that_cannot_be_read_is_refused_and_the_sentence_names_the_file() {
    let fixture: AFixtureWhere = AFixtureWhere::under("values-the-intent-no-boot");
    let missing: PathBuf = fixture.root.join("no-such-boot-file");
    let said: String =
        the_callers_property_read_under(A_NONCE, fixture.table.as_path(), missing.as_path())
            .expect_err("a boot identifier that cannot be read writes nothing");
    assert!(
        said.contains("boot identifier"),
        "the refusal names what could not be read: {said}"
    );
    assert!(
        said.contains("no-such-boot-file"),
        "the refusal names the file it read: {said}"
    );
    std::fs::remove_dir_all(fixture.root.as_path()).expect("the fixture goes");
}

/// What:
///  A nonce no intent could carry is refused by both values,
///  so no value is ever written under another request's nonce.
/// Why:
///  The handler compares the three nonces,
///  and a value it cannot read authorizes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => theForceProperty('not-a-nonce')).toThrow(/nonce/);
/// ```
#[test]
fn a_nonce_no_intent_could_carry_is_refused_by_both_values() {
    let said: String =
        the_force_property("not-a-nonce").expect_err("a nonce no intent could carry is refused");
    assert!(
        said.contains("nonce"),
        "the refusal names the nonce: {said}"
    );
    let fixture: AFixtureWhere = AFixtureWhere::under("values-the-intent-bad-nonce");
    let refused: String = the_callers_property_read_under(
        "not-a-nonce",
        fixture.table.as_path(),
        fixture.boot.as_path(),
    )
    .expect_err("a nonce no intent could carry is refused");
    assert!(
        refused.contains("nonce"),
        "the refusal names the nonce: {refused}"
    );
    std::fs::remove_dir_all(fixture.root.as_path()).expect("the fixture goes");
}
