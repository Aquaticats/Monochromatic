//! Hold uncompressed PCM conversion to a small multiple of copying a result block.
//! Reading a container can outweigh a slow conversion,
//! so this test times the converter alone.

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

/// The number of samples one turn converts or copies before stopping the clock.
/// Why:
/// Two million samples per turn is the existing budget shared by the playback comparisons.
const TURN_SAMPLES: usize = 2_000_000;

/// Measured copy-control arms agreed within 1.5 on the probes;
/// allow a little more for busy machines.
/// Why:
/// A control spread beyond this only refuses a verdict when the bound lies between its two arms.
const MOST_CONTROL_SPREAD: f64 = 2.0;

/// Conversion may take at most this many times copying a result block for signed 16-bit PCM.
/// Why:
/// The measured post-fix ratio is about 1 and copying a result block is the memory floor;
/// the measured `Vec::with_capacity` with `push` ratio is above 12.
const SIGNED16_MOST_TIMES: f64 = 4.0;

/// Conversion may take at most this many times copying a result block for signed 24-bit PCM.
/// Why:
/// Packed 24-bit unpacking is the slowest layout;
/// its measured post-fix ratio is about 9,
/// while the measured `push` form is about 15,
/// so the bound sits between them.
const SIGNED24_MOST_TIMES: f64 = 12.0;

/// Conversion may take at most this many times copying a result block for signed 32-bit PCM.
/// Why:
/// The measured post-fix ratio is about 1 and the measured `push` form is above 11.
const SIGNED32_MOST_TIMES: f64 = 4.0;

/// Conversion may take at most this many times copying a result block for 32-bit float PCM.
/// Why:
/// The post-fix ratio was about 6.8 on x86-64-v3 and 5 to 6 on ARM,
/// while the x86 `push` form was above 13;
/// the bound leaves room for the finite check pass and ARM variance while catching the early-return loop on x86.
const FLOAT32_MOST_TIMES: f64 = 8.0;

/// Conversion may take at most this many times copying a result block for either G.711 table.
/// Why:
/// The post-fix ratio was about 4.5 on x86-64-v3 and 2.7 on ARM,
/// while the measured `push` form was above 11 on x86
/// and above 6 on ARM.
const LAW_MOST_TIMES: f64 = 6.0;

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

/// Build deterministic input bytes and a result-sized copy source for one converter path.
/// Why:
/// Both timed sides allocate and write one `Vec<f32>` of the same length,
/// so only conversion work differs.
fn fixture(kind: Kind) -> (Vec<u8>, Vec<f32>) {
    let mut bytes = Vec::new();
    let mut copy_source = Vec::with_capacity(BLOCK_SAMPLES);
    match kind {
        Kind::Signed16 => {
            for value in i16::MIN..=i16::MAX {
                bytes.extend_from_slice(&value.to_le_bytes());
                copy_source.push(0.0);
            }
        }
        Kind::Signed24 => {
            for index in 0..BLOCK_SAMPLES * size_of::<[u8; 3]>() {
                bytes.push(index as u8);
            }
            for _ in 0..BLOCK_SAMPLES {
                copy_source.push(0.0);
            }
        }
        Kind::Signed32 => {
            for index in 0..BLOCK_SAMPLES * size_of::<i32>() {
                bytes.push(index as u8);
            }
            for _ in 0..BLOCK_SAMPLES {
                copy_source.push(0.0);
            }
        }
        Kind::Float32 => {
            for index in 0..BLOCK_SAMPLES {
                let value = index as f32 / BLOCK_SAMPLES as f32;
                bytes.extend_from_slice(&value.to_le_bytes());
                copy_source.push(value);
            }
        }
        Kind::ALaw | Kind::MuLaw => {
            for index in 0..BLOCK_SAMPLES {
                bytes.push(index as u8);
            }
            for _ in 0..BLOCK_SAMPLES {
                copy_source.push(0.0);
            }
        }
    }
    return (bytes, copy_source);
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

/// One timed case:
/// the converter under test and the result-sized copy it is compared with.
struct Case {
    /// Which sample layout this case converts.
    kind: Kind,
    /// Input bytes converted on the subject side.
    bytes: Vec<u8>,
    /// Result-sized float block copied on the control side.
    copy_source: Vec<f32>,
    /// How many conversions or copies one turn performs.
    passes: usize,
}

/// Give the shared comparer one subject turn and two identical control turns.
impl TimeASide for Case {
    /// Time one batch of conversion or of result-sized copying.
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        let started = Instant::now();
        for _ in 0..self.passes {
            let output = match side {
                Side::Subject => convert(self.kind, black_box(&self.bytes)),
                Side::Control => self.copy_source.to_vec(),
            };
            black_box(output);
        }
        return started.elapsed();
    }
}

/// Check every converter path against its copy control and collect all failures at once.
#[test]
fn uncompressed_pcm_conversion_stays_near_a_result_copy() {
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
        let (bytes, copy_source) = fixture(kind);
        let mut case = Case {
            kind,
            bytes,
            copy_source,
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
        "PCM conversion took too long against a result copy: {failures:?}"
    );
}
