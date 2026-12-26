//! What:
//!  Controls of the record of a try to settle and of the word that makes one let go.
//! Why:
//!  A record of another add must say nothing,
//!  and a word nobody waits behind must stop nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a record of another add says nothing', ...);
//! ```

use super::{
    Attempt,
    AttemptState,
    GAVE_WAY,
    ask_to_give_way,
    give_way_if_asked,
    read_attempt,
    the_try_let_go,
    watch_for_the_word,
    withdraw_the_word_to_give_way,
    write_attempt,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::path::PathBuf;

/// A record reads back whole,
/// with a reason of several lines,
/// and is nothing to another add of the slot.
#[test]
fn a_record_reads_back_for_its_own_add_alone() {
    let home: PathBuf = fixture("unfinished-add-attempt-record");
    let written: Attempt = Attempt {
        state: AttemptState::Stays,
        pid: 7,
        seen: String::from("abc"),
        said: String::from("one line\nand another = with a sign"),
        tries: 0,
    };
    write_attempt(home.as_path(), "topic", "nonce-a", &written).expect("the record writes");
    assert_eq!(
        read_attempt(home.as_path(), "topic", Some("nonce-a")),
        Some(written.clone())
    );
    assert_eq!(read_attempt(home.as_path(), "topic", None), Some(written));
    assert_eq!(read_attempt(home.as_path(), "topic", Some("nonce-b")), None);
    assert_eq!(read_attempt(home.as_path(), "other", None), None);
    // A running try has said nothing yet, and a removal must be able to read that it runs.
    let running: Attempt = Attempt {
        state: AttemptState::Running,
        pid: 7,
        seen: String::new(),
        said: String::new(),
        tries: 0,
    };
    write_attempt(home.as_path(), "topic", "nonce-a", &running).expect("the record writes");
    assert_eq!(read_attempt(home.as_path(), "topic", None), Some(running));
    remove(home.as_path());
}

/// The word stops only a thread that watches the slot it was left for,
/// and no longer once it is withdrawn.
#[test]
fn the_word_stops_only_the_thread_that_watches_for_it() {
    let home: PathBuf = fixture("unfinished-add-give-way");
    assert_eq!(give_way_if_asked(), Ok(()), "a thread that watches nothing");
    watch_for_the_word(Some((home.as_path(), "topic")));
    assert_eq!(give_way_if_asked(), Ok(()), "no word stands yet");
    ask_to_give_way(home.as_path(), "other").expect("the word writes");
    assert_eq!(give_way_if_asked(), Ok(()), "a word for another slot");
    ask_to_give_way(home.as_path(), "topic").expect("the word writes");
    assert_eq!(give_way_if_asked(), Err(String::from(GAVE_WAY)));
    assert!(
        the_try_let_go(),
        "the try records that it was asked to let go"
    );
    withdraw_the_word_to_give_way(home.as_path(), "topic");
    assert_eq!(give_way_if_asked(), Ok(()), "the word was withdrawn");
    assert!(the_try_let_go(), "the flag outlives the withdrawn word");
    watch_for_the_word(Some((home.as_path(), "topic")));
    assert!(!the_try_let_go(), "the next try starts with no let-go flag");
    watch_for_the_word(None);
    remove(home.as_path());
}

/// A word left by a removal that no longer runs stops nothing.
#[test]
fn a_dead_removals_word_stops_nothing() {
    let home: PathBuf = fixture("unfinished-add-dead-word");
    ask_to_give_way(home.as_path(), "topic").expect("the word writes");
    let marker: PathBuf = home.join("topic.give-way");
    // No process has this number: Linux never gives one above 4,194,304.
    std::fs::write(marker.as_path(), "pid=4294967295\n").expect("the word of a dead process");
    watch_for_the_word(Some((home.as_path(), "topic")));
    assert_eq!(give_way_if_asked(), Ok(()));
    watch_for_the_word(None);
    remove(home.as_path());
}
