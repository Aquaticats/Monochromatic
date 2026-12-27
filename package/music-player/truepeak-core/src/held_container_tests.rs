//! Tests of the shared held-container helpers.

use super::held_container::{
    frames_from_ticks,
    ticks_from_frames,
    track_shows_moving_picture,
};
use symphonia::core::codecs::CodecParameters;
use symphonia::core::codecs::audio::AudioCodecParameters;
use symphonia::core::codecs::video::VideoCodecId;
use symphonia::core::codecs::video::VideoCodecParameters;
use symphonia::core::codecs::video::well_known::CODEC_ID_MJPEG;
use symphonia::core::common::FourCc;
use symphonia::core::formats::Track;
use symphonia::core::units::TimeBase;

#[test]
fn matroska_milliseconds_convert_to_frames_and_back() {
    let time_base = TimeBase::try_new(1, 1000);
    assert_eq!(frames_from_ticks(time_base, 48_000, -21), -1_008);
    assert_eq!(frames_from_ticks(time_base, 48_000, 7979), 382_992);
    assert_eq!(ticks_from_frames(time_base, 48_000, 383_184), 7_983);
    assert_eq!(frames_from_ticks(None, 48_000, 383_184), 383_184);
    assert_eq!(ticks_from_frames(None, 48_000, 383_184), 383_184);
    assert_eq!(frames_from_ticks(time_base, 0, 123), 123);
    assert_eq!(ticks_from_frames(time_base, 0, 123), 123);
}

#[test]
fn moving_pictures_are_told_from_still_covers() {
    let mut film = Track::new(1);
    film.with_codec_params(CodecParameters::Video(VideoCodecParameters {
        codec: VideoCodecId::new(FourCc::new(*b"vp09")),
        ..Default::default()
    }));
    assert!(track_shows_moving_picture(&film));
    let mut cover = Track::new(2);
    cover.with_codec_params(CodecParameters::Video(VideoCodecParameters {
        codec: VideoCodecId::new(FourCc::new(*b"png ")),
        ..Default::default()
    }));
    assert!(!track_shows_moving_picture(&cover));
    let mut still = Track::new(3);
    still.with_codec_params(CodecParameters::Video(VideoCodecParameters {
        codec: CODEC_ID_MJPEG,
        ..Default::default()
    }));
    assert!(!track_shows_moving_picture(&still));
    let mut sound = Track::new(4);
    sound.with_codec_params(CodecParameters::Audio(AudioCodecParameters::new()));
    assert!(!track_shows_moving_picture(&sound));
}
