//! Vorbis speaker order and comment validation,
//! independent of Ogg framing.

use super::{
    reorder,
    validate_comments,
};

#[test]
fn speaker_positions_match_the_player_for_every_vorbis_layout() {
    // One-based source positions make omission, duplication and order visible.
    // The expected destination order is front pair, center, LFE, rear, side.
    for expected in [
        &[1][..],
        &[1, 2],
        &[1, 3, 2],
        &[1, 2, 3, 4],
        &[1, 3, 2, 4, 5],
        &[1, 3, 2, 6, 4, 5],
        &[1, 3, 2, 7, 6, 4, 5],
        &[1, 3, 2, 8, 6, 7, 4, 5],
    ] {
        let channels = expected.len();
        let mut samples: Vec<_> = (1..=channels).map(|n| return n as f32).collect();
        samples.extend((1..=channels).map(|n| return -(n as f32)));
        reorder(&mut samples, channels);
        for (position, &source) in expected.iter().enumerate() {
            assert_eq!(samples[position], source as f32);
            assert_eq!(samples[channels + position], -(source as f32));
        }
    }
}

#[test]
fn comments_check_every_length_and_the_framing_bit_without_decoding_tag_text() {
    // Vorbis I section 5.2 permits a vendor and user fields containing arbitrary bytes.
    let comment = b"\x03vorbis\x01\0\0\0X\x01\0\0\0\x03\0\0\0K=V\x01";
    validate_comments(comment).expect("vendor and one tag");
    for end in 0..comment.len() {
        assert!(validate_comments(&comment[..end]).is_err());
    }
    let mut absent_flag = *comment;
    *absent_flag.last_mut().expect("framing byte") = 0;
    assert!(validate_comments(&absent_flag).is_err());
    assert!(validate_comments(b"\x03vorbis\xff\xff\xff\xff").is_err());
    assert!(validate_comments(b"\x03vorbis\0\0\0\0\xff\xff\xff\xff\x01").is_err());
    assert!(validate_comments(b"\x05vorbis\0\0\0\0\0\0\0\0\x01").is_err());
}
