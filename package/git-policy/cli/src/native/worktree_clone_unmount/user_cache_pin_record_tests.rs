//! What:
//!  The words a removal prints when the `user-cache` pin is absent, which is what
//!  a machine with no hand-written pin answers.
//! Why:
//!  That sentence used to send a person to a one-time setup no release ships
//!  (the alpha.55 read's M2),
//!  so a person whose removal stopped there had no stated way on.
//!  The sentence now says that,
//!  writes down the record a person makes by hand until one exists,
//!  and the reason it must exist,
//!  and this control holds all three.

use super::{
    MAXIMUM_PIN_BYTES,
    PIN_KIND,
    PIN_VERSION,
    PinRefusal,
    USER_CACHE_PIN_PATH,
};
use std::path::Path;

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
    assert!(
        Path::new(USER_CACHE_PIN_PATH).is_absolute(),
        "the pin's path is the absolute one this control just read out of the sentence"
    );
    assert!(
        MAXIMUM_PIN_BYTES > 0,
        "the reader this refusal belongs to is bounded"
    );
}

/// The pin record this control's own sentence describes is one the reader accepts.
/// Why:
///  A sentence that names fields the reader refuses would send a person to a
///  record that cannot work,
///  so the object it describes is read back here.
#[test]
fn the_record_the_sentence_describes_is_one_this_route_reads() {
    let text: String = format!(
        "{{\"version\": \"{PIN_VERSION}\", \"kind\": \"{PIN_KIND}\", \"source\": \"tank/cache\", \"root-inode\": \"1\", \"device\": \"2\"}}\n"
    );
    let pin = super::pin_from_text(text.as_str()).expect("the described record reads");
    assert_eq!(pin.source, "tank/cache");
}
