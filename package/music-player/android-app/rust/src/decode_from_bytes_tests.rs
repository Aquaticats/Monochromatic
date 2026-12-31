//! Exercise the real WAVE route through the player decoder.

/// An extensionless source,
/// like a provider's descriptor,
/// routes by the RIFF signature.
#[test]
fn extensionless_wave_uses_the_shared_reader_and_can_seek_before_delivery() {
    use std::io::Cursor;
    use symphonia::core::formats::probe::Hint;
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../desktop-app/fixture/tone.wav");
    let bytes = std::fs::read(path).expect("stereo PCM fixture");
    let mut source = crate::decode::open_media_source(Box::new(Cursor::new(bytes)), Hint::new())
        .expect("WAVE without a file name");
    let spec = source.spec();
    source
        .seek(spec.duration_secs)
        .expect("seek before first chunk");
    assert!(source.next_chunk().expect("end of WAVE").is_empty());
    source.seek(0.0).expect("restart");
    let frames = 1_usize << (spec.rate / 10).ilog2();
    let samples = source.next_chunk().expect("FFmpeg-sized PCM packet");
    assert_eq!(samples.len(), frames * usize::from(spec.channels));
}
