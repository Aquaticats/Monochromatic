//! Controls for the isolated merge's findings.

use super::*;

/// The one JSON object a finding prints.
fn parsed(line: &str) -> serde_json::Value {
    assert!(
        line.ends_with('\n') && line.matches('\n').count() == 1,
        "{line:?}"
    );
    return serde_json::from_str(line).expect("a JSON line");
}

/// A conflict names its paths and the remedies.
#[test]
fn the_conflict_finding_names_the_paths_and_the_remedies() {
    let paths: Vec<String> = vec![String::from("x.txt"), String::from("y/z.txt")];
    let why: WhyNotStopped = WhyNotStopped::WorkInTheWay(vec![
        (String::from("edited.txt"), Work::Edited),
        (String::from("new file.txt"), Work::NotTracked),
    ]);
    let value = parsed(conflict_finding("feature", paths.as_slice(), &why).as_str());
    assert_eq!(value["code"], format!("{CORE_ID}/{CONFLICT_CODE}"));
    let message: &str = value["message"].as_str().expect("message");
    assert!(message.contains("x.txt, y/z.txt"), "{message}");
    assert!(
        message.contains("edited.txt (edited, not staged), new file.txt (not tracked)"),
        "{message}"
    );
    let here: usize = message.find("commit that work here").expect("stay here");
    let elsewhere: usize = message.find("another linked worktree").expect("elsewhere");
    assert!(here < elsewhere, "staying here comes first: {message}");
    assert!(message.contains("git add -- 'new file.txt'"), "{message}");
    assert!(!message.contains("not yours"), "{message}");
}

/// A refused last step says nothing changed and what to do.
#[test]
fn the_refused_apply_finding_quotes_gits_reason() {
    let value = parsed(not_applied_finding("feature", "untracked file x").as_str());
    assert_eq!(value["code"], format!("{CORE_ID}/{APPLY_REFUSED_CODE}"));
    let message: &str = value["message"].as_str().expect("message");
    assert!(
        message.contains("untracked file x") && message.contains("as they were"),
        "{message}"
    );
}
