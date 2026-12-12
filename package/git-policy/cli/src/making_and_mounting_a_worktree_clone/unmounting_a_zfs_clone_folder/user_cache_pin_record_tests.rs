//! What:
//!  The words a removal prints when the `user-cache` pin is absent,
//!  which is what a machine with no hand-written pin answers.
//! Why:
//!  That sentence used to send a person to a one-time setup no release ships,
//!  which the alpha.55 read's M2 found,
//!  so a person whose removal stopped there had no stated way on.
//!  The sentence now says that,
//!  writes down the record a person makes by hand until one exists,
//!  and the reason it must exist,
//!  and this control holds all three.

use super::{
    PIN_KIND,
    PIN_VERSION,
    PinRefusal,
    USER_CACHE_PIN_PATH,
};

#[test]
fn an_absent_pins_refusal_says_no_release_ships_the_setup_and_what_a_person_writes() {
    let refusal: PinRefusal = PinRefusal::Missing {
        path: std::path::PathBuf::from(USER_CACHE_PIN_PATH),
    };
    let sentence: String = refusal.message();
    assert!(
        sentence.contains("No release ships the one-time setup that records this pin"),
        "the sentence says that no release ships the setup: {sentence}"
    );
    assert!(
        sentence.contains(PIN_VERSION) && sentence.contains(PIN_KIND),
        "the record a person writes carries this route's version and kind: {sentence}"
    );
    assert!(
        sentence.contains("write `root-inode` and `device` as quoted decimal strings"),
        "a person creating the pin needs the JSON field types: {sentence}"
    );
    assert!(
        sentence.contains("as root"),
        "and the sentence says who writes it: {sentence}"
    );
    assert!(
        sentence.contains(USER_CACHE_PIN_PATH),
        "and names the file: {sentence}"
    );
    assert!(
        sentence.contains("lands on the home underlay"),
        "and says what a bind made too early would do: {sentence}"
    );
}

/// The pin record this control's own sentence describes is one the reader accepts.
/// Why:
///  A sentence that names fields the reader refuses would send a person to a
///  record that cannot work,
///  so the object it describes is read back here.
#[test]
fn the_record_the_sentence_describes_is_one_this_route_reads() {
    let inode = u64::MAX;
    let device = u64::MIN;
    let text: String = format!(
        r#"{{"version":"{PIN_VERSION}","kind":"{PIN_KIND}","source":"tank/cache","root-inode":"{inode}","device":"{device}"}}"#
    );
    let pin = super::pin_from_text(text.as_str()).expect("the described record reads");
    assert_eq!(pin.source, "tank/cache");
    assert_eq!(pin.root_inode, inode);
    assert_eq!(pin.device, device);
    for (field, number) in [("root-inode", inode), ("device", device)] {
        let bare = text.replace(&format!(r#""{number}""#), &number.to_string());
        let refusal = super::pin_from_text(&bare).expect_err("a JSON number is not a string");
        let message = refusal.message();
        assert!(
            message.contains(field) && message.contains("quoted decimal string"),
            "the refusal needs to explain which field to quote: {message}"
        );
    }
}
