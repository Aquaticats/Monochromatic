//! The unit tests of the refusal lines both the catalog CLI and the shadow print:
//! the count is the findings alone,
//! and the way back stands after them without a finding bullet.

use super::finding_lines;

const HEADING: &str = "Install refused; no Cargo.lock was left changed";
const WAY_BACK: &str = "To go back to an older release instead: CARGO_SHADOW_TRUST_BASE=<commit> cargo check\n<commit>: any commit whose package/p/one/Cargo.lock does not hold it yet; \"git log -- package/p/one/Cargo.lock\" lists them.";

fn finding(name: &str) -> String {
    return format!(
        "{name}@1.0.1 was published 2026-10-29T09:00:00Z and passes minimumReleaseAge (1440 minutes) at 2026-10-30T09:00:00.000Z"
    );
}

/// One young release is one finding and the way back stands after it without a bullet.
#[test]
fn one_finding_and_the_way_back_stay_separate() {
    let problems: Vec<String> = vec![finding("dep")];
    let lines: Vec<String> = finding_lines(HEADING, &problems, Some(WAY_BACK));
    let joined: String = lines.join("\n");

    assert_eq!(
        lines[0],
        format!("{HEADING}: 1 finding(s)."),
        "{lines:?}"
    );
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(lines[1].starts_with("- dep@1.0.1"), "{lines:?}");
    assert_eq!(lines[2], WAY_BACK, "{lines:?}");
    assert_eq!(
        joined.matches("To go back to an older release instead").count(),
        1,
        "{joined}"
    );
    assert!(!joined.contains("- To go back"), "{joined}");
    assert_eq!(
        lines[2].lines().count(),
        2,
        "the way back is two lines together: {joined}"
    );
}

/// Several young releases are several findings,
/// and the way back is printed once after them.
#[test]
fn several_findings_count_only_the_findings_and_print_the_way_back_once() {
    let problems: Vec<String> = vec![finding("dep"), finding("other")];
    let lines: Vec<String> = finding_lines(HEADING, &problems, Some(WAY_BACK));
    let joined: String = lines.join("\n");

    assert_eq!(
        lines[0],
        format!("{HEADING}: 2 finding(s)."),
        "{lines:?}"
    );
    assert_eq!(lines.len(), 4, "{lines:?}");
    assert!(lines[1].starts_with("- dep@1.0.1"), "{lines:?}");
    assert!(lines[2].starts_with("- other@1.0.1"), "{lines:?}");
    assert_eq!(lines[3], WAY_BACK, "{lines:?}");
    assert_eq!(
        joined.matches("To go back to an older release instead").count(),
        1,
        "{joined}"
    );
    assert!(!joined.contains("- To go back"), "{joined}");
}

/// A refusal with no young release has no way back at all.
#[test]
fn a_refusal_without_a_young_release_has_no_way_back() {
    let problems: Vec<String> = vec!["dep@1.0.1 has trust level 1, below an earlier release's 3"
        .to_string()];
    let lines: Vec<String> = finding_lines(HEADING, &problems, None);
    let joined: String = lines.join("\n");

    assert_eq!(
        lines[0],
        format!("{HEADING}: 1 finding(s)."),
        "{lines:?}"
    );
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[1].starts_with("- dep@1.0.1 has trust level 1"), "{lines:?}");
    assert!(!joined.contains("To go back"), "{joined}");
}
