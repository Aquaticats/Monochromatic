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
fn linux_is_told_to_start_the_sound_server_or_set_up_a_card() {
    let message = audio_unavailable_message_on(SoundSystem::Linux);
    for part in ["No sound output", "PipeWire", "ALSA", "by itself"] {
        assert!(message.contains(part), "{part}: {message}");
    }
}

#[test]
fn macos_and_windows_are_told_to_connect_an_output_and_nothing_of_linux() {
    for (system, verb) in [
        (SoundSystem::MacOs, "Connect"),
        (SoundSystem::Windows, "Plug in"),
    ] {
        let message = audio_unavailable_message_on(system);
        for part in [
            "No sound output",
            verb,
            "turn on",
            "headphones",
            "by itself",
        ] {
            assert!(message.contains(part), "{part}: {message}");
        }
        assert!(
            !message.contains("PipeWire") && !message.contains("ALSA"),
            "{message}"
        );
    }
}

#[test]
fn a_chosen_file_with_a_long_name_keeps_the_end_of_the_report() {
    let name = format!("start{}end.flac", "a".repeat(200));
    let message = chosen_file_unplayable_message(&Path::new("/lib").join(&name));
    assert!(
        message.ends_with("end.flac can't be played."),
        "got {message:?}"
    );
    assert!(
        message.starts_with("start") && message.contains('\u{2026}'),
        "got {message:?}"
    );
}

#[test]
fn a_denied_file_with_a_long_name_keeps_the_end_of_the_report() {
    let name = format!("start{}end.flac", "a".repeat(200));
    let message = denied_file_message(&Path::new("/lib").join(&name));
    assert!(message.ends_with("end.flac."), "got {message:?}");
    assert!(
        message.contains("read start") && message.contains('\u{2026}'),
        "got {message:?}"
    );
}

#[test]
fn a_folder_that_does_not_answer_is_named_with_a_long_name_cut_in_the_middle() {
    let name = format!("start{}end.flac", "a".repeat(200));
    let message = folder_not_answering_message(&name);
    assert!(
        message.ends_with(
            "end.flac” is not answering yet. It opens by itself when its drive answers."
        ),
        "got {message:?}"
    );
    assert!(
        message.starts_with("The folder “start") && message.contains('\u{2026}'),
        "got {message:?}"
    );
}

#[test]
fn a_chosen_file_with_a_short_name_is_reported_in_the_notification_words() {
    assert_eq!(
        chosen_file_unplayable_message(Path::new("/lib/02.wav")),
        "02.wav can't be played."
    );
}

#[test]
fn a_chosen_file_without_sound_says_it_has_no_sound() {
    assert_eq!(
        chosen_file_no_sound_message(Path::new("/lib/Silent Reel.mkv")),
        "Silent Reel.mkv can't be played. It has no sound."
    );
}
