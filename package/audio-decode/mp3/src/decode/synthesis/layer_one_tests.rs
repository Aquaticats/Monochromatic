//! Tests of Layer I's factored synthesis against the direct filter bank.
use super::super::polyphase_blocks;
use super::layer1_blocks;
use crate::frame::SUBBANDS;

/// Exercise consecutive mono and interleaved stereo frames across multiple turns of the history ring.
/// The direct product in `polyphase_blocks` is the reference.
#[cfg(all(test, any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn layer1_factored_output_matches_direct_within_one_signed_sample_step() {
    let mut seed = 48_000_u32;
    for stride in [1, 2] {
        let mut direct = [0.0; 1024];
        let mut factored = [0.0; 1024];
        let mut head = 0;
        for _ in 0..64 {
            let blocks = std::array::from_fn(|_| {
                return std::array::from_fn(|_| {
                    seed ^= seed << 13;
                    seed ^= seed >> 17;
                    seed ^= seed << 5;
                    return seed as f32 / u32::MAX as f32 - 0.5;
                });
            });
            let mut baseline = vec![0.0; 12 * SUBBANDS * stride];
            let mut actual = baseline.clone();
            polyphase_blocks(&blocks, &mut direct, &mut baseline, stride);
            layer1_blocks(&blocks, &mut factored, &mut head, &mut actual, stride);
            for (a, b) in baseline.iter().zip(actual) {
                assert!((a - b).abs() <= 1.0 / 32768.0, "direct {a} factored {b}");
            }
        }
    }
}
