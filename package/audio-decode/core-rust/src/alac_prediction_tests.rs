//! Exercise syntax choices that the player fixtures' encoders never select.
//! Use literal residuals to isolate predictor arithmetic from Rice parameters.

use super::{
    Decoder,
    MONO,
    PAIR,
    Packet,
    cookie,
};

/// A stream whose history stays above the zero-run threshold.
fn fixed(
    channels: u8,
    depth: u8,
    frames: usize,
) -> Decoder {
    let mut config = cookie(depth, channels, frames as u32);
    config[7] = u8::MAX;
    return Decoder::open(&config).expect("fixed history stream");
}

impl Packet {
    /// A prediction header with a constant history multiplier of zero.
    fn predictor(
        &mut self,
        mode: u32,
        quant: u32,
        coefficients: &[i16],
    ) {
        self.put(4, mode);
        self.put(4, quant);
        self.put(3, 0);
        self.put(5, coefficients.len() as u32);
        for &coefficient in coefficients {
            self.put(16, coefficient as u32);
        }
    }

    /// Nine ones introduce a literal.
    /// The low bit of the unsigned value carries the sign.
    fn literal(
        &mut self,
        width: u32,
        sample: i32,
    ) {
        self.put(9, u32::MAX);
        self.put(width, ((sample as u32) << 1) ^ ((sample >> 31) as u32));
    }
}

fn prediction(
    mode: u32,
    coefficients: &[i16],
    errors: &[i32],
) -> Vec<i32> {
    let mut packet = Packet::default();
    packet.audio(MONO, false, 0, None);
    packet.put(16, 0);
    packet.predictor(mode, 1, coefficients);
    for &error in errors {
        packet.literal(16, error);
    }
    let samples = fixed(1, 16, errors.len())
        .decode(&packet.finish())
        .expect("prediction");
    return samples
        .iter()
        .map(|&s| return (s * 32_768.0) as i32)
        .collect();
}

#[test]
fn predictor_modes_warm_up_clip_and_adapt_without_crossing_packet_boundaries() {
    let errors = [1, 2, -3, 5];
    assert_eq!(prediction(0, &[], &errors), errors);
    // Order 31 is a first-order pass. Mode 15 adds another such pass.
    let first_order = [1, 3, 0, 5];
    assert_eq!(prediction(0, &[0; 31], &errors), first_order);
    assert_eq!(prediction(15, &[], &errors), first_order);
    assert_eq!(prediction(15, &[0; 31], &errors), [1, 4, 4, 9]);
    // A short packet can finish before the end of the predictor warm-up.
    assert_eq!(prediction(0, &[0; 8], &errors), first_order);
    assert_eq!(
        prediction(0, &[0; 31], &[32_767, 1, -1]),
        [32_767, -32_768, 32_767]
    );
    // A half-scaled weight of two increases after the positive error and
    // decreases after the negative one, changing the following output.
    assert_eq!(prediction(0, &[2], &[4, 2, 1, -1, 2]), [4, 6, 7, 7, 9]);
    // The predictor starts at an offset from the oldest sample, even for zero coefficients.
    assert_eq!(
        prediction(0, &[0; 8], &[1; 10]),
        [1, 2, 3, 4, 5, 6, 7, 8, 9, 2]
    );
}

#[test]
fn stereo_mixing_precedes_restoration_of_the_separate_low_bytes() {
    for (depth, low) in [(24u8, 8u32), (32, 16)] {
        let mut packet = Packet::default();
        packet.audio(PAIR, false, low / u8::BITS, None);
        packet.put(8, 1);
        packet.put(8, (-3i32) as u32);
        packet.predictor(0, 0, &[]);
        packet.predictor(0, 0, &[]);
        packet.put(low, 0x34);
        packet.put(low, 0x56);
        // The pair has one extra bit for the signed difference.
        packet.literal(17, 100);
        packet.literal(17, -6);
        let samples = fixed(2, depth, 1).decode(&packet.finish()).expect("matrix");
        let divisor = (1u32 << (depth - 1)) as f32;
        // Right = 100 - ((-6 * -3) >> 1), left = right - 6.
        assert_eq!(
            samples,
            [
                ((85u32 << low) | 0x34) as f32 / divisor,
                ((91u32 << low) | 0x56) as f32 / divisor,
            ]
        );
    }
}

#[test]
fn disappearing_zero_run_suffix_bit_belongs_to_the_next_field() {
    // With initial history ten, the first sample uses k=1.
    // A zero error signals a run with k=4 and divisor fifteen.
    let mut start = Packet::default();
    start.audio(MONO, false, 0, None);
    start.put(16, 0);
    start.predictor(0, 0, &[]);
    start.put(1, 0);
    let mut exact = start.clone();
    exact.put(2, 0b10);
    exact.put(3, 0);
    // The next bit belongs to the END tag, not the zero remainder.
    let mut silent = Decoder::open(&cookie(16, 1, 16)).expect("header");
    assert_eq!(silent.decode(&exact.finish()).expect("zero run"), [0.0; 16]);
    let mut short = start.clone();
    short.put(5, 4);
    short.put(1, 0);
    let mut decoder = Decoder::open(&cookie(16, 1, 5)).expect("header");
    // Three more zeros, then code zero plus the sign bias yields negative one.
    assert_eq!(
        decoder.decode(&short.finish()).expect("biased residual"),
        [0.0, 0.0, 0.0, 0.0, -1.0 / 32_768.0]
    );
    let mut oversized = start;
    oversized.put(5, 6);
    assert!(decoder.decode(&oversized.finish()).is_err());
}

#[test]
fn rejects_invalid_widths_prediction_modes_and_out_of_range_mixing() {
    for (tag, low, shift, weight, mode) in [
        (MONO, 3, 0, 0, 0),
        (MONO, 2, 0, 0, 0),
        (MONO, 0, 0, 1, 0),
        (MONO, 0, 0, 0, 1),
        (PAIR, 0, 32, 1, 0),
    ] {
        let mut bad = Packet::default();
        bad.audio(tag, false, low, None);
        bad.put(8, shift);
        bad.put(8, weight);
        let width = if tag == PAIR { 2 } else { 1 };
        for _ in 0..width {
            bad.predictor(mode, 0, &[]);
        }
        for _ in 0..width {
            bad.literal(if tag == PAIR { 17 } else { 16 }, 7);
        }
        assert!(fixed(width, 16, 1).decode(&bad.finish()).is_err());
    }
    let mut wide = Packet::default();
    wide.audio(PAIR, false, 0, None);
    assert!(fixed(2, 32, 1).decode(&wide.finish()).is_err());
}
