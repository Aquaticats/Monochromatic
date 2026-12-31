//! GENERATED:
//! the 512-tap polyphase synthesis window D[] (ISO 11172-3
//! Table 3-B.3).
//! Canonical ISO values.
mod window_taps_000_to_063;
mod window_taps_064_to_127;
mod window_taps_128_to_191;
mod window_taps_192_to_255;
mod window_taps_256_to_319;
mod window_taps_320_to_383;
mod window_taps_384_to_447;
mod window_taps_448_to_511;

pub static SYNTH_D: [f32; 512] = join_window_blocks([
    window_taps_000_to_063::WINDOW_TAPS_000_TO_063,
    window_taps_064_to_127::WINDOW_TAPS_064_TO_127,
    window_taps_128_to_191::WINDOW_TAPS_128_TO_191,
    window_taps_192_to_255::WINDOW_TAPS_192_TO_255,
    window_taps_256_to_319::WINDOW_TAPS_256_TO_319,
    window_taps_320_to_383::WINDOW_TAPS_320_TO_383,
    window_taps_384_to_447::WINDOW_TAPS_384_TO_447,
    window_taps_448_to_511::WINDOW_TAPS_448_TO_511,
]);

const fn join_window_blocks(blocks: [[f32; 64]; 8]) -> [f32; 512] {
    let mut all = [0.0; 512];
    let mut block = 0;
    while block < 8 {
        let mut tap = 0;
        while tap < 64 {
            all[block * 64 + tap] = blocks[block][tap];
            tap += 1;
        }
        block += 1;
    }
    return all;
}
