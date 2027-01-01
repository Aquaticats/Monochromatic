//! What:
//!  Controls of the command line's statuses:
//!  the help and version words answer zero,
//!  every gated mode word answers the refusal status,
//!  a refused gate never calls a mode's own work,
//!  and a probe caller that is not root is refused before the gate or any write.
//! Why:
//!  A boot unit's `ExecStart` and `ExecStopPost` read this status,
//!  so a mode that refuses while answering zero would report a reconciled boot that never happened
//!  (`handler_mode_dispatch`).
//!  Every mode runs from fixture places and behind a gate that answers without this machine,
//!  so a control reads the command line's own decision and never this host's configuration,
//!  store,
//!  mount table or `/dev/zfs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(run(['--help'])).toBe(0); expect(runBehindAt(gate, fixtures, [])).toBe(2);
//! ```

use super::super::attaching_sweep_mode;
use super::super::boot_reconcile_mode;
use super::{
    DispatchPlaces,
    EXIT_DONE,
    EXIT_REFUSED,
    EventIdentity,
    answer_a_delivery,
    behind_the_gate,
    behind_the_gate_for_the_probe_as,
    opening_with_the_words,
    report,
    run_behind,
    run_behind_at,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_start_probe::RecordPlace;
/// The writer every fixture of this crate hands its configuration to,
/// so the mode comes from the fixture rather than from the shell's mask.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::a_fixture_configuration_only_this_account_may_write::write_a_fixture_configuration_only_this_account_may_write;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::gate_verdict::{
    Facts,
    Verdict,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::{
    BeforeRequests,
    gate_words::TESTED_MODULE_VERSION,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::per_slot_root_claim::SlotClaimDirectory;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::ReadinessFile;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::ShutdownUnmountPlaces;
use rustix::process::geteuid;
use std::cell::Cell;
use std::ffi::OsString;
use std::path::PathBuf;

/// The gate a control hands in:
/// compatible,
/// with the tested module's release text,
/// so a mode's own answer is what the control reads.
struct PassingGate;

impl BeforeRequests for PassingGate {
    fn verdict(&self) -> Verdict {
        return Verdict::Compatible(Facts {
            target: "x86_64",
            version: Some(String::from(TESTED_MODULE_VERSION)),
            absent: Vec::new(),
            base_btf_bytes: 10,
            module_btf_bytes: 10,
            header_bytes: (32, 32),
        });
    }
}

/// The gate that refuses,
/// as a machine with no device answers.
struct RefusingGate;

impl BeforeRequests for RefusingGate {
    fn verdict(&self) -> Verdict {
        return Verdict::Refused(
            monochromatic_zfs_request_to_openzfs_kernel_device::CompatibilityRefusal {
                step: monochromatic_zfs_request_to_openzfs_kernel_device::CompatibilityStep::Device,
                file: None,
                detail: String::from("it is absent"),
            },
        );
    }
}

/// One invocation through the passing gate,
/// from this machine's installed places.
///
/// Only the words that read no place run this way:
/// `--help` and `--version` answer before any mode,
/// and an unreadable invocation never reaches one.
fn run(words: &[OsString]) -> i32 {
    return run_behind(&PassingGate, words);
}

/// The arguments of one invocation,
/// as the kernel hands them over.
fn arguments(words: &[&str]) -> Vec<OsString> {
    return words
        .iter()
        .map(|word| return OsString::from(*word))
        .collect();
}

/// What:
///  One command line's places,
///  all of them in one fixture folder,
///  with a configuration file that is there and holds nothing.
/// Why:
///  An empty file is refused before any mode reaches the device,
///  the store or `/run`,
///  so each mode answers its own work without touching this machine,
///  and every place is under the folder the control removes.
fn fixture_places(label: &str) -> DispatchPlaces {
    let root: PathBuf = fixture(label);
    let configuration: PathBuf = root.join("git-worktree-clone-mounts.jsonc");
    write_a_fixture_configuration_only_this_account_may_write(configuration.as_path(), "");
    let store: PathBuf = root.join("store");
    let probe_record: PathBuf = root.join("probe-record");
    return DispatchPlaces {
        sweep: super::SweepPlaces::at(configuration.clone(), store.clone(), probe_record.clone()),
        reconcile: super::ReconcilePlaces::at(configuration.clone(), store.clone(), probe_record),
        shutdown: ShutdownUnmountPlaces {
            readiness: ReadinessFile::at(root.join("readiness"), geteuid().as_raw()),
            configuration: configuration.clone(),
            claims: SlotClaimDirectory::at(root.join("claims"), geteuid().as_raw()),
            store,
            boot_identity: root.join("boot_id"),
            proc_root: root.join("proc"),
            self_task: root.join("proc").join("self"),
        },
        readiness: ReadinessFile::at(root.join("readiness"), geteuid().as_raw()),
        probe: RecordPlace::at(root.join("records")),
        probe_configuration: configuration,
    };
}

/// One line reaches the stream with the newline that ends it,
/// so no two lines run together.
#[test]
fn one_line_carries_its_own_newline() {
    assert_eq!(
        super::line_to_write("monochromatic-git-policy-cli zfs-root 0.6.1-alpha.44"),
        "monochromatic-git-policy-cli zfs-root 0.6.1-alpha.44\n"
    );
}

/// The two statuses are zero and the wrapper's own refusal status.
#[test]
fn the_two_statuses_are_zero_and_the_refusal_status() {
    assert_eq!(EXIT_DONE, 0);
    assert_eq!(EXIT_REFUSED, 2);
}

/// The words that ask what this build is answer zero.
#[test]
fn the_help_and_version_words_answer_zero() {
    assert_eq!(run(arguments(&["--help"]).as_slice()), EXIT_DONE);
    assert_eq!(run(arguments(&["--version"]).as_slice()), EXIT_DONE);
}

/// Every gated mode word answers the refusal status,
/// from the places the control hands in.
#[test]
fn every_gated_mode_word_answers_the_refusal_status() {
    let places: DispatchPlaces = fixture_places("dispatch-gated-statuses");
    for words in [
        Vec::<&str>::new(),
        vec!["boot-reconcile"],
        vec!["shutdown-unmount"],
    ] {
        assert_eq!(
            run_behind_at(
                &PassingGate,
                &places,
                arguments(words.as_slice()).as_slice()
            ),
            EXIT_REFUSED,
            "{words:?}"
        );
    }
}

/// An unreadable invocation is a refusal,
/// never a mode taken by default.
#[test]
fn an_unreadable_invocation_answers_the_refusal_status() {
    let places: DispatchPlaces = fixture_places("dispatch-unreadable");
    for words in [
        vec!["sweep"],
        vec!["boot-reconcile", "--force"],
        vec!["adopt-worktree-parent"],
        vec!["adopt-worktree-parent", "--checkout"],
    ] {
        assert_eq!(
            run_behind_at(
                &PassingGate,
                &places,
                arguments(words.as_slice()).as_slice()
            ),
            EXIT_REFUSED,
            "{words:?}"
        );
    }
}

/// A refused gate never calls the mode's own work,
/// and the line it answers says so.
#[test]
fn a_refused_gate_keeps_the_mode_unentered_and_says_so() {
    let ran: Cell<bool> = Cell::new(false);
    let answer: Result<String, String> = behind_the_gate(&RefusingGate, || {
        ran.set(true);
        return Ok(String::from("the mode ran"));
    });
    let Err(line): Result<String, String> = answer else {
        panic!("a refused gate ran the mode");
    };
    assert!(!ran.get(), "the refused gate called the mode");
    assert!(line.contains("no mode was entered"), "{line}");
    assert!(!line.contains("the mode ran"), "{line}");
    let passed: Result<String, String> = behind_the_gate(&PassingGate, || {
        ran.set(true);
        return Ok(String::from("the mode ran"));
    });
    assert!(passed.is_ok(), "a passing gate refused the mode");
    assert!(ran.get(), "a passing gate did not call the mode");
}

/// A refused gate answers a refusal that opens with the words,
/// because the gate's own sentence names the compatibility check and nothing ties it to the modes.
#[test]
fn a_refused_gate_opens_with_the_words() {
    let named: String =
        crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_install_paths::root_modes_name();
    let answer: Result<String, String> =
        behind_the_gate(&RefusingGate, || return Ok(String::new()));
    let Err(line): Result<String, String> = answer else {
        panic!("a refused gate ran the mode");
    };
    assert!(
        line.starts_with(&format!("{named}: ")),
        "the gate's refusal opens with the words: {line}"
    );
    assert!(
        line.contains("the start-time ZFS compatibility gate refused"),
        "the gate's own line stays: {line}"
    );
}

/// A refusal a mode answers gains the words exactly once,
/// whether its own sentence names its cause first or opens with them already.
///
/// The sweep,
/// the boot reconciliation,
/// the holder scan and the unbuilt mode answer their own sentences without the words,
/// and the gate,
/// the caller's sentence and the two modes that build a prefix answer with them;
/// the one place every refusal is printed adds them where they are missing.
#[test]
fn a_refusal_a_mode_answers_opens_with_the_words_exactly_once() {
    let named: String =
        crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_install_paths::root_modes_name();
    let opening: String = format!("{named}: ");
    let bare: String =
        opening_with_the_words(String::from("the clone-mount configuration is empty"));
    assert!(
        bare.starts_with(opening.as_str()),
        "a sentence with no words gains them: {bare}"
    );
    assert!(
        bare.ends_with("the clone-mount configuration is empty"),
        "the mode's own sentence stays: {bare}"
    );
    let said: String =
        format!("{named}: checkout-record-differs: the record's GUID is 1 and the kernel shows 2.");
    assert_eq!(
        opening_with_the_words(said.clone()),
        said,
        "a sentence that opens with the words keeps them once"
    );
    assert_eq!(
        opening_with_the_words(said.clone())
            .matches(named.as_str())
            .count(),
        1,
        "the words are printed once: {said}"
    );
    let gate: String =
        format!("{named}: the start-time ZFS compatibility gate refused: it is absent");
    assert_eq!(
        opening_with_the_words(gate.clone()),
        gate,
        "the gate's line keeps one opening"
    );
}

/// A refused gate answers the refusal status,
/// and the mode's own work is never called:
/// the closure that stands for a mode records that it ran,
/// so a build that entered it answers zero here.
#[test]
fn a_refused_gate_answers_the_refusal_status_and_runs_no_mode() {
    let ran: Cell<bool> = Cell::new(false);
    let outcome = || {
        ran.set(true);
        return Ok(String::new());
    };
    assert_eq!(
        report(behind_the_gate(&RefusingGate, outcome)),
        EXIT_REFUSED,
        "a refused gate answered a status other than the refusal status"
    );
    assert!(!ran.get(), "the refused gate called the mode's own work");
    let passed = || {
        ran.set(true);
        return Ok(String::new());
    };
    assert_eq!(
        report(behind_the_gate(&PassingGate, passed)),
        EXIT_DONE,
        "a passing gate did not answer the mode's own status"
    );
    assert!(ran.get(), "a passing gate did not call the mode's own work");
}

/// What:
///  The sweep and the boot reconciliation are built,
///  so a passing gate enters them instead of a step's refusal,
///  and each answers the mode's own word.
/// Why:
///  The two modes plan step 8 builds must not answer as a step that has not landed,
///  and a configuration file that is there and holds nothing is refused by the mode's own read,
///  so neither opens the device the control's gate would have let it open.
#[test]
fn the_sweep_and_the_boot_reconciliation_answer_their_own_work_on_fixture_places() {
    let places: DispatchPlaces = fixture_places("dispatch-modes-own-work");
    let sweep: Result<String, String> = attaching_sweep_mode::run_at(&places.sweep);
    let Err(said): Result<String, String> = sweep else {
        panic!("the sweep answered a configuration that holds nothing");
    };
    assert!(
        said.contains("is empty"),
        "the sweep answered its own refusal: {said}"
    );
    assert!(
        !said.contains("is not built yet"),
        "a built mode must not answer as one whose step has not landed: {said}"
    );
    let boot: Result<String, String> =
        boot_reconcile_mode::run_at(&places.reconcile, &places.readiness);
    let Err(boot_said): Result<String, String> = boot else {
        panic!("the boot reconciliation answered a configuration that holds nothing");
    };
    assert!(
        boot_said.contains("is empty"),
        "the boot reconciliation answered its own refusal: {boot_said}"
    );
    assert!(
        !boot_said.contains("is not built yet"),
        "a built mode must not answer as one whose step has not landed: {boot_said}"
    );
}

/// The probe's own gate refusal writes a skipped record in the place it is given,
/// names the gate's step,
/// and never reaches the mode's own work.
#[test]
fn the_probes_gate_refusal_writes_a_skipped_record_in_the_given_place() {
    let root: PathBuf = fixture("start-probe-dispatch-skip");
    let place: RecordPlace = RecordPlace::at(root.join("records"));
    let configuration: PathBuf = root.join("handler.jsonc");
    write_a_fixture_configuration_only_this_account_may_write(configuration.as_path(), "{}");
    let answer: Result<String, String> =
        behind_the_gate_for_the_probe_as(&RefusingGate, &place, configuration.as_path(), true, 0);
    let line: String = answer.expect("a skipped probe is a verdict, not a refusal");
    assert!(line.contains("start probe skipped"), "{line}");
    assert!(line.contains("device"), "{line}");
    let text: String =
        std::fs::read_to_string(place.result()).expect("the skipped record is written");
    assert!(text.contains("verdict skipped"), "{text}");
    assert!(text.contains("skip-reason device"), "{text}");
}

/// A caller that is not root is refused before the gate is asked and before anything is written,
/// in the sentence the adoption answers with,
/// and the status is the refusal status.
///
/// The caller's answer is an argument because a control cannot change its own effective user:
/// the command line passes the user the kernel reports.
#[test]
fn a_start_probe_that_is_not_root_is_refused_before_the_gate_or_any_write() {
    let root: PathBuf = fixture("start-probe-not-root");
    let named: String =
        crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_install_paths::root_modes_name();
    let place: RecordPlace = RecordPlace::at(root.join("records"));
    let configuration: PathBuf = root.join("handler.jsonc");
    write_a_fixture_configuration_only_this_account_may_write(configuration.as_path(), "{}");
    let answer: Result<String, String> = behind_the_gate_for_the_probe_as(
        &RefusingGate,
        &place,
        configuration.as_path(),
        false,
        1000,
    );
    let Err(line): Result<String, String> = answer else {
        panic!("a caller that is not root started the probe: {answer:?}");
    };
    assert!(line.contains("the start-probe mode runs as root"), "{line}");
    assert!(
        line.starts_with(&format!("{named}: ")),
        "the caller's refusal opens with the words every root-mode refusal opens with: {line}"
    );
    assert!(line.contains("effective user is 1000"), "{line}");
    assert!(
        !line.contains("compatibility gate"),
        "the refusal is the caller's, not the gate's: {line}"
    );
    assert!(
        !place.result().exists(),
        "the refused caller wrote a record"
    );
}

/// A refusal here means the gate was reached.
/// It cannot open the machine's device.
#[test]
fn an_unrelated_delivery_finishes_before_the_compatibility_check() {
    let places: DispatchPlaces = fixture_places("early-event-filter");
    let configuration: &std::path::Path = places.sweep.configuration.as_path();
    write_a_fixture_configuration_only_this_account_may_write(
        configuration,
        r#"{"cloneMounts":{"parent":"sample/clones","checkout":"/unused","checkoutDataset":"sample/source"}}"#,
    );
    for (pool, dataset) in [
        ("neighbor", "neighbor/clones"),
        ("sample", "sample/clones-other"),
        ("sample", "sample/source@autosnap_hourly"),
    ] {
        let event: EventIdentity = EventIdentity::of(Some(pool), Some(dataset));
        let line: String = answer_a_delivery(&RefusingGate, &places.sweep, &event)
            .expect("an unrelated event cannot reach the refusing gate");
        assert!(line.contains("no pass ran"), "{line}");
        assert!(line.contains(pool), "{line}");
    }
    assert!(!places.sweep.store.exists());
}

/// A matching or uncertain event still has to pass every device check.
#[test]
fn a_relevant_or_uncertain_delivery_cannot_skip_the_gate() {
    let places: DispatchPlaces = fixture_places("event-needs-gate");
    let configuration: &std::path::Path = places.sweep.configuration.as_path();
    let outside: EventIdentity = EventIdentity::of(Some("elsewhere"), Some("elsewhere/source"));
    // The empty configuration cannot prove that any given event is unrelated.
    let refused: String = answer_a_delivery(&RefusingGate, &places.sweep, &outside)
        .expect_err("unknown parent must reach the gate");
    assert!(refused.contains("it is absent"), "{refused}");
    write_a_fixture_configuration_only_this_account_may_write(
        configuration,
        r#"{"cloneMounts":{"parent":"sample/clones","checkout":"/unused","checkoutDataset":"sample/source"}}"#,
    );
    for event in [
        EventIdentity::of(Some("sample"), Some("sample/clones")),
        EventIdentity::of(Some("sample"), Some("sample/clones/one")),
        EventIdentity::of(Some("sample"), Some("sample/clones/one@snap")),
        EventIdentity::of(Some("sample"), None),
        EventIdentity::of(None, Some("elsewhere/source")),
        EventIdentity::of(None, None),
    ] {
        let line: String = answer_a_delivery(&RefusingGate, &places.sweep, &event)
            .expect_err("the gate refused before the sweep");
        assert!(line.contains("it is absent"), "{line}");
    }
    assert!(!places.sweep.store.exists());
}
