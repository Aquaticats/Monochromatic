//! What:
//! Which stand-ins are replaced.
//! Why:
//! A secret must not get anywhere the rules do not name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('replacing stand-ins', () => {});
//! ```

/// What:
/// The types under test.
/// Why:
/// Each test replaces in one text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Place, SwapProblem, Written } from './replacing_stand_ins.ts';
/// ```
use super::{
    Place,
    SwapProblem,
    Written,
};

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

/// The rules of most tests:
/// `A` goes to one site in one header,
/// and `B` to another site.
const RULES: &str = r#"
    "A": { "goesTo": ["a[.]example"], "sentIn": ["authorization"] },
    "B": { "goesTo": ["b[.]example"], "sentIn": ["authorization"] }
"#;

/// The value stands where the stand-in was,
/// and everything around it stays.
#[test]
fn an_allowed_stand_in_is_replaced() {
    let store = StoreForTests::with(RULES, &[("A", b"real")]);
    let text: String = format!("é {0} and {0}!", store.stand_in("A"));
    let mut swap = store.swap_for("a.example");
    let replaced = swap
        .replace(&text, Place::Header("authorization"), Written::AsItIs)
        .expect("replaces");
    assert_eq!(replaced.expect("has changed").as_str(), "é real and real!");
    assert_eq!(swap.refusals, []);
}

/// At another place it stays,
/// and the refusal names the place.
#[test]
fn at_another_place_it_stays() {
    let store = StoreForTests::with(RULES, &[("A", b"real")]);
    let text: String = store.stand_in("A");
    for (place, words) in [
        (Place::Header("x-note"), "header x-note"),
        (Place::Path, "path"),
        (
            Place::AddressField("authorization"),
            "address field authorization",
        ),
        (
            Place::TextField("authorization"),
            "text field authorization",
        ),
    ] {
        let mut swap = store.swap_for("a.example");
        assert!(
            swap.replace(&text, place, Written::AsItIs)
                .expect("can look")
                .is_none()
        );
        assert_eq!(swap.refusals.len(), 1);
        assert!(swap.refusals[0].why.contains(words), "{:?}", swap.refusals);
    }
}

/// A site does not get the secret of another site,
/// also when both are in one text.
#[test]
fn a_secret_of_another_site_stays() {
    let store = StoreForTests::with(RULES, &[("A", b"real-a"), ("B", b"real-b")]);
    let other: String = store.stand_in("B");
    let text: String = format!("{} {other}", store.stand_in("A"));
    let mut swap = store.swap_for("a.example");
    let replaced = swap
        .replace(&text, Place::Header("authorization"), Written::AsItIs)
        .expect("replaces");
    assert_eq!(
        replaced.expect("has changed").as_str(),
        format!("real-a {other}")
    );
    assert_eq!(swap.refusals.len(), 1);
    assert_eq!(swap.refusals[0].name.as_text(), "B");
}

/// A forged one stays,
/// and the refusal says how to get a good one.
#[test]
fn a_forged_one_stays() {
    let store = StoreForTests::with(RULES, &[("A", b"real")]);
    let forged: String = store.stand_in("B").replace("-B-", "-A-");
    let mut swap = store.swap_for("a.example");
    assert!(
        swap.replace(&forged, Place::Header("authorization"), Written::AsItIs)
            .expect("can look")
            .is_none()
    );
    assert!(
        swap.refusals[0].why.contains("secret shell"),
        "{:?}",
        swap.refusals
    );
}

/// In an address,
/// signs that mean something there are encoded.
#[test]
fn a_value_is_encoded_for_an_address() {
    let rules: &str = r#""A": { "goesTo": ["a[.]example"], "sentInAddress": ["key"] }"#;
    let store = StoreForTests::with(rules, &[("A", "a&b=c d/é%".as_bytes())]);
    let mut swap = store.swap_for("a.example");
    let replaced = swap
        .replace(
            &store.stand_in("A"),
            Place::AddressField("key"),
            Written::PercentEncoded,
        )
        .expect("replaces");
    assert_eq!(
        replaced.expect("has changed").as_str(),
        "a%26b%3Dc%20d%2F%C3%A9%25"
    );
}

/// A secret that is missing or no text stops the request,
/// and the message names it without showing it.
#[test]
fn an_unusable_secret_stops_the_request() {
    let store = StoreForTests::with(RULES, &[("A", &[b'x', 0xff, b'y'])]);
    let mut swap = store.swap_for("a.example");
    let problem = swap
        .replace(
            &store.stand_in("A"),
            Place::Header("authorization"),
            Written::AsItIs,
        )
        .expect_err("is no text");
    assert!(matches!(problem, SwapProblem::NotText(_)), "{problem:?}");
    assert_eq!(
        problem.to_string(),
        "A is not text, so it cannot be sent in a request"
    );
    let mut other_swap = store.swap_for("b.example");
    let missing = other_swap
        .replace(
            &store.stand_in("B"),
            Place::Header("authorization"),
            Written::AsItIs,
        )
        .expect_err("is not there");
    assert_eq!(missing.to_string(), "there is no secret B");
}
