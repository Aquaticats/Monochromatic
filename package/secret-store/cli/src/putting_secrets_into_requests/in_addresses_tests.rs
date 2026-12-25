//! What:
//! Replacing in the address of a request.
//! Why:
//! Some keys are a field or a part of the path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('in addresses', () => {});
//! ```

/// What:
/// The function under test.
/// Why:
/// Every test calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { replaceInAddress } from './in_addresses.ts';
/// ```
use super::replace_in_address;

/// What:
/// A small store with rules and secrets.
/// Why:
/// Each test puts values from it into a request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoreForTests } from './a_store_for_tests.ts';
/// ```
use crate::putting_secrets_into_requests::a_store_for_tests::StoreForTests;

/// One secret that is sent in the field `key`,
/// and one behind `/bot` in the path.
const RULES: &str = r#"
    "FIELD": { "goesTo": ["a[.]example"], "sentInAddress": ["key"] },
    "PATH": { "goesTo": ["a[.]example"], "sentInPath": ["/bot"] }
"#;

/// What:
/// What becomes of an address.
/// `FIELD` and `PATH` in it are written as stand-ins first.
/// Why:
/// The tests can then show plain addresses.
fn sent(address: &str) -> Option<String> {
    let store = StoreForTests::with(RULES, &[("FIELD", b"a&b"), ("PATH", b"1:x/y")]);
    let with_stand_ins: String = address
        .replace("FIELD", &store.stand_in("FIELD"))
        .replace("PATH", &store.stand_in("PATH"));
    let replaced = replace_in_address(&with_stand_ins, &mut store.swap_for("a.example"))
        .expect("goes through");
    return replaced.map(|text| return text.to_string());
}

/// Only the value of the right field changes,
/// and it is encoded.
/// The rest keeps its unusual spelling.
#[test]
fn the_right_field_is_replaced() {
    assert_eq!(
        sent("/x%2f?b=%7e&key=FIELD&&c&d=").as_deref(),
        Some("/x%2f?b=%7e&key=a%26b&&c&d=")
    );
}

/// Signs without a special meaning stay as they are,
/// because a site may compare the key without putting them back.
#[test]
fn only_signs_with_a_meaning_are_encoded() {
    let key: &str = "7:AA-b_c.d~e+f=g&h/i?j#k%l é";
    let store = StoreForTests::with(
        RULES,
        &[("FIELD", key.as_bytes()), ("PATH", key.as_bytes())],
    );
    let address: String = format!(
        "/bot{}/getMe?key={}",
        store.stand_in("PATH"),
        store.stand_in("FIELD")
    );
    let replaced = replace_in_address(&address, &mut store.swap_for("a.example"))
        .expect("goes through")
        .expect("something changes");
    assert_eq!(
        replaced.as_str(),
        "/bot7:AA-b_c.d~e+f=g&h%2Fi%3Fj%23k%25l%20%C3%A9/getMe\
         ?key=7%3AAA-b_c.d~e%2Bf%3Dg%26h%2Fi%3Fj%23k%25l%20%C3%A9"
    );
}

/// The name of the field can be encoded.
#[test]
fn an_encoded_field_name_is_understood() {
    assert_eq!(sent("/?%6bey=FIELD").as_deref(), Some("/?%6bey=a%26b"));
}

/// In a path the text in front of the secret decides,
/// and a slash in the secret does not become a new part of the path.
#[test]
fn a_secret_in_the_path_is_replaced() {
    assert_eq!(
        sent("/botPATH/getMe?x=1").as_deref(),
        Some("/bot1:x%2Fy/getMe?x=1")
    );
    assert_eq!(sent("/other/PATH/getMe"), None);
}

/// Both can be in one address.
#[test]
fn path_and_field_together() {
    assert_eq!(
        sent("/botPATH?key=FIELD").as_deref(),
        Some("/bot1:x%2Fy?key=a%26b")
    );
}

/// In another field,
/// as a field name or without a field,
/// nothing changes.
#[test]
fn elsewhere_nothing_changes() {
    for address in [
        "/",
        "/?other=FIELD",
        "/?FIELD=key",
        "/?FIELD",
        "/FIELD?key=1",
        "/?key=PATH",
    ] {
        assert_eq!(sent(address), None, "{address}");
    }
}
