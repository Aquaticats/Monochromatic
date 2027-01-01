//! Reading one AAC access unit's top-level element sequence.
//!
//! What:
//!     A generic AAC access unit (`raw_data_block`) is a loop of syntax elements (SCE,
//!     CPE,
//!     CCE,
//!     LFE,
//!     DSE,
//!     PCE,
//!     FIL) ended by `ID_END`;
//!     each channel element holds 1024 spectral lines per channel,
//!     which the IMDCT turns into 2048 time samples,
//!     windowed and overlap-added to 1024 new samples per frame.
//!     `decode_ga_frame` walks that loop and routes each element;
//!     `decode_er_frame` reads the fixed error-resilient element order.
//! Why:
//!     This is where a frame is put together:
//!     which elements exist,
//!     which tags they use,
//!     which elements are marked present for synthesis,
//!     and where fill payloads such as SBR are read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function decodeGaFrame(decoder: Decoder, r: BitReader): void {
//! //   while (true) { const ty = r.read(3); if (ty === ID_END) break; routeElement(decoder, r, ty, r.read(4)); }
//! //   decoder.spectralToSample();
//! // }
//! ```

/// What:
///     the channel parser and decoder helpers a frame walk calls.
/// Why:
///     the module is split by role,
///     so each sibling lists the names it uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import from ./channel.ts
/// ```
use super::channel::decode_ics;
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
    self,
    TYPE_CPE,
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
use super::tools;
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
    ID_CCE,
    ID_CPE,
    ID_DSE,
    ID_END,
    ID_FIL,
    ID_LFE,
    ID_PCE,
    ID_SCE,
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
    pub(super) fn decode_ga_frame(
        &mut self,
        r: &mut BitReader,
    ) -> Result<()> {
        self.tags_mapped = 0;
        let mut presence = [[0u8; 16]; 4];
        let mut prev: Option<((usize, usize), u8)> = None;
        let mut audio_found = false;
        let mut pce_found = false;
        let payload_alignment = r.position();
        let sx = self.syntax;
        loop {
            let elem_type8 = r.read_u8(3)?;
            let elem_type = u32::from(elem_type8);
            if elem_type == ID_END {
                break;
            }
            let elem_id8 = r.read_u8(4)?;
            let mut elem_id = usize::from(elem_id8);
            if self.oc.channels() == 0 && elem_type != ID_PCE && self.discovery.is_none() {
                return Err(Error::invalid("aac: channel element before any layout"));
            }
            let mut at = None;
            if elem_type < ID_DSE {
                let p = &mut presence[elem_type as usize][elem_id];
                if *p > 1 {
                    return Err(Error::invalid("aac: duplicate channel element"));
                }
                *p += 1;
                at = Some(match self.get_che(elem_type8, elem_id8) {
                    Some(slot) => slot,
                    None => return Err(Error::invalid("aac: channel element is not allocated")),
                });
                // Cannot fail: `at` was set on the line above.
                self.el(at.unwrap()).present = true;
            }
            match elem_type {
                ID_SCE | ID_LFE => {
                    // Cannot fail: SCE/LFE are below ID_DSE, so `at` was set above.
                    let at_slot = at.unwrap();
                    let rng = &mut self.rng;
                    let el = self.elements[at_slot.0][at_slot.1].as_mut().unwrap();
                    let sce = &mut el.ch[0];
                    decode_ics(r, &sx, &mut sce.ics, &mut sce.data, false, rng)?;
                    if sx.aot == aot::AAC_MAIN {
                        let (ics, data, pred, init) =
                            (&sce.ics, &mut sce.data, &mut sce.pred, &mut sce.pred_init);
                        tools::apply_prediction(ics, sx.sf_index, &mut data.coeffs, pred, init);
                    }
                    audio_found = true;
                }
                ID_CPE => {
                    // Cannot fail: CPE is below ID_DSE, so `at` was set above.
                    self.decode_cpe(r, at.unwrap())?;
                    audio_found = true;
                }
                // Cannot fail: CCE is below ID_DSE, so `at` was set above.
                ID_CCE => self.decode_cce(r, at.unwrap())?,
                ID_DSE => {
                    let align = r.read_bool()?;
                    let mut count = r.read_bits(8)? as usize;
                    if count == 255 {
                        count += r.read_bits(8)? as usize;
                    }
                    if align {
                        r.byte_align();
                    }
                    r.skip(8 * count)?;
                }
                ID_PCE => {
                    let p = crate::config::Pce::parse_after_tag(r, elem_id8, payload_alignment)?;
                    if !pce_found {
                        self.output_configure(layout::pce_layout(&p));
                        self.chan_config = 0;
                        pce_found = true;
                    }
                }
                ID_FIL => {
                    if elem_id == 15 {
                        // `cnt = 15 + esc_count - 1` (ISO 14496-3 §4.4.2.7). Add
                        // first: `esc as usize - 1` underflowed for esc = 0, a
                        // panic in any build with overflow checks.
                        elem_id += r.read_bits(8)? as usize;
                        elem_id -= 1;
                    }
                    if r.bits_left() < 8 * elem_id {
                        return Err(Error::invalid("aac: fill element overruns the frame"));
                    }
                    let mut cnt = elem_id;
                    while cnt > 0 {
                        let used = self.decode_extension_payload(r, cnt, prev)?;
                        cnt = cnt.saturating_sub(used.max(1));
                    }
                }
                _ => unreachable!(),
            }
            if elem_type < ID_DSE {
                // Cannot fail: guarded by `elem_type < ID_DSE`, the same condition that set `at`.
                prev = Some((at.unwrap(), elem_type8));
            }
            if r.bits_left() < 3 {
                return Err(Error::invalid("aac: frame ends before ID_END"));
            }
        }
        if let Some(rows) = self.discovery.take() {
            if rows.is_empty() {
                self.discovery = Some(rows);
            } else {
                self.output_configure(Self::discovered_layout(rows));
            }
        }
        if self.oc.channels() == 0 {
            return Err(Error::Again);
        }
        self.spectral_to_sample();
        if audio_found {
            self.locked = true;
        }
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
    pub(super) fn decode_er_frame(
        &mut self,
        r: &mut BitReader,
    ) -> Result<()> {
        self.tags_mapped = 0;
        let cc = self.chan_config;
        let rows = match layout::default_layout(cc, false) {
            Some(layout_rows) => layout_rows,
            None => return Err(Error::unsupported("aac: unknown ER channel configuration")),
        };
        let sx = self.syntax;
        for row in rows {
            let at = match self.get_che(row.syn_ele, row.id) {
                Some(slot) => slot,
                None => return Err(Error::invalid("aac: channel element is not allocated")),
            };
            self.el(at).present = true;
            if !sx.eld() {
                r.skip(4)?;
            }
            if row.syn_ele == TYPE_CPE {
                self.decode_cpe(r, at)?;
            } else {
                let rng = &mut self.rng;
                // Cannot fail: `at` comes from `get_che`, which returns only allocated slots (`instance`).
                // Cannot fail: `at` comes from `get_che`, which returns only allocated slots (`instance`).
                let el = self.elements[at.0][at.1].as_mut().unwrap();
                let sce = &mut el.ch[0];
                decode_ics(r, &sx, &mut sce.ics, &mut sce.data, false, rng)?;
            }
        }
        // An ELD frame with low-delay SBR carries the LD-SBR payload after the
        // channel elements. It is not reconstructed (it needs the complex
        // low-delay filterbank); the core is output at the core rate.
        self.spectral_to_sample();
        self.locked = true;
        return Ok(());
    }
}
