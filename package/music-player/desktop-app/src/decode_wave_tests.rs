//! Exercise the real WAVE route through the player decoder.

/// A held reader temporarily hides seekability to keep Symphonia away from the footer.
/// A WAVE probe must still use it without consuming that first seekability check.
#[test]
fn held_wave_uses_the_shared_reader_and_reports_its_packet_bound() {
    let path = crate::test_fixture::fixture("tone.wav");
    let mut player = crate::read_ahead::ReadAhead::default();
    let held = player.play(&path);
    let mut source = crate::decode::open_heard(&path, held).expect("held PCM file");
    // FFmpeg's PCM packet size rounds one tenth of a second down to a power of two.
    let spec = source.spec();
    let frames = 1_usize << (spec.rate / 10).ilog2();
    let samples = frames * usize::from(spec.channels);
    assert_eq!(
        source.largest_packet_bytes(),
        (samples * size_of::<i16>()) as u64
    );
    assert_eq!(
        source.next_chunk().expect("first WAVE packet").len(),
        samples
    );
    source.seek(spec.duration_secs).expect("end of track");
    assert!(source.next_chunk().expect("clean EOF").is_empty());
}
