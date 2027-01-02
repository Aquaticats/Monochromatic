//! Sidecar tests for the guest step ending helpers.

use super::*;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::path::PathBuf;

fn words(items: &[&str]) -> Vec<String> {
    return items
        .iter()
        .map(|item| return String::from(*item))
        .collect();
}

#[test]
fn step_text_names_the_program_and_arguments_separated_by_spaces() {
    assert_eq!(
        step_text_of("mvm", &words(&["push", "guest a", "/logs/a b"])),
        "mvm push guest a /logs/a b"
    );
    assert_eq!(step_text_of("mvm", &[]), "mvm ");
}

#[test]
fn timeout_refusal_names_the_bound_and_what_was_stopped() {
    assert_eq!(
        timeout_refusal("mvm list", 120_000),
        "mvm list was still running after 120000 ms, the bound it is given, so it and everything it started were stopped."
    );
}

#[test]
fn failed_step_refusal_says_a_command_that_wrote_nothing_wrote_nothing() {
    let failed: FailedStepRecord = FailedStepRecord {
        kept: String::from("/logs/guest-push.log.failed"),
        tail: Vec::new(),
    };
    assert_eq!(
        failed_step_refusal("mvm push", 1, "guest-push.log", &failed),
        "mvm push exited 1 and wrote nothing; what it wrote is kept in /logs/guest-push.log.failed"
    );
}

#[test]
fn failed_step_refusal_says_what_the_failed_command_wrote_and_where_it_is_kept() {
    let failed: FailedStepRecord = FailedStepRecord {
        kept: String::from("/logs/guest-push.log.failed"),
        tail: words(&["mvm: provider answered 500", "line two"]),
    };
    assert_eq!(
        failed_step_refusal("mvm push", 1, "guest-push.log", &failed),
        "mvm push exited 1, and the last lines it wrote are:\nmvm: provider answered 500\nline two\nits whole output is kept in /logs/guest-push.log.failed, which a later call cannot write over;\nguest-push.log holds this call's output alone, and the next call of this task opens it again"
    );
}

#[test]
fn last_lines_quotes_the_last_ten_nonempty_lines_trimmed_as_javascript() {
    let output: &str = "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n \n\t\n\u{feff}trimmed\u{feff}\n";
    assert_eq!(
        last_lines(output),
        words(&["4", "5", "6", "7", "8", "9", "10", "11", "12", "trimmed"])
    );
    assert_eq!(last_lines("a\n\nb\n \n c \n"), words(&["a", "b", "c"]));
    assert_eq!(
        last_lines("\u{85}\n\u{feff}x\u{feff}\n x\u{200b}y \n"),
        words(&["\u{85}", "x", "x\u{200b}y"])
    );
}

#[test]
fn keep_the_failed_steps_output_copies_it_beside_the_log_with_owner_only_mode() {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&parent).expect("target directory exists");
    let scratch = tempfile::tempdir_in(&parent).expect("scratch directory is created");
    let logs: PathBuf = scratch.path().join("logs");
    std::fs::create_dir_all(&logs).expect("logs directory is created");
    std::fs::write(logs.join("guest-push.log"), "line1\nline2\n").expect("step log is written");
    let record: FailedStepRecord =
        keep_the_failed_steps_output(logs.to_str().expect("logs path is UTF-8"), "guest-push.log")
            .expect("failed output is kept");
    assert_eq!(record.tail, words(&["line1", "line2"]));
    assert!(record.kept.ends_with("/logs/guest-push.log.failed"));
    let kept_stats = std::fs::metadata(&record.kept).expect("kept file exists");
    assert_eq!(kept_stats.permissions().mode() & 0o777, 0o600);
    assert_eq!(
        std::fs::read_to_string(&record.kept).expect("kept file is readable"),
        "line1\nline2\n"
    );
}
