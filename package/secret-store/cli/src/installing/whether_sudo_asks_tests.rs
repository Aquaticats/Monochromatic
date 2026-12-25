//! What:
//! Reading what `sudo` says about its rules.
//! Why:
//! A person must not be told that they are protected when they are not.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('whether sudo asks', () => {});
//! ```

/// What:
/// The function under test.
/// Why:
/// Every test gives it a list of rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { allowsEverything } from './whether_sudo_asks.ts';
/// ```
use super::allows_everything;

/// Only a rule for everything without a password counts,
/// and a later rule for everything takes its place.
#[test]
fn the_last_rule_for_everything_counts() {
    let start: &str = "Matching Defaults entries for you on pc:\n    secure_path=/usr/bin\n\nUser you may run the following commands on pc:\n";
    for (rules, expected) in [
        ("    (ALL : ALL) NOPASSWD: ALL\n", true),
        ("    (ALL) ALL\n", false),
        (
            "    (ALL : ALL) ALL\n    (root) NOPASSWD: /usr/bin/pacman\n",
            false,
        ),
        ("    (ALL : ALL) NOPASSWD: ALL\n    (ALL) ALL\n", false),
        ("    (ALL) ALL\n    (ALL : ALL) NOPASSWD: ALL\n", true),
        ("", false),
    ] {
        assert_eq!(
            allows_everything(&format!("{start}{rules}")),
            expected,
            "{rules}"
        );
    }
}
