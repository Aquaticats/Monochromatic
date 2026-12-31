//! What:
//!     Construction of a fresh Parametric Stereo state and the `started` query.
//!     A fresh state has every header flag off,
//!     every parameter row zero,
//!     every history
//!     buffer zeroed and 32 QMF slots per frame;
//!     `started` reports whether a PS header has been read and PS should run.
//! Why:
//!     Each SBR stream owns one `PsState`,
//!     allocated the first time a PS payload arrives.
//!     Zeroed history means the first frames blend in from silence instead of stale audio,
//!     and the three methods here are the only ones the SBR decoder calls besides reading
//!     parameters and applying a frame.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods of PsState
//! new(): PsState;
//! started(): boolean;
//! ```

/// What:
///     `AP_LINKS` is the parent module's count of all-pass filter links per band (3),
///     used
///     here to size each row of the all-pass delay history.
/// Why:
///     `ap_delay` stores one delay line per link,
///     so the allocation needs the link count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AP_LINKS } from '../ps.ts';
/// ```
use super::AP_LINKS;

/// What:
///     `MAX_AP_DELAY` is the parent module's extra all-pass history past a frame (5 slots),
///     used here to size each all-pass delay line large enough for one frame plus its read
///     lookback.
/// Why:
///     `ap_delay` must keep those extra slots between frames.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_AP_DELAY } from '../ps.ts';
/// ```
use super::MAX_AP_DELAY;

/// What:
///     `MAX_DELAY` is the parent module's longest fixed decorrelator delay (14 slots),
///     used
///     here to size each row of `delay` as one frame plus that delay.
/// Why:
///     A frame of up to 32 slots needs 46 slots of history per row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_DELAY } from '../ps.ts';
/// ```
use super::MAX_DELAY;

/// What:
///     `MAX_ENV` is the parent module's maximum envelope count (5),
///     used here to size the
///     per-envelope parameter rows and the envelope axis of the mixing history.
/// Why:
///     Every state that holds one row per envelope is allocated with this bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_ENV } from '../ps.ts';
/// ```
use super::MAX_ENV;

/// What:
///     `MAX_PAR` is the parent module's maximum parameter band count (34),
///     used here to size
///     each parameter row,
///     the matrix history and the phase index histories.
/// Why:
///     The 34-band mode is the widest,
///     so fixed arrays use this bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_PAR } from '../ps.ts';
/// ```
use super::MAX_PAR;

/// What:
///     `MAX_SSB` is the parent module's maximum hybrid row count (91),
///     used here to size the
///     per-row vectors `delay`,
///     `lbuf` and `rbuf`.
/// Why:
///     The 34-band mode has 91 hybrid rows,
///     so all three vectors need that many entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_SSB } from '../ps.ts';
/// ```
use super::MAX_SSB;

/// What:
///     `PsState` is the parent module's Parametric Stereo state type whose fields this file
///     initializes and whose `started` method it implements.
/// Why:
///     The struct itself lives in the root file so all child modules can share its fields,
///     while construction and the started query live in this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PsState } from '../ps.ts';
/// ```
use super::PsState;

/// What:
///     `QMF_SLOTS` is the parent module's maximum number of QMF slots per frame (32),
///     used
///     here to initialize `slots` and to size the decorrelator and all-pass history rows.
/// Why:
///     A newly created state starts as if its stream used 1024-sample frames;
///     `read_data`
///     later replaces it with the actual frame's slot count (30 for 960-sample frames).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { QMF_SLOTS } from '../ps.ts';
/// ```
use super::QMF_SLOTS;

/// What:
///     This `impl PsState` block holds the constructor `new` and the query `started` for the
///     state struct declared in the root module.
/// Why:
///     The SBR decoder creates one state per stream with `PsState::new` and checks
///     `started()` before calling `apply`,
///     so both live together here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PsState {
///   constructor() { /* ... */ }
///   started(): boolean { return this.start; }
/// }
/// ```
impl PsState {
    /// What:
    ///     `new` builds a fresh `PsState` with every flag false,
    ///     every count zero,
    ///     every
    ///     parameter row zero and every history vector allocated and zero-filled.
    ///     The initial `slots` is `QMF_SLOTS` (32),
    ///     to be overwritten by `read_data` from the
    ///     SBR frame length.
    /// Why:
    ///     The SBR decoder calls this once when PS is first signalled;
    ///     starting from a known
    ///     zero state makes the first decoded frame independent of earlier streams.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new(): PsState {
    ///   return {
    ///     start: false, enableIid: false, iidQuant: 0,
    ///     // ... all zeroed fields ...
    ///     slots: 32,
    ///     inBuf: [5][44], delay: [91][46], apDelay: [50][3][37],
    ///     lbuf: [91][32], rbuf: [91][32], gain: [34][32],
    ///     peakDecayNrg: [34], powerSmooth: [34], peakDecayDiffSmooth: [34],
    ///     h: [4][2][6][34], opdHist: [34], ipdHist: [34],
    ///   };
    /// }
    /// ```
    pub(crate) fn new() -> Self {
        // What:     `Self { ... }` builds the struct whose type is being implemented, filling
        //           every field in declaration order. The first fields are the parsed header
        //           and parameter state, all set to their "nothing read yet" values (false or 0).
        //           `return` hands the completed value to the caller.
        // Why:      A decoder stream must start with no header flags and no parameter values,
        //           so the first `ps_data` header sets everything it needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { start: false, enableIid: false, iidQuant: 0, ... };
        // ```
        return Self {
            // What:     `start: false` says no PS header has been read yet.
            // Why:      Until a header arrives the caller copies the mono channel to the right
            //           instead of running PS.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // start: false,
            // ```
            start: false,
            // What:     `enable_iid: false` is the default for "this frame carries IID data".
            // Why:      The header sets it when present; before that there are no IID values.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // enableIid: false,
            // ```
            enable_iid: false,
            // What:     `iid_quant: 0` selects the coarse IID quantization (7 levels) by default.
            // Why:      A mode index of 0 means coarse; the header replaces this when it selects
            //           a fine-quantization mode.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // iidQuant: 0,
            // ```
            iid_quant: 0,
            // What:     `nr_iid_par: 0` is the default number of IID parameter bands.
            // Why:      It is filled from the mode when an IID header arrives, so a stream
            //           without IID has no bands to read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // nrIidPar: 0,
            // ```
            nr_iid_par: 0,
            // What:     `nr_ipdopd_par: 0` is the default number of phase parameter bands.
            // Why:      It is set with the IID mode; no phase values are read while it is zero.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // nrIpdopdPar: 0,
            // ```
            nr_ipdopd_par: 0,
            // What:     `enable_icc: false` is the default for "this frame carries coherence data".
            // Why:      The header sets it when present.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // enableIcc: false,
            // ```
            enable_icc: false,
            // What:     `icc_mode: 0` selects mixing procedure R_A by default.
            // Why:      Mode 0 is the first of the six ICC modes; the header changes it if needed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // iccMode: 0,
            // ```
            icc_mode: 0,
            // What:     `nr_icc_par: 0` is the default number of ICC bands.
            // Why:      It is filled from the ICC mode when an ICC header arrives.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // nrIccPar: 0,
            // ```
            nr_icc_par: 0,
            // What:     `enable_ext: false` is the default for "extension blocks follow".
            // Why:      Extensions are optional; without the flag the reader stops after the
            //           main parameters.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // enableExt: false,
            // ```
            enable_ext: false,
            // What:     `num_env_old: 0` remembers zero envelopes in the previous frame.
            // Why:      Delta decoding predicts from the previous frame only when it had one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // numEnvOld: 0,
            // ```
            num_env_old: 0,
            // What:     `num_env: 0` says the current frame has no envelopes yet.
            // Why:      The reader sets it from the frame's coded envelope count.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // numEnv: 0,
            // ```
            num_env: 0,
            // What:     `enable_ipdopd: false` says no phase parameters are present.
            // Why:      Only the extension payload turns phase rotation on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // enableIpdopd: false,
            // ```
            enable_ipdopd: false,
            // What:     `border_position: [0; MAX_ENV + 1]` allocates six zeroed signed ints for
            //           the envelope borders; `[value; count]` is Rust's array-repeat initializer.
            // Why:      The reader writes border 0 as -1 and the rest from the frame; starting
            //           zeroed avoids an uninitialized array.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // borderPosition: new Int32Array(6),
            // ```
            border_position: [0; MAX_ENV + 1],
            // What:     `iid_par: [[0; MAX_PAR]; MAX_ENV]` allocates five rows of 34 zeroed `i8`
            //           cells, one row per envelope and one cell per band.
            // Why:      The reader fills these cells for each envelope.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // iidPar: new Int8Array(5 * 34),
            // ```
            iid_par: [[0; MAX_PAR]; MAX_ENV],
            // What:     `icc_par` allocates the matching five-by-34 zeroed coherence rows.
            // Why:      The ICC reader fills these cells when ICC is enabled.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // iccPar: new Int8Array(5 * 34),
            // ```
            icc_par: [[0; MAX_PAR]; MAX_ENV],
            // What:     `ipd_par` allocates the matching five-by-34 zeroed IPD phase rows.
            // Why:      The phase extension fills these when phase is enabled.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ipdPar: new Int8Array(5 * 34),
            // ```
            ipd_par: [[0; MAX_PAR]; MAX_ENV],
            // What:     `opd_par` allocates the matching five-by-34 zeroed OPD phase rows.
            // Why:      The phase extension fills these alongside IPD.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // opdPar: new Int8Array(5 * 34),
            // ```
            opd_par: [[0; MAX_PAR]; MAX_ENV],
            // What:     `is34bands: false` starts in 20-band mode.
            // Why:      Mode selection comes from the first header; until then the 20-band tables
            //           are the default.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // is34bands: false,
            // ```
            is34bands: false,
            // What:     `is34bands_old: false` matches the initial mode so no mode-change reset
            //           happens on the first frame.
            // Why:      A mismatch between old and current mode triggers history clearing; both
            //           start false to avoid that on frame one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // is34bandsOld: false,
            // ```
            is34bands_old: false,
            // What:     `slots: QMF_SLOTS` sets 32 QMF slots per frame until `read_data` supplies
            //           the stream's actual 30 or 32.
            // Why:      The constructor cannot know the frame length; 32 is the upper bound and the
            //           value used for 1024-sample frames.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // slots: QMF_SLOTS,
            // ```
            slots: QMF_SLOTS,
            // What:     `in_buf: vec![[[0.0; 2]; 44]; 5]` allocates five vectors (one per low QMF
            //           band) of 44 complex zeros. `vec![item; n]` creates a growable `Vec<T>` with
            //           `n` copies of `item`; its sibling array `[item; n]` has fixed size on the
            //           stack, while `Vec` keeps the history heap-allocated and movable into state.
            // Why:      The hybrid analysis history belongs to the stream and must outlive the
            //           call, so it is owned by the state.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // inBuf: Array.from({length: 5}, () => new Float32Array(44 * 2)),
            // ```
            in_buf: vec![[[0.0; 2]; 44]; 5],
            // What:     `delay` allocates 91 rows (one per possible hybrid row) of
            //           `QMF_SLOTS + MAX_DELAY` (46) complex zeros for the fixed-delay inputs.
            // Why:      The decorrelator reads up to 14 slots back, so each row needs a frame plus
            //           that lookback of history.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // delay: Array.from({length: MAX_SSB}, () => new Float32Array((QMF_SLOTS + MAX_DELAY) * 2)),
            // ```
            delay: vec![[[0.0; 2]; QMF_SLOTS + MAX_DELAY]; MAX_SSB],
            // What:     `ap_delay` allocates 50 rows (the largest all-pass band count) of three
            //           links, each with `QMF_SLOTS + MAX_AP_DELAY` (37) complex zeros.
            // Why:      The three-link all-pass chain keeps one delay line per link for its
            //           recursive feedback.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // apDelay: Array.from({length: 50}, () => Array.from({length: AP_LINKS}, () => new Float32Array((QMF_SLOTS + MAX_AP_DELAY) * 2))),
            // ```
            ap_delay: vec![[[[0.0; 2]; QMF_SLOTS + MAX_AP_DELAY]; AP_LINKS]; 50],
            // What:     `lbuf` allocates 91 hybrid rows of 32 complex zeros for the working left
            //           matrix; `rbuf` allocates the same shape for the right/side matrix.
            // Why:      Both matrices persist across frames and start as zeros, matching a fresh
            //           silence start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // lbuf: Array.from({length: MAX_SSB}, () => new Float32Array(32 * 2)),
            // rbuf: Array.from({length: MAX_SSB}, () => new Float32Array(32 * 2)),
            // ```
            lbuf: vec![[[0.0; 2]; 32]; MAX_SSB],
            rbuf: vec![[[0.0; 2]; 32]; MAX_SSB],
            // What:     `gain` allocates 34 parameter bands by 32 slots of `0.0` gain factors.
            // Why:      Decorrelation writes the ducking gains here; starting at zero means the
            //           first frame's gains are produced before the matrix is used (the stage
            //           fills the rows it reads).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // gain: Array.from({length: 34}, () => new Float32Array(32)),
            // ```
            gain: vec![[0.0; 32]; 34],
            // What:     `peak_decay_nrg`, `power_smooth` and `peak_decay_diff_smooth` initialize
            //           the 34-band transient detector state to zeros, one array per smoothed
            //           quantity.
            // Why:      With no previous frame the detector starts from silence and no transient.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // peakDecayNrg: new Float32Array(34),
            // powerSmooth: new Float32Array(34),
            // peakDecayDiffSmooth: new Float32Array(34),
            // ```
            peak_decay_nrg: [0.0; 34],
            power_smooth: [0.0; 34],
            peak_decay_diff_smooth: [0.0; 34],
            // What:     `h` allocates four coefficients by two (real and imaginary) by six
            //           envelope slots (`MAX_ENV + 1`, including the previous envelope at index 0)
            //           by 34 bands, all zeros.
            // Why:      Every matrix cell starts at zero before the first mix builds it; the
            //           persistence at envelope index 0 lets a frame continue from the last matrix.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // h: Array.from({length: 4}, () => Array.from({length: 2}, () => Array.from({length: MAX_ENV + 1}, () => new Float32Array(MAX_PAR)))),
            // ```
            h: [[[[0.0; MAX_PAR]; MAX_ENV + 1]; 2]; 4],
            // What:     `opd_hist` and `ipd_hist` initialize the per-band phase smoothing histories
            //           (34 signed bytes each) to zero.
            // Why:      The first frame's phase smoothing starts from angle index 0.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // opdHist: new Int8Array(34),
            // ipdHist: new Int8Array(34),
            // ```
            opd_hist: [0; MAX_PAR],
            ipd_hist: [0; MAX_PAR],
        };
    }

    /// What:
    ///     `started` returns the state's `start` flag as a `bool`.
    /// Why:
    ///     The SBR decoder checks `started()` before calling `apply`;
    ///     before the first PS header
    ///     it copies the mono QMF grid into the right channel instead.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// started(): boolean { return this.start; }
    /// ```
    pub(crate) fn started(&self) -> bool {
        // What:     `self.start` reads the boolean field through the shared borrow `&self`;
        //           `return` hands it to the caller.
        // Why:      The caller needs only the flag, not a mutable borrow of the state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.start;
        // ```
        return self.start;
    }
}
