//! What:
//! What a rule looks like in the list.
//! Why:
//! A person reads there which program gets what.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('a rule in the list', () => {});
//! ```

/// What:
/// The function under test.
/// Why:
/// It makes the words behind each name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { whoGetsIt } from './looking_at_the_store.ts';
/// ```
use super::who_gets_it;

/// What:
/// The checked name of a secret.
/// Why:
/// The list has one line for each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SecretName } from '../keeping_secrets_in_files/names_of_secrets.ts';
/// ```
use crate::keeping_secrets_in_files::names_of_secrets::SecretName;

/// What:
/// The checked rules.
/// Why:
/// The words are made from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rules } from '../reading_the_rules/rules_that_were_checked.ts';
/// ```
use crate::reading_the_rules::rules_that_were_checked::Rules;

/// Every way to get a secret is named,
/// and so is every other name that it has.
#[test]
fn every_way_and_every_name_is_shown() {
    let rules: Rules = Rules::read(
        r#"{
            "secrets": {
                "SENT": { "goesTo": ["a[.]example"], "sentIn": ["authorization"], "alsoCalled": ["TWO", "THREE"] },
                "GIVEN": { "goesTo": ["b[.]example"], "realValueFor": ["/bin/one"] },
                "FREE": { "realValueWithoutLimitsFor": ["/bin/two"] },
                "SIGNS": { "sshKey": true }
            },
            "appPasswords": { "nightly": { "apps": ["/bin/three"], "read": ["ASKED"] } }
        }"#,
        "/home/you",
    )
    .expect("has no mistake");
    for (name, words) in [
        (
            "SENT",
            "goes to a[.]example; also called TWO; also called THREE",
        ),
        (
            "GIVEN",
            "/bin/one gets the real value and can only reach b[.]example",
        ),
        ("FREE", "/bin/two gets the real value without limits"),
        ("SIGNS", "signs in over SSH and is never given out"),
        ("ASKED", "/bin/three gets it with the app password nightly"),
        ("UNKNOWN", "no program gets it"),
    ] {
        let secret: SecretName = SecretName::from_text(name).expect("is a name");
        assert_eq!(who_gets_it(&rules, &secret), words, "{name}");
    }
}
