//! Controls for reading a request.

/// Everything in the file under test.
use super::*;

/// A request with every field,
/// as the TypeScript package writes one.
// `r#".."#` is a text in which quotes need no escaping.
const EVERY_FIELD: &str = r#"{"appName":"App","appIcon":"dialog-information","title":"T","body":"B",
    "urgency":"critical","channel":"org.example.kind","stays":true,"sound":"silent"}"#;

/// Reads a request that has to be readable.
fn read(text: &str) -> Request {
    // `.expect(..)` takes the value and fails the test with these words when there is none.
    return serde_json::from_str(text).expect("a readable request");
}

/// Every field arrives where the crate looks for it.
// `#[test]` hands the function to the test runner, and a failing `assert_eq!` fails it.
#[test]
fn every_field_arrives() {
    // `let (a, b) =` takes the pair apart.
    let (identity, notice) = read(EVERY_FIELD).into_identity_and_notice();
    assert_eq!(identity.app_name, "App");
    assert_eq!(identity.app_icon, "dialog-information");
    assert_eq!(notice.title, "T");
    assert_eq!(notice.body, "B");
    assert_eq!(notice.urgency, Urgency::Critical);
    // `.as_deref()` looks at the text inside the `Option<String>` without taking it.
    assert_eq!(notice.channel.as_deref(), Some("org.example.kind"));
    assert_eq!(notice.lifetime, Lifetime::UntilWithdrawn);
    assert_eq!(notice.sound, Sound::Silent);
    // `.is_empty()` is true for a list without entries.
    assert!(notice.buttons.is_empty());
}

/// The other choices of each field,
/// and no channel when the request has none.
#[test]
fn the_other_choices_arrive_and_no_channel_stays_none() {
    // `[..]` is a fixed list of pairs: the word of the request and the case expected for it.
    let urgencies: [(&str, Urgency); 2] = [("low", Urgency::Low), ("normal", Urgency::Normal)];
    // `for (word, urgency) in urgencies` takes each pair apart.
    for (word, urgency) in urgencies {
        // `format!` fills `{word}` in; `{{` and `}}` are braces written as they are.
        let text: String = format!(
            r#"{{"appName":"App","appIcon":"","title":"T","body":"","urgency":"{word}","stays":false,"sound":"allowed"}}"#
        );
        // `&text` lends the owned text as a borrowed one.
        let (_, notice) = read(&text).into_identity_and_notice();
        assert_eq!(notice.urgency, urgency);
        assert_eq!(notice.channel, None);
        assert_eq!(notice.lifetime, Lifetime::GoesByItself);
        assert_eq!(notice.sound, Sound::Allowed);
    }
}

/// A field or a word the type does not have is refused in words.
#[test]
fn a_field_or_word_nobody_knows_is_refused() {
    // `.replace` makes a changed copy of the request.
    let misspelled: String = EVERY_FIELD.replace("\"stays\"", "\"stay\"");
    let unknown_word: String = EVERY_FIELD.replace("critical", "urgent");
    // What:     `.expect_err(..)` takes the error of a `Result` and fails the test when there is none.
    //           `::<Request>` names the type to read.
    // Why:      The words say which name is wrong.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(() => v.parse(Request, JSON.parse(misspelled))).toThrow('stay');
    // ```
    let first: String = serde_json::from_str::<Request>(&misspelled)
        .expect_err("an unknown field")
        .to_string();
    let second: String = serde_json::from_str::<Request>(&unknown_word)
        .expect_err("an unknown word")
        .to_string();
    assert!(first.contains("stay"), "{first}");
    assert!(second.contains("urgent"), "{second}");
}

/// A zero character in any text becomes a mark.
#[test]
fn zero_characters_become_marks() {
    // `\u0000` is how JSON writes the zero character; `.replace` puts one into every text.
    let text: String = EVERY_FIELD
        .replace("App", "A\\u0000")
        .replace("dialog-information", "I\\u0000")
        .replace("\"T\"", "\"T\\u0000\"")
        .replace("\"B\"", "\"B\\u0000\"")
        .replace("org.example.kind", "C\\u0000");
    let (identity, notice) = read(&text).into_identity_and_notice();
    assert_eq!(identity.app_name, "A\u{fffd}");
    assert_eq!(identity.app_icon, "I\u{fffd}");
    assert_eq!(notice.title, "T\u{fffd}");
    assert_eq!(notice.body, "B\u{fffd}");
    assert_eq!(notice.channel.as_deref(), Some("C\u{fffd}"));
}
