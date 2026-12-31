//! Cold and replay HE-AAC seek speed and sample tests.

use super::*;

/// Alternate directions and include the two boundary cases where the
/// previous seek history had its largest errors.
/// Validate every presented
/// sample before timing the first chunk from each independent jump.
#[test]
fn he_aac_seek_meets_previous_player_speed() {
    let mut failures = Vec::new();
    let tone = include_bytes!("../../../music-player/desktop-app/fixture/tone.he-aac.m4a");
    let ticks = include_bytes!("../../../music-player/desktop-app/fixture/ticks.he-aac-v2.m4a");
    for (name, bytes, boundary) in [
        ("tone.he-aac.m4a", tone.as_slice(), 33_792 - 1),
        ("ticks.he-aac-v2.m4a", ticks.as_slice(), 96_256 - 1),
    ] {
        let old = Previous::open_he(bytes);
        let Opened::Ready(candidate) =
            Opened::open(Cursor::new(bytes), Access::Complete).expect("MP4")
        else {
            panic!("declined {name}");
        };
        let reference = crate::previous_player::decode(bytes, false);
        let width = old.width;
        let frames = (reference.len() / width) as i64;
        assert_eq!(old.rate, candidate.rate());
        assert_eq!(width, usize::from(candidate.channels()));
        let mut batch = Jumps {
            candidate,
            old,
            targets: [frames * 3 / 4, frames / 3, frames - 1, boundary],
        };
        for target in batch.targets {
            let first = batch.jump(target);
            let baseline = batch.old.he_at(target);
            assert!(!first.is_empty());
            assert_eq!(first.len(), baseline.len());
            let offset = target as usize * width;
            let expected = &reference[offset..offset + first.len()];
            // The 0.001 existing cold seek limit plus the HE-AAC v2
            // full-stream bound in mp4_original_aac.rs.
            assert!(
                first
                    .iter()
                    .zip(expected)
                    .all(|(a, b)| return (a - b).abs() <= 0.001 + 0.000035)
            );
        }
        compare_turns(&format!("{name} seek"), &mut batch, &mut failures);
        // The old path always reconstructs a fresh decoder. Prime the MP4
        // header observations to time the replay path independently too.
        batch.candidate.seek_seconds(0.0).expect("rewind");
        while !batch.candidate.next_chunk().expect("prime").is_empty() {}
        compare_turns(&format!("{name} replay seek"), &mut batch, &mut failures);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
