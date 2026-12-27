//! Holds the desktop app's check that every test holding a time stands in this package's limits profile,
//! and hands the time itself to `monochromatic-waiting-in-tests`.
//!
//! The ordinary suite prints the time and goes on.
//! A run of the speed tests alone,
//! in an optimized build,
//! fails when a limit is passed
//! (D184 in `design/decisions.md`).
//! Under nextest,
//! every build also checks that the test's name stands in the `limits` profile's filter,
//! so a new caller cannot miss the speed job.

/// The length of a time.
/// What:
/// `Duration` is a span,
/// not a point on a clock (sibling:
/// `Instant`).
/// Why:
/// what a test took and what it may take are spans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// What:
/// `NEXTEST_CONFIG` is the committed nextest configuration of this package.
/// Why:
/// `hold_to_the_limit` reads the `limits` profile's filter from it and names it in a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEXTEST_CONFIG = readFileSync('../.config/nextest.toml', 'utf8');
/// ```
const NEXTEST_CONFIG: &str = include_str!("../.config/nextest.toml");

/// What:
/// `limits_profile_pattern` returns the names the `limits` profile's `default-filter` selects.
/// Why:
/// nextest gives each test its own `NEXTEST_TEST_NAME`,
/// so `hold_to_the_limit` compares the running test's name against this pattern.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function limitsProfilePattern(): string
/// ```
fn limits_profile_pattern() -> String {
    let mut in_limits: bool = false;
    for line in NEXTEST_CONFIG.lines() {
        let trimmed: &str = line.trim();
        if trimmed.starts_with('[') {
            in_limits = trimmed == "[profile.limits]";
            continue;
        }
        if !in_limits {
            continue;
        }
        let Some(value) = trimmed.strip_prefix("default-filter = \"") else {
            continue;
        };
        let Some(filter) = value.strip_suffix('"') else {
            continue;
        };
        let pattern: Option<&str> = filter
            .strip_prefix("test(/")
            .and_then(|rest| return rest.strip_suffix("/)"));
        if let Some(names) = pattern {
            return names.to_string();
        }
    }
    panic!(
        "the limits profile in package/music-player/desktop-app/.config/nextest.toml has no default-filter of the form test(/.../)"
    );
}

/// What:
/// `hold_to_the_limit` prints the time and,
/// in an optimized build,
/// fails the test when `took` reaches `limit`;
/// under nextest it also fails when the test's name is missing from this package's `limits` profile.
/// Why:
/// one place decides where a time counts,
/// and this package checks that the speed job runs every test that holds a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdToTheLimit(took: Duration, limit: Duration, what: string): void
/// ```
pub(crate) fn hold_to_the_limit(
    took: Duration,
    limit: Duration,
    what: &str,
) {
    if let Ok(test_name) = std::env::var("NEXTEST_TEST_NAME") {
        let pattern: String = limits_profile_pattern();
        let listed: bool = pattern
            .split('|')
            .any(|name| return test_name.contains(name));
        assert!(
            listed,
            "{test_name} calls hold_to_the_limit, but the limits profile in package/music-player/desktop-app/.config/nextest.toml does not select it; add its name to default-filter there so the speed job runs it"
        );
    }
    monochromatic_waiting_in_tests::hold_to_the_limit(took, limit, what);
}
