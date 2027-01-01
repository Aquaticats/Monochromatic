//! Tests of the factored synthesis against the direct matrix on AArch64.
use super::super::{
    as_uninit,
    head_after,
    polyphase_into,
    polyphase_stereo_into,
};
use super::GRANULE_LINES;

/// Compare the actual NEON path (including its final overlapping pair and
/// FIFO wraparound) with the unmodified direct matrix on the same CPU.
#[test]
fn arm_factored_and_direct_synthesis_agree_within_one_signed_sample_step() {
    assert!(super::super::super::isa::use_simd());
    let mut seed = 44_100_u32;
    let mut granule = || -> [f32; GRANULE_LINES] {
        return std::array::from_fn(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            return seed as f32 / u32::MAX as f32 - 0.5;
        });
    };
    let mut direct = [[0.0; 1024]; 3];
    let mut fast = [[0.0; 1024]; 3];
    let mut max_error = 0.0f32;
    let mut check = |a: &[f32], b: &[f32]| {
        assert_eq!(a.len(), b.len());
        for (&x, &y) in a.iter().zip(b) {
            let error = (x - y).abs();
            assert!(error <= 1.0 / 32768.0, "direct {x} factored {y}");
            max_error = max_error.max(error);
        }
    };
    let mut head = 0;
    for _ in 0..64 {
        let (l, r) = (granule(), granule());
        let mut wanted = [0.0; GRANULE_LINES];
        let mut got = [0.0; GRANULE_LINES];
        polyphase_into::<false>(&l, &mut direct[2], head, as_uninit(&mut wanted));
        polyphase_into::<true>(&l, &mut fast[2], head, as_uninit(&mut got));
        check(&wanted, &got);
        let mut stereo_wanted = [0.0; 2 * GRANULE_LINES];
        let mut stereo_got = [0.0; 2 * GRANULE_LINES];
        let [d0, d1, _] = &mut direct;
        let [f0, f1, _] = &mut fast;
        polyphase_stereo_into::<false>([&l, &r], [d0, d1], head, as_uninit(&mut stereo_wanted));
        polyphase_stereo_into::<true>([&l, &r], [f0, f1], head, as_uninit(&mut stereo_got));
        check(&stereo_wanted, &stereo_got);
        for (a, b) in direct.iter().zip(&fast) {
            check(a, b);
        }
        head = head_after(head);
    }
    // The two decompositions must have different rounding on dense inputs.
    assert!(
        max_error > 0.0,
        "both control arms used the same arithmetic"
    );
    eprintln!("maximum direct versus factored error: {max_error}");
}
