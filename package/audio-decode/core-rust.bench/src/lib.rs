//! D203 compares the same player inputs with controls that take turns.

#![forbid(unsafe_code)]

#[cfg(test)]
mod compare_playback_cost;

#[cfg(test)]
mod previous_player;

#[cfg(test)]
mod playback_tests;

#[cfg(test)]
mod mp4_clock_tests;

#[cfg(test)]
mod mp4_speed_tests;

#[cfg(test)]
mod mp3_speed_tests;

#[cfg(test)]
mod vorbis_speed_tests;

#[cfg(test)]
mod matroska_tests;

#[cfg(test)]
mod previous_seek;

#[cfg(test)]
mod alac_speed_tests;

#[cfg(test)]
mod adpcm_speed_tests;

#[cfg(test)]
mod aiff_speed_tests;

#[cfg(test)]
mod mp4_held_speed_tests;

#[cfg(test)]
mod elementary_speed_tests;

#[cfg(test)]
mod previous_clock;

#[cfg(test)]
mod prefix_speed_tests;

#[cfg(test)]
mod ogg_flac_speed_tests;

#[cfg(test)]
mod mp4_audio_speed_tests;

#[cfg(test)]
mod caf_speed_tests;
