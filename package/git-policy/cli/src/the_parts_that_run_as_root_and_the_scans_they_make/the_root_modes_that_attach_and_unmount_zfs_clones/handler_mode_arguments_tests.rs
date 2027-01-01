//! What:
//!  Controls of the handler's argument grammar:
//!  the default invocation,
//!  each mode word,
//!  the adoption's three options in any order,
//!  and every refusal with the argument it names.
//! Why:
//!  The grammar is the only door into a root program,
//!  so a word that slips through becomes a mode nobody asked for;
//!  each control shows one answer of the door
//!  (`handler_mode_arguments`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(parse([])).toEqual({ kind: 'sweep' });
//! expect(() => parse(['sweep'])).toThrow(ArgumentRefusal.UnknownMode);
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use super::parse;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_install_paths::version_line;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_install_paths::{
    ROOT_MODE_INSTALL_PATH,
    ZEDLET_INSTALL_PATH,
    root_modes_name,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_mode_argument_refusals::ArgumentRefusal;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_mode_arguments_requests::WriteBootUnitsRequest;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_mode_arguments_requests::{
    HandlerMode,
    HolderScanInvocation,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_mode_words::{
    CHECKOUT_OPTION,
    DATASET_OPTION,
    DEVICE_OPTION,
    HELP_WORD,
    INODE_OPTION,
    MODE_WORDS,
    NONCE_OPTION,
    PRINT_OPTION,
    REPLACE_OPTION,
    VERSION_WORD,
    usage,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::root_mode_names::ZEDLET_START_NAME;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use monochromatic_zfs_request_to_openzfs_kernel_device::DEVICE_PATH;
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;

/// The arguments of one invocation,
/// as the kernel hands them over.
fn arguments(words: &[&str]) -> Vec<OsString> {
    return words
        .iter()
        .map(|word| return OsString::from(*word))
        .collect();
}

/// The adoption a complete invocation asks for.
fn adoption() -> HandlerMode {
    return HandlerMode::AdoptWorktreeParent(
        crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_mode_arguments_requests::AdoptRequest {
            checkout: PathBuf::from(control_home("user", "Monochromatic")),
            device: 66306,
            inode: 1_234_567,
        },
    );
}

/// No word at all is the sweep the zedlet's own start reads.
#[test]
fn no_argument_is_the_sweep() {
    assert_eq!(parse(&arguments(&[])), Ok(HandlerMode::AttachingSweep));
}

/// Each mode word is the mode it names,
/// and the help and version words are their own answers.
#[test]
fn every_mode_word_reads_as_its_mode() {
    assert_eq!(
        parse(&arguments(&["boot-reconcile"])),
        Ok(HandlerMode::BootReconcile)
    );
    assert_eq!(
        parse(&arguments(&["start-probe"])),
        Ok(HandlerMode::StartProbe)
    );
    assert_eq!(
        parse(&arguments(&["shutdown-unmount"])),
        Ok(HandlerMode::ShutdownUnmount)
    );
    assert_eq!(parse(&arguments(&[HELP_WORD])), Ok(HandlerMode::Help));
    assert_eq!(parse(&arguments(&[VERSION_WORD])), Ok(HandlerMode::Version));
    assert_eq!(
        MODE_WORDS,
        [
            "boot-reconcile",
            "start-probe",
            "shutdown-unmount",
            "holder-scan",
            "adopt-worktree-parent",
            "record-checkout",
            "mount-path-descendant",
            "write-boot-units"
        ]
    );
}

/// The holder scan reads its dataset and its optional nonce,
/// and refuses a missing,
/// repeated or unreadable one.
#[test]
fn the_holder_scan_reads_its_dataset_and_its_nonce() {
    let wanted = HandlerMode::HolderScan(HolderScanInvocation {
        dataset: String::from("zpcachyos/nosnap/clones/one"),
        nonce: None,
    });
    assert_eq!(
        parse(&arguments(&[
            "holder-scan",
            DATASET_OPTION,
            "zpcachyos/nosnap/clones/one"
        ])),
        Ok(wanted)
    );
    let nonce: &str = "00112233445566778899aabbccddeeff";
    let named = HandlerMode::HolderScan(HolderScanInvocation {
        dataset: String::from("zpcachyos/nosnap/clones/one"),
        nonce: Some(RequestNonce::parse(nonce).expect("the fixture nonce is one")),
    });
    assert_eq!(
        parse(&arguments(&[
            "holder-scan",
            NONCE_OPTION,
            nonce,
            DATASET_OPTION,
            "zpcachyos/nosnap/clones/one"
        ])),
        Ok(named.clone())
    );
    assert_eq!(
        parse(&arguments(&[
            "holder-scan",
            DATASET_OPTION,
            "zpcachyos/nosnap/clones/one",
            NONCE_OPTION,
            nonce
        ])),
        Ok(named)
    );
    assert_eq!(
        parse(&arguments(&["holder-scan", NONCE_OPTION, nonce])),
        Err(ArgumentRefusal::MissingOption {
            option: DATASET_OPTION
        })
    );
    assert_eq!(
        parse(&arguments(&["holder-scan", NONCE_OPTION])),
        Err(ArgumentRefusal::MissingValue {
            option: NONCE_OPTION
        })
    );
    assert_eq!(
        parse(&arguments(&[
            "holder-scan",
            DATASET_OPTION,
            "a",
            DATASET_OPTION,
            "b"
        ])),
        Err(ArgumentRefusal::RepeatedOption {
            option: DATASET_OPTION
        })
    );
    assert_eq!(
        parse(&arguments(&[
            "holder-scan",
            DATASET_OPTION,
            "pool/one",
            NONCE_OPTION,
            nonce,
            NONCE_OPTION,
            nonce
        ])),
        Err(ArgumentRefusal::RepeatedOption {
            option: NONCE_OPTION
        })
    );
    let refusal: ArgumentRefusal = parse(&arguments(&[
        "holder-scan",
        DATASET_OPTION,
        "pool/one@snapshot",
    ]))
    .expect_err("a snapshot is no dataset name");
    assert!(
        matches!(refusal, ArgumentRefusal::DatasetName { .. }),
        "{refusal:?}"
    );
    assert!(refusal.message().contains("@"), "{}", refusal.message());
    for typed in [
        "00112233445566778899AABBCCDDEEFF",
        "00112233445566778899aabbccddee",
        "zz112233445566778899aabbccddeeff",
    ] {
        let not_a_nonce: ArgumentRefusal = parse(&arguments(&[
            "holder-scan",
            DATASET_OPTION,
            "pool/one",
            NONCE_OPTION,
            typed,
        ]))
        .expect_err("a nonce is 32 lowercase hex digits");
        assert!(
            matches!(not_a_nonce, ArgumentRefusal::Nonce { .. }),
            "{typed}: {not_a_nonce:?}"
        );
    }
    assert_eq!(
        parse(&arguments(&["holder-scan", "--force", "/a"])),
        Err(ArgumentRefusal::UnexpectedArgument {
            word: String::from("--force")
        })
    );
}

/// The record mode reads its checkout and its optional replacement token,
/// and the mount mode reads one dataset,
/// each option once and in any order.
#[test]
fn the_two_new_modes_read_their_options() {
    let recorded = HandlerMode::RecordCheckout(crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_mode_arguments_requests::RecordCheckoutRequest {
        checkout: PathBuf::from(control_home("user", "Monochromatic")),
        replace: None,
    });
    assert_eq!(
        parse(&arguments(&[
            "record-checkout",
            CHECKOUT_OPTION,
            control_home("user", "Monochromatic")
        ])),
        Ok(recorded)
    );
    let replacing = HandlerMode::RecordCheckout(crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_mode_arguments_requests::RecordCheckoutRequest {
        checkout: PathBuf::from(control_home("user", "Monochromatic")),
        replace: Some(String::from("9876543210987654321")),
    });
    assert_eq!(
        parse(&arguments(&[
            "record-checkout",
            REPLACE_OPTION,
            "9876543210987654321",
            CHECKOUT_OPTION,
            control_home("user", "Monochromatic")
        ])),
        Ok(replacing)
    );
    assert_eq!(
        parse(&arguments(&["record-checkout", REPLACE_OPTION, "1"])),
        Err(ArgumentRefusal::MissingOption {
            option: CHECKOUT_OPTION
        })
    );
    assert_eq!(
        parse(&arguments(&[
            "record-checkout",
            CHECKOUT_OPTION,
            "/a",
            CHECKOUT_OPTION,
            "/b"
        ])),
        Err(ArgumentRefusal::RepeatedOption {
            option: CHECKOUT_OPTION
        })
    );
    assert_eq!(
        parse(&arguments(&["record-checkout", CHECKOUT_OPTION])),
        Err(ArgumentRefusal::MissingValue {
            option: CHECKOUT_OPTION
        })
    );
    assert_eq!(
        parse(&arguments(&["record-checkout", "--force", "/a"])),
        Err(ArgumentRefusal::UnexpectedArgument {
            word: String::from("--force")
        })
    );
    let mounted = HandlerMode::MountPathDescendant(crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_mode_arguments_requests::MountPathDescendantRequest {
        dataset: String::from("zpcachyos/nosnap/vm-builder-output"),
    });
    assert_eq!(
        parse(&arguments(&[
            "mount-path-descendant",
            DATASET_OPTION,
            "zpcachyos/nosnap/vm-builder-output"
        ])),
        Ok(mounted)
    );
    assert_eq!(
        parse(&arguments(&["mount-path-descendant"])),
        Err(ArgumentRefusal::MissingOption {
            option: DATASET_OPTION
        })
    );
    assert_eq!(
        parse(&arguments(&[
            "mount-path-descendant",
            DATASET_OPTION,
            "a",
            DATASET_OPTION,
            "b"
        ])),
        Err(ArgumentRefusal::RepeatedOption {
            option: DATASET_OPTION
        })
    );
    assert_eq!(
        parse(&arguments(&[
            "mount-path-descendant",
            CHECKOUT_OPTION,
            "/a"
        ])),
        Err(ArgumentRefusal::UnexpectedArgument {
            word: String::from(CHECKOUT_OPTION)
        })
    );
    let pool: ArgumentRefusal = parse(&arguments(&[
        "mount-path-descendant",
        DATASET_OPTION,
        "pool/one@snapshot",
    ]))
    .expect_err("a snapshot is no dataset name");
    let ArgumentRefusal::DatasetName {
        mode,
        ..
    } = &pool
    else {
        panic!("a snapshot is no dataset name: {pool:?}");
    };
    assert_eq!(mode, &"mount-path-descendant");
    assert!(
        pool.message().contains("the nested dataset's full name"),
        "the sentence is the mode's own: {}",
        pool.message()
    );
}

/// The adoption's three options read as one request,
/// in the order the help gives them and in another order.
#[test]
fn the_adoption_reads_its_three_options_in_any_order() {
    assert_eq!(
        parse(&arguments(&[
            "adopt-worktree-parent",
            CHECKOUT_OPTION,
            control_home("user", "Monochromatic"),
            DEVICE_OPTION,
            "66306",
            INODE_OPTION,
            "1234567"
        ])),
        Ok(adoption())
    );
    assert_eq!(
        parse(&arguments(&[
            "adopt-worktree-parent",
            INODE_OPTION,
            "1234567",
            DEVICE_OPTION,
            "66306",
            CHECKOUT_OPTION,
            control_home("user", "Monochromatic")
        ])),
        Ok(adoption())
    );
}

/// What:
///  The usage's first line is a spelling that works when typed,
///  and its closing sentences say who installs the root-owned file and when.
/// Why:
///   The words follow whatever path starts the program,
///  so the usage naming them alone prints a command Git answers as an unknown word,
///  and a usage claiming the file is installed states paths no release creates
///  (`doc/decision/cli-git-alpha-46-release-pass-four-answers.md`,
///  "How the root modes' usage reads").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(usage().split('\n')[0]).toBe('usage: <file> monochromatic-git-policy-cli zfs-root <mode>');
/// ```
#[test]
fn the_usage_opens_with_the_spelling_that_works_and_says_who_installs_the_file() {
    let text: String = usage();
    let first: &str = text.lines().next().expect("the usage has a first line");
    assert_eq!(first, format!("usage: <file> {} <mode>", root_modes_name()));
    assert!(
        !text.contains("[mode]"),
        "no line offers a mode in brackets: {text}"
    );
    assert!(
        text.contains(ROOT_MODE_INSTALL_PATH),
        "the usage names the root-owned file's path: {text}"
    );
    assert!(
        text.contains("Plan step 19's setup installs"),
        "the usage says who installs the file: {text}"
    );
    assert!(
        text.contains("no release installs it yet"),
        "the usage says no release installs the file yet: {text}"
    );
    assert!(
        text.contains(ZEDLET_START_NAME),
        "the usage names the ZED event's own file name: {text}"
    );
}

/// The usage names the program,
/// every mode word,
/// both installed paths and the device the request modes open.
#[test]
fn the_usage_names_the_modes_the_paths_and_the_device() {
    let text: String = usage();
    for word in MODE_WORDS {
        assert!(text.contains(word), "the usage names {word}: {text}");
    }
    assert!(text.contains(ROOT_MODE_INSTALL_PATH), "{text}");
    assert!(
        text.contains(&root_modes_name()),
        "the usage opens with the words: {text}"
    );
    assert!(
        text.contains(crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::root_mode_names::ZEDLET_START_NAME),
        "the usage names the ZED event's own file name: {text}"
    );
    assert!(text.contains(DEVICE_PATH), "{text}");
}

/// What:
///  The usage names the sweep by ZED's own spelling,
///  and no row under the words names it.
/// Why:
///   Every row below the first line hangs under `... zfs-root <mode>`,
///  so a row there is a mode word,
///  and `zfs-root` with no mode word after it is refused:
///  the sweep is the history event link ZED starts with no argument,
///  never a word a person types after the group word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(usage()).not.toContain('(no argument)');
/// expect(rows(usage()).every((word) => MODE_WORDS.includes(word))).toBe(true);
/// ```
#[test]
fn the_sweep_is_named_by_the_zed_start_and_never_by_a_row_under_the_words() {
    let text: String = usage();
    assert!(
        !text.contains("(no argument)"),
        "no row offers the sweep where a mode word belongs: {text}"
    );
    let mut rows: usize = 0;
    for rest in text
        .lines()
        .skip(1)
        .filter_map(|line| return line.strip_prefix("  "))
    {
        if rest.is_empty() || rest.starts_with(' ') {
            continue;
        }
        rows += 1;
        let word: &str = rest.split(' ').next().expect("a row opens with a word");
        assert!(
            word == HELP_WORD || word == VERSION_WORD || MODE_WORDS.contains(&word),
            "the row `{rest}` names no word the grammar accepts: {text}"
        );
    }
    assert!(
        rows >= MODE_WORDS.len(),
        "every mode row is found: {rows} rows in {text}"
    );
    assert!(
        text.contains(&format!(
            "ZED starts {ZEDLET_INSTALL_PATH} with no argument"
        )),
        "the sweep is named by ZED's own start: {text}"
    );
    assert!(
        text.contains("Every mode with a word is reached through the words"),
        "the closing sentence says which modes the words reach: {text}"
    );
}

/// The shutdown-unmount row says what the mode does now,
/// and never that this build refuses it,
/// because the mode runs the pass plan step 19's gate unit stops with
/// (`shutdown_unmount_mode.rs`,
/// `run`),
/// and a row still naming a step would send a person to look for code in their binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const row = usage().split('\n').find((line) => line.trimStart().startsWith('shutdown-unmount '));
/// expect(row).toContain('the mounts this boot verified');
/// ```
#[test]
fn the_shutdown_unmount_row_says_what_the_mode_does() {
    let text: String = usage();
    let row: &str = text
        .lines()
        .find(|line| return line.trim_start().starts_with("shutdown-unmount "))
        .expect("the usage names the shutdown mode");
    assert!(
        row.contains("unmounts the mounts this boot verified"),
        "the row says what the mode does: {row}"
    );
    assert!(
        row.contains("readiness withdrawn first"),
        "and names the order the design fixes: {row}"
    );
    assert!(
        row.contains("the gate's ExecStopPost"),
        "and the unit line that runs it: {row}"
    );
    assert!(
        !row.contains("refuses"),
        "and never that this build refuses the mode: {row}"
    );
    assert!(
        !row.contains("plan step"),
        "nor a plan step a person would read as work still owed: {row}"
    );
}

/// The version line names the program and this build's release.
#[test]
fn the_version_line_names_the_words_and_the_release() {
    assert_eq!(
        version_line(),
        format!("{} {}", root_modes_name(), env!("CARGO_PKG_VERSION"))
    );
}

/// A leading word that is no mode is refused as that word,
/// and the answer lists the modes this build has.
#[test]
fn an_unknown_mode_is_refused_by_its_word() {
    let refusal: ArgumentRefusal = parse(&arguments(&["sweep"]))
        .expect_err("`sweep` is not the word for the default invocation");
    assert_eq!(
        refusal,
        ArgumentRefusal::UnknownMode {
            word: String::from("sweep")
        }
    );
    let message: String = refusal.message();
    assert!(message.contains("`sweep`"), "{message}");
    for word in MODE_WORDS {
        assert!(
            message.contains(word),
            "the refusal says which modes exist, and it lacks {word}: {message}"
        );
    }
}

/// A mode takes no extra word.
#[test]
fn a_word_a_mode_does_not_take_is_refused() {
    assert_eq!(
        parse(&arguments(&["boot-reconcile", "--force"])),
        Err(ArgumentRefusal::UnexpectedArgument {
            word: String::from("--force")
        })
    );
    assert_eq!(
        parse(&arguments(&[HELP_WORD, "boot-reconcile"])),
        Err(ArgumentRefusal::UnexpectedArgument {
            word: String::from("boot-reconcile")
        })
    );
}

/// An option at the end has no value,
/// and the refusal names the option.
#[test]
fn an_option_without_a_value_is_refused() {
    let refusal: ArgumentRefusal = parse(&arguments(&["adopt-worktree-parent", CHECKOUT_OPTION]))
        .expect_err("the option has no value");
    assert_eq!(
        refusal,
        ArgumentRefusal::MissingValue {
            option: CHECKOUT_OPTION
        }
    );
    assert!(refusal.message().contains(CHECKOUT_OPTION), "{refusal:?}");
}

/// An option given twice,
/// or an option of the adoption that is missing,
/// is refused rather than guessed.
#[test]
fn a_repeated_or_missing_option_is_refused() {
    assert_eq!(
        parse(&arguments(&[
            "adopt-worktree-parent",
            CHECKOUT_OPTION,
            "/a",
            CHECKOUT_OPTION,
            "/b",
            DEVICE_OPTION,
            "1",
            INODE_OPTION,
            "2"
        ])),
        Err(ArgumentRefusal::RepeatedOption {
            option: CHECKOUT_OPTION
        })
    );
    assert_eq!(
        parse(&arguments(&[
            "adopt-worktree-parent",
            CHECKOUT_OPTION,
            "/a",
            DEVICE_OPTION,
            "1"
        ])),
        Err(ArgumentRefusal::MissingOption {
            option: INODE_OPTION
        })
    );
    assert_eq!(
        parse(&arguments(&[
            "adopt-worktree-parent",
            DEVICE_OPTION,
            "1",
            INODE_OPTION,
            "2"
        ])),
        Err(ArgumentRefusal::MissingOption {
            option: CHECKOUT_OPTION
        })
    );
}

/// A device or inode that is not decimal digits is refused with what was typed.
#[test]
fn a_value_that_is_no_decimal_count_is_refused() {
    for typed in ["0x10", "-1", "+1", "1_000", "", "6.5"] {
        let refusal: ArgumentRefusal = parse(&arguments(&[
            "adopt-worktree-parent",
            CHECKOUT_OPTION,
            "/a",
            DEVICE_OPTION,
            typed,
            INODE_OPTION,
            "2",
        ]))
        .expect_err("a value that is no decimal count");
        assert_eq!(
            refusal,
            ArgumentRefusal::OptionNotACount {
                option: DEVICE_OPTION,
                text: String::from(typed)
            }
        );
        assert!(
            refusal.message().contains(typed),
            "the refusal quotes what was typed: {refusal:?}"
        );
    }
}

/// An argument that is not text is refused by its place,
/// which is how a name the shell produced but the kernel did not keep as text is answered.
#[test]
fn an_argument_that_is_not_text_is_refused_by_its_place() {
    let mut words: Vec<OsString> = arguments(&["adopt-worktree-parent", CHECKOUT_OPTION]);
    words.push(OsString::from_vec(vec![0x2f, 0xff, 0xfe]));
    assert_eq!(
        parse(words.as_slice()),
        Err(ArgumentRefusal::NotText {
            place: 3
        })
    );
}

/// What:
///  The boot-units write reads its checkout and its two flags,
///  each once and in any order,
///  and refuses a repeated flag,
///  a missing value and a word it does not take.
/// Why:
///  the flag set is the person's choice of what this run does,
///  so a repeated one would leave which was meant,
///  and the checkout is the folder the units' lines name,
///  which the mode compares with the route's record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parse(arguments(['write-boot-units', '--checkout', '/repo', '--print']))).toEqual({ kind: 'write-boot-units', request: { checkout: '/repo', print: true, replace: false } });
/// ```
#[test]
fn the_boot_units_write_reads_its_checkout_and_its_flags() {
    assert_eq!(
        parse(&arguments(&[
            "write-boot-units",
            CHECKOUT_OPTION,
            control_home("user", "Monochromatic"),
            PRINT_OPTION,
        ])),
        Ok(HandlerMode::WriteBootUnits(WriteBootUnitsRequest {
            checkout: PathBuf::from(control_home("user", "Monochromatic")),
            print: true,
            replace: false,
        }))
    );
    assert_eq!(
        parse(&arguments(&[
            "write-boot-units",
            REPLACE_OPTION,
            CHECKOUT_OPTION,
            control_home("user", "Monochromatic"),
        ])),
        Ok(HandlerMode::WriteBootUnits(WriteBootUnitsRequest {
            checkout: PathBuf::from(control_home("user", "Monochromatic")),
            print: false,
            replace: true,
        }))
    );
    assert_eq!(
        parse(&arguments(&[
            "write-boot-units",
            CHECKOUT_OPTION,
            control_home("user", "Monochromatic"),
            PRINT_OPTION,
            PRINT_OPTION,
        ])),
        Err(ArgumentRefusal::RepeatedOption {
            option: PRINT_OPTION
        })
    );
    assert_eq!(
        parse(&arguments(&["write-boot-units", PRINT_OPTION])),
        Err(ArgumentRefusal::MissingOption {
            option: CHECKOUT_OPTION
        })
    );
    assert_eq!(
        parse(&arguments(&["write-boot-units", CHECKOUT_OPTION])),
        Err(ArgumentRefusal::MissingValue {
            option: CHECKOUT_OPTION
        })
    );
    assert_eq!(
        parse(&arguments(&["write-boot-units", "--nowhere"])),
        Err(ArgumentRefusal::UnexpectedArgument {
            word: String::from("--nowhere")
        })
    );
}

/// What:
///  The boot-units row says what the mode writes and that the load,
///  the enable and the root-owned file's install are the person's acts.
/// Why:
///  a row that promised a loaded and enabled unit would describe a mode this build does not have:
///  the mode writes the files and runs no `systemctl`,
///  and a person reading the help has to learn that here rather than from a unit that never started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const row = rows(usage()).find((line) => line.startsWith('  write-boot-units '));
/// expect(row).toContain("the manager's own re-read");
/// ```
#[test]
fn the_boot_units_row_names_every_act_the_person_keeps() {
    let text: String = usage();
    let rows: Vec<&str> = text
        .lines()
        .skip_while(|line| return !line.trim_start().starts_with("write-boot-units "))
        .take_while(|line| {
            return line.starts_with("  ") || line.starts_with("                       ");
        })
        .collect();
    let row: String = rows.join(" ");
    for wanted in [
        "write the route's boot and shutdown units",
        "the manager's own re-read",
        "enabling the gate",
        "the root-owned file's install",
        "the person's acts",
        PRINT_OPTION,
        REPLACE_OPTION,
    ] {
        assert!(
            row.contains(wanted),
            "the row names `{wanted}`, and it reads: {row}"
        );
    }
}
