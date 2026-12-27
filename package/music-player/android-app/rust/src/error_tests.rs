//! Cause classification tests for `PlayerError`.

use super::{
    PlayerError,
    PlayerErrorCause,
};

/// A file without an audio track,
/// and one whose track gives no sound,
/// have the no-sound cause of their own.
#[test]
fn no_sound_errors_have_their_own_cause() {
    for error in [
        PlayerError::no_audio_track(),
        PlayerError::no_sound(),
    ] {
        assert_eq!(error.cause(), PlayerErrorCause::NoSound);
    }
    let other = PlayerError::no_audio_codec_parameters();
    assert_eq!(other.cause(), PlayerErrorCause::Other);
}
