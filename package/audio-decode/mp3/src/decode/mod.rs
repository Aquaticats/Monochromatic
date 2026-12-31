// Monochromatic: use the factored DCT on AArch64 for decoded frames.
//! MP3 decode pipeline.
//!
//! One frame flows through these bricks in order:
//!
//! ```text
//!  header ─▶ side info ─▶ bit reservoir ─▶ Huffman ─▶ scalefactors ─▶
//!  requantize ─▶ stereo (MS/intensity) ─▶ alias reduction ─▶
//!  hybrid IMDCT (+overlap) ─▶ polyphase synthesis ─▶ PCM
//! ```
//!
//! State that persists across frames lives on [`Mp3Decode`]:
//! the bit reservoir,
//! the per-channel IMDCT overlap,
//! and the synthesis filterbank FIFO.

use std::mem::MaybeUninit;

use crate::{
    Error,
    Result,
};

use crate::frame::{
    GRANULE_LINES,
    GranuleSideInfo,
    GranuleSpectrum,
    SUBBAND_LINES,
    SideInfo,
};
use crate::header::FrameHeader;

pub mod antialias;
pub mod codebooks;
pub mod huffman;
pub mod imdct;
pub mod requantize;
pub mod reservoir;
pub mod scalefactors;
pub mod sideinfo;
pub mod stereo;
pub mod synth_window;
pub mod synthesis;

/// Decode-stage profiler,
/// read via [`prof::dump`].
/// Same role as the encoder's:
/// find the real decode hotspots before optimizing.
///
/// The stage CLOCK is behind the `profile` cargo feature.
/// It used to run on every
/// build:
/// two `Instant::now()` per stage per granule and channel, ~52 clock reads
/// per stereo frame on the shipping path,
/// which is real time on a decoder doing a
/// frame in a few microseconds.
/// Without the feature [`time`] is a plain call.
/// The
/// deterministic censuses (block types,
/// kernel reach) stay on:
/// they cost a
/// handful of relaxed adds per frame and back `MP3_CENSUS` (the `env-tuning`
/// feature).
pub mod prof {
    use std::sync::atomic::{
        AtomicU64,
        Ordering,
    };
    // No clock on the browser target -- see `time` below.
    #[cfg(all(
        feature = "profile",
        not(all(target_arch = "wasm32", target_os = "unknown"))
    ))]
    use std::time::Instant;

    pub static HUFFMAN: AtomicU64 = AtomicU64::new(0);
    pub static SCALEFAC: AtomicU64 = AtomicU64::new(0);
    pub static REQUANT: AtomicU64 = AtomicU64::new(0);
    pub static STEREO: AtomicU64 = AtomicU64::new(0);
    pub static ANTIALIAS: AtomicU64 = AtomicU64::new(0);
    pub static IMDCT: AtomicU64 = AtomicU64::new(0);
    pub static SYNTH: AtomicU64 = AtomicU64::new(0);

    /// Deterministic block-type census,
    /// counted per granule x channel.
    /// A stage
    /// share tells you which path is hot;
    /// this tells you what POPULATION that
    /// path serves — the two IMDCT paths (36-point long vs 3x12-point short)
    /// have different kernels,
    /// so "the IMDCT got 2x cheaper" is only a claim
    /// about the population these counters actually saw.
    pub static N_LONG: AtomicU64 = AtomicU64::new(0);
    pub static N_SHORT: AtomicU64 = AtomicU64::new(0);
    /// Mixed blocks:
    /// short overall,
    /// but the lowest two subbands stay long,
    /// so
    /// they exercise BOTH IMDCT paths within one granule.
    pub static N_MIXED: AtomicU64 = AtomicU64::new(0);

    /// KERNEL REACH census,
    /// tallied once per granule (never per element,
    /// so the
    /// tap cannot become the thing measured).
    /// Units:
    /// long subbands through the
    /// 36-point IMDCT,
    /// and synthesis passes (18 per granule per channel,
    /// each one
    /// matrixing + windowing call).
    /// Every arm counts,
    /// so "the fast arm ran" comes
    /// with "the slow arm did not" (codec-vectorize-kernel REACHABILITY.md).
    pub static K_IMDCT_SIMD: AtomicU64 = AtomicU64::new(0);
    pub static K_IMDCT_SCALAR: AtomicU64 = AtomicU64::new(0);
    pub static K_SYNTH_SIMD: AtomicU64 = AtomicU64::new(0);
    pub static K_SYNTH_SCALAR: AtomicU64 = AtomicU64::new(0);

    /// Add `n` units to a kernel-arm counter.
    #[inline]
    pub fn kernel_tally(
        c: &AtomicU64,
        n: u64,
    ) {
        c.fetch_add(n, Ordering::Relaxed);
    }

    /// One line:
    /// how much of the decode reached each kernel arm.
    pub fn kernel_census() -> String {
        let pct = |a: u64, b: u64| return 100.0 * a as f64 / (a + b).max(1) as f64;
        let (ia, is) = (
            K_IMDCT_SIMD.load(Ordering::Relaxed),
            K_IMDCT_SCALAR.load(Ordering::Relaxed),
        );
        let (sa, ss) = (
            K_SYNTH_SIMD.load(Ordering::Relaxed),
            K_SYNTH_SCALAR.load(Ordering::Relaxed),
        );
        return format!(
            "kernel census: imdct36 simd {ia} scalar {is} ({:.2}% simd) | synthesis simd {sa} scalar {ss} ({:.2}% simd)",
            pct(ia, is),
            pct(sa, ss)
        );
    }

    /// Print the block-type census and reset it.
    pub fn census() {
        let (l, s, m) = (
            N_LONG.swap(0, Ordering::Relaxed),
            N_SHORT.swap(0, Ordering::Relaxed),
            N_MIXED.swap(0, Ordering::Relaxed),
        );
        let tot = (l + s + m).max(1);
        eprintln!(
            "  block census: long {l} ({:.1}%), short {s} ({:.1}%), mixed {m} ({:.1}%)  \
             [granule x channel]",
            100.0 * l as f64 / tot as f64,
            100.0 * s as f64 / tot as f64,
            100.0 * m as f64 / tot as f64,
        );
    }

    /// Time `f` into `bucket` (nanoseconds,
    /// summed across calls).
    ///
    /// **There is no clock on `wasm32-unknown-unknown`.**
    /// `Instant::now()` traps
    /// there,
    /// and this wrapper sits on EVERY stage,
    /// so the codec aborted on its
    /// first frame in a browser while compiling cleanly and passing every test on
    /// the host.
    /// WASI has a clock and keeps its timing;
    /// only the bare-wasm target
    /// compiles it out and runs `f` unwrapped.
    #[cfg(all(
        feature = "profile",
        not(all(target_arch = "wasm32", target_os = "unknown"))
    ))]
    #[inline]
    pub fn time<T>(
        bucket: &AtomicU64,
        f: impl FnOnce() -> T,
    ) -> T {
        let t = Instant::now();
        let r = f();
        bucket.fetch_add(t.elapsed().as_nanos() as u64, Ordering::Relaxed);
        r
    }

    /// Clock-free twin (no `profile` feature,
    /// or the browser target):
    /// run the
    /// stage,
    /// record nothing.
    #[cfg(not(all(
        feature = "profile",
        not(all(target_arch = "wasm32", target_os = "unknown"))
    )))]
    #[inline]
    pub fn time<T>(
        _bucket: &AtomicU64,
        f: impl FnOnce() -> T,
    ) -> T {
        return f();
    }

    /// Whether this build records stage times (see the module docs).
    pub const TIMED: bool = cfg!(all(
        feature = "profile",
        not(all(target_arch = "wasm32", target_os = "unknown"))
    ));

    pub fn dump() {
        if !TIMED {
            eprintln!(
                "--- decode stage profile: not recorded (build with `--features profile`) ---"
            );
            return;
        }
        let stages = [
            ("huffman", &HUFFMAN),
            ("scalefactors", &SCALEFAC),
            ("requantize", &REQUANT),
            ("stereo", &STEREO),
            ("antialias", &ANTIALIAS),
            ("imdct+overlap", &IMDCT),
            ("synthesis", &SYNTH),
        ];
        let total: u64 = stages
            .iter()
            .map(|(_, b)| return b.load(Ordering::Relaxed))
            .sum();
        eprintln!(
            "--- decode stage profile (total {:.1} ms) ---",
            total as f64 / 1e6
        );
        for (name, b) in stages {
            let ns = b.swap(0, Ordering::Relaxed);
            eprintln!(
                "  {name:<14} {:>8.1} ms  {:>5.1}%",
                ns as f64 / 1e6,
                100.0 * ns as f64 / total.max(1) as f64
            );
        }
    }
}

/// Which instruction set the decode kernels may use.
///
/// With the `env-tuning` cargo feature,
/// `MP3_ISA=scalar` forces every kernel
/// onto its scalar twin,
/// read ONCE per process.
/// It exists for two measurements
/// no build flag can give cleanly:
/// the ISA-rung A/B (the value of every vector
/// kernel at once,
/// same binary both arms) and the scalar-arm census (proof that
/// the slow arm is not also what production runs).
/// Both arms are bit-identical
/// by construction,
/// so flipping it changes speed only.
///
/// The feature is off by default:
/// a shipping decoder never reads the
/// environment,
/// so no variable can change which kernels it runs.
pub mod isa {
    /// A SIMD twin exists AND can run on this CPU (raw,
    /// ignores the override):
    /// AVX by runtime detection on x86_64;
    /// NEON on aarch64,
    /// where it is baseline
    /// (every AArch64 core has it,
    /// so there is nothing to detect);
    /// `simd128` on
    /// wasm32 when the build enables it (wasm has no runtime detection);
    /// none
    /// elsewhere.
    #[inline]
    #[must_use]
    pub fn simd_available() -> bool {
        #[cfg(target_arch = "x86_64")]
        {
            return std::arch::is_x86_feature_detected!("avx");
        }
        #[cfg(target_arch = "aarch64")]
        {
            true
        }
        #[cfg(target_arch = "wasm32")]
        {
            cfg!(target_feature = "simd128")
        }
        #[cfg(not(any(
            target_arch = "x86_64",
            target_arch = "aarch64",
            target_arch = "wasm32"
        )))]
        {
            false
        }
    }

    /// `MP3_ISA=scalar` in the environment (`env-tuning` builds only).
    #[cfg(feature = "env-tuning")]
    fn forced_scalar() -> bool {
        matches!(std::env::var("MP3_ISA").as_deref(), Ok("scalar"))
    }

    /// Without `env-tuning` nothing can force the scalar kernels.
    #[cfg(not(feature = "env-tuning"))]
    const fn forced_scalar() -> bool {
        return false;
    }

    /// Whether the shipping path takes the SIMD kernels:
    /// available AND not forced off.
    #[inline]
    pub fn use_simd() -> bool {
        static V: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        return *V.get_or_init(|| return simd_available() && !forced_scalar());
    }

    /// Whether to run the copies of safe code compiled for AVX2:
    /// [`use_simd`],
    /// on an
    /// x86-64 CPU that has it.
    /// They give the same bits;
    /// lanes are all that differs.
    #[inline]
    #[must_use]
    pub fn use_avx2() -> bool {
        #[cfg(target_arch = "x86_64")]
        {
            static V: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            return *V
                .get_or_init(|| return use_simd() && std::arch::is_x86_feature_detected!("avx2"));
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            false
        }
    }
}

/// The transform half of the decoder's persistent state.
///
/// Split out from [`Mp3Decode`] because the decoder's state divides cleanly in
/// two:
/// the bit reservoir belongs to the ENTROPY stage (frame-sync,
/// Huffman,
/// scalefactors,
/// requantize),
/// while the IMDCT overlap and synthesis FIFO belong
/// to the TRANSFORM stage.
/// Nothing is shared,
/// which is what lets the two stages
/// run as a pipeline on separate threads in the upstream crate.
pub struct TransformState {
    /// Previous granule's IMDCT tail for overlap-add,
    /// `[channel][line]`.
    imdct_overlap: [[f32; GRANULE_LINES]; 2],
    /// Synthesis filterbank FIFO `V[]`,
    /// `[channel][1024]`,
    /// a ring.
    synth_fifo: [[f32; 1024]; 2],
    /// Where each ring's newest slot is.
    /// The two advance together while a stream
    /// is stereo;
    /// mono granules advance only the first.
    synth_head: [usize; 2],
    /// IMDCT output for the synthesis stage,
    /// `[channel][line]`.
    /// Scratch,
    /// not
    /// state:
    /// `hybrid_into` writes all 576 lines before synthesis reads them,
    /// so
    /// it is reused rather than returned as a fresh zeroed array per granule.
    time: [[f32; GRANULE_LINES]; 2],
    /// What is known of the silent top of each `imdct_overlap` and `time`.
    above: [imdct::Above; 2],
    /// The second channel's overlap,
    /// ring and head are the first's,
    /// which alone are
    /// kept up to date:
    /// both channels have had the same spectra for a while.
    twins: bool,
}

impl Default for TransformState {
    fn default() -> Self {
        return Self {
            imdct_overlap: [[0.0; GRANULE_LINES]; 2],
            synth_fifo: [[0.0; 1024]; 2],
            synth_head: [0; 2],
            time: [[0.0; GRANULE_LINES]; 2],
            above: Default::default(),
            twins: false,
        };
    }
}

impl TransformState {
    #[must_use]
    pub fn new() -> Self {
        return Self::default();
    }

    /// FACTORED selects the AArch64 fast path.
    /// The original bitwise reference
    /// remains selectable by the upstream tests.
    /// Stage 2 for one granule:
    /// alias reduction → hybrid IMDCT → polyphase
    /// synthesis,
    /// appending interleaved PCM.
    /// Sequential per channel (the overlap
    /// and FIFO carry across granules),
    /// which is why the pipeline parallelises
    /// ACROSS stages rather than across granules.
    pub fn granule_to_pcm<const FACTORED: bool>(
        &mut self,
        gi: &[GranuleSideInfo; 2],
        spectrum: &mut GranuleSpectrum,
        channels: usize,
        pcm: &mut Vec<f32>,
    ) {
        let Self {
            imdct_overlap,
            synth_fifo,
            synth_head: [h0, h1],
            time,
            above,
            twins,
        } = self;
        // The same spectrum in both channels: one signal, played by both speakers.
        // From equal states it gives equal samples and equal states.
        let windows =
            |g: &GranuleSideInfo| return (g.window_switching, g.block_type, g.mixed_block);
        let [l, r] = &spectrum.lines;
        let same = channels == 2 && windows(&gi[0]) == windows(&gi[1]) && crate::alike(l, r);
        if same && !*twins {
            *twins = *h0 == *h1
                && crate::alike(&imdct_overlap[0], &imdct_overlap[1])
                && crate::alike(&synth_fifo[0], &synth_fifo[1]);
        } else if *twins && !same {
            imdct_overlap[1] = imdct_overlap[0];
            time[1] = time[0];
            above[1] = above[0];
            synth_fifo[1] = synth_fifo[0];
            *h1 = *h0;
            *twins = false;
        }
        for ch in 0..if *twins { 1 } else { channels } {
            let live = prof::time(&prof::ANTIALIAS, || {
                let lines = &mut spectrum.lines[ch];
                return antialias::reduce_live(&gi[ch], lines, live_subbands(lines));
            });
            prof::time(&prof::IMDCT, || {
                imdct::hybrid_into(
                    &gi[ch],
                    &spectrum.lines[ch],
                    live,
                    &mut imdct_overlap[ch],
                    &mut time[ch],
                    &mut above[ch],
                );
            });
        }
        let [t0, t1] = &*time;
        if channels == 2 {
            // D12: both channels' synthesis in one pass, written interleaved
            // straight into the frame's PCM (no per-channel copy, no per-sample
            // push).
            pcm.reserve(2 * GRANULE_LINES);
            let Some(out) = pcm.spare_capacity_mut().first_chunk_mut() else {
                return; // unreachable: room for one stereo granule was just reserved
            };
            let [f0, f1] = synth_fifo;
            if *twins {
                let mut one = [MaybeUninit::uninit(); GRANULE_LINES];
                prof::time(&prof::SYNTH, || {
                    synthesis::polyphase_into::<FACTORED>(t0, f0, *h0, &mut one);
                });
                let out_slots: &mut [MaybeUninit<f32>; 2 * GRANULE_LINES] = out;
                for (frame, sample) in out_slots.as_chunks_mut::<2>().0.iter_mut().zip(one) {
                    frame.fill(sample);
                }
                *h0 = synthesis::head_after(*h0);
                // SAFETY: `out` was the first 1,152 spare slots, so they are within the
                // capacity; `polyphase_into` wrote every one of `one`, and the loop two
                // of them from each.
                unsafe { pcm.set_len(pcm.len() + 2 * GRANULE_LINES) };
                return;
            }
            if h0 != h1 {
                // The stream was mono for a while: line the second ring up.
                f1.rotate_left((*h1 + 1024 - *h0) & 1023);
            }
            prof::time(&prof::SYNTH, || {
                synthesis::polyphase_stereo_into::<FACTORED>([t0, t1], [f0, f1], *h0, out);
            });
            *h0 = synthesis::head_after(*h0);
            *h1 = *h0;
            // SAFETY: `out` was the first 1,152 spare slots, so they are within the
            // capacity, and `polyphase_stereo_into` wrote every one of them.
            unsafe { pcm.set_len(pcm.len() + 2 * GRANULE_LINES) };
        } else {
            pcm.reserve(GRANULE_LINES);
            let Some(out) = pcm.spare_capacity_mut().first_chunk_mut() else {
                return; // unreachable: room for one mono granule was just reserved
            };
            prof::time(&prof::SYNTH, || {
                synthesis::polyphase_into::<FACTORED>(t0, &mut synth_fifo[0], *h0, out);
            });
            *h0 = synthesis::head_after(*h0);
            // SAFETY: `out` was the first 576 spare slots, so they are within the
            // capacity, and `polyphase_into` wrote every one of them.
            unsafe { pcm.set_len(pcm.len() + GRANULE_LINES) };
        }
    }
}

/// The subband from which up every line is +0.0.
fn live_subbands(lines: &[f32; GRANULE_LINES]) -> usize {
    let (subbands, _) = lines.as_chunks::<SUBBAND_LINES>();
    let silent = |sb: &&[f32; SUBBAND_LINES]| {
        return sb.iter().fold(0, |any, x| return any | x.to_bits()) == 0;
    };
    return subbands.len() - subbands.iter().rev().take_while(silent).count();
}

/// One granule handed from the entropy stage to the transform stage.
pub struct GranuleWork {
    pub side: [GranuleSideInfo; 2],
    pub spectrum: GranuleSpectrum,
}

/// Persistent decoder state across frames.
#[derive(Default)]
pub struct Mp3Decode {
    /// Carries leftover main-data bytes between frames (`main_data_begin`).
    reservoir: reservoir::Reservoir,
    /// The transform half (IMDCT overlap + synthesis FIFO).
    transform: TransformState,
    /// Every granule of the last frame decoded was silence standing in for
    /// main data that is not there (see [`Self::last_frame_concealed`]).
    last_concealed: bool,
    /// The granule spectrum the entropy stage writes and the transform reads,
    /// reused so a granule does not start by zeroing 4.6 KB (see `entropy`).
    spectrum: GranuleSpectrum,
    /// Per channel,
    /// the line `spectrum` is +0.0 from:
    /// what the last granule wrote,
    /// and what the transform spread from it,
    /// lies below (see `touched_lines`).
    dirty: [usize; 2],
}

/// The line above which a granule leaves its spectrum all +0.0,
/// given that the
/// stages up to requantization wrote only lines below `coded`.
///
/// Two later stages write the spectrum in place.
/// Joint stereo maps a line of one
/// channel to the same line of both,
/// and zero to zero,
/// so `coded` is the larger of
/// the two channels'.
/// Alias reduction combines the eight lines either side of a
/// subband edge,
/// so it can carry a value past `coded` only across the edge at or
/// above it,
/// by eight lines.
/// Both turn +0.0 inputs into +0.0:
/// alias reduction
/// forms `0 * cs - 0 * ca` and `0 * cs + 0 * ca` with `ca < 0 < cs`,
/// which are
/// `0 - (-0)` and `0 + (-0)`,
/// and the stereo stages add,
/// subtract or scale by a
/// positive factor.
/// `spectrum_is_zero_above_the_watermark` checks the claim.
fn touched_lines(coded: usize) -> usize {
    if coded == 0 {
        return 0;
    }
    return (coded.div_ceil(SUBBAND_LINES) * SUBBAND_LINES + 8).min(GRANULE_LINES);
}

impl Mp3Decode {
    #[must_use]
    pub fn new() -> Self {
        return Self::default();
    }

    /// Decode one frame's side-info + main-data into interleaved PCM samples.
    ///
    /// # Errors
    /// Whatever [`decode_frame_entropy`](Self::decode_frame_entropy) returns
    /// (a frame whose side information is invalid),
    /// and
    /// [`Error::InvalidData`](crate::Error::InvalidData) for a frame that
    /// decodes beyond [`MAX_OUTPUT_AMPLITUDE`](crate::MAX_OUTPUT_AMPLITUDE).
    /// Such a frame is to be dropped;
    /// the decoder stays usable.
    pub fn decode_frame(
        &mut self,
        header: &FrameHeader,
        side_info_bytes: &[u8],
        frame_main_data: &[u8],
    ) -> Result<Vec<f32>> {
        let channels = header.channel_mode.channels();
        let mut pcm = Vec::with_capacity(header.version.granules() * GRANULE_LINES * channels);
        // Each granule goes from the entropy stage straight into the transform
        // stage, by reference. The serial path used to collect the frame's
        // granules into a `Vec<GranuleWork>` first -- an allocation per frame,
        // and every granule's spectrum (4.6 KB) copied in and copied out again.
        // The two stages own disjoint state, so running them per granule rather
        // than per frame changes nothing they compute.
        let Self {
            reservoir,
            transform,
            last_concealed,
            spectrum,
            dirty,
        } = self;
        *last_concealed = false;
        *last_concealed = entropy(
            reservoir,
            (spectrum, dirty),
            header,
            side_info_bytes,
            frame_main_data,
            |side, granule_spectrum| {
                transform.granule_to_pcm::<true>(side, granule_spectrum, channels, &mut pcm)
            },
        )?;
        // The backstop for damage that is still valid syntax: see
        // `MAX_OUTPUT_AMPLITUDE`. The transform memory holds the same garbage,
        // so it goes too; the reservoir is the entropy stage's and stays.
        if !crate::within_output_bound(&pcm) {
            *transform = TransformState::default();
            *last_concealed = false;
            return Err(Error::invalid(
                "mp3 frame: decodes beyond MAX_OUTPUT_AMPLITUDE",
            ));
        }
        return Ok(pcm);
    }

    /// **Stage 1 (entropy).**
    /// Side info → reservoir → Huffman → scalefactors →
    /// requantize → joint stereo,
    /// producing one [`GranuleWork`] per granule.
    ///
    /// Touches only the bit reservoir,
    /// never the IMDCT overlap or synthesis FIFO,
    /// which is what makes it safe to run on its own thread ahead of stage 2.
    ///
    /// # Errors
    /// [`Error::InvalidData`](crate::Error::InvalidData) when the side information
    /// is malformed (see [`sideinfo::parse`]).
    pub fn decode_frame_entropy(
        &mut self,
        header: &FrameHeader,
        side_info_bytes: &[u8],
        frame_main_data: &[u8],
    ) -> Result<Vec<GranuleWork>> {
        // The pipelined decoder hands granules to another thread, so it needs
        // them OWNED; this is the one place they are collected.
        let mut out = Vec::with_capacity(header.version.granules());
        self.last_concealed = false;
        self.last_concealed = entropy(
            &mut self.reservoir,
            (&mut self.spectrum, &mut self.dirty),
            header,
            side_info_bytes,
            frame_main_data,
            |side, spectrum| {
                out.push(GranuleWork {
                    side: side.clone(),
                    spectrum: spectrum.clone(),
                });
            },
        )?;
        return Ok(out);
    }

    /// Whether every granule of the frame the last successful
    /// [`decode_frame`](Self::decode_frame) (or
    /// [`decode_frame_entropy`](Self::decode_frame_entropy)) returned is
    /// silence standing in for main data that is not there:
    /// the frame reaches
    /// back into a bit reservoir the decoder never saw (the stream was cut
    /// ahead of it,
    /// or frames before it were lost),
    /// so none of its audio could
    /// be decoded.
    /// `false` after a refused frame.
    ///
    /// Such frames keep their place at the start of a real stream (FFmpeg
    /// gives the same silence),
    /// but a "stream" of nothing else is not audio:
    /// The caller checks whether any frame contains real audio.
    #[must_use]
    pub fn last_frame_concealed(&self) -> bool {
        return self.last_concealed;
    }
}

/// The entropy stage over one frame,
/// handing each finished granule to
/// `granule` by reference (its side info and its spectrum,
/// ready for the
/// transform stage).
/// A free function over the reservoir alone,
/// so a caller can
/// lend it the reservoir while holding the transform state for `granule`.
/// `Ok(true)`:
/// every granule was silence standing in for missing main data.
fn entropy(
    reservoir: &mut reservoir::Reservoir,
    (spectrum, dirty): (&mut GranuleSpectrum, &mut [usize; 2]),
    header: &FrameHeader,
    side_info_bytes: &[u8],
    frame_main_data: &[u8],
    mut granule: impl FnMut(&[GranuleSideInfo; 2], &mut GranuleSpectrum),
) -> Result<bool> {
    let channels = header.channel_mode.channels();
    let granules = header.version.granules();

    // 1. Side information → the per-granule decode recipe. A frame whose side
    //    information is invalid is refused whole (as minimp3 and FFmpeg refuse
    //    it): the granule lengths must also fit the main data the frame can
    //    reach -- its own plus the `main_data_begin` bytes before it
    //    (minimp3's `part_23_sum` check). The frame's main data still joins the
    //    reservoir, so the frames after it find their back-pointers where the
    //    stream put them.
    let si: SideInfo = match sideinfo::parse(header, side_info_bytes) {
        Ok(si) => si,
        Err(e) => {
            reservoir.carry(frame_main_data);
            return Err(e);
        }
    };
    let part2_3_bits: usize = si.granules[..granules]
        .iter()
        .flat_map(|g| return &g[..channels])
        .map(|g| return usize::from(g.part2_3_length))
        .sum();
    if part2_3_bits > (frame_main_data.len() + usize::from(si.main_data_begin)) * 8 {
        reservoir.carry(frame_main_data);
        return Err(Error::invalid(
            "mp3 side-info: part2_3_length beyond the frame's main data",
        ));
    }

    // 2. Reassemble main data across the reservoir boundary. `missing_bits`:
    //    how much of this frame's main data lies BEFORE what the reservoir
    //    holds -- the stream was cut ahead of this frame, or frames before it
    //    were lost. Zero in an intact stream.
    let mut missing_bits =
        usize::from(si.main_data_begin).saturating_sub(reservoir.available()) * 8;
    let mut concealed = 0usize;
    let main = reservoir.assemble(si.main_data_begin, frame_main_data);

    let mut bit_pos = 0usize;
    // Granule 0's scalefactors are retained per channel for granule 1 `scfsi`
    // reuse.
    let mut scalefac: [[scalefactors::ScaleFactors; 2]; 2] = Default::default();
    for gr in 0..granules {
        // `spectrum` is reused across granules and frames, not rebuilt zeroed
        // per granule: each coded channel's writer defines its lines below
        // `dirty[ch]` (a long block writes its coded lines and clears the rest; a
        // short block, whose reorder skips about, clears first), and the lines
        // above are +0.0 already. `nonzero[ch]`
        // is set alongside. Channel 1 of a mono stream is neither read nor
        // written, so it keeps its mark. Only a concealed granule must start
        // from zero.
        if missing_bits > 0 {
            *spectrum = GranuleSpectrum::default();
            *dirty = [0; 2];
            // This granule starts in main data that is not there. Reading it
            // from wherever the buffer happens to start decodes garbage (loud:
            // it is Huffman data read out of phase), so it is SILENT instead,
            // exactly as FFmpeg does it (`mp_decode_layer3`): a zero spectrum
            // through the transform, and the next granule starts where this
            // one's `part2_3_length`s say it ends.
            let len: usize = si.granules[gr][..channels]
                .iter()
                .map(|g| return usize::from(g.part2_3_length))
                .sum();
            if len >= missing_bits {
                bit_pos = len - missing_bits;
                missing_bits = 0;
            } else {
                missing_bits -= len;
            }
            granule(&si.granules[gr], spectrum);
            concealed += 1;
            continue;
        }
        let mut coded = [0usize; 2];
        for ch in 0..channels {
            let gi = &si.granules[gr][ch];
            // Block-type census: which IMDCT path this granule/channel takes.
            {
                use std::sync::atomic::Ordering::Relaxed;
                let short = gi.window_switching && gi.block_type == crate::frame::BlockType::Short;
                match (short, gi.mixed_block) {
                    (true, true) => prof::N_MIXED.fetch_add(1, Relaxed),
                    (true, false) => prof::N_SHORT.fetch_add(1, Relaxed),
                    _ => prof::N_LONG.fetch_add(1, Relaxed),
                };
            }
            // part2 (scalefactors) + part3 (Huffman) share one bit budget.
            let part2_3_start = bit_pos;
            let prev = (gr == 1).then(|| return &scalefac[0][ch]);
            let sf = prof::time(&prof::SCALEFAC, || {
                return scalefactors::decode(main, &mut bit_pos, header, &si, gr, ch, prev);
            });
            let part2_3_end = part2_3_start + gi.part2_3_length as usize;
            let short = gi.window_switching && gi.block_type == crate::frame::BlockType::Short;
            let nz = if short {
                // Huffman, requantize and reorder fused too (timed as Huffman).
                let lines = &mut spectrum.lines[ch];
                lines[..dirty[ch]].fill(0.0);
                let (nz, top) = prof::time(&prof::HUFFMAN, || {
                    return huffman::decode_dequant_short(
                        main,
                        &mut bit_pos,
                        part2_3_end,
                        header,
                        gi,
                        &sf,
                        lines,
                    );
                });
                coded[ch] = top;
                nz
            } else {
                // D16: Huffman and requantize fused (timed as Huffman).
                coded[ch] = prof::time(&prof::HUFFMAN, || {
                    return huffman::decode_dequant_coded(
                        main,
                        &mut bit_pos,
                        part2_3_end,
                        header,
                        gi,
                        &sf,
                        &mut spectrum.lines[ch],
                    );
                });
                if let Some(stale) = spectrum.lines[ch].get_mut(coded[ch]..dirty[ch]) {
                    stale.fill(0.0);
                }
                coded[ch]
            };
            spectrum.nonzero[ch] = nz;
            scalefac[gr][ch] = sf;
        }
        // Joint stereo can spread either channel's lines to the other.
        dirty[..channels].fill(touched_lines(coded[0].max(coded[1])));

        // 7. Joint-stereo (MS / intensity) across the two channels.
        prof::time(&prof::STEREO, || {
            stereo::process(header, &si.granules[gr], &scalefac[gr][1], spectrum);
        });

        granule(&si.granules[gr], spectrum);
    }
    return Ok(concealed == granules);
}

/// Inputs and comparisons shared by the SIMD oracle tests.
#[cfg(test)]
pub(crate) mod test_inputs {
    /// Inputs a decoder can be fed when the stream is hostile:
    /// signed zeros,
    /// denormals,
    /// the edges of the finite range,
    /// infinities and NaN,
    /// between
    /// ordinary values at magnitudes from 1e-30 to 1e+8.
    pub fn hostile(
        seed: u32,
        i: usize,
    ) -> f32 {
        let mut st = seed
            .wrapping_mul(2_654_435_761)
            .wrapping_add(i as u32 * 40_503);
        st ^= st >> 13;
        st = st.wrapping_mul(0x5bd1_e995);
        st ^= st >> 15;
        let sign = if st & 1 == 0 { 1.0 } else { -1.0 };
        match st % 20 {
            0 => return -0.0,
            1 => return 0.0,
            2 => return sign * f32::from_bits(st >> 9),
            3 => return sign * f32::MIN_POSITIVE,
            4 => return sign * 3.0e38,
            5 => return sign * f32::MAX,
            6 if seed % 8 == 0 => return sign * f32::INFINITY,
            7 if seed % 8 == 1 => return f32::NAN,
            _ => return f32::from_bits((st & 0x807f_ffff) | (((st >> 23) % 130 + 27) << 23)),
        }
    }

    /// Bit-identical,
    /// except that two NaNs match whatever their payloads.
    pub fn same(
        a: f32,
        b: f32,
    ) -> bool {
        return a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan());
    }
    /// The signed zero whose product with `c` is `-0.0`:
    /// a sum of such
    /// products is `+0.0` from a `+0.0` start and `-0.0` from a `-0.0` start.
    pub fn negative_zero_times(c: f32) -> f32 {
        if c.is_sign_negative() {
            return 0.0;
        } else {
            return -0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::BlockType;

    /// Streams that change channel count leave the two synthesis rings at
    /// different heads;
    /// the PCM must be what rings rotated back to 0 after every
    /// granule give.
    #[test]
    fn channel_count_changes_keep_both_synthesis_rings_aligned() {
        let mut st = 0x1F12_3BB5u32;
        let mut state = TransformState::new();
        let (mut overlap, mut fifo) = ([[0f32; GRANULE_LINES]; 2], [[0f32; 1024]; 2]);
        let gi = [GranuleSideInfo::default(), GranuleSideInfo::default()];
        let counts = [2, 1, 2, 1, 1, 1, 2, 2, 1, 1, 2];
        let granules = if cfg!(miri) { 3 } else { counts.len() };
        for (g, channels) in counts.into_iter().take(granules).enumerate() {
            let mut spectrum = GranuleSpectrum::default();
            for x in spectrum.lines[..channels].as_flattened_mut() {
                st ^= st << 13;
                st ^= st >> 17;
                st ^= st << 5;
                *x = (st >> 8) as f32 / (1u32 << 24) as f32 - 0.5;
            }
            let mut want = vec![0f32; GRANULE_LINES * channels];
            for ch in 0..channels {
                let mut lines = spectrum.lines[ch];
                antialias::reduce(&gi[ch], &mut lines);
                let time = imdct::hybrid(&gi[ch], &lines, &mut overlap[ch]);
                let pcm = synthesis::polyphase(&time, &mut fifo[ch]);
                for (n, x) in pcm.into_iter().enumerate() {
                    want[n * channels + ch] = x;
                }
            }
            let mut got = Vec::new();
            state.granule_to_pcm::<false>(&gi, &mut spectrum, channels, &mut got);
            let bits = |v: &[f32]| return v.iter().map(|x| return x.to_bits()).collect::<Vec<_>>();
            assert_eq!(bits(&got), bits(&want), "granule {g}, {channels} channels");
        }
    }

    /// Granules whose spectra end at every height,
    /// in every window and in one or two
    /// channels,
    /// alike or not:
    /// skipping their silent tops must not show in the PCM.
    #[test]
    fn silent_tops_of_any_height_give_the_same_samples() {
        let mut st = 0x2545_F491u32;
        let mut next = || {
            st ^= st << 13;
            st ^= st >> 17;
            st ^= st << 5;
            return st;
        };
        let mut state = TransformState::new();
        let (mut overlap, mut fifo) = ([[0f32; GRANULE_LINES]; 2], [[0f32; 1024]; 2]);
        for g in 0..if cfg!(miri) { 4 } else { 600 } {
            let window = |r: u32| {
                return GranuleSideInfo {
                    window_switching: r & 4 != 0,
                    block_type: match r & 3 {
                        _ if r & 4 == 0 => BlockType::Long,
                        0 => BlockType::Start,
                        1 => BlockType::Stop,
                        _ => BlockType::Short,
                    },
                    mixed_block: r & 0b1100 == 0b1100,
                    ..Default::default()
                };
            };
            let mut gi = [window(next() >> 8), window(next() >> 8)];
            let channels = if next() >> 28 == 0 { 1 } else { 2 };
            let mut spectrum = GranuleSpectrum::default();
            for lines in &mut spectrum.lines[..channels] {
                let r = next() >> 8;
                let top = r as usize % if r & 1 == 0 { 600 } else { 60 };
                for x in lines.iter_mut().take(if r & 0b1110 == 0 { 0 } else { top }) {
                    let sample = next();
                    *x = if sample >> 30 == 0 {
                        -0.0
                    } else {
                        (sample >> 8) as f32 / (1u32 << 24) as f32 - 0.5
                    };
                }
            }
            if g / 16 % 3 == 1 {
                gi[1] = gi[0].clone();
                spectrum.lines[1] = spectrum.lines[0];
            }
            let mut want = vec![0f32; GRANULE_LINES * channels];
            for ch in 0..channels {
                let mut lines = spectrum.lines[ch];
                antialias::reduce(&gi[ch], &mut lines);
                let time = imdct::hybrid(&gi[ch], &lines, &mut overlap[ch]);
                let pcm = synthesis::polyphase(&time, &mut fifo[ch]);
                for (n, x) in pcm.into_iter().enumerate() {
                    want[n * channels + ch] = x;
                }
            }
            let mut got = Vec::new();
            state.granule_to_pcm::<false>(&gi, &mut spectrum, channels, &mut got);
            let bits = |v: &[f32]| return v.iter().map(|x| return x.to_bits()).collect::<Vec<_>>();
            assert_eq!(bits(&got), bits(&want), "granule {g}, {channels} channels");
        }
    }

    /// The claim `touched_lines` rests on:
    /// whatever a granule codes,
    /// its spectrum
    /// is +0.0 (not -0.0) from the watermark up once the transform is done,
    /// for
    /// every stereo mode.
    #[test]
    fn spectrum_is_zero_above_the_watermark() {
        use crate::frame::ChannelMode;
        let mut st = 0x3C6E_F372u32;
        for nz in (0..=GRANULE_LINES).step_by(if cfg!(miri) { 190 } else { 2 }) {
            for mode in 0..4u8 {
                let mut spectrum = GranuleSpectrum::default();
                for ch in 0..2 {
                    for x in &mut spectrum.lines[ch][..nz >> (ch * (nz & 3))] {
                        st ^= st << 13;
                        st ^= st >> 17;
                        st ^= st << 5;
                        *x = (st >> 8) as f32 / (1u32 << 24) as f32 - 0.5;
                    }
                }
                let mut header = FrameHeader::parse([0xFF, 0xFB, 0x90, 0x40])
                    .expect("fixture MPEG-1 Layer III header");
                header.channel_mode = ChannelMode::JointStereo {
                    ms_stereo: mode & 1 != 0,
                    intensity_stereo: mode & 2 != 0,
                };
                let gi = [GranuleSideInfo::default(), GranuleSideInfo::default()];
                let sf = scalefactors::ScaleFactors::default();
                stereo::process(&header, &gi, &sf, &mut spectrum);
                for lines in &mut spectrum.lines {
                    antialias::reduce(&gi[0], lines);
                    let clean = lines[touched_lines(nz)..]
                        .iter()
                        .all(|x| return x.to_bits() == 0);
                    assert!(clean, "nz {nz}, mode {mode}");
                }
            }
        }
    }
}
