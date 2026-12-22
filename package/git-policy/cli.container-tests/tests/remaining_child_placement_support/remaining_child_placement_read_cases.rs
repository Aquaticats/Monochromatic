//! What:
//!  The four dead `uses/` links and round nine's allow-list count cases.
//! Why:
//!  The TypeScript cases assert both this checkout's own absence of the four
//!  links and lines and that round nine counts exactly the allow-list entries
//!  it reads,
//!  reading done only when the list is empty.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-read-from-the-tree.unit.test.ts
//! ```

/// Import the round nine reading.
use git_policy_cli_container_tests::split_file_and_library_readings::round_nine;
/// Import the allow-list entry line reader.
use git_policy_cli_container_tests::split_syntax_in_code_lines::entry_lines;
/// Import the standing path reader and its answer.
use git_policy_cli_container_tests::source_groups_folder_rule_standing::{
    Standing,
    standing_at,
};
/// Import JSON values for captured expectations.
use serde_json::Value;
/// Import filesystem reads and writes.
use std::fs;
/// Import path types for fixture roots.
use std::path::{
    Path,
    PathBuf,
};

use super::fixture::{
    materialize_tree,
    read_fixture_json,
    repository_root,
    string_list,
};

/// The program's folder-rule allow list as the line names it from the repo root.
const PROGRAM_FOLDER_RULE_LIST: &str =
    "package/git-policy/cli/layout-allow-list/folder-rule.txt";
/// The four `uses` links of the program crate the round deleted.
const FOUR_DEAD_LINKS: [&str; 4] = [
    "package/git-policy/cli/src/checkout_boot_units/uses/testing",
    "package/git-policy/cli/src/the_dataset_the_checkout_sits_on/uses/testing",
    "package/git-policy/cli/src/worktree_clone_removal_cancel/uses/testing",
    "package/git-policy/cli/src/worktree_clone_removal_cancel/uses/lock",
];
/// The four allow-list lines the round deleted with those links.
const FOUR_DEAD_ALLOW_LIST_LINES: [&str; 4] = [
    "link src/checkout_boot_units/uses/testing not-a-source-folder",
    "link src/the_dataset_the_checkout_sits_on/uses/testing not-a-source-folder",
    "link src/worktree_clone_removal_cancel/uses/testing not-a-source-folder",
    "unused-link src/worktree_clone_removal_cancel/uses/lock",
];
/// The allow-list text of the fixture whose list holds no entry.
const ZERO_ALLOW_LIST_TEXT: &str = "# A folder allow list with no entry.\n";

/// What:
///  How many findings round nine's sentence says the allow list still tolerates.
/// Why:
///  The TypeScript control reads the first number of the reason and treats a
///  non-number such as `no` as zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = Math.trunc(Number(reason.split(' ')[0]));
/// return Number.isNaN(said) ? 0 : said;
/// ```
fn findings_still_tolerated(reason: &str) -> usize {
    let first: &str = reason.split(' ').next().unwrap_or("");
    let said: f64 = match first.parse::<f64>() {
        Ok(value) => value,
        Err(_) => return 0,
    };
    if said.is_nan() {
        return 0;
    }
    return said.trunc() as usize;
}

/// What:
///  Write one fixture's folder-rule allow list.
/// Why:
///  The tests change the disposable fixture's list between the empty,
///  baseline and restored variants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFixtureFile({ root, path: PROGRAM_FOLDER_RULE_LIST, text });
/// ```
fn write_allow_list(
    root: &Path,
    text: &str,
) {
    let list_path: PathBuf = root.join(PROGRAM_FOLDER_RULE_LIST);
    fs::write(list_path.as_path(), text.as_bytes()).expect("the fixture allow list is written");
}

/// TypeScript case:
/// the four dead uses/ links stand in no folder,
/// and the allow list holds no
/// line for them.
#[test]
fn the_four_dead_uses_links_are_absent_and_their_allow_list_lines_are_gone() {
    let root: PathBuf = repository_root();
    for link in FOUR_DEAD_LINKS {
        let found = standing_at(root.join(link).as_path()).expect("the link path is readable");
        assert_eq!(
            found,
            Standing::Absent,
            "the dead link {link} stands in the tree again"
        );
    }
    let list_text: String = fs::read_to_string(root.join(PROGRAM_FOLDER_RULE_LIST).as_path())
        .expect("the allow list is readable");
    let entries: Vec<String> = entry_lines(list_text.as_str());
    for line in FOUR_DEAD_ALLOW_LIST_LINES {
        assert!(
            !entries.iter().any(|entry| return entry == line),
            "the allow list still holds {line}"
        );
    }
}

/// TypeScript case:
/// round 9 counts the data lines of the allow list,
/// and four more with the
/// four dead lines written back.
#[test]
fn round_nine_counts_allow_list_entries_and_reads_done_only_with_no_entry() {
    let captured: Value = read_fixture_json("captured.json");
    let repository: PathBuf = repository_root();
    let live_text: String =
        fs::read_to_string(repository.join(PROGRAM_FOLDER_RULE_LIST).as_path())
            .expect("this checkout's allow list is readable");
    let live_entries: Vec<String> = entry_lines(live_text.as_str());
    let live_reading = round_nine(repository.as_path()).expect("round nine reads this checkout");
    assert_eq!(
        findings_still_tolerated(&live_reading.reason),
        live_entries.len(),
        "this checkout's round nine count equals its allow-list entries"
    );
    assert_eq!(
        live_reading.done,
        live_entries.is_empty(),
        "this checkout's round nine is done exactly when its allow list has no entry"
    );

    let (_temporary, root) = materialize_tree("round_nine_tree.json");
    let baseline_text: String = fs::read_to_string(root.join(PROGRAM_FOLDER_RULE_LIST).as_path())
        .expect("the baseline allow list is readable");
    let baseline_entries: Vec<String> = entry_lines(baseline_text.as_str());
    let expected_baseline_entries: Vec<String> =
        string_list(&captured["roundNine"]["baseline"]["entries"]);
    assert_eq!(
        baseline_entries, expected_baseline_entries,
        "the baseline fixture entries match the capture"
    );
    let baseline = round_nine(root.as_path()).expect("round nine reads the baseline fixture");
    assert_eq!(
        baseline.reason,
        captured["roundNine"]["baseline"]["reason"]
            .as_str()
            .expect("the captured baseline reason is text")
    );
    assert_eq!(
        baseline.done,
        captured["roundNine"]["baseline"]["done"]
            .as_bool()
            .expect("the captured baseline done is a boolean")
    );
    assert_eq!(
        findings_still_tolerated(&baseline.reason),
        baseline_entries.len(),
        "the baseline count equals its allow-list entries"
    );
    assert_eq!(
        baseline.done,
        baseline_entries.is_empty(),
        "the baseline fixture is done exactly when its allow list has no entry"
    );
    assert!(
        !baseline.done,
        "a baseline allow list with entries is not done"
    );

    write_allow_list(root.as_path(), ZERO_ALLOW_LIST_TEXT);
    let zero_entries: Vec<String> = entry_lines(ZERO_ALLOW_LIST_TEXT);
    let zero = round_nine(root.as_path()).expect("round nine reads the empty fixture");
    assert_eq!(
        zero.reason,
        captured["roundNine"]["zero"]["reason"]
            .as_str()
            .expect("the captured zero reason is text")
    );
    assert_eq!(
        zero.done,
        captured["roundNine"]["zero"]["done"]
            .as_bool()
            .expect("the captured zero done is a boolean")
    );
    assert_eq!(
        findings_still_tolerated(&zero.reason),
        zero_entries.len(),
        "the zero count equals its allow-list entries"
    );
    assert_eq!(
        zero.done,
        zero_entries.is_empty(),
        "the empty fixture is done exactly when its allow list has no entry"
    );
    assert!(zero.done, "an allow list with no entry is done");

    let plus_text: String = format!(
        "{baseline_text}\n{}\n",
        FOUR_DEAD_ALLOW_LIST_LINES.join("\n")
    );
    write_allow_list(root.as_path(), plus_text.as_str());
    let plus_entries: Vec<String> = entry_lines(plus_text.as_str());
    let plus = round_nine(root.as_path()).expect("round nine reads the restored fixture");
    assert_eq!(
        plus.reason,
        captured["roundNine"]["plusFourDeadLines"]["reason"]
            .as_str()
            .expect("the captured restored reason is text")
    );
    assert_eq!(
        plus.done,
        captured["roundNine"]["plusFourDeadLines"]["done"]
            .as_bool()
            .expect("the captured restored done is a boolean")
    );
    assert_eq!(
        findings_still_tolerated(&plus.reason),
        plus_entries.len(),
        "the restored count equals its allow-list entries"
    );
    assert_eq!(
        plus.done,
        plus_entries.is_empty(),
        "the restored fixture is done exactly when its allow list has no entry"
    );
    assert_eq!(
        findings_still_tolerated(&plus.reason)
            - findings_still_tolerated(&baseline.reason),
        FOUR_DEAD_ALLOW_LIST_LINES.len(),
        "writing the four dead lines back raises the count by four"
    );
}
