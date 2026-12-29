//! The shell lines of a try's test steps,
//! which run the controls that need Btrfs on the machine's own btrfs folder.
//!
//! Every selected control runs once on an ordinary folder.
//! A control that needs Btrfs fails there within milliseconds and says so in its message,
//! also when it reaches the check through a helper,
//! so the run itself names the controls to run again.
//! No list of names is kept and no source is searched.

/// Import the quoting of one word for the machine's `sh`,
/// because each awk program travels as one argument.
use crate::guest_script_script_text::shell_quote;
/// Import the btrfs folder path the machine's preparation mounts,
/// which the btrfs controls read as their fixture root.
use crate::remote_prepare_machine_constants::RENTED_BTRFS_ROOT;
/// Import the one preparation of a btrfs folder that the other rented command runs,
/// so a try makes no second copy of those lines.
use crate::remote_prepare_prepare_script::btrfs_lines_of;
/// Import the words a control asks for Btrfs with and the two lines the log's reader knows.
use crate::remote_try_controls_that_asked_for_btrfs::{
    ASKS_FOR_BTRFS,
    LEFT_OUT_PREFIX,
    RUN_AGAIN_PREFIX,
};

/// The run of the wrapper's tests that both passes of a try make.
const NEXTEST_RUN: &str = "cargo nextest run --locked --features test-only-switches --no-fail-fast --no-tests=fail --status-level fail --final-status-level fail --failure-output final";

/// The start of a line on which nextest names a failed test.
const FAILED_LINE: &str = r"^ +(FAIL|TIMEOUT|ABORT|LEAK-FAIL|SIG[A-Z]+) \[";

/// The awk program that prints the nextest filterset selecting exactly the names of one file.
const FILTER_AWK: &str =
    r#"BEGIN { printf "test(/^(" } { printf "%s%s", (NR>1?"|":""), $0 } END { printf ")$/)" }"#;

/// The awk program that prints each failed test whose message asks for Btrfs.
fn asked_awk() -> String {
    return format!(
        "/{FAILED_LINE}/ {{ name=$NF; next }} /{ASKS_FOR_BTRFS}/ {{ if (name != \"\") print name }}"
    );
}

/// The awk program that prints each failed test the first file does not name.
fn other_reds_awk() -> String {
    return format!(
        "FILENAME==ARGV[1] {{ asked[$1]=1; next }} /{FAILED_LINE}/ {{ if (!($NF in asked)) print $NF }}"
    );
}

/// The shell lines defining the try's `tests` function.
///
/// Its status is the first run's when a test failed for another reason than Btrfs,
/// else the second run's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = testsFunctionLinesOf();
/// ```
pub(crate) fn tests_function_lines_of() -> Vec<String> {
    let mut lines: Vec<String> = vec![
        String::from("tests() {"),
        String::from("  test_started=$(date +%s)"),
        format!(
            "  try_test_root=/home/ubuntu/git-tests try_real_btrfs_root= as_a_person {NEXTEST_RUN} \"$@\" > /tmp/g.log 2>&1"
        ),
        String::from("  status=$?"),
        String::from("  clean /tmp/g.log > /tmp/g-clean.log"),
        format!(
            "  awk {} /tmp/g-clean.log | sort -u > /tmp/try-btrfs.txt",
            shell_quote(asked_awk().as_str())
        ),
        String::from("  btrfs_ready=0"),
        String::from("  btrfs_reason="),
        String::from("  if [ -s /tmp/try-btrfs.txt ]; then"),
        format!(
            "    if [ -z \"$(awk {} /tmp/try-btrfs.txt /tmp/g-clean.log)\" ]; then status=0; fi",
            shell_quote(other_reds_awk().as_str())
        ),
        String::from("    btrfs_started=$(date +%s)"),
        String::from("    ("),
        String::from("      set -eu"),
    ];
    for line in btrfs_lines_of() {
        lines.push(format!("      {line}"));
    }
    lines.extend(vec![
        String::from("    ) > /tmp/btrfs.log 2>&1"),
        String::from("    btrfs_status=$?"),
        format!(
            "    if [ $btrfs_status -eq 0 ] && grep --quiet --word-regexp btrfs /proc/filesystems && mountpoint --quiet {RENTED_BTRFS_ROOT}; then btrfs_ready=1; fi"
        ),
        String::from(
            "    echo \"BTRFS $((1 - btrfs_ready)) after $(( $(date +%s) - btrfs_started )) s\"",
        ),
        String::from("    if [ $btrfs_ready -eq 1 ]; then"),
        format!(
            "      btrfs_filter=$(awk {} /tmp/try-btrfs.txt)",
            shell_quote(FILTER_AWK)
        ),
        format!(
            "      try_test_root={RENTED_BTRFS_ROOT} try_real_btrfs_root={RENTED_BTRFS_ROOT} as_a_person {NEXTEST_RUN} \"$@\" -E \"$btrfs_filter\" > /tmp/g-btrfs.log 2>&1"
        ),
        String::from("      btrfs_test_status=$?"),
        String::from("      if [ $status -eq 0 ]; then status=$btrfs_test_status; fi"),
        String::from("    else"),
        String::from("      btrfs_reason=$(grep -a '^RENTED-MACHINE:' /tmp/btrfs.log | tail -n 1)"),
        String::from(
            "      if [ -z \"$btrfs_reason\" ]; then btrfs_reason=$(tail -n 1 /tmp/btrfs.log); fi",
        ),
        String::from("      clean /tmp/btrfs.log | tail -n 20"),
        String::from("    fi"),
        String::from("  fi"),
        String::from("  echo \"TESTS $status after $(( $(date +%s) - test_started )) s\""),
        String::from("  cat /tmp/g-clean.log"),
        String::from("  if [ -s /tmp/try-btrfs.txt ]; then"),
        String::from("    asked=$(wc -l < /tmp/try-btrfs.txt | tr -d ' ')"),
        String::from("    if [ $btrfs_ready -eq 1 ]; then"),
        format!("      echo \"{RUN_AGAIN_PREFIX}$asked\""),
        String::from("      clean /tmp/g-btrfs.log"),
        String::from("    else"),
        format!("      printf '{LEFT_OUT_PREFIX}%s (%s)\\n' \"$asked\" \"$btrfs_reason\""),
        String::from("    fi"),
        String::from("  fi"),
        String::from("}"),
    ]);
    return lines;
}
