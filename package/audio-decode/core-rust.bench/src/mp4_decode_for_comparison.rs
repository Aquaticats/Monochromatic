//! Use the same MP4 source selection and packet decoders as the players.
use monochromatic_audio_decode::playback::{
    Access,
    Opened,
    Track,
};
use std::io::Cursor;
use truepeak_core::mp4_packet_decoder;

/// An unclaimed file would measure a fallback against itself.
pub(super) fn play(
    bytes: &[u8],
    first: bool,
) -> Vec<f32> {
    let Opened::Ready(mut track) = Opened::with_mp4(
        Cursor::new(bytes),
        Access::Complete,
        mp4_packet_decoder::create,
    )
    .expect("MP4 probe") else {
        panic!("MP4 reader did not claim the fixture");
    };
    assert!(matches!(*track, Track::Mp4(_)));
    let mut pcm = Vec::new();
    loop {
        let chunk = track.next_chunk().expect("shared MP4 samples");
        if first {
            return chunk;
        }
        if chunk.is_empty() {
            return pcm;
        }
        pcm.extend(chunk);
    }
}
