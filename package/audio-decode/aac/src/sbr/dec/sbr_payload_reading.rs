//! What:
//!     Reading one SBR extension payload from the AAC fill element:
//!     `decode_extension` reads the optional CRC bits and header flag,
//!     applies the header through `read_header`,
//!     rebuilds the band tables through `sbr_reset` when the spectrum changed,
//!     and reads the data elements through `read_data`;
//!     `read_header` fills the header fields (`start_freq`,
//!     `stop_freq`,
//!     `xover_band`,
//!     the two extension flags and their defaults,
//!     and the limiter/smoothing fields);
//!     `read_data` reads each channel type's envelope grid,
//!     levels,
//!     noise,
//!     harmonics and the optional Parametric Stereo extension.
//!     A worked example in numbers:
//!     a Channel Pair Element with `bs_coupling = 1` reads one time grid,
//!     copies it to the second channel,
//!     then reads envelope and noise data for both channels (2 rows of envelope values);
//!     an extended payload with a 4-bit count of 15 adds the next 8 bits,
//!     so 23 bytes of extension payload can be skipped or handed to PS.
//!     The `bits` argument to `decode_extension` is the payload size in bits;
//!     if the reader advances past it,
//!     the payload is invalid and SBR turns off.
//! Why:
//!     SBR stores the high-band description as a few header fields and short per-band indices;
//!     this is the only module that reads the bitstream into the state fields the other stages use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function decodeExtension(self: SbrChannelState, payload: Uint8Array, bits: number, crc: boolean,
//!   idAac: number, nts: number, psAllowed: boolean, rate: number): boolean;
//! function readHeader(self: SbrChannelState, r: BitReader): void;
//! function readData(self: SbrChannelState, r: BitReader, idAac: number, nts: number, psAllowed: boolean): boolean;
//! ```

/// What:
///     `SbrChannelState` is the element state from `state.rs` whose payload readers live here.
/// Why:
///     The readers fill the state's header fields,
///     band tables and channel payload arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SbrChannelState } from './state.ts';
/// ```
use super::state::SbrChannelState;

/// What:
///     `Spectrum` is the six-field header layout value from `state.rs`.
/// Why:
///     `read_header` builds a new `Spectrum` from the header bits and compares it with the old one
///     to decide whether the band tables need rebuilding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Spectrum } from './state.ts';
/// ```
use super::state::Spectrum;

/// What:
///     `sx64` and `ux` are the two syntax-bounded number conversions from `syntax_bounded_numbers.rs`:
///     `sx64` widens a non-negative `usize` count to `i64` for the bit-budget arithmetic,
///     and `ux` narrows a checked non-negative `i64` back to `usize` for the reader's skip length.
/// Why:
///     The extension's bit count is read as a signed budget (`i64`) so a PS reader's returned
///     length can be subtracted,
///     while `skip` and `read_data` take `usize`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sx64, ux } from './syntax_bounded_numbers.ts';
/// ```
use super::syntax_bounded_numbers::{
    sx64,
    ux,
};

/// What:
///     `Result` is the crate's result alias `Result<T, crate::Error>`.
/// Why:
///     Every bit read can fail on a truncated payload,
///     and the readers propagate that error with `?`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: functions throw on a truncated bitstream.
/// ```
use crate::Result;

/// What:
///     `BitReader` is the bit-level reader from `bits.rs` (`read_bool`,
///     `read_i32`,
///     `read_bits`,
///     `skip`,
///     `position`,
///     `peek_bits`).
/// Why:
///     The SBR payload is packed without byte alignment;
///     every field is read at the current bit position and the reader tracks how far it advanced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BitReader } from '../../bits.ts';
/// ```
use crate::bits::BitReader;

/// What:
///     `TYPE_CCE`,
///     `TYPE_CPE` and `TYPE_SCE` are the element type bytes of a coupling channel,
///     a channel pair and a single channel element from `decode/layout.rs`.
/// Why:
///     `read_data` chooses the payload layout from the element type:
///     single and coupling elements read one channel,
///     a pair reads two and may couple them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TYPE_CCE, TYPE_CPE, TYPE_SCE } from '../../decode/layout.ts';
/// ```
use crate::decode::layout::{
    TYPE_CCE,
    TYPE_CPE,
    TYPE_SCE,
};

/// What:
///     `PsState` is the Parametric Stereo state from the sibling `ps` module;
///     `read_data` creates it lazily on the first PS extension and then calls its `read_data`.
/// Why:
///     A stream without PS never allocates the PS state;
///     a PS payload creates it once per element.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PsState } from '../ps.ts';
/// ```
use super::super::ps::PsState;

/// What:
///     `new_ps_state` allocates a fresh heap boxed `PsState`.
/// Why:
///     `Option<Box<PsState>>::get_or_insert_with` takes a function with no captures;
///     naming the allocation lets the call pass a function path instead of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newPsState(): Box<PsState> {
///   return new PsState();
/// }
/// ```
fn new_ps_state() -> Box<PsState> {
    // What:     `Box::new(PsState::new())` builds the PS state and moves it into an owning heap
    //           box; `return` hands the box back.
    // Why:      The element stores the PS state behind `Option<Box<PsState>>` so the element
    //           struct stays small.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new PsState();
    // ```
    return Box::new(PsState::new());
}

/// What:
///     `SbrChannelState` has four methods here:
///     the private `read_header`,
///     `read_data`,
///     `read_extension_body`,
///     and the `pub(super)` entry point `decode_extension`.
///     They are one reading pipeline:
///     bits enter through `decode_extension`,
///     the header fills the element state,
///     and the body reads each channel's data.
/// Why:
///     Keeping the payload parsing together shows every field read from the stream in one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // impl block with decodeExtension, readExtensionBody, readHeader, readData
/// ```
impl SbrChannelState {
    /// What:
    ///     `read_header` reads the `sbr_header()` fields after the header-present bit:
    ///     the amplitude-resolution bit `bs_amp_res_header`,
    ///     the three spectrum codes `start_freq` (4 bits),
    ///     `stop_freq` (4) and `xover_band` (3),
    ///     two reserved bits skipped by `r.skip(2)?`,
    ///     the two extension flags `extra1` and `extra2`:
    ///     when `extra1` is set it reads `freq_scale` (2),
    ///     `alter_scale` (1) and `noise_bands` (2),
    ///     otherwise sets the defaults 2,
    ///     1 and 2;
    ///     when `extra2` is set it reads `bs_limiter_bands` (2),
    ///     `bs_limiter_gains` (2),
    ///     `bs_interpol_freq` (1) and `bs_smoothing_mode` (1),
    ///     otherwise sets the defaults 2,
    ///     2,
    ///     true and true.
    ///     It sets `reset` when the new `Spectrum` differs from the previous one,
    ///     and rebuilds the limiter table when the limiter band code changed without a reset.
    ///     `&mut BitReader` borrows the reader so each read advances its position,
    ///     and the `?` operator returns early on a truncated payload.
    ///     The `#[warn(...)]` attribute re-enables the cast lints for the narrowing `as usize` on `bs_limiter_gains`.
    /// Why:
    ///     The header tells the decoder the band layout and limiter settings;
    ///     reading it only when the header-present bit is set lets a stream repeat or omit it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readHeader(r: BitReader): void
    /// ```
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    fn read_header(
        &mut self,
        r: &mut BitReader,
    ) -> Result<()> {
        // What:     Sets `start` true and `ready_for_dequant` false before reading: a header
        //           arrives only at the start of a valid SBR payload, and fresh data will be read
        //           after it.
        // Why:      `apply` checks these flags to decide whether dequantisation may run this frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.start = true;
        // self.readyForDequant = false;
        // ```
        self.start = true;
        self.ready_for_dequant = false;
        // What:     `old` copies the previous `Spectrum` value and `old_lim` the previous limiter
        //           band code, for the comparisons below.
        // Why:      A repeated header must be told apart from a changed one; the limiter table
        //           depends on its own code.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const old = self.spectrum;
        // const oldLim = self.bsLimiterBands;
        // ```
        let old = self.spectrum;
        let old_lim = self.bs_limiter_bands;
        // What:     `self.bs_amp_res_header = r.read_bool()?` reads one bit into the header's
        //           amplitude-resolution flag; `?` propagates a read error.
        // Why:      The flag is the default resolution for envelopes of this payload's channels.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.bsAmpResHeader = r.readBool();
        // ```
        self.bs_amp_res_header = r.read_bool()?;
        // What:     `sp` is a new `Spectrum` struct literal with `start_freq`, `stop_freq` and
        //           `xover_band` read as 4, 4 and 3-bit signed integers and the remaining three
        //           fields copied from `old` by the `..old` struct update syntax.
        // Why:      The optional extra1 extension below may overwrite the scale fields; starting
        //           from the old values keeps them when the header omits the extension.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let sp = { ...old, startFreq: r.readI32(4), stopFreq: r.readI32(4), xoverBand: r.readI32(3) };
        // ```
        let mut sp = Spectrum {
            start_freq: r.read_i32(4)?,
            stop_freq: r.read_i32(4)?,
            xover_band: r.read_i32(3)?,
            ..old
        };
        // What:     `r.skip(2)?` skips the two reserved header bits (`bs_reserved`).
        // Why:      The standard reserves them for future use; they carry no data today.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // r.skip(2);
        // ```
        r.skip(2)?;
        // What:     `extra1` and `extra2` read the two 1-bit extension flags.
        // Why:      Each flag says whether the optional group of fields below is present or whether
        //           the defaults apply.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const extra1 = r.readBool();
        // const extra2 = r.readBool();
        // ```
        let extra1 = r.read_bool()?;
        let extra2 = r.read_bool()?;
        // What:     When `extra1` is true the three scale fields are read: `freq_scale` 2 bits,
        //           `alter_scale` 1 bit and `noise_bands` 2 bits; otherwise the defaults 2, 1 and 2.
        // Why:      These codes select the band spacing and noise band count in the table builders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (extra1) { sp.freqScale = r.readI32(2); sp.alterScale = r.readI32(1); sp.noiseBands = r.readI32(2); }
        // else { sp.freqScale = 2; sp.alterScale = 1; sp.noiseBands = 2; }
        // ```
        if extra1 {
            sp.freq_scale = r.read_i32(2)?;
            sp.alter_scale = r.read_i32(1)?;
            sp.noise_bands = r.read_i32(2)?;
        } else {
            sp.freq_scale = 2;
            sp.alter_scale = 1;
            sp.noise_bands = 2;
        }
        // What:     Stores `sp` into `self.spectrum`; `if sp != old` uses the derived `PartialEq`
        //           to compare all six fields and sets `self.reset = true` on any difference.
        // Why:      The band tables are built from the spectrum; a different spectrum needs them
        //           rebuilt, and the seek snapshot's spectrum check relies on this comparison.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.spectrum = sp;
        // if (!spectrumEquals(sp, old)) self.reset = true;
        // ```
        self.spectrum = sp;
        if sp != old {
            self.reset = true;
        }
        // What:     When `extra2` is true it reads the limiter band code (2 bits),
        //           the limiter gain code (2 bits, widened to `usize` by `as usize`),
        //           the frequency-interpolation flag (1 bit) and the smoothing flag (1 bit);
        //           otherwise it sets the defaults 2, 2, true and true.
        // Why:      These fields choose the limiter table, ceiling and energy-estimation branch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (extra2) {
        //   self.bsLimiterBands = r.readI32(2); self.bsLimiterGains = r.readBits(2);
        //   self.bsInterpolFreq = r.readBool(); self.bsSmoothingMode = r.readBool();
        // } else { self.bsLimiterBands = 2; self.bsLimiterGains = 2; self.bsInterpolFreq = true; self.bsSmoothingMode = true; }
        // ```
        if extra2 {
            self.bs_limiter_bands = r.read_i32(2)?;
            self.bs_limiter_gains = r.read_bits(2)? as usize;
            self.bs_interpol_freq = r.read_bool()?;
            self.bs_smoothing_mode = r.read_bool()?;
        } else {
            self.bs_limiter_bands = 2;
            self.bs_limiter_gains = 2;
            self.bs_interpol_freq = true;
            self.bs_smoothing_mode = true;
        }
        // What:     When the limiter band code changed and `reset` is not set, it calls
        //           `make_f_tablelim` to rebuild only the limiter table (the other band tables stay
        //           because the spectrum did not change).
        // Why:      A header that repeats the spectrum but changes limiter grouping still changes
        //           the limiter band borders the gain stage uses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.bsLimiterBands !== oldLim && !self.reset) self.makeFTablelim();
        // ```
        if self.bs_limiter_bands != old_lim && !self.reset {
            self.make_f_tablelim();
        }
        // What:     `return Ok(())` reports success; the unit value `()` means "no result value".
        // Why:      The caller needs only to know the header parsed without truncation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    ///     `read_data` reads `sbr_data()` for the element type `id_aac`:
    ///     it stores `id_aac` and sets `ready_for_dequant = true`,
    ///     then reads the per-element layout:
    ///     for `TYPE_SCE` or `TYPE_CCE`:
    ///     optional reserved bit (4 bits skipped),
    ///     one time grid,
    ///     delta flags,
    ///     inverse-filter modes,
    ///     envelope,
    ///     noise and harmonics for channel 0;
    ///     for `TYPE_CPE`:
    ///     optional reserved bit (8 bits skipped),
    ///     the coupling flag,
    ///     and if coupled one time grid copied to channel 1 with shared grid data,
    ///     delta flags for both channels,
    ///     inverse-filter modes for channel 0 copied to channel 1,
    ///     and envelope and noise for both channels;
    ///     if not coupled,
    ///     separate grids,
    ///     flags,
    ///     modes,
    ///     envelopes and noise for both channels;
    ///     then harmonics for both;
    ///     for any other type it returns `Ok(false)`.
    ///     Finally,
    ///     an extended-data flag reads a 4-bit or (when 15) 12-bit byte count and either
    ///     passes the extension bits to PS (id 2,
    ///     when allowed) or skips them.
    ///     The `bits_left` budget is a signed `i64`:
    ///     two bits are subtracted for the extension id,
    ///     a PS reader's returned bit consumption is subtracted,
    ///     and the remaining bits are skipped.
    ///     `Ok(false)` reports invalid data;
    ///     the caller turns SBR off.
    ///     The `#[warn(...)]` attribute keeps the cast lints active around the bit casts.
    /// Why:
    ///     This is the per-frame payload that carries every band level,
    ///     noise level and sinusoid flag;
    ///     the channels' state fields are filled here for the processing stages.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readData(r: BitReader, idAac: number, nts: number, psAllowed: boolean): boolean
    /// ```
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    fn read_data(
        &mut self,
        r: &mut BitReader,
        id_aac: u8,
        nts: usize,
        ps_allowed: bool,
    ) -> Result<bool> {
        // What:     Stores the element type and marks that fresh payload data is ready for
        //           dequantisation.
        // Why:      `apply` compares `id_aac` when the layout changes and runs `dequant` only when
        //           this flag is set.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.idAac = idAac;
        // self.readyForDequant = true;
        // ```
        self.id_aac = id_aac;
        self.ready_for_dequant = true;
        // What:     The outer `if id_aac == TYPE_SCE || id_aac == TYPE_CCE` selects the single-channel
        //           layout (a single channel or a coupling channel element both carry one channel).
        //           Inside, an optional reserved bit skips 4 bits, then `read_grid` reads the time
        //           grid for channel 0; `if !self.read_grid(...) { return Ok(false); }` rejects an
        //           invalid grid. Then `read_dtdf`, `read_invf`, `read_envelope` and `read_noise`
        //           fill channel 0's fields (each `?` propagates read errors, and the combined
        //           condition returns `Ok(false)` on invalid data), followed by `read_harmonics`.
        // Why:      A single element has one payload channel; reading it in standard field order is
        //           required because the fields are variable-length bit-coded.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (idAac === TYPE_SCE || idAac === TYPE_CCE) {
        //   if (r.readBool()) r.skip(4); // bs_reserved
        //   if (!self.readGrid(r, 0, nts)) return false;
        //   self.readDtdf(r, 0); self.readInvf(r, 0);
        //   if (!self.readEnvelope(r, 0) || !self.readNoise(r, 0)) return false;
        //   self.readHarmonics(r, 0);
        // }
        // ```
        if id_aac == TYPE_SCE || id_aac == TYPE_CCE {
            if r.read_bool()? {
                r.skip(4)?; // bs_reserved
            }
            if !self.read_grid(r, 0, nts)? {
                return Ok(false);
            }
            self.read_dtdf(r, 0)?;
            self.read_invf(r, 0)?;
            if !self.read_envelope(r, 0)? || !self.read_noise(r, 0)? {
                return Ok(false);
            }
            self.read_harmonics(r, 0)?;
        } else if id_aac == TYPE_CPE {
            // What:     The pair-element branch: an optional reserved bit skips 8 bits, then
            //           `self.bs_coupling` reads the coupling flag.
            // Why:      A pair can code one shared envelope with panning (coupled) or two
            //           independent channels (uncoupled), and the flag decides which layout follows.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // } else if (idAac === TYPE_CPE) {
            //   if (r.readBool()) r.skip(8); // bs_reserved
            //   self.bsCoupling = r.readBool();
            // ```
            if r.read_bool()? {
                r.skip(8)?; // bs_reserved
            }
            self.bs_coupling = r.read_bool()?;
            // What:     The coupled path reads one grid for channel 0, copies it to channel 1 with
            //           `copy_grid`, reads the delta flags for both channels and channel 0's inverse
            //           filter modes, copies those modes to channel 1 (`bs_invf_mode[1]` then
            //           `[0]`), and reads envelope and noise for both channels in a loop `ch in 0..2`.
            // Why:      A coupled pair shares its time grid and filter modes between the channels,
            //           while each channel has its own envelope and noise rows.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (self.bsCoupling) {
            //   if (!self.readGrid(r, 0, nts)) return false;
            //   self.copyGrid();
            //   self.readDtdf(r, 0); self.readDtdf(r, 1); self.readInvf(r, 0);
            //   self.data[1].bsInvfMode[1] = self.data[1].bsInvfMode[0];
            //   self.data[1].bsInvfMode[0] = self.data[0].bsInvfMode[0];
            //   for (let ch = 0; ch < 2; ch++) {
            //     if (!self.readEnvelope(r, ch) || !self.readNoise(r, ch)) return false;
            //   }
            // }
            // ```
            if self.bs_coupling {
                if !self.read_grid(r, 0, nts)? {
                    return Ok(false);
                }
                self.copy_grid();
                self.read_dtdf(r, 0)?;
                self.read_dtdf(r, 1)?;
                self.read_invf(r, 0)?;
                self.data[1].bs_invf_mode[1] = self.data[1].bs_invf_mode[0];
                self.data[1].bs_invf_mode[0] = self.data[0].bs_invf_mode[0];
                for ch in 0..2 {
                    if !self.read_envelope(r, ch)? || !self.read_noise(r, ch)? {
                        return Ok(false);
                    }
                }
            } else {
                // What:     The uncoupled path reads separate grids for both channels, then delta
                //           flags, inverse-filter modes, envelopes and noise for both channels.
                //           Each combined check returns `Ok(false)` on invalid data.
                // Why:      Two independent SBR channels each carry their full payload fields.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // } else {
                //   if (!self.readGrid(r, 0, nts) || !self.readGrid(r, 1, nts)) return false;
                //   self.readDtdf(r, 0); self.readDtdf(r, 1); self.readInvf(r, 0); self.readInvf(r, 1);
                //   if (!self.readEnvelope(r, 0) || !self.readEnvelope(r, 1)) return false;
                //   if (!self.readNoise(r, 0) || !self.readNoise(r, 1)) return false;
                // }
                // ```
                if !self.read_grid(r, 0, nts)? || !self.read_grid(r, 1, nts)? {
                    return Ok(false);
                }
                self.read_dtdf(r, 0)?;
                self.read_dtdf(r, 1)?;
                self.read_invf(r, 0)?;
                self.read_invf(r, 1)?;
                if !self.read_envelope(r, 0)? || !self.read_envelope(r, 1)? {
                    return Ok(false);
                }
                if !self.read_noise(r, 0)? || !self.read_noise(r, 1)? {
                    return Ok(false);
                }
            }
            // What:     Both pair paths end by reading the sinusoid flags for both channels.
            // Why:      Harmonics follow the envelope and noise data regardless of coupling.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // self.readHarmonics(r, 0); self.readHarmonics(r, 1);
            // ```
            self.read_harmonics(r, 0)?;
            self.read_harmonics(r, 1)?;
        } else {
            // What:     Any element type other than single, coupling or pair returns `Ok(false)`
            //           (invalid SBR payload for this element).
            // Why:      The SBR payload layout is defined only for these element types.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // } else { return false; }
            // ```
            return Ok(false);
        }
        // What:     `if r.read_bool()?` reads the extended-data flag; if set, the block reads the
        //           extension payload length and its elements.
        // Why:      Parametric Stereo and future extensions travel in this tail after the channel
        //           data; without the flag none of it is present.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (r.readBool()) {
        // ```
        if r.read_bool()? {
            // What:     The comment says this is `bs_extended_data`, carrying `sbr_extension()`
            //           elements where id 2 is Parametric Stereo.
            // Why:      The standard's extension id 2 names PS; other ids are skipped.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // bs_extended_data: sbr_extension() elements (PS is id 2).
            // ```
            // What:     `cnt` is the extension byte count: it reads 4 bits as `u32`, widens to `i64`
            //           with `i64::from`; when the value is 15 it adds 8 more bits (an escape to a
            //           12-bit count). `cnt * 8` gives the bit budget.
            // Why:      Four bits cover 0 to 14 bytes; 15 means "read the next 8 bits for the real
            //           count".
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let cnt = BigInt(r.readBits(4));
            // if (cnt === 15n) cnt += BigInt(r.readBits(8));
            // let bitsLeft = cnt * 8n;
            // ```
            let mut cnt = i64::from(r.read_bits(4)?);
            if cnt == 15 {
                cnt += i64::from(r.read_bits(8)?);
            }
            let mut bits_left = cnt * 8;
            // What:     The loop runs while more than 7 bits remain (at least one 2-bit id plus a
            //           byte's worth of payload). Each turn subtracts 2 bits for the id, reads the
            //           id with `r.read_bits(2)?`; if the id is 2 and `ps_allowed` is true it gets
            //           or creates the PS state with `get_or_insert_with(new_ps_state)` and subtracts
            //           `sx64(ps.read_data(r, ux(bits_left), 2 * nts))` bits, the number of bits PS
            //           consumed, converted back with `ux`. For any other id, it skips the remaining
            //           `ux(bits_left)` bits and sets `bits_left = 0`.
            // Why:      Extensions are self-describing with a 2-bit id and a bit count; skipping an
            //           unknown extension keeps the reader aligned for the next frame, while PS reads
            //           its own bits and reports how many it used so the loop can continue.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (bitsLeft > 7n) {
            //   bitsLeft -= 2n;
            //   const id = r.readBits(2);
            //   if (id === 2 && psAllowed) {
            //     const ps = self.ps ??= newPsState();
            //     bitsLeft -= BigInt(ps.readData(r, Number(bitsLeft), 2 * nts));
            //   } else { r.skip(Number(bitsLeft)); bitsLeft = 0n; }
            // }
            // ```
            while bits_left > 7 {
                bits_left -= 2;
                let id = r.read_bits(2)?;
                if id == 2 && ps_allowed {
                    let ps = self.ps.get_or_insert_with(new_ps_state);
                    bits_left -= sx64(ps.read_data(r, ux(bits_left), 2 * nts));
                } else {
                    r.skip(ux(bits_left))?;
                    bits_left = 0;
                }
            }
            // What:     If any bits remain (1 to 7), the `if bits_left > 0` block skips them so the
            //           bit reader ends after the extension payload.
            // Why:      The tail may hold padding bits; skipping them keeps the frame's next read
            //           aligned.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (bitsLeft > 0n) r.skip(Number(bitsLeft));
            // ```
            if bits_left > 0 {
                r.skip(ux(bits_left))?;
            }
        }
        // What:     `return Ok(true)` reports that the SBR data parsed successfully.
        // Why:      The header flag's validity then decides whether `apply` keeps the payload.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return Ok(true);
    }

    /// What:
    ///     `read_extension_body` is the body of `decode_extension` between creating the bit reader
    ///     and checking its position:
    ///     it skips 10 CRC bits when `crc` is true,
    ///     copies the current crossover `kx[1]` and width `m[1]` into previous slots `[0]`,
    ///     marks `kx_and_m_pushed = true`,
    ///     reads the header-present bit into `*header`,
    ///     reads the header when set,
    ///     rebuilds tables when `reset` is set,
    ///     and reads the data when `start` is set (else returns `Ok(true)`).
    ///     `header: &mut bool` is a mutable borrow of the caller's flag so the return of
    ///     `decode_extension` can answer whether a header was read even when the data read fails.
    /// Why:
    ///     An immediately invoked closure used to hold the `?` early returns inside `decode_extension`;
    ///     a named method gives the same early returns without a closure,
    ///     and takes the reader and flags as ordinary parameters.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readExtensionBody(r: BitReader, crc: boolean, idAac: number, nts: number,
    ///   psAllowed: boolean, header: { value: boolean }): boolean
    /// ```
    fn read_extension_body(
        &mut self,
        r: &mut BitReader,
        crc: bool,
        id_aac: u8,
        nts: usize,
        ps_allowed: bool,
        header: &mut bool,
    ) -> Result<bool> {
        // What:     `if crc { r.skip(10)?; }` skips the 10-bit SBR CRC field (`bs_sbr_crc_bits`)
        //           when the payload carries it.
        // Why:      The payload layout includes CRC bits before the header flag for the CRC variant
        //           of the fill element.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (crc) r.skip(10);
        // ```
        if crc {
            r.skip(10)?; // bs_sbr_crc_bits
        }
        // What:     Copies the current `kx[1]` and `m[1]` into `kx[0]` and `m[0]`, and sets
        //           `kx_and_m_pushed = true`.
        // Why:      A payload header describes this frame's crossover and high width;
        //           the previous values must stay available for the low-band window, and the push flag
        //           tells `apply` the payload already performed the copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.kx[0] = self.kx[1]; self.m[0] = self.m[1]; self.kxAndMPushed = true;
        // ```
        self.kx[0] = self.kx[1];
        self.m[0] = self.m[1];
        self.kx_and_m_pushed = true;
        // What:     `*header = r.read_bool()?` reads the header-present bit into the caller's flag
        //           through the mutable reference (`*header` writes through `&mut bool`).
        // Why:      `decode_extension` returns this flag to the caller as "a valid header was read".
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // header.value = r.readBool();
        // ```
        *header = r.read_bool()?;
        // What:     When `*header` is true, `self.read_header(r)?` reads the header fields.
        // Why:      A stream repeats its header only occasionally; the bit says whether fields follow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (header.value) self.readHeader(r);
        // ```
        if *header {
            self.read_header(r)?;
        }
        // What:     When `reset` was set by the header, `sbr_reset` rebuilds the band tables (and
        //           turns SBR off if they are invalid).
        // Why:      The new spectrum needs new band tables before data is read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.reset) self.sbrReset();
        // ```
        if self.reset {
            self.sbr_reset();
        }
        // What:     When `start` is true it returns the result of `read_data(r, id_aac, nts, ps_allowed)`;
        //           otherwise it returns `Ok(true)` (an SBR payload without an active SBR stream reads
        //           no data).
        // Why:      `sbr_reset` may have turned SBR off on a bad table, and a turned-off element has
        //           no data fields until the next header.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.start) return self.readData(r, idAac, nts, psAllowed);
        // return true;
        // ```
        if self.start {
            return self.read_data(r, id_aac, nts, ps_allowed);
        }
        // What:     `return Ok(true)` is the successful answer when SBR is not started.
        // Why:      The caller uses this as "payload parsed, no header".
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return Ok(true);
    }

    /// What:
    ///     `decode_extension` reads one SBR extension payload from an AAC fill element:
    ///     it records the rate on the first payload,
    ///     creates a `BitReader` over `payload`,
    ///     clears `reset`,
    ///     runs `read_extension_body` to skip CRC bits,
    ///     read the header flag and data,
    ///     and accepts the result only when it is `Ok(true)` and the reader position `<= bits`
    ///     (the payload bit length);
    ///     otherwise it calls `turnoff` and returns `false`.
    ///     The return value is whether a header was present and valid.
    ///     `payload: &[u8]` borrows the payload bytes;
    ///     `bits: usize` is the bit length,
    ///     `crc` whether the 10-bit CRC is present,
    ///     `id_aac` the element type,
    ///     `nts` the time slot count,
    ///     `ps_allowed` whether PS is allowed,
    ///     and `rate` the SBR sample rate.
    ///     `#[allow(clippy::too_many_arguments)]` keeps Clippy quiet about the standard's seven parameters;
    ///     the `pub(super)` visibility lets `apply` in `dec.rs` call it.
    /// Why:
    ///     The decode pipeline hands the element's SBR payload to this one entry point once per frame;
    ///     it validates the payload and turns SBR off on any error so a corrupt payload cannot make
    ///     later stages use half-updated state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decodeExtension(payload: Uint8Array, bits: number, crc: boolean, idAac: number,
    ///   nts: number, psAllowed: boolean, rate: number): boolean
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub(super) fn decode_extension(
        &mut self,
        payload: &[u8],
        bits: usize,
        crc: bool,
        id_aac: u8,
        nts: usize,
        ps_allowed: bool,
        rate: u32,
    ) -> bool {
        // What:     On the first payload the element has no SBR rate yet (`sample_rate == 0`), so
        //           it stores the caller's `rate`; the `if` runs once per element.
        // Why:      Band tables need the rate, and the payload supplies it through the caller's
        //           stream configuration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.sampleRate === 0) self.sampleRate = rate;
        // ```
        if self.sample_rate == 0 {
            self.sample_rate = rate;
        }
        // What:     `r` is a fresh `BitReader` over the borrowed payload bytes;
        //           `self.reset = false` clears the reset flag for this payload;
        //           `header` starts false and receives the header-present flag.
        // Why:      Each payload is read from its own first bit, and reset is recomputed by
        //           `read_header` only when a header arrives.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let r = new BitReader(payload);
        // self.reset = false;
        // let header = false;
        // ```
        let mut r = BitReader::new(payload);
        self.reset = false;
        let mut header = false;
        // What:     `res` is the result of `read_extension_body(&mut r, crc, id_aac, nts, ps_allowed,
        //           &mut header)`: the named method replaces the immediately invoked closure and
        //           borrows the reader and header flag mutably.
        // Why:      The method's `Result<bool>` lets `decode_extension` inspect both parse errors and
        //           invalid-data answers in the single `match` below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let res: boolean | Error;
        // try { res = self.readExtensionBody(r, crc, idAac, nts, psAllowed, headerBox); }
        // catch (e) { res = e; }
        // ```
        let res = self.read_extension_body(&mut r, crc, id_aac, nts, ps_allowed, &mut header);
        // What:     The `match res` has one accepting arm `Ok(true) if r.position() <= bits => return
        //           header` and a catch-all `_` that calls `self.turnoff()` and returns `false`.
        //           `r.position()` is the number of bits the reader consumed; the guard requires it not
        //           to exceed the payload's `bits`.
        // Why:      A payload that parsed as valid but claimed more bits than the fill element holds
        //           is corrupt; turning SBR off keeps the decoder safe.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (res === true && r.position() <= bits) return header;
        // self.turnoff();
        // return false;
        // ```
        match res {
            Ok(true) if r.position() <= bits => return header,
            _ => {
                self.turnoff();
                return false;
            }
        }
    }
}
