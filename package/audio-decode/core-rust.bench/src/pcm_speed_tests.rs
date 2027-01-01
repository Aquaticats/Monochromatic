//! Hold uncompressed PCM conversion ahead of the per-sample push form.
//! Reading a container can outweigh a slow conversion,
//! so this test times the converter alone against the old `Vec::with_capacity` and `push` loop.

/// Include the real shared PCM source so the speed gate covers the exact code containers call.
/// Why:
/// The shared file also holds helpers for containers this gate does not time,
/// so unused-helper warnings are expected here.
#[allow(dead_code)]
#[path = "../../core-rust/src/pcm.rs"]
mod pcm;

/// Import what a pair of timed programs needs from the shared turn-taking library.
use monochromatic_speed_comparison_in_turns::{
    comparing_two_programs::{
        Rounds,
        Side,
        TimeASide,
        compare_two_programs,
    },
    judging_the_turns::{
        Bounds,
        Figure,
        Verdict,
    },
};
/// Import the monotonic clock and the optimization barrier.
use std::{
    hint::black_box,
    time::{
        Duration,
        Instant,
    },
};

/// A block of 65,536 samples:
/// one of every signed 16-bit value and enough work to dwarf a small allocation.
/// Why:
/// Small blocks spend much of a turn in the allocator,
/// while this block shows the conversion loop's own cost.
const BLOCK_SAMPLES: usize = 1 << 16;

/// The number of samples one turn converts before stopping the clock.
/// Why:
/// Two million samples per turn is the existing budget shared by the playback comparisons.
const TURN_SAMPLES: usize = 2_000_000;

/// Measured control arms agreed within 1.5 on the probes;
/// allow a little more for busy machines.
/// Why:
/// A control spread beyond this only refuses a verdict when the bound lies between its two arms.
const MOST_CONTROL_SPREAD: f64 = 2.0;

/// Conversion may take at most this many times the per-sample push form for signed 16-bit PCM.
/// Why:
/// Measured ratios were 0.069 on AMD EPYC,
/// 0.130 on Intel Xeon and 0.187 on ARM Neoverse-N1,
/// while the push form itself is 1.0.
const SIGNED16_MOST_TIMES: f64 = 0.40;

/// Conversion may take at most this many times the per-sample push form for signed 24-bit PCM on x86-64.
/// Why:
/// The AVX2 build measured 0.741 on AMD EPYC and 0.699 on Intel Xeon,
/// while the push form itself is 1.0.
#[cfg(not(target_arch = "aarch64"))]
const SIGNED24_MOST_TIMES: f64 = 0.90;

/// Conversion may take at most this many times the per-sample push form for signed 24-bit PCM on ARM.
/// Why:
/// On ARM the iterator form measured 1.052 of the push form on Neoverse-N1,
/// so the listener there gets the slightly slower iterator form.
/// The x86-64 build enables AVX2 and vectorizes this loop in its scalar push form;
/// the ARM build uses only the baseline NEON instructions and does not vectorize the 3-byte unpack,
/// leaving both forms scalar with the iterator overhead.
#[cfg(target_arch = "aarch64")]
const SIGNED24_MOST_TIMES: f64 = 1.20;

/// Conversion may take at most this many times the per-sample push form for signed 32-bit PCM.
/// Why:
/// Measured ratios were 0.101 on AMD EPYC,
/// 0.141 on Intel Xeon and 0.169 on ARM Neoverse-N1,
/// while the push form itself is 1.0.
const SIGNED32_MOST_TIMES: f64 = 0.40;

/// Conversion may take at most this many times the per-sample push form for 32-bit float PCM.
/// Why:
/// Measured ratios were 0.738 on AMD EPYC,
/// 0.815 on Intel Xeon and 0.664 on ARM Neoverse-N1,
/// while the push form itself is 1.0;
/// the finite check is separate from the push loop,
/// so the gain shows directly against the old check-and-push loop.
const FLOAT32_MOST_TIMES: f64 = 0.90;

/// Conversion may take at most this many times the per-sample push form for either G.711 table.
/// Why:
/// Measured ratios were 0.284 and 0.276 on AMD EPYC,
/// 0.339 and 0.344 on Intel Xeon and 0.437 and 0.439 on ARM Neoverse-N1,
/// while the push form itself is 1.0.
const LAW_MOST_TIMES: f64 = 0.60;

/// The six converter paths this gate covers.
#[derive(Clone, Copy, Debug)]
enum Kind {
    /// Signed 16-bit little-endian integers through `signed16`.
    Signed16,
    /// Packed 24-bit little-endian integers through `integers`.
    Signed24,
    /// Signed 32-bit little-endian integers through `integers`.
    Signed32,
    /// 32-bit little-endian floats through `floats`.
    Float32,
    /// G.711 A-law bytes through `alaw`.
    ALaw,
    /// G.711 mu-law bytes through `mulaw`.
    MuLaw,
}

/// Build deterministic input bytes for one converter path.
/// Why:
/// Both timed sides receive identical bytes and allocate one result of the same length,
/// so only conversion work differs.
fn fixture(kind: Kind) -> Vec<u8> {
    let mut bytes = Vec::new();
    match kind {
        Kind::Signed16 => {
            for value in i16::MIN..=i16::MAX {
                bytes.extend_from_slice(&value.to_le_bytes());
            }
        }
        Kind::Signed24 => {
            for index in 0..BLOCK_SAMPLES * size_of::<[u8; 3]>() {
                bytes.push(index as u8);
            }
        }
        Kind::Signed32 => {
            for index in 0..BLOCK_SAMPLES * size_of::<i32>() {
                bytes.push(index as u8);
            }
        }
        Kind::Float32 => {
            for index in 0..BLOCK_SAMPLES {
                let value = index as f32 / BLOCK_SAMPLES as f32;
                bytes.extend_from_slice(&value.to_le_bytes());
            }
        }
        Kind::ALaw | Kind::MuLaw => {
            for index in 0..BLOCK_SAMPLES {
                bytes.push(index as u8);
            }
        }
    }
    return bytes;
}

/// The 256 expanded values one G.711 law uses,
/// built once outside the timed turns.
/// Why:
/// The old push form pushed one lookup per byte;
/// building the table from the production converter keeps its values identical without timing the table construction.
fn expanded_law_values(kind: Kind) -> Vec<f32> {
    let convert = match kind {
        Kind::ALaw => pcm::alaw,
        Kind::MuLaw => pcm::mulaw,
        _ => return Vec::new(),
    };
    return (0..=u8::MAX)
        .map(|byte| return convert(&[byte])[0])
        .collect();
}

/// Convert one complete fixture block through the exact shared source function.
/// Why:
/// The subject side must call the production converter,
/// not an inline copy in the test.
fn convert(
    kind: Kind,
    bytes: &[u8],
) -> Vec<f32> {
    return match kind {
        Kind::Signed16 => pcm::signed16(bytes, -1, i16::from_le_bytes),
        Kind::Signed24 => pcm::integers(bytes, -1, pcm::signed24_little),
        Kind::Signed32 => pcm::integers(bytes, -1, pcm::signed32_little),
        Kind::Float32 => pcm::floats(bytes, f32::from_le_bytes).expect("finite float fixture"),
        Kind::ALaw => pcm::alaw(bytes),
        Kind::MuLaw => pcm::mulaw(bytes),
    };
}

/// The old per-sample push loop for integer PCM.
/// Why:
/// This control keeps the `Vec::with_capacity` and `push` shape the optimized converter replaced.
fn push_integers<const N: usize>(
    bytes: &[u8],
    mask: i32,
    unpack: impl Fn([u8; N]) -> i32 + Clone,
) -> Vec<f32> {
    let magnitude = (1_u64 << (N * u8::BITS as usize - 1)) as f32;
    let (samples, _) = bytes.as_chunks::<N>();
    let mut decoded = Vec::with_capacity(samples.len());
    for &sample in samples {
        decoded.push((unpack(sample) & mask) as f32 / magnitude);
    }
    return decoded;
}

/// The old per-sample finite check and push loop for floating-point PCM.
/// Why:
/// This control rejects non-finite samples inside the loop and pushes one value at a time as the old converter did.
fn push_floats<const N: usize>(
    bytes: &[u8],
    unpack: impl Fn([u8; N]) -> f32 + Clone,
) -> std::io::Result<Vec<f32>> {
    let (samples, _) = bytes.as_chunks::<N>();
    let mut decoded = Vec::with_capacity(samples.len());
    for &sample in samples {
        let value = unpack(sample);
        if !value.is_finite() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "non-finite PCM sample",
            ));
        }
        decoded.push(value);
    }
    return Ok(decoded);
}

/// The old per-sample push loop for signed 16-bit PCM.
/// Why:
/// Masking at 16 bits before widening keeps the control identical to the old converter.
fn push_signed16(
    bytes: &[u8],
    mask: i32,
    unpack: impl Fn([u8; size_of::<i16>()]) -> i16 + Clone,
) -> Vec<f32> {
    let precision = mask as i16;
    let (words, _) = bytes.as_chunks::<{ size_of::<i16>() }>();
    let mut decoded = Vec::with_capacity(words.len());
    for &word in words {
        let signed = unpack(word) & precision;
        decoded.push(f32::from(signed) * (1.0 / -f32::from(i16::MIN)));
    }
    return decoded;
}

/// The old per-sample push loop for one G.711 law.
/// Why:
/// Both laws share one table lookup per byte and differ only in the table values.
fn push_law(
    bytes: &[u8],
    values: &[f32],
) -> Vec<f32> {
    let mut decoded = Vec::with_capacity(bytes.len());
    for &byte in bytes {
        decoded.push(values[usize::from(byte)]);
    }
    return decoded;
}

/// Convert one complete fixture block through the old per-sample push form.
/// Why:
/// The control side must perform the same conversion the optimized form replaced.
fn push_form(
    kind: Kind,
    bytes: &[u8],
    law_values: &[f32],
) -> Vec<f32> {
    return match kind {
        Kind::Signed16 => push_signed16(bytes, -1, i16::from_le_bytes),
        Kind::Signed24 => push_integers(bytes, -1, pcm::signed24_little),
        Kind::Signed32 => push_integers(bytes, -1, pcm::signed32_little),
        Kind::Float32 => push_floats(bytes, f32::from_le_bytes).expect("finite float fixture"),
        Kind::ALaw | Kind::MuLaw => push_law(bytes, law_values),
    };
}

/// One timed case:
/// the production converter and the old per-sample push form it is compared with.
struct Case {
    /// Which sample layout this case converts.
    kind: Kind,
    /// Input bytes converted on both sides.
    bytes: Vec<u8>,
    /// Expanded G.711 values,
    /// empty for non-law kinds.
    law_values: Vec<f32>,
    /// How many conversions one turn performs.
    passes: usize,
}

/// Give the shared comparer one subject turn and two identical control turns.
impl TimeASide for Case {
    /// Time one batch of the production conversion or the old push form.
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        let started = Instant::now();
        for _ in 0..self.passes {
            let output = match side {
                Side::Subject => convert(self.kind, black_box(&self.bytes)),
                Side::Control => push_form(self.kind, black_box(&self.bytes), &self.law_values),
            };
            black_box(output);
        }
        return started.elapsed();
    }
}

/// Check every converter path against the old push form and collect all failures at once.
#[test]
fn uncompressed_pcm_conversion_stays_ahead_of_a_per_sample_push() {
    let cases = [
        ("signed16", Kind::Signed16, SIGNED16_MOST_TIMES),
        ("signed24", Kind::Signed24, SIGNED24_MOST_TIMES),
        ("signed32", Kind::Signed32, SIGNED32_MOST_TIMES),
        ("float32", Kind::Float32, FLOAT32_MOST_TIMES),
        ("alaw", Kind::ALaw, LAW_MOST_TIMES),
        ("mulaw", Kind::MuLaw, LAW_MOST_TIMES),
    ];
    let passes = (TURN_SAMPLES / BLOCK_SAMPLES).clamp(1, 128);
    let mut failures = Vec::new();
    for (name, kind, most_times) in cases {
        let bytes = fixture(kind);
        let law_values = expanded_law_values(kind);
        let mut case = Case {
            kind,
            bytes,
            law_values,
            passes,
        };
        let judgement = compare_two_programs(
            &mut case,
            Rounds {
                warm_up: 1,
                at_least: 9,
                at_most: 27,
            },
            Bounds {
                figure: Figure::Middle,
                most_times,
                most_control_spread: MOST_CONTROL_SPREAD,
            },
        );
        let line = judgement.line(name);
        eprintln!("{line}");
        if judgement.verdict != Verdict::Within {
            failures.push(line);
        }
    }
    assert!(
        failures.is_empty(),
        "PCM conversion took too long against the per-sample push form: {failures:?}"
    );
}
