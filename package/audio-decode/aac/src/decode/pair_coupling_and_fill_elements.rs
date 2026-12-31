//! Reading CPE (channel pair),
//! CCE (coupling channel) and fill-element payloads.
//!
//! What:
//!     `decode_cpe` reads two channels that may share one window and apply M/S,
//!     prediction and intensity;
//!     `decode_cce` reads a coupling channel's target list,
//!     coupling point and per-band gains;
//!     `decode_extension_payload` inspects a fill element's 4-bit type and either stores an SBR payload,
//!     skips a dynamic-range payload,
//!     or skips an unknown payload.
//! Why:
//!     These three element kinds share the common-window and coupling state of one element,
//!     and the fill payload is how SBR bits reach the high-efficiency stage.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function decodeCpe(decoder, r, at): void; function decodeCce(decoder, r, at): void; function decodeExtensionPayload(decoder, r, cnt, prev): number;
//! ```

/// What:
///     the channel parsing types and helpers the element readers call.
/// Why:
///     the module is split by role,
///     so each sibling lists the names it uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import from ./channel.ts
/// ```
use super::channel::{
    decode_ics,
    decode_ltp,
    parse_ics_info,
};
/// What:
///     the names imported on this `use` line.
/// Why:
///     this file reads or calls them,
///     so they are imported instead of written as full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import those names from the module named on the use line
/// ```
use super::layout::{
    TYPE_CPE,
    TYPE_SCE,
};
/// What:
///     the names imported on this `use` line.
/// Why:
///     this file reads or calls them,
///     so they are imported instead of written as full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import those names from the module named on the use line
/// ```
use super::tools::{
    self,
    Coupling,
};
/// What:
///     the names imported on this `use` line.
/// Why:
///     this file reads or calls them,
///     so they are imported instead of written as full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import those names from the module named on the use line
/// ```
use super::{
    EXT_DYNAMIC_RANGE,
    EXT_SBR_DATA,
    EXT_SBR_DATA_CRC,
};
/// What:
///     the names imported on this `use` line.
/// Why:
///     this file reads or calls them,
///     so they are imported instead of written as full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import those names from the module named on the use line
/// ```
use crate::bits::BitReader;
/// What:
///     the names imported on this `use` line.
/// Why:
///     this file reads or calls them,
///     so they are imported instead of written as full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import those names from the module named on the use line
/// ```
use crate::config::aot;
/// What:
///     the names imported on this `use` line.
/// Why:
///     this file reads or calls them,
///     so they are imported instead of written as full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import those names from the module named on the use line
/// ```
use crate::tables::SCALEFACTOR_BOOK;
/// What:
///     the names imported on this `use` line.
/// Why:
///     this file reads or calls them,
///     so they are imported instead of written as full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import those names from the module named on the use line
/// ```
use crate::{
    Error,
    Result,
};

/// What:
///     the methods grouped on the type named on this `impl` line.
/// Why:
///     grouping methods on one type keeps its state and its operations together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class C { /* methods */ }
/// ```
impl super::Decoder {
    /// What:
    ///     a function of this module.
    /// Why:
    ///     another function here calls it for its step of decoding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function name(...) { /* ... */ }
    /// ```
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn decode_cpe(
        &mut self,
        r: &mut BitReader,
        at: (usize, usize),
    ) -> Result<()> {
        let sx = self.syntax;
        let rng = &mut self.rng;
        // Cannot fail: `at` comes from `get_che`, which returns only allocated slots (`instance`).
        // Cannot fail: `at` comes from `get_che`, which returns only allocated slots (`instance`).
        let el = self.elements[at.0][at.1].as_mut().unwrap();
        let common_window = sx.eld() || r.read_bool()?;
        el.common_window = common_window;
        el.ms_present = 0;
        if common_window {
            parse_ics_info(r, &sx, &mut el.ch[0].ics)?;
            let kbd1 = el.ch[1].ics.info.window_shape_kbd;
            // Channel 1 takes channel 0's ICS, its grouping copied into the
            // Vec channel 1 already owns (a plain clone allocated a new one
            // and freed the old every CPE frame).
            let g0 = std::mem::take(&mut el.ch[0].ics.info.window_group_length);
            let mut g1 = std::mem::take(&mut el.ch[1].ics.info.window_group_length);
            g1.clone_from(&g0);
            el.ch[1].ics = el.ch[0].ics.clone();
            el.ch[0].ics.info.window_group_length = g0;
            el.ch[1].ics.info.window_group_length = g1;
            el.ch[1].ics.prev_kbd = kbd1;
            if el.ch[1].ics.predictor_present && sx.aot != aot::AAC_MAIN {
                el.ch[1].ics.ltp.present = r.read_bool()?;
                if el.ch[1].ics.ltp.present {
                    let m = el.ch[1].ics.info.max_sfb as usize;
                    decode_ltp(r, &mut el.ch[1].ics.ltp, m)?;
                }
            }
            let msp = r.read_u8(2)?;
            if msp == 3 {
                return Err(Error::invalid("aac: ms_mask_present = 3 is reserved"));
            }
            el.ms_present = msp;
            let info = &el.ch[0].ics.info;
            let n = info.num_window_groups * info.max_sfb as usize;
            for mask in el.ms_mask.iter_mut().take(n) {
                *mask = match msp {
                    1 => r.read_bool()?,
                    2 => true,
                    _ => false,
                };
            }
        }
        {
            let [c0, c1] = &mut el.ch;
            decode_ics(r, &sx, &mut c0.ics, &mut c0.data, common_window, rng)?;
            decode_ics(r, &sx, &mut c1.ics, &mut c1.data, common_window, rng)?;
        }
        if common_window && el.ms_present != 0 {
            let [c0, c1] = &mut el.ch;
            tools::apply_ms(&c0.ics, &el.ms_mask, &mut c0.data, &mut c1.data);
        }
        if sx.aot == aot::AAC_MAIN {
            for c in &mut el.ch {
                let (ics, data, pred, init) = (&c.ics, &mut c.data, &mut c.pred, &mut c.pred_init);
                tools::apply_prediction(ics, sx.sf_index, &mut data.coeffs, pred, init);
            }
        }
        let [c0, c1] = &mut el.ch;
        tools::apply_is(
            &c1.ics,
            el.ms_present != 0,
            &el.ms_mask,
            &c0.data,
            &mut c1.data,
        );
        return Ok(());
    }

    /// What:
    ///     a function of this module.
    /// Why:
    ///     another function here calls it for its step of decoding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function name(...) { /* ... */ }
    /// ```
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn decode_cce(
        &mut self,
        r: &mut BitReader,
        at: (usize, usize),
    ) -> Result<()> {
        let sx = self.syntax;
        let rng = &mut self.rng;
        // Cannot fail: `at` comes from `get_che`, which returns only allocated slots (`instance`).
        // Cannot fail: `at` comes from `get_che`, which returns only allocated slots (`instance`).
        let el = self.elements[at.0][at.1].as_mut().unwrap();
        let mut point = 2 * r.read_u8(1)?;
        let num_coupled = r.read_bits(3)? as usize;
        let mut num_gain = 0usize;
        let mut targets = Vec::new();
        for _ in 0..=num_coupled {
            num_gain += 1;
            let is_cpe = r.read_bool()?;
            let id = r.read_u8(4)?;
            let ch_select = if is_cpe {
                let s = r.read_u8(2)?;
                if s == 3 {
                    num_gain += 1;
                }
                s
            } else {
                2
            };
            targets.push((if is_cpe { TYPE_CPE } else { TYPE_SCE }, id, ch_select));
        }
        point += u8::from(r.read_bool()? || (point >> 1) != 0);
        let sign = r.read_bool()?;
        let scale =
            [1.090_507_7f32, 1.189_207_1, std::f32::consts::SQRT_2, 2.0][r.read_bits(2)? as usize];
        decode_ics(r, &sx, &mut el.ch[0].ics, &mut el.ch[0].data, false, rng)?;
        let info = el.ch[0].ics.info.clone();
        let max_sfb = info.max_sfb as usize;
        let mut gains = vec![vec![0f32; 128]; num_gain];
        for (c, gc) in gains.iter_mut().enumerate() {
            let mut cge = true;
            let mut gain = 0i32;
            let mut gain_cache = 1.0f32;
            if c > 0 {
                cge = if point == tools::AFTER_IMDCT {
                    true
                } else {
                    r.read_bool()?
                };
                gain = if cge {
                    i32::from(SCALEFACTOR_BOOK.decode(r)?) - 60
                } else {
                    0
                };
                gain_cache = scale.powf(-(gain as f32));
            }
            if point == tools::AFTER_IMDCT {
                gc[0] = gain_cache;
            } else {
                for g in 0..info.num_window_groups {
                    for sfb in 0..max_sfb {
                        let idx = g * max_sfb + sfb;
                        if el.ch[0].data.band_type[idx] != 0 {
                            if !cge {
                                let mut t = i32::from(SCALEFACTOR_BOOK.decode(r)?) - 60;
                                if t != 0 {
                                    let mut s = 1.0f32;
                                    gain += t;
                                    t = gain;
                                    if sign {
                                        s -= 2.0 * (t & 1) as f32;
                                        t >>= 1;
                                    }
                                    gain_cache = scale.powf(-(t as f32)) * s;
                                }
                            }
                            gc[idx] = gain_cache;
                        }
                    }
                }
            }
        }
        el.coup = Coupling {
            point,
            targets,
            gains,
        };
        return Ok(());
    }

    /// `extension_payload` inside a fill element.
    /// Returns bytes consumed.
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn decode_extension_payload(
        &mut self,
        r: &mut BitReader,
        cnt: usize,
        prev: Option<((usize, usize), u8)>,
    ) -> Result<usize> {
        let ext = r.read_bits(4)?;
        match ext {
            EXT_SBR_DATA | EXT_SBR_DATA_CRC => {
                self.saw_sbr = true;
                let Some((at, _)) = prev else {
                    r.skip(8 * cnt - 4)?;
                    return Ok(cnt);
                };
                if self.sbr_state == Some(false) {
                    r.skip(8 * cnt - 4)?;
                    return Ok(cnt);
                }
                if self.sbr_state.is_none() {
                    if self.locked {
                        // Implicit SBR first seen after the first frame: ignored.
                        r.skip(8 * cnt - 4)?;
                        return Ok(cnt);
                    }
                    self.sbr_state = Some(true);
                    if self.ps_state.is_none()
                        && self.oc.channels() == 1
                        && self.cfg.object_type == aot::AAC_LC
                    {
                        self.ps_state = Some(true);
                        let map = self.oc.map.clone();
                        self.output_configure(map);
                    }
                }
                // Hand the raw payload to the SBR stage.
                let bits = 8 * cnt - 4;
                let mut payload = Vec::with_capacity(cnt);
                let mut left = bits;
                while left >= 8 {
                    payload.push(r.read_u8(8)?);
                    left -= 8;
                }
                if left > 0 {
                    // `left` < 8 here, so the shifted value fills one byte exactly.
                    payload.push(r.read_u8(u32::try_from(left).unwrap_or(7))? << (8 - left));
                }
                let el = self.el(at);
                el.sbr_payload = Some((payload, bits, ext == EXT_SBR_DATA_CRC));
                return Ok(cnt);
            }
            EXT_DYNAMIC_RANGE => {
                // Parsed for its length; DRC is metadata and not applied (as
                // in the reference decoder's default configuration).
                let mut n = 1usize;
                if r.read_bool()? {
                    r.skip(8)?;
                    n += 1;
                }
                if r.read_bool()? {
                    let mut k = 0;
                    loop {
                        r.skip(7)?;
                        k += 7;
                        if k >= 64 - 7 || !r.read_bool()? {
                            break;
                        }
                    }
                    n += k / 7;
                }
                let mut bands = 1usize;
                if r.read_bool()? {
                    let incr = r.read_bits(4)? as usize;
                    r.skip(4)?;
                    n += 1;
                    bands += incr;
                    r.skip(8 * bands)?;
                    n += bands;
                }
                if r.read_bool()? {
                    r.skip(8)?;
                    n += 1;
                }
                r.skip(8 * bands)?;
                n += bands;
                return Ok(n);
            }
            _ => {
                r.skip(8 * cnt - 4)?;
                return Ok(cnt);
            }
        }
    }
}
