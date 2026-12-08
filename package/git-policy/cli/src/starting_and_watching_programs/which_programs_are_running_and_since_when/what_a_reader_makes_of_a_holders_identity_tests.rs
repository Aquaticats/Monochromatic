//! Controls of what a reader makes of the holder an identity names.

use super::*;
use crate::starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::{
    BOOT_SEPARATOR,
    split_identity,
};

/// The birth identity a process of this platform carries,
/// as a control states one.
const BIRTH: &str = "linux:8423337";

/// Another process's start,
/// which is what a reused number carries.
const ANOTHER_BIRTH: &str = "linux:8423338";

/// The boot this reader is in,
/// and a boot it is not.
const THIS_BOOT: &str = "5b86b6aed7c94d0f8a1b2c3d4e5f6071";
const ANOTHER_BOOT: &str = "1a2b3c4d5e6f708192a3b4c5d6e7f801";

/// The namespace this reader is in,
/// and one it is not.
const THIS_SCOPE: &str = "4026531836";
const ANOTHER_SCOPE: &str = "4026533000";

/// A machine this reader is on,
/// and one it is not.
const THIS_MACHINE: &str = "0123456789abcdef0123456789abcdef";
const ANOTHER_MACHINE: &str = "fedcba9876543210fedcba9876543210";

/// What this reader says about its own numbering,
/// which every control here starts from and one part of it changes.
fn the_readers_view() -> ReaderView<'static> {
    return ReaderView {
        boot: THIS_BOOT,
        scope: Some(THIS_SCOPE),
        machine: Some(THIS_MACHINE),
        procfs_agrees: true,
    };
}

/// What the platform answers about the process a control names.
#[derive(Clone, Copy)]
enum Asked {
    /// No process carries the number.
    NoProcess,
    /// A process carries the number and this start.
    BornWith(&'static str),
    /// The platform would not report on it.
    Refused,
}

/// A holder of this boot,
/// in this namespace and on this machine,
/// about whose process the platform answers `asked`.
fn judged(
    view: &ReaderView<'_>,
    identity: &str,
    asked: Asked,
) -> HolderState {
    let ask = |_pid: i64| {
        return match asked {
            Asked::NoProcess => Ok(None),
            Asked::BornWith(birth) => Ok(Some(String::from(birth))),
            Asked::Refused => Err(ProcessIdentityError::MalformedStat {
                pid: 4242,
            }),
        };
    };
    return holder_state_in(Some((4242, split_identity(identity))), view, &ask);
}

/// The identity this release writes for a process of this host.
fn identity_of_this_host() -> String {
    return format!(
        "{BIRTH}{}{THIS_BOOT}{}{THIS_SCOPE}{}{THIS_MACHINE}",
        BOOT_SEPARATOR, BOOT_SEPARATOR, BOOT_SEPARATOR
    );
}

/// A holder of this boot and namespace whose process still runs is running,
/// and one whose number carries another start is gone.
#[test]
fn a_process_of_this_boot_that_runs_is_running_and_a_reused_number_is_gone() {
    let view: ReaderView<'static> = the_readers_view();
    let identity: String = identity_of_this_host();
    assert_eq!(
        judged(&view, identity.as_str(), Asked::BornWith(BIRTH)),
        HolderState::Running
    );
    assert_eq!(
        judged(&view, identity.as_str(), Asked::NoProcess),
        HolderState::Gone
    );
    assert_eq!(
        judged(&view, identity.as_str(), Asked::BornWith(ANOTHER_BIRTH)),
        HolderState::Gone,
        "the number is reused by a process born since"
    );
}

/// A holder of another boot of this machine is gone,
/// because a boot that has ended ends every process in it.
#[test]
fn a_holder_of_another_boot_of_this_machine_is_gone() {
    let view: ReaderView<'static> = the_readers_view();
    let identity: String = format!(
        "{BIRTH}{}{ANOTHER_BOOT}{}{THIS_SCOPE}{}{THIS_MACHINE}",
        BOOT_SEPARATOR, BOOT_SEPARATOR, BOOT_SEPARATOR
    );
    assert_eq!(
        judged(&view, identity.as_str(), Asked::BornWith(BIRTH)),
        HolderState::Gone,
        "no process of an ended boot runs, whatever a number here says"
    );
}

/// A record of another machine is never gone,
/// because no boot of this host says anything about it.
#[test]
fn a_holder_of_another_machine_is_unknown() {
    let view: ReaderView<'static> = the_readers_view();
    let identity: String = format!(
        "{BIRTH}{}{THIS_BOOT}{}{THIS_SCOPE}{}{ANOTHER_MACHINE}",
        BOOT_SEPARATOR, BOOT_SEPARATOR, BOOT_SEPARATOR
    );
    assert_eq!(
        judged(&view, identity.as_str(), Asked::NoProcess),
        HolderState::Unknown(WhyUnknown::AnotherMachine)
    );
}

/// A machine part that is not the kind of text a machine ID is cannot be compared.
#[test]
fn a_machine_part_of_another_shape_is_unknown() {
    let view: ReaderView<'static> = the_readers_view();
    let identity: String = format!(
        "{BIRTH}{}{THIS_BOOT}{}{THIS_SCOPE}{}not-a-machine",
        BOOT_SEPARATOR, BOOT_SEPARATOR, BOOT_SEPARATOR
    );
    assert_eq!(
        judged(&view, identity.as_str(), Asked::NoProcess),
        HolderState::Unknown(WhyUnknown::MachineShape)
    );
}

/// A record that names another boot and no machine cannot be told from another machine's,
/// when this reader has a machine ID of its own.
#[test]
fn a_holder_of_a_boot_that_names_no_machine_is_unknown_when_this_reader_has_one() {
    let view: ReaderView<'static> = the_readers_view();
    let identity: String = format!(
        "{BIRTH}{}{ANOTHER_BOOT}{}{THIS_SCOPE}",
        BOOT_SEPARATOR, BOOT_SEPARATOR
    );
    assert_eq!(
        judged(&view, identity.as_str(), Asked::NoProcess),
        HolderState::Unknown(WhyUnknown::BootOfNoMachine)
    );
    let machine_less: ReaderView<'static> = ReaderView {
        machine: None,
        ..view
    };
    assert_eq!(
        judged(&machine_less, identity.as_str(), Asked::NoProcess),
        HolderState::Gone,
        "a reader with no machine keeps the earlier reading"
    );
}

/// A boot in a spelling the kernel does not write is no boot this reader can compare,
/// rather than another boot.
#[test]
fn a_boot_part_of_another_shape_is_unknown() {
    let view: ReaderView<'static> = the_readers_view();
    let identity: String = format!(
        "{BIRTH}{}{}{}{THIS_SCOPE}{}{THIS_MACHINE}",
        BOOT_SEPARATOR, BOOT_SEPARATOR, "5b86b6ae-d7c9-4d0f-8a1b-2c3d4e5f6071", BOOT_SEPARATOR
    );
    assert_eq!(
        judged(&view, identity.as_str(), Asked::NoProcess),
        HolderState::Unknown(WhyUnknown::BootShape)
    );
}

/// A namespace in a spelling that is not the number the link reads cannot be compared.
#[test]
fn a_namespace_part_of_another_shape_is_unknown() {
    let view: ReaderView<'static> = the_readers_view();
    let identity: String = format!(
        "{BIRTH}{}{THIS_BOOT}{}pid:[{THIS_SCOPE}]{}{THIS_MACHINE}",
        BOOT_SEPARATOR, BOOT_SEPARATOR, BOOT_SEPARATOR
    );
    assert_eq!(
        judged(&view, identity.as_str(), Asked::NoProcess),
        HolderState::Unknown(WhyUnknown::ScopeShape)
    );
}

/// A boot this reader cannot read is no proof of another boot.
#[test]
fn a_boot_this_reader_cannot_read_is_unknown() {
    let unread: ReaderView<'static> = ReaderView {
        boot: "",
        ..the_readers_view()
    };
    assert_eq!(
        judged(&unread, identity_of_this_host().as_str(), Asked::NoProcess),
        HolderState::Unknown(WhyUnknown::BootNotReadHere)
    );
}

/// A `/proc` that numbers this reader as another process numbers the holder just as badly,
/// so its own record is what lets the number decide.
#[test]
fn a_proc_that_does_not_agree_with_this_reader_is_unknown() {
    let disagreeing: ReaderView<'static> = ReaderView {
        procfs_agrees: false,
        ..the_readers_view()
    };
    assert_eq!(
        judged(
            &disagreeing,
            identity_of_this_host().as_str(),
            Asked::NoProcess
        ),
        HolderState::Unknown(WhyUnknown::ProcfsDoesNotAgree)
    );
}

/// A namespace that is not this reader's leaves the process number meaningless here.
#[test]
fn a_holder_of_another_namespace_is_unknown() {
    let view: ReaderView<'static> = the_readers_view();
    let identity: String = format!(
        "{BIRTH}{}{THIS_BOOT}{}{ANOTHER_SCOPE}{}{THIS_MACHINE}",
        BOOT_SEPARATOR, BOOT_SEPARATOR, BOOT_SEPARATOR
    );
    assert_eq!(
        judged(&view, identity.as_str(), Asked::NoProcess),
        HolderState::Unknown(WhyUnknown::AnotherNamespace)
    );
}

/// A start that is not one this platform writes cannot be compared with a process.
#[test]
fn a_start_of_another_shape_is_unknown() {
    let view: ReaderView<'static> = the_readers_view();
    let identity: String = format!(
        "linux:8423337x{}{THIS_BOOT}{}{THIS_SCOPE}{}{THIS_MACHINE}",
        BOOT_SEPARATOR, BOOT_SEPARATOR, BOOT_SEPARATOR
    );
    assert_eq!(
        judged(&view, identity.as_str(), Asked::NoProcess),
        HolderState::Unknown(WhyUnknown::BirthShape)
    );
}

/// A platform that will not report on the process proves nothing about it.
#[test]
fn a_refusal_to_report_on_the_process_is_unknown() {
    let view: ReaderView<'static> = the_readers_view();
    assert_eq!(
        judged(&view, identity_of_this_host().as_str(), Asked::Refused),
        HolderState::Unknown(WhyUnknown::PlatformRefused)
    );
}

/// A record that names no process at all decides nothing,
/// as it always did.
#[test]
fn a_record_that_names_no_process_is_unknown() {
    let view: ReaderView<'static> = the_readers_view();
    let ask = |_pid: i64| return Ok(None);
    assert_eq!(
        holder_state_in(None, &view, &ask),
        HolderState::Unknown(WhyUnknown::NoProcessNamed)
    );
}

/// A holder of another machine,
/// of another boot with no machine,
/// or a record naming nothing is elsewhere,
/// and one of this machine and boot is here.
#[test]
fn a_holder_is_elsewhere_when_no_boot_of_this_machine_says_anything_about_it() {
    let view: ReaderView<'static> = the_readers_view();
    assert!(!holder_is_elsewhere_in(
        Some((4242, split_identity(identity_of_this_host().as_str()))),
        &view
    ));
    let another_machine: String = format!(
        "{BIRTH}{}{THIS_BOOT}{}{THIS_SCOPE}{}{ANOTHER_MACHINE}",
        BOOT_SEPARATOR, BOOT_SEPARATOR, BOOT_SEPARATOR
    );
    assert!(holder_is_elsewhere_in(
        Some((4242, split_identity(another_machine.as_str()))),
        &view
    ));
    let another_boot: String = format!(
        "{BIRTH}{}{ANOTHER_BOOT}{}{THIS_SCOPE}",
        BOOT_SEPARATOR, BOOT_SEPARATOR
    );
    assert!(holder_is_elsewhere_in(
        Some((4242, split_identity(another_boot.as_str()))),
        &view
    ));
    assert!(holder_is_elsewhere_in(None, &view));
}
