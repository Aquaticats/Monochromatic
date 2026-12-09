//! Controls of the parts an identity is spelled in and of the facts a reader compares them with.

use super::*;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::path::PathBuf;

/// A machine ID this host's controls may use as their own,
/// and one that is valid but another machine's.
const A_MACHINE: &str = "0123456789abcdef0123456789abcdef";
const ANOTHER_MACHINE: &str = "fedcba9876543210fedcba9876543210";

/// A boot ID of the shape the kernel writes,
/// which is no boot of this host unless the host says so.
const A_BOOT: &str = "5b86b6aed7c94d0f8a1b2c3d4e5f6071";

/// What `is_boot_id` reads as a boot and what it does not.
#[test]
fn a_boot_id_is_thirty_two_lowercase_hexadecimal_digits_and_nothing_else() {
    assert!(is_boot_id(A_BOOT));
    assert!(!is_boot_id("0123456789ABCDEF0123456789ABCDEF"), "capitals");
    assert!(
        !is_boot_id("01234567-89ab-cdef-0123-456789abcdef"),
        "dashes"
    );
    assert!(!is_boot_id(""), "empty");
    assert!(!is_boot_id("0123456789abcdef0123456789abcde"), "short");
    assert!(!is_boot_id("0123456789abcdef0123456789abcdefa"), "long");
    assert!(!is_boot_id("g123456789abcdef0123456789abcdef"), "no digit");
}

/// What `is_machine_id` reads as a machine and what it does not.
#[test]
fn a_machine_id_is_a_boot_id_that_names_a_machine() {
    assert!(is_machine_id(A_MACHINE));
    assert!(
        !is_machine_id("00000000000000000000000000000000"),
        "all zero"
    );
    assert!(!is_machine_id("uninitialized"), "a fresh image");
    assert!(!is_machine_id(""), "empty");
}

/// A PID namespace is digits,
/// which is the number inside the link's `pid:[...]`.
#[test]
fn a_pid_namespace_is_digits_and_nothing_else() {
    assert!(is_pid_scope("4026531836"));
    assert!(!is_pid_scope(""));
    assert!(!is_pid_scope("pid:[4026531836]"));
    assert!(!is_pid_scope("4026531836 "));
}

/// The namespace number the link reads is what an identity carries,
/// and a text of another shape is no namespace.
#[test]
fn the_namespace_of_a_link_is_the_number_inside_it() {
    assert_eq!(
        scope_of_link("pid:[4026531836]"),
        Some(String::from("4026531836"))
    );
    assert_eq!(scope_of_link("pid:[not a number]"), None);
    assert_eq!(scope_of_link("/proc/self/ns/pid"), None);
}

/// This process's namespace is the one its own link names.
#[test]
fn the_namespace_of_this_process_is_the_number_its_link_holds() {
    let link: String = std::fs::read_link("/proc/self/ns/pid")
        .expect("a Linux host names the namespace")
        .to_string_lossy()
        .into_owned();
    assert_eq!(current_pid_scope(), scope_of_link(link.as_str()).as_deref());
}

/// This host's reader view is either a value of the right shape or an absent one,
/// never a text of another shape.
#[test]
fn the_view_of_this_process_holds_a_boot_a_namespace_and_a_machine_of_their_own_shapes() {
    let view: ReaderView<'static> = current_reader_view();
    assert!(
        view.boot.is_empty() || is_boot_id(view.boot),
        "a boot or nothing: {}",
        view.boot
    );
    assert!(
        view.scope.is_none_or(is_pid_scope),
        "a namespace or nothing: {:?}",
        view.scope
    );
    assert!(
        view.machine.is_none_or(is_machine_id),
        "a machine or nothing: {:?}",
        view.machine
    );
    assert!(
        view.procfs_agrees,
        "this process reads its own number in its own /proc"
    );
}

/// A machine ID is taken from the first place that holds one and from no place that does not.
#[test]
fn the_first_machine_id_of_the_usual_places_is_the_one_read() {
    let root: PathBuf = fixture("holder-parts-machine-id");
    let missing: PathBuf = root.join("missing");
    let uninitialised: PathBuf = root.join("uninitialised");
    std::fs::write(uninitialised.as_path(), b"uninitialized\n").expect("written");
    let machine: PathBuf = root.join("machine-id");
    std::fs::write(machine.as_path(), format!("{A_MACHINE}\n").as_bytes()).expect("written");
    let another: PathBuf = root.join("another");
    std::fs::write(another.as_path(), format!("{ANOTHER_MACHINE}\n").as_bytes()).expect("written");
    assert_eq!(machine_id_from(&[]), "", "no place holds one");
    assert_eq!(
        machine_id_from(&[missing.as_path(), uninitialised.as_path()]),
        ""
    );
    assert_eq!(
        machine_id_from(&[
            missing.as_path(),
            uninitialised.as_path(),
            machine.as_path(),
            another.as_path(),
        ]),
        A_MACHINE,
        "the first place that holds one wins"
    );
    remove(root.as_path());
}

/// The parts of an identity are read from their order,
/// and a part a writer left out is absent rather than empty.
#[test]
fn an_identity_is_split_into_the_parts_its_writer_wrote() {
    let birth: &str = "linux:8423337";
    assert_eq!(
        split_identity(birth),
        HolderParts {
            birth,
            boot: None,
            scope: None,
            machine: None,
        }
    );
    assert_eq!(
        split_identity(format!("{birth}{BOOT_SEPARATOR}{A_BOOT}").as_str()),
        HolderParts {
            birth,
            boot: Some(A_BOOT),
            scope: None,
            machine: None,
        }
    );
    assert_eq!(
        split_identity(
            format!("{birth}{BOOT_SEPARATOR}{A_BOOT}{BOOT_SEPARATOR}4026531836").as_str()
        ),
        HolderParts {
            birth,
            boot: Some(A_BOOT),
            scope: Some("4026531836"),
            machine: None,
        },
        "a writer that could name no machine leaves that part off"
    );
    assert_eq!(
        split_identity(
            format!(
                "{birth}{BOOT_SEPARATOR}{A_BOOT}{BOOT_SEPARATOR}4026531836{BOOT_SEPARATOR}{A_MACHINE}"
            )
            .as_str()
        ),
        HolderParts {
            birth,
            boot: Some(A_BOOT),
            scope: Some("4026531836"),
            machine: Some(A_MACHINE),
        }
    );
}

/// The PID a `/proc` record names is its first field,
/// and a record of another number or of no number is not this process's.
#[test]
fn the_number_in_a_proc_record_is_read_and_compared_with_the_process_itself() {
    let own: u32 = 4242;
    assert_eq!(
        pid_of_stat(format!("{own} (cli) S 1 2 3").as_bytes()),
        Some(4242)
    );
    assert_eq!(pid_of_stat(b""), None);
    assert_eq!(pid_of_stat(b" (cli) S"), None);
    assert!(check_procfs_view(format!("{own} (cli) S 1 2 3").as_bytes(), own).is_ok());
    assert!(matches!(
        check_procfs_view(b"1 (init) S 0 1 1", own),
        Err(ProcessIdentityError::ProcMismatch {
            procfs: 1,
            own: 4242
        })
    ));
    assert!(matches!(
        check_procfs_view(b"", own),
        Err(ProcessIdentityError::MalformedStat { .. })
    ));
    assert!(procfs_agrees_with(
        Ok(format!("{own} (cli) S 1").into_bytes()),
        own
    ));
    assert!(!procfs_agrees_with(
        Err(std::io::Error::from_raw_os_error(2)),
        own
    ));
}
