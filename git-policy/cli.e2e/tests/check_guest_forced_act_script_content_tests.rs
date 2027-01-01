//! Source guard holding the arm scripts to the pushed-binary facts.
//!
//! What:
//!  Checks the libtest helper's declared paths and both arm script sources against the pushed binary launch,
//!  archive unpack,
//!  SKIPPED refusal and marker greps.
//! Why:
//!  A script that compiles in the guest or drops a refusal passes a run no arm performed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! declaredPathOf({ helper, name });
//! scriptOf({ scripts, opens, closes });
//! ```

use monochromatic_empty_home as _;

use git_policy_cli_e2e::check_guest_forced_act_script_source::check_arm_script_source;
use git_policy_cli_e2e::check_guest_forced_act_script_source::check_helper_paths;
use git_policy_cli_e2e::check_guest_forced_act_script_source::declared_path_of;
use git_policy_cli_e2e::check_guest_forced_act_script_source::helper_paths_of;
use git_policy_cli_e2e::check_guest_forced_act_script_source::script_of;

/// The constants source the libtest helper paths are read from.
const HELPER_SOURCE: &str = include_str!("../src/check_guest_forced_act_constants.rs");
/// The arm scripts source.
const SCRIPTS_SOURCE: &str = include_str!("../src/check_guest_forced_act_arm_scripts.rs");

/// One arm's source boundary,
/// test filter and log constant.
struct ArmSource {
    /// The function opening that starts the arm source slice.
    opens: &'static str,
    /// The next declaration that ends the slice,
    /// empty for the last arm.
    closes: &'static str,
    /// The libtest filter naming the arm's test set.
    filter: &'static str,
    /// The log constant the arm script writes.
    log_constant: &'static str,
}

/// The two arms in module declaration order.
const THE_TWO_ARMS: [ArmSource; 2] = [
    ArmSource {
        opens: "pub fn arm_script(",
        closes: "pub fn release_arm_script(",
        filter: "the_forced_act_guest_arm_tests",
        log_constant: "ARM_LOG",
    },
    ArmSource {
        opens: "pub fn release_arm_script(",
        closes: "",
        filter: "the_forced_act_guest_arm_release_tests",
        log_constant: "RELEASE_LOG",
    },
];

/// The helper declares the binary inside the folder and the archive in the shared folder.
#[test]
fn the_helper_declares_the_binary_inside_the_folder_and_the_archive_in_the_guest_shared_folder() {
    check_helper_paths(HELPER_SOURCE).expect("helper paths are inside the guest folders");
    let paths = helper_paths_of(HELPER_SOURCE);
    assert!(paths.folder.starts_with("/root/"));
    assert!(paths.binary.starts_with("/root/"));
    assert!(
        paths
            .binary
            .starts_with(format!("{}/", paths.folder).as_str())
    );
    assert!(paths.archive.starts_with("/mnt/shared/"));
}

/// Neither arm runs the compile word or nextest's filterset.
#[test]
fn neither_arm_runs_the_compile_word_or_nextest_filterset() {
    for arm in &THE_TWO_ARMS {
        check_arm_script_source(
            SCRIPTS_SOURCE,
            arm.opens,
            arm.closes,
            arm.filter,
            arm.log_constant,
        )
        .expect("the arm source keeps its pushed-binary facts");
        let script: String =
            script_of(SCRIPTS_SOURCE, arm.opens, arm.closes).expect("the arm source slices");
        assert!(!script.contains("cargo nextest run"));
        assert!(!script.contains("--filterset"));
    }
}

/// Each arm starts the helper's own path with libtest's filter.
#[test]
fn each_arm_starts_the_helpers_own_path_with_libtest_filter() {
    for arm in &THE_TWO_ARMS {
        let script: String =
            script_of(SCRIPTS_SOURCE, arm.opens, arm.closes).expect("the arm source slices");
        assert!(
            script.contains(
                format!(
                    "{{LIBTEST_BINARY_IN_THE_GUEST}} {} --include-ignored --nocapture",
                    arm.filter
                )
                .as_str()
            ),
            "arm {} starts the pushed binary with its filter",
            arm.filter
        );
    }
}

/// Each arm unpacks the helper's archive into the helper's folder.
#[test]
fn each_arm_unpacks_the_helpers_archive_into_the_helpers_folder() {
    assert!(SCRIPTS_SOURCE.contains("tar --extract --gzip --file"));
    assert!(SCRIPTS_SOURCE.contains("{LIBTEST_ARCHIVE_IN_THE_GUEST}"));
    assert!(SCRIPTS_SOURCE.contains("{LIBTEST_FOLDER_IN_THE_GUEST}"));
}

/// Each arm keeps the SKIPPED refusal and one grep per marker.
#[test]
fn each_arm_keeps_the_skipped_refusal_and_one_grep_per_marker() {
    for arm in &THE_TWO_ARMS {
        let script: String =
            script_of(SCRIPTS_SOURCE, arm.opens, arm.closes).expect("the arm source slices");
        assert!(
            script.contains("grep --quiet '^SKIPPED'"),
            "arm {}",
            arm.filter
        );
        assert!(SCRIPTS_SOURCE.contains("grep --quiet --fixed-strings"));
        assert!(script.contains(format!("{{{}}}", arm.log_constant).as_str()));
    }
}

/// A module that declares no arm is refused,
/// never guessed.
#[test]
fn a_module_that_declares_no_arm_is_refused_never_guessed() {
    assert!(script_of(SCRIPTS_SOURCE, "pub fn an_arm_nothing_declares(", "",).is_err());
}

/// A helper that declares no constant answers empty text,
/// never a guess.
#[test]
fn a_helper_that_declares_no_constant_answers_empty_text_never_a_guess() {
    assert_eq!(declared_path_of("", "LIBTEST_BINARY_IN_THE_GUEST"), "");
    assert_eq!(
        declared_path_of(
            "pub const LIBTEST_BINARY_IN_THE_GUEST: &str = \"\";\n",
            "LIBTEST_BINARY_IN_THE_GUEST",
        ),
        ""
    );
}

/// A changed script drops the guard's fact and is refused.
#[test]
fn a_changed_script_without_the_skipped_refusal_is_refused() {
    let mutated: String = SCRIPTS_SOURCE.replace("grep --quiet '^SKIPPED'", "grep --quiet '^SKIP'");
    assert!(
        check_arm_script_source(
            mutated.as_str(),
            THE_TWO_ARMS[0].opens,
            THE_TWO_ARMS[0].closes,
            THE_TWO_ARMS[0].filter,
            THE_TWO_ARMS[0].log_constant,
        )
        .is_err()
    );
}
