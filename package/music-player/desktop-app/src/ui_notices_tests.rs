// What:     Unit tests for `ui_notices.rs`, pulled in by `#[cfg(test)] #[path = "ui_notices_tests.rs"] mod tests;`.
// Why:      The message names the file and avoids developer words.

use super::*;

#[test]
fn a_removed_playing_file_says_playback_stopped() {
    assert_eq!(
        file_gone_message(Path::new("/lib/Tiny/02.wav"), true),
        "02.wav was removed from the folder, so playback stopped."
    );
}

#[test]
fn a_removed_idle_file_does_not_claim_a_stop() {
    assert_eq!(
        file_gone_message(Path::new("/lib/Tiny/02.wav"), false),
        "02.wav was removed from the folder."
    );
}

#[test]
fn a_path_without_a_file_name_is_shown_whole() {
    assert_eq!(
        file_gone_message(Path::new("/"), false),
        "/ was removed from the folder."
    );
}

#[test]
fn the_missing_audio_message_names_the_cause_and_both_ways_to_fix_it() {
    let message = audio_unavailable_message();
    assert!(
        message.contains("No sound output"),
        "the cause is stated: {message}"
    );
    assert!(
        message.contains("PipeWire"),
        "the sound server option is named: {message}"
    );
    assert!(
        message.contains("ALSA"),
        "the sound card option is named: {message}"
    );
    assert!(
        message.contains("by itself"),
        "the person is told that nothing else has to be done: {message}"
    );
}

#[test]
fn a_chosen_file_with_a_long_name_keeps_the_end_of_the_report() {
    let name = format!("start{}end.flac", "a".repeat(200));
    let message = chosen_file_unplayable_message(&Path::new("/lib").join(&name));
    assert!(message.ends_with("end.flac can't be played."), "got {message:?}");
    assert!(message.starts_with("start") && message.contains('\u{2026}'), "got {message:?}");
}

#[test]
fn a_denied_file_with_a_long_name_keeps_the_end_of_the_report() {
    let name = format!("start{}end.flac", "a".repeat(200));
    let message = denied_file_message(&Path::new("/lib").join(&name));
    assert!(message.ends_with("end.flac."), "got {message:?}");
    assert!(message.contains("read start") && message.contains('\u{2026}'), "got {message:?}");
}

#[test]
fn a_chosen_file_with_a_short_name_is_reported_in_the_notification_words() {
    assert_eq!(
        chosen_file_unplayable_message(Path::new("/lib/02.wav")),
        "02.wav can't be played."
    );
}
