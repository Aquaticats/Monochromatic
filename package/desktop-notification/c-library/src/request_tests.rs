//! Controls for reading a request.

/// Everything in the file under test.
use super::*;

/// A request with every field,
/// as the TypeScript package writes one.
// `r#".."#` is a text in which quotes need no escaping.
const EVERY_FIELD: &str = r#"{"appName":"App","appIcon":"dialog-information","title":"T","body":"B",
    "urgency":"critical","channel":{"name":"org.example.kind","title":"Kind","description":"What it is",
    "icon":"dialog-warning","startsWithoutPopUp":true},"stays":true,"sound":"silent"}"#;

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
    assert_eq!(
        notice.channel,
        Some(Channel {
            name: "org.example.kind".to_string(),
            title: "Kind".to_string(),
            description: "What it is".to_string(),
            icon: "dialog-warning".to_string(),
            starts_without_pop_up: true,
        }),
    );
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

/// A request says whether it can be withdrawn,
/// and one without the field cannot.
#[test]
fn only_a_request_that_asks_for_it_can_be_withdrawn() {
    // `.replace` makes a changed copy of the request.
    let asking: String = EVERY_FIELD.replace("\"stays\"", "\"withdrawable\":true,\"stays\"");
    assert!(read(&asking).withdrawable);
    assert!(!read(EVERY_FIELD).withdrawable);
}

/// A field or a word the type does not have is refused in words.
#[test]
fn a_field_or_word_nobody_knows_is_refused() {
    // `.replace` makes a changed copy of the request.
    let misspelled: String = EVERY_FIELD.replace("\"stays\"", "\"stay\"");
    let unknown_word: String = EVERY_FIELD.replace("critical", "urgent");
    let misspelled_in_the_channel: String =
        EVERY_FIELD.replace("startsWithoutPopUp", "startsWithoutPopup");
    let bare_name: String = EVERY_FIELD.replace(
        "\"channel\":{",
        "\"channel\":\"org.example.kind\",\"was\":{",
    );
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
    let third: String = serde_json::from_str::<Request>(&misspelled_in_the_channel)
        .expect_err("an unknown field of the channel")
        .to_string();
    let fourth: String = serde_json::from_str::<Request>(&bare_name)
        .expect_err("a channel that is a name alone")
        .to_string();
    assert!(third.contains("startsWithoutPopup"), "{third}");
    assert!(fourth.contains("string"), "{fourth}");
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
        .replace("org.example.kind", "C\\u0000")
        .replace("\"Kind\"", "\"K\\u0000\"")
        .replace("What it is", "W\\u0000")
        .replace("dialog-warning", "D\\u0000");
    let (identity, notice) = read(&text).into_identity_and_notice();
    assert_eq!(identity.app_name, "A\u{fffd}");
    assert_eq!(identity.app_icon, "I\u{fffd}");
    assert_eq!(notice.title, "T\u{fffd}");
    assert_eq!(notice.body, "B\u{fffd}");
    // `.expect(..)` takes the channel and fails the test when there is none.
    let channel: Channel = notice.channel.expect("the channel");
    assert_eq!(channel.name, "C\u{fffd}");
    assert_eq!(channel.title, "K\u{fffd}");
    assert_eq!(channel.description, "W\u{fffd}");
    assert_eq!(channel.icon, "D\u{fffd}");
}
