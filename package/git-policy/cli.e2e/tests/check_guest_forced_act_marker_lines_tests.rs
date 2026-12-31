//! Source guard between the driver's markers and the guest arm's phases.
//!
//! What:
//!  Reads the marker list from the driver source and every `phase_line` literal from the arm's Rust sources,
//!  in both directions,
//!  and checks the stated phase count and formatter word.
//! Why:
//!  The arm and the driver share no constant,
//!  so a phase or marker drift must fail before any guest round.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! phasesNoMarkerNames({ phases, markers });
//! markersNamingNoPhase({ markers, phases });
//! ```

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::rented_options_javascript_text::is_ascii_digits;
use git_policy_cli_container_tests::source_layout_rust_module::rust_source_file_of_module;
use git_policy_cli_e2e::check_guest_forced_act_marker_source::driver_markers;
use git_policy_cli_e2e::check_guest_forced_act_marker_source::markers_naming_no_phase;
use git_policy_cli_e2e::check_guest_forced_act_marker_source::phase_name_of;
use git_policy_cli_e2e::check_guest_forced_act_marker_source::phase_names_of;
use git_policy_cli_e2e::check_guest_forced_act_marker_source::phases_no_marker_names;
use git_policy_cli_e2e::check_guest_forced_act_marker_source::the_phases_the_arm_states;
use serde_json::Value;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// The driver source the marker list is read from.
const DRIVER_SOURCE: &str = include_str!("../src/check_guest_forced_act_constants.rs");

/// Check that the shared digit rule accepts only decimal digit words.
#[test]
fn the_shared_ascii_digit_rule_accepts_only_decimal_digits() {
    assert!(is_ascii_digits("0"));
    assert!(is_ascii_digits("17"));
    assert!(!is_ascii_digits(""));
    assert!(!is_ascii_digits("1x"));
    assert!(!is_ascii_digits("١٢"));
}
/// What every arm file name begins with.
const THE_ARMS_FILES_OPEN: &str = "the_forced_act_guest_arms";
/// The release step's file prefix,
/// which has phases of its own.
const THE_RELEASE_STEPS_FILE_OPEN: &str = "the_forced_act_guest_arms_release";
/// The formatter file whose phase line opens with the marker words.
const THE_PHASES_FORMATTER_FILE: &str = "the_forced_act_guest_fixture_tests.rs";
/// The format string the formatter writes a phase's line with.
const THE_PHASE_LINE_FORMAT: &str = "format!(\"FORCEDACT phase={phase}\")";

/// Find the arm folder through the module the arms test declares.
fn arm_folder() -> PathBuf {
    let crate_directory: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli");
    let module = rust_source_file_of_module(crate_directory.as_path(), "the_forced_act_guest_arms")
        .expect("the forced-act arm module is declared");
    let file: PathBuf = PathBuf::from(module.file);
    return file
        .parent()
        .expect("the arm module file has a parent folder")
        .to_path_buf();
}

/// Read the arm's own Rust files,
/// excluding the release step's file.
fn arm_files(folder: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(folder)
        .expect("the arm folder is readable")
        .flatten()
    {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(THE_ARMS_FILES_OPEN)
            && !name.starts_with(THE_RELEASE_STEPS_FILE_OPEN)
            && entry.path().is_file()
        {
            files.push(entry.path());
        }
    }
    files.sort();
    return files;
}

/// Read every arm phase name and the names each file writes.
fn arms_phases() -> (Vec<String>, BTreeMap<String, Vec<String>>) {
    let folder: PathBuf = arm_folder();
    let files: Vec<PathBuf> = arm_files(folder.as_path());
    assert!(!files.is_empty(), "the arm folder holds arm files");
    let mut names: Vec<String> = Vec::new();
    let mut by_file: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for path in files {
        let source: String = fs::read_to_string(path.as_path()).expect("an arm source is readable");
        let read: Vec<String> =
            phase_names_of(source.as_str()).expect("the phase calls are readable");
        assert!(
            !read.is_empty(),
            "arm file names at least one phase: {}",
            path.display()
        );
        names.extend(read.iter().cloned());
        by_file.insert(
            path.file_name()
                .expect("an arm file has a name")
                .to_string_lossy()
                .into_owned(),
            read,
        );
    }
    return (names, by_file);
}

/// Read the captured marker and arm facts.
fn expected_facts() -> Value {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/guest-forced-act/marker-lines.expected.json");
    let text: String = fs::read_to_string(path.as_path()).expect("the marker fixture is readable");
    return serde_json::from_str(text.as_str()).expect("the marker fixture is JSON");
}

/// Every phase the arm writes is named by a marker.
#[test]
fn every_phase_the_arm_writes_is_named_by_a_marker() {
    let (phases, _by_file) = arms_phases();
    let markers: Vec<String> = driver_markers(DRIVER_SOURCE).expect("driver markers parse");
    let missing: Vec<String> =
        phases_no_marker_names(phases.as_slice(), markers.as_slice()).expect("markers name phases");
    assert_eq!(missing, Vec::<String>::new());
}

/// Every marker names a phase the arm writes.
#[test]
fn every_marker_names_a_phase_the_arm_writes() {
    let (phases, _by_file) = arms_phases();
    let markers: Vec<String> = driver_markers(DRIVER_SOURCE).expect("driver markers parse");
    let stray: Vec<String> = markers_naming_no_phase(markers.as_slice(), phases.as_slice())
        .expect("marker phases parse");
    assert_eq!(stray, Vec::<String>::new());
}

/// The arm states the number of phases this reading finds.
#[test]
fn the_arm_states_the_number_of_phases_this_reading_finds() {
    let expected: Value = expected_facts();
    let (phases, _by_file) = arms_phases();
    let folder: PathBuf = arm_folder();
    let arm_tests: String = fs::read_to_string(folder.join("the_forced_act_guest_arms_tests.rs"))
        .expect("the arm test source is readable");
    let stated: usize = the_phases_the_arm_states(arm_tests.as_str()).expect("the count parses");
    assert_eq!(
        stated as i64,
        expected["statedPhaseCount"]
            .as_i64()
            .expect("statedPhaseCount is a number")
    );
    let mut special: BTreeSet<String> = BTreeSet::new();
    for name in expected["specialPhasesWithoutOwnLine"]
        .as_array()
        .expect("special phases are an array")
    {
        special.insert(name.as_str().expect("a special phase is text").to_owned());
    }
    let mut printed: BTreeSet<String> = BTreeSet::new();
    for phase in phases {
        if !special.contains(phase.as_str()) {
            printed.insert(phase);
        }
    }
    assert_eq!(printed.len(), stated);
}

/// The arm writes its phases under the words the driver greps.
#[test]
fn the_arm_writes_its_phases_under_the_words_the_driver_greps() {
    let folder: PathBuf = arm_folder();
    let formatter: String = fs::read_to_string(folder.join(THE_PHASES_FORMATTER_FILE))
        .expect("the formatter source is readable");
    assert!(formatter.contains(THE_PHASE_LINE_FORMAT));
}

/// The captured marker list and arm phases match the live sources.
#[test]
fn the_captured_markers_and_arm_phases_match_the_live_sources() {
    let expected: Value = expected_facts();
    let markers: Vec<String> = driver_markers(DRIVER_SOURCE).expect("driver markers parse");
    let expected_markers: Vec<String> = expected["driverMarkers"]
        .as_array()
        .expect("driverMarkers is an array")
        .iter()
        .map(|value| return value.as_str().expect("a marker is text").to_owned())
        .collect();
    assert_eq!(markers, expected_markers);
    let (_phases, by_file) = arms_phases();
    let expected_files = expected["armPhasesByFile"]
        .as_object()
        .expect("armPhasesByFile is an object");
    assert_eq!(by_file.len(), expected_files.len());
    for (name, phases) in by_file {
        let expected_phases: Vec<String> = expected_files[name.as_str()]
            .as_array()
            .expect("an arm file phase list is an array")
            .iter()
            .map(|value| return value.as_str().expect("a phase is text").to_owned())
            .collect();
        assert_eq!(phases, expected_phases, "captured phases for {name}");
    }
}

/// Taking one marker out of the list leaves its phase unnamed.
#[test]
fn a_marker_taken_out_of_the_list_leaves_its_phase_unnamed() {
    let (phases, _by_file) = arms_phases();
    let markers: Vec<String> = driver_markers(DRIVER_SOURCE).expect("driver markers parse");
    let taken_out: String = markers
        .first()
        .expect("the marker list is not empty")
        .clone();
    let missing: Vec<String> =
        phases_no_marker_names(phases.as_slice(), markers[1..].to_vec().as_slice())
            .expect("the remaining markers parse");
    assert!(missing.contains(&phase_name_of(taken_out.as_str()).expect("marker names a phase")));
}

/// A phase a source adds is reported unnamed.
#[test]
fn a_phase_a_source_adds_is_reported_unnamed() {
    let folder: PathBuf = arm_folder();
    let arm_tests: String = fs::read_to_string(folder.join("the_forced_act_guest_arms_tests.rs"))
        .expect("the arm test source is readable");
    let added: String = String::from("a-phase-no-marker-names");
    let source: String =
        format!("{arm_tests}\nfn f() {{ return phase_line(\"a-phase-no-marker-names\", &[]); }}\n");
    let phases: Vec<String> = phase_names_of(source.as_str()).expect("the phase calls parse");
    assert!(phases.contains(&added));
    let markers: Vec<String> = driver_markers(DRIVER_SOURCE).expect("driver markers parse");
    let missing: Vec<String> =
        phases_no_marker_names(phases.as_slice(), markers.as_slice()).expect("markers parse");
    assert!(missing.contains(&added));
}

/// A marker for a phase no source writes is reported.
#[test]
fn a_marker_for_a_phase_no_source_writes_is_reported() {
    let (phases, _by_file) = arms_phases();
    let markers: Vec<String> = driver_markers(DRIVER_SOURCE).expect("driver markers parse");
    let stray: String = String::from("FORCEDACT phase=a-phase-no-source-writes");
    let mut widened: Vec<String> = markers;
    widened.push(stray.clone());
    let reported: Vec<String> =
        markers_naming_no_phase(widened.as_slice(), phases.as_slice()).expect("markers parse");
    assert!(reported.contains(&stray));
}

/// A phase line the guard cannot read is refused,
/// never guessed.
#[test]
fn a_phase_line_the_guard_cannot_read_is_refused_never_guessed() {
    let refused = [
        "fn f() { return phase_line(the_name, &[]); }",
        "fn f() { return phase_line(\"a-phase-never-closed); }",
    ];
    for source in refused {
        assert!(
            phase_names_of(source).is_err(),
            "source {source} must be refused"
        );
    }
}

/// A driver without its list is refused,
/// never guessed.
#[test]
fn a_driver_without_its_list_is_refused_never_guessed() {
    let mutated: String =
        DRIVER_SOURCE.replace("pub const EXPECTED_MARKERS", "pub const EXPECTED_MARKER");
    assert!(driver_markers(mutated.as_str()).is_err());
}

/// A marker line the guard cannot read is refused,
/// never guessed.
#[test]
fn a_marker_line_the_guard_cannot_read_is_refused_never_guessed() {
    let mutated: String = DRIVER_SOURCE.replace(
        "    \"FORCEDACT phase=arm-finished\",",
        "    FORCEDACT phase=arm-finished,",
    );
    assert!(driver_markers(mutated.as_str()).is_err());
    let markers: Vec<String> = driver_markers(DRIVER_SOURCE).expect("driver markers parse");
    assert!(markers.contains(&String::from("FORCEDACT phase=arm-finished")));
}
