//! What:
//!     Stage timing and SIMD-arm census counters for the decoder,
//!     active only when the crate's `profile` feature is on.
//!     A stage is one measured step such as spectral decoding or the inverse transform,
//!     timed once around its whole loop so the timing tap itself is not what gets measured.
//!     The census counts elements handled by each kernel's vector and scalar arms,
//!     which proves the vector path is actually reached from playback,
//!     because both arms produce identical samples and an output comparison cannot tell them apart.
//! Why:
//!     The vectorisation work needed to know where time went and whether the vector kernels ran,
//!     and a build without the `profile` feature compiles the calls to empty no-ops so shipping playback pays nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export enum Stage { DecIcs, DecSpectral, /* ... */ }
//! export function bump(counter: Counter, count: number): void {}
//! export function scope(stage: Stage): { [Symbol.dispose](): void } { /* ... */ }
//! ```

/// What:
///     The pipeline stages the profile timer can measure,
///     covering encoder steps still present for the upstream tests and decoder
///     steps from side-information parsing through output interleaving.
///     `#[repr(usize)]` makes each variant store as a machine-sized index;
///     its sibling default representation would leave the numeric order to the compiler,
///     which the parallel name array relies on.
///     `#[derive(Clone, Copy)]` lets a stage be passed by value without moving.
/// Why:
///     One scope guard per stage records time in a slot `STAGES` indexes by the same number,
///     so the enum and its names cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// enum Stage {
///   EncMdct, EncPsy, /* ... */, DecOutput,
/// }
/// ```

pub enum Stage {
    /// What:
    ///     the encoder forward MDCT analysis of one frame.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Stage.EncMdct
    /// ```
    EncMdct,
    /// What:
    ///     the encoder perceptual-offset calculation.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Stage.EncPsy
    /// ```
    EncPsy,
    /// What:
    ///     the encoder temporal-noise-shaping analysis.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Stage.EncTns
    /// ```
    EncTns,
    /// What:
    ///     the encoder magnitude power |x|^0.75 step.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Stage.EncXpow
    /// ```
    EncXpow,
    /// What:
    ///     the encoder rate-loop estimate.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Stage.EncEstimate
    /// ```
    EncEstimate,
    /// What:
    ///     the encoder quantisation core.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Stage.EncQuant
    /// ```
    EncQuant,
    /// What:
    ///     the encoder Huffman codebook selection.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Stage.EncCodebook
    /// ```
    EncCodebook,
    /// What:
    ///     the decoder side-information parse (sections,
    ///     scale factors,
    ///     TNS).
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Stage.DecIcs
    /// ```
    DecIcs,
    /// What:
    ///     the decoder spectral Huffman decode.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Stage.DecSpectral
    /// ```
    DecSpectral,
    /// What:
    ///     the decoder dequantisation step that raises |q| to 4/3 and applies gain and noise.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Stage.DecDequant
    /// ```
    DecDequant,
    /// What:
    ///     the decoder channel tools (mid/side,
    ///     intensity,
    ///     prediction,
    ///     LTP,
    ///     TNS).
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Stage.DecTools
    /// ```
    DecTools,
    /// What:
    ///     the decoder inverse MDCT and windowing.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Stage.DecImdct
    /// ```
    DecImdct,
    /// What:
    ///     the decoder SBR QMF analysis.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Stage.DecSbrAnalysis
    /// ```
    DecSbrAnalysis,
    /// What:
    ///     the decoder SBR high-frequency generation and adjustment.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Stage.DecSbrHf
    /// ```
    DecSbrHf,
    /// What:
    ///     the decoder SBR QMF synthesis.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Stage.DecSbrSynthesis
    /// ```
    DecSbrSynthesis,
    /// What:
    ///     the decoder parametric-stereo step.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Stage.DecPs
    /// ```
    DecPs,
    /// What:
    ///     the decoder final interleave of channels into output samples.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Stage.DecOutput
    /// ```
    DecOutput,
}

/// What:
///     The printed name of each `Stage`,
///     at the same index as the enum;
///     it is a fixed array of string slices because the count is a compile-time
///     constant and the names live for the whole program.
/// Why:
///     The profile report prints these names beside the nanoseconds and call
///     counts so a reader knows which stage a number belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAGES: readonly string[] = ['enc mdct (analyze_long/short)', /* ... */];
/// ```

/// indexed by [`Stage`].
pub const STAGES: [&str; 17] = [
    "enc mdct (analyze_long/short)",
    "enc psy (perceptual offsets)",
    "enc tns analysis",
    "enc xpow (|x|^0.75)",
    "enc rate-loop estimate",
    "enc quantize (code_core)",
    "enc codebook select",
    "dec ics side info (section/sf/tns)",
    "dec spectral huffman",
    "dec dequant (|q|^4/3 x gain, pns)",
    "dec tools (ms/is/pred/ltp/tns)",
    "dec imdct + window",
    "dec sbr qmf analysis",
    "dec sbr hf gen + adjust",
    "dec sbr qmf synthesis",
    "dec ps",
    "dec output (interleave)",
];

/// What:
///     The kernels that can have a vector twin and a scalar fallback,
///     named by the work they do over an array.
///     `#[repr(usize)]` keeps each variant's slot equal to its index in `KERNELS`,
///     and `Copy` lets the counter pass it by value.
/// Why:
///     The census counts elements per kernel and arm,
///     and the vectorisation work read those counts to see which twin ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// enum Kernel { Quantize, Xpow, Fft, FmulWindow, QmfWindow }
/// ```

pub enum Kernel {
    /// What:
    ///     the band quantiser.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Kernel.Quantize
    /// ```
    Quantize,
    /// What:
    ///     the magnitude power step.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Kernel.Xpow
    /// ```
    Xpow,
    /// What:
    ///     the radix-2 fast Fourier transform under the transforms.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Kernel.Fft
    /// ```
    Fft,
    /// What:
    ///     the multiplication by a synthesis window.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Kernel.FmulWindow
    /// ```
    FmulWindow,
    /// What:
    ///     the quadrature-mirror-filter window step.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Kernel.QmfWindow
    /// ```
    QmfWindow,
}

/// What:
///     The printed name of each `Kernel`,
///     indexed like the enum,
///     stored as fixed string slices because the names never change.
/// Why:
///     The census report labels each kernel row with its name so a reader can
///     tell which vector twin the counts came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KERNELS: readonly string[] = ['quantize_band', 'xpow', /* ... */];
/// ```

/// indexed by [`Kernel`].
pub const KERNELS: [&str; 5] = [
    "quantize_band",
    "xpow",
    "radix2 fft",
    "fmul_window",
    "qmf_window",
];

/// What:
///     Deterministic workload counts that describe what one decoded stream asked the decoder to do,
///     row by row in `COUNTERS`.
///     `#[repr(usize)]` makes the variant a direct index into the per-thread counter array,
///     and `Copy` lets the counter name travel by value.
/// Why:
///     Unlike a timing share,
///     these counts repeat exactly from run to run,
///     so they can show a test actually exercised a slow path such as an escape tuple or a TNS-active channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// enum Counter { ChannelFrames, ShortFrames, /* ... */ }
/// ```

pub enum Counter {
    /// What:
    ///     number of decoded channel frames.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Counter.ChannelFrames
    /// ```
    ChannelFrames,
    /// What:
    ///     number of eight-short-window channel frames.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Counter.ShortFrames
    /// ```
    ShortFrames,
    /// What:
    ///     number of spectral Huffman codewords read.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Counter.Codewords
    /// ```
    Codewords,
    /// What:
    ///     number of Huffman-coded spectral coefficients.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Counter.CodedCoeffs
    /// ```
    CodedCoeffs,
    /// What:
    ///     number of perceptual-noise-substitution coefficients.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Counter.PnsCoeffs
    /// ```
    PnsCoeffs,
    /// What:
    ///     number of zero or intensity coefficients.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Counter.ZeroCoeffs
    /// ```
    ZeroCoeffs,
    /// What:
    ///     number of channel frames with active temporal noise shaping.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Counter.TnsChannels
    /// ```
    TnsChannels,
    /// What:
    ///     number of spectral tuples sent through the generic decoder.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Counter.SlowTuples
    /// ```
    SlowTuples,
    /// What:
    ///     number of codebook-11 tuples carrying an escape value.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Counter.EscTuples
    /// ```
    EscTuples,
    /// What:
    ///     number of generic-path tuples whose codeword fit but signs did not.
    /// Why:
    ///     The profile rows are printed in this name's order,
    ///     so the variant's position is its slot index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Counter.SymTuples
    /// ```
    SymTuples,
}

/// What:
///     The printed name of each `Counter`,
///     indexed like the enum,
///     stored as fixed string slices one per deterministic workload count.
/// Why:
///     A test or profile report prints these labels next to the counts so a
///     number such as escape tuples is readable without the enum table open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTERS: readonly string[] = ['channel frames', /* ... */];
/// ```

/// indexed by [`Counter`].
pub const COUNTERS: [&str; 10] = [
    "channel frames",
    "eight-short channel frames",
    "spectral codewords",
    "huffman-coded coeffs",
    "pns noise coeffs",
    "zero/intensity coeffs",
    "tns-active channel frames",
    "spectral tuples via generic path",
    "book-11 tuples with escapes",
    "  of the generic: codeword fits, signs do not",
];
/// What:
///     The profile-enabled implementation of the counters and scopes,
///     selected by the `profile` feature.
///     It keeps one atomic slot per stage and kernel plus a per-thread counter cell,
///     so calls from several threads can report without locking each other out.
/// Why:
///     Only a measurement build needs the storage and the atomic increments;
///     the sibling `#[cfg(not(feature = "profile"))]` module makes the same names
///     vanish to no-ops in a shipping build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: conditional imports do not exist; a build flag picks this module.
/// ```
#[cfg(feature = "profile")]
mod imp {
    // What:     `use super::{...}` imports this file's enums and name arrays into the profile module; the braces group the names one per line.
    /// Why:
    ///      The module indexes its slot arrays with the same enum constants the public API takes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { COUNTERS, Counter, KERNELS, Kernel, STAGES, Stage } from './prof.ts';
    /// ```
    use super::{
        COUNTERS,
        Counter,
        KERNELS,
        Kernel,
        STAGES,
        Stage,
    };
    /// What:
    ///     `AtomicU64` is a 64-bit integer safe to update from several threads at once;
    /// `Relaxed` says no other memory needs ordering around it,
    /// because only the counter's final sum matters.
    /// Why:
    ///      Encoder stages run on worker threads and add into the same stage slot,
    /// and relaxed addition is the cheapest correct choice for a statistic nobody synchronises on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in: JavaScript has one thread per worker; SharedArrayBuffer with Atomics.add is the closest.
    /// ```
    use std::sync::atomic::{
        AtomicU64,
        Ordering::Relaxed,
    };
    /// What:
    ///     `Instant` is a monotonic clock reading used to time one scope.
    /// Why:
    ///      Stage shares compare durations inside one run,
    /// and a monotonic clock cannot jump backwards when the wall clock adjusts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in: performance.now().
    /// ```
    use std::time::Instant;

    /// What:
    ///     `NS` holds accumulated nanoseconds per stage,
    /// one atomic slot per enum variant;
    /// the repeated `const { AtomicU64::new(0) }` builds the fixed array without a runtime loop.
    /// Why:
    ///      A stage scope adds its elapsed time into its own slot when dropped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const NS = new BigUint64Array(STAGES.length);
    /// ```
    static NS: [AtomicU64; STAGES.len()] = [const { AtomicU64::new(0) }; STAGES.len()];
    /// What:
    ///     `CALLS` counts how many times each stage scope ran.
    /// Why:
    ///      A total alone cannot tell one slow call from many fast ones,
    /// so the share is read with its call count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const CALLS = new BigUint64Array(STAGES.length);
    /// ```
    static CALLS: [AtomicU64; STAGES.len()] = [const { AtomicU64::new(0) }; STAGES.len()];
    /// What:
    ///     `SIMD` counts elements each kernel sent through its vector arm.
    /// Why:
    ///      A nonzero count proves the vector path was reached during playback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const SIMD = new BigUint64Array(KERNELS.length);
    /// ```
    static SIMD: [AtomicU64; KERNELS.len()] = [const { AtomicU64::new(0) }; KERNELS.len()];
    /// What:
    ///     `SCALAR` counts elements each kernel sent through its scalar fallback arm.
    /// Why:
    ///      Comparing it with `SIMD` shows how much work still takes the slow path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const SCALAR = new BigUint64Array(KERNELS.length);
    /// ```
    static SCALAR: [AtomicU64; KERNELS.len()] = [const { AtomicU64::new(0) }; KERNELS.len()];
    // Per-thread plain cells, not atomics: some counters bump per band, and a
    // `lock xadd` per band was itself a measurable share of the spectral stage
    // in the profile build. The decoder runs on the caller's thread, so
    // `take_counters` on that thread sees everything.
    // What:     `thread_local!` declares a fixed array of `Cell<u64>` values that exists separately on each thread; `Cell` allows updating a plain number without a lock.
    // Why:      Counters bump per band in the decoder, and one lock-free load-and-add per band measured as a real share of the spectral stage, while the decoder runs on the caller's thread so that thread reads every count back.
    // Gotcha:   Counts from another thread are invisible here; the decoder's counters are read on the thread that decoded.
    // In TS you'd write (pseudocode):
    // ```ts
    // // Built in: ordinary module variables are already per-thread in a Web Worker.
    // let COUNT = new Array(COUNTERS.length).fill(0);
    // ```
    thread_local! {
        static COUNT: [std::cell::Cell<u64>; COUNTERS.len()] =
            const { [const { std::cell::Cell::new(0) }; COUNTERS.len()] };
    }

    /// What:
    ///     `bump(c, n)` adds `n` to this thread's count for counter `c`.
    ///     `n: usize` is the natural count of elements a loop just handled,
    ///     and it is widened to `u64` for the cell;
    ///     the sibling `u32` would fit element counts but the cell stores `u64` totals.
    /// Why:
    ///     Every decoded band calls this to record work that happened,
    ///     and the per-thread cell keeps that call cheap.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function bump(c: Counter, n: number): void {
    ///   COUNT[c] += n;
    /// }
    /// ```
    #[inline]
    pub fn bump(
        c: Counter,
        n: usize,
    ) {
        // What:     `COUNT.with(|t| ...)` borrows this thread's cell array, then `set(get() + n)` replaces the old total with the sum; `c as usize` indexes it and `n as u64` widens the increment.
        // Why:      A `Cell` has no atomic operation, so read then write is safe only because this thread is the only one touching its own cells.
        // In TS you'd write (pseudocode):
        // ```ts
        // COUNT[c] += n;
        // ```
        COUNT.with(|t| t[c as usize].set(t[c as usize].get() + n as u64));
    }

    /// What:
    ///     `take_counters()` reads this thread's workload counters and resets each to zero,
    ///     returning one `(name, count)` pair per counter.
    ///     `Vec<(&'static str, u64)>` owns a growable list of borrowed static names and totals;
    ///     its sibling `[(&str, u64); N]` would need the count
    ///     in the type and `&mut` would make the caller borrow the storage.
    /// Why:
    ///     A test or report reads counts for one run and starts the next at zero,
    ///     and an owned vector lets it keep the result after the call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function takeCounters(): [string, bigint][] {
    ///   return COUNTERS.map((name, i) => [name, takeCell(i)]);
    /// }
    /// ```
    #[must_use]
    pub fn take_counters() -> Vec<(&'static str, u64)> {
        // What:     `COUNT.with(...)` reads every cell, `t[i].replace(0)` returns the old total and stores zero, and `.collect()` builds the owned vector.
        // Why:      Resetting on read makes each measurement start from zero without a separate clear call.
        // In TS you'd write (pseudocode):
        // ```ts
        // return COUNTERS.map((name, i) => [name, resetCell(i)]);
        // ```
        COUNT.with(|t| {
            // What:     `(0..COUNTERS.len())` is a half-open range over every counter index; `.map(...)` pairs each name with its reset total and `.collect()` gathers them.
            // Why:      The range keeps the array order that `COUNTERS` defines.
            // In TS you'd write (pseudocode):
            // ```ts
            // return COUNTERS.map((name, i) => [name, t[i].replace(0)]);
            // ```
            (0..COUNTERS.len())
                .map(|i| (COUNTERS[i], t[i].replace(0)))
                .collect()
        })
    }

    /// What:
    ///     `Scope` is the guard returned by `scope`;
    ///     it stores the stage index
    ///     and the instant the stage started,
    ///     and adds the elapsed time when Rust drops it at the end of its block.
    ///     A tuple struct is chosen over named fields because nothing outside this module reads them,
    ///     and `Drop` is what runs the timer.
    /// Why:
    ///     Tying the end of timing to scope exit keeps every early return and
    ///     error path accounted for without a stop call at each exit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// class Scope {
    ///   constructor(private stage: number, private started: number) {}
    ///   [Symbol.dispose](): void { /* add elapsed */ }
    /// }
    /// ```
    pub struct Scope(
        /// What:
        ///     the stage slot index this guard records into;
        ///     `usize` indexes the stage arrays.
        /// Why:
        ///     it is the same numeric slot the enum variant maps to.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// stage: number
        /// ```
        usize,
        /// What:
        ///     the clock reading taken when the scope opened;
        ///     `Instant` is a monotonic time point.
        /// Why:
        ///     subtracting it from the drop-time reading gives the stage duration.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// started: number
        /// ```
        Instant,
    );

    /// What:
    ///     `Drop` is the destructor trait that Rust calls automatically when a `Scope` leaves its block;
    ///     this impl adds the elapsed nanoseconds to the stage slot and counts one call.
    /// Why:
    ///     The guard must record its time even when the function returns early,
    ///     and the language's drop order guarantees it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in: the using keyword calls [Symbol.dispose]() on scope exit.
    /// ```
    impl Drop for Scope {
        /// What:
        ///     `drop(&mut self)` reads the clock started in `scope`,
        ///     adds its nanoseconds and one call to this stage's slots,
        ///     and then returns.
        ///     `&mut self` borrows the guard mutably because `Drop` hands over a mutable reference;
        ///     nothing here changes the guard's fields.
        /// Why:
        ///     This is the only place a completed stage duration is recorded.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// [Symbol.dispose](): void { NS[this.stage] += elapsed; CALLS[this.stage]++; }
        /// ```
        fn drop(&mut self) {
            // What:     `fetch_add(..., Relaxed)` atomically adds to the stage's nanosecond slot and returns the old value, which is discarded; `as_nanos()` converts the elapsed duration to whole nanoseconds.
            // Why:      Several worker threads can drop scopes for the same stage, and an atomic add keeps their totals.
            // In TS you'd write (pseudocode):
            // ```ts
            // NS[this.stage] += elapsed;
            // ```
            NS[self.0].fetch_add(self.1.elapsed().as_nanos() as u64, Relaxed);
            // `fetch_add(1, ...)` counts one more completed call of this stage.
            CALLS[self.0].fetch_add(1, Relaxed);
        }
    }

    /// What:
    ///     `scope(s)` starts timing stage `s` and returns the guard that stops it when dropped.
    ///     `#[must_use]` warns if a caller starts a scope and drops it at once.
    /// Why:
    ///     Callers wrap one whole loop,
    ///     never one element,
    ///     so the measured time is the stage's work rather than thousands of timer reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function scope(s: Stage): Scope { return new Scope(s, performance.now()); }
    /// ```
    #[inline]
    #[must_use]
    pub fn scope(s: Stage) -> Scope {
        // What:     `s as usize` stores the stage's numeric slot, and `Instant::now()` records the starting clock reading; `Scope(...)` constructs the guard.
        // Why:      Both pieces are needed when the guard drops to compute one duration.
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Scope(s, performance.now());
        // ```
        Scope(s as usize, Instant::now())
    }

    /// What:
    ///     `count(k, simd, elems)` adds `elems` to kernel `k`'s vector or scalar element total,
    ///     chosen by `simd`.
    ///     `elems: usize` counts the elements one call processed;
    ///     `&SIMD` and `&SCALAR` borrow one of the two static arrays so the add below has one path.
    /// Why:
    ///     Both arms of a kernel stay equal in output by design,
    ///     so only this census proves the vector arm was reached.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function count(k: Kernel, simd: boolean, elems: number): void {
    ///   (simd ? SIMD : SCALAR)[k] += elems;
    /// }
    /// ```
    #[inline]
    pub fn count(
        k: Kernel,
        simd: bool,
        elems: usize,
    ) {
        // What:     The `if` picks `&SIMD` or `&SCALAR` as a shared reference to the chosen fixed array; its `else` arm is the scalar fallback.
        // Why:      One `fetch_add` below then serves both arms without duplicating the add.
        // In TS you'd write (pseudocode):
        // ```ts
        // const t = simd ? SIMD : SCALAR;
        // ```
        let t = if simd { &SIMD } else { &SCALAR };
        // `fetch_add(elems as u64, ...)` atomically adds the element count to slot `k`.
        t[k as usize].fetch_add(elems as u64, Relaxed);
    }

    /// What:
    ///     `Row` is one printed profile line:
    ///     a borrowed fixed name and two `u64` numbers (nanoseconds and calls for a stage,
    ///     or vector and scalar element counts for a kernel).
    ///     A tuple alias is chosen over a struct because the report only prints
    ///     the three fields in order and never names them;
    ///     its sibling `(String, u64, u64)` would own a copy of a static name.
    /// Why:
    ///     Both stage rows and kernel rows share this shape so one printer can format either list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type Row = [string, bigint, bigint];
    /// ```
    pub type Row = (&'static str, u64, u64);

    /// What:
    ///     `take()` reads and clears every stage row and every kernel row,
    ///     returning two owned vectors of `Row`.
    ///     Each stage row is `(name, nanoseconds, calls)` and each kernel row is
    ///     `(name, simd elements, scalar elements)`.
    /// Why:
    ///     A report takes one snapshot and leaves the counters at zero for the next measurement;
    ///     `swap(0, ...)` reads and clears in one atomic step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function take(): [Row[], Row[]] { /* snapshot and clear */ }
    /// ```
    #[must_use]
    pub fn take() -> (Vec<Row>, Vec<Row>) {
        // What:     `(0..STAGES.len())` is a range over every stage slot; `.map(...)` builds one row per slot and `.collect()` gathers the owned vector.
        // Why:      The stage rows follow the enum order the name array uses.
        // In TS you'd write (pseudocode):
        // ```ts
        // const stages = STAGES.map((name, i) => [name, swap(NS, i), swap(CALLS, i)]);
        // ```
        let stages = (0..STAGES.len())
            .map(|i| (STAGES[i], NS[i].swap(0, Relaxed), CALLS[i].swap(0, Relaxed)))
            .collect();
        // A second range builds the kernel rows the same way from `SIMD` and `SCALAR`, taking the old totals with `swap(0, ...)`.
        // In TS you'd write (pseudocode):
        // ```ts
        // const kernels = KERNELS.map((name, i) => [name, swap(SIMD, i), swap(SCALAR, i)]);
        // ```
        let kernels = (0..KERNELS.len())
            .map(|i| {
                (
                    KERNELS[i],
                    SIMD[i].swap(0, Relaxed),
                    SCALAR[i].swap(0, Relaxed),
                )
            })
            .collect();
        // What:     `(stages, kernels)` is the tail tuple returned as one value; its sibling two `&mut` out-parameters would make callers declare variables first.
        // Why:      One call gives the report both lists together.
        // In TS you'd write (pseudocode):
        // ```ts
        // return [stages, kernels];
        // ```
        (stages, kernels)
    }
}
/// What:
///     The profile-disabled twin of the module above,
///     with the same public names as zero-cost no-ops.
///     Every function is `#[inline(always)]` so calls disappear in a shipping build,
///     and `Scope` has an empty `Drop`.
/// Why:
///     Decoder code always calls `scope`,
///     `bump` and `count`;
///     this module lets those calls compile away when nobody is measuring,
///     rather than making every call site conditional.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a build flag can trim calls, but there are no zero-cost no-ops to declare.
/// ```
#[cfg(not(feature = "profile"))]
mod imp {
    /// What:
    ///     `use super::{Counter, Kernel, Stage}` imports the three enum names the no-op signatures still mention.
    /// Why:
    ///      The empty functions keep the same argument types as the profile build so callers compile unchanged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import type { Counter, Kernel, Stage } from './prof.ts';
    /// ```
    use super::{
        Counter,
        Kernel,
        Stage,
    };

    /// What:
    ///     `Scope` is the empty guard of a build without the profile feature.
    ///     Its sibling in the profile module holds a stage index and a clock;
    ///     this one holds nothing,
    ///     so it cannot cost a byte.
    /// Why:
    ///     `scope` must still return something that can be bound and dropped,
    ///     and an empty struct is the zero-size value for that.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// class Scope {}
    /// ```
    pub struct Scope;

    /// What:
    ///     The no-op destructor for the empty `Scope`;
    ///     it does nothing on drop.
    /// Why:
    ///     The profile build records time here,
    ///     and keeping an empty impl gives both builds the same drop shape without a conditional at call sites.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose](): void {}
    /// ```
    impl Drop for Scope {
        /// What:
        ///     `drop(&mut self)` does nothing;
        /// `&mut self` is the reference `Drop` requires.
        /// Why:
        ///      There is no timing to record when profiling is off.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// [Symbol.dispose](): void {}
        /// ```
        fn drop(&mut self) {}
    }

    /// What:
    ///     `bump(_, _)` is the no-op counter increment for a shipping build.
    /// Why:
    ///     Callers record workload without asking whether profiling is on,
    ///     and this signature lets that call vanish at compile time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function bump(_c: Counter, _n: number): void {}
    /// ```
    #[inline(always)]
    pub fn bump(
        _: Counter,
        _: usize,
    ) {
    }

    /// What:
    ///     `scope(_)` returns an empty `Scope` without reading a clock.
    /// Why:
    ///     A timed block in decoder code still opens a scope when profiling is off,
    ///     and this no-op makes that free.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function scope(_s: Stage): Scope { return new Scope(); }
    /// ```
    #[inline(always)]
    pub fn scope(_: Stage) -> Scope {
        // What:     `return Scope` constructs the empty guard and returns it; the tail form is the same value without `return`.
        // Why:      The caller binds the guard to hold the stage open.
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Scope();
        // ```
        return Scope;
    }

    /// What:
    ///     `count(_, _, _)` is the no-op kernel census for a shipping build.
    /// Why:
    ///     The decoder calls it after every kernel arm without a feature check.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function count(_k: Kernel, _simd: boolean, _elems: number): void {}
    /// ```
    #[inline(always)]
    pub fn count(
        _: Kernel,
        _: bool,
        _: usize,
    ) {
    }
}
/// What:
///     `pub use imp::*` re-exports whichever module the feature selected,
///     so callers name `prof::scope` and never the inner module.
///     Its sibling a public `mod imp` would expose two names for the same item;
///     a plain `use` would keep it private to this file.
/// Why:
///     The two builds must look identical to decoder code,
///     and this one re-export is what makes the selected module the public API.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './prof-impl.ts';
/// ```
pub use imp::*;
