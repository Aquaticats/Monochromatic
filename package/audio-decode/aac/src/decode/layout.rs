//! Output channel configuration:
//! which channel element feeds which output channel,
//! in which order.
//!
//! AAC carries channels as *elements* (SCE/CPE/LFE,
//! plus CCE coupling) named by a 4-bit tag.
//! The program — a `channelConfiguration` index or a PCE — says where each element sits (front/side/back/LFE).
//! This module turns that into an ordered output list using the **same model FFmpeg's decoder uses**:
//! the elements are assigned speaker positions per height layer,
//! sorted by the position's bit in the WAVE/FFmpeg channel mask,
//! and routed to by tag (PCE streams) or by arrival order with the documented fallbacks for mis-tagged
//! streams (indexed configurations).
//! Matching that model exactly is what makes multichannel output sample-for-sample comparable with FFmpeg.

// Untrusted input: narrowing casts are lint-enforced here (H-17).
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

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
use super::layout_channel_sniffing::sniff_channel_order;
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
use crate::config::Pce;

/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub const TYPE_SCE: u8 = 0;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub const TYPE_CPE: u8 = 1;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub const TYPE_CCE: u8 = 2;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub const TYPE_LFE: u8 = 3;

/// `enum ChannelPosition` (speaker group of an element).
pub const POS_OFF: u8 = 0;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub const POS_FRONT: u8 = 1;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub const POS_SIDE: u8 = 2;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub const POS_BACK: u8 = 3;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub const POS_LFE: u8 = 4;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub const POS_CC: u8 = 5;

/// One `(syn_ele, elem_id, position)` row of a layout map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tag {
    /// What:
    ///     a field of `syn_ele`:
    ///     the struct declared above it.
    /// Why:
    ///     the struct carries it between the functions that read and write that state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// field: T;
    /// ```
    pub syn_ele: u8,
    /// What:
    ///     a field of `id`:
    ///     the struct declared above it.
    /// Why:
    ///     the struct carries it between the functions that read and write that state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// field: T;
    /// ```
    pub id: u8,
    /// What:
    ///     a field of `pos`:
    ///     the struct declared above it.
    /// Why:
    ///     the struct carries it between the functions that read and write that state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// field: T;
    /// ```
    pub pos: u8,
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
const fn t(
    syn_ele: u8,
    id: u8,
    pos: u8,
) -> Tag {
    return Tag {
        syn_ele,
        id,
        pos,
    };
}

/// Element rows per `channelConfiguration` (ISO Table 1.19 / 23003-3).
#[must_use]
pub fn default_layout(
    cc: u8,
    strict_71_wide: bool,
) -> Option<Vec<Tag>> {
    let (s, c, l) = (TYPE_SCE, TYPE_CPE, TYPE_LFE);
    let (f, b, si, lf) = (POS_FRONT, POS_BACK, POS_SIDE, POS_LFE);
    let mut v = match cc {
        1 => vec![t(s, 0, f)],
        2 => vec![t(c, 0, f)],
        3 => vec![t(s, 0, f), t(c, 0, f)],
        4 => vec![t(s, 0, f), t(c, 0, f), t(s, 1, b)],
        5 => vec![t(s, 0, f), t(c, 0, f), t(c, 1, b)],
        6 => vec![t(s, 0, f), t(c, 0, f), t(c, 1, b), t(l, 0, lf)],
        7 => vec![t(s, 0, f), t(c, 0, f), t(c, 1, f), t(c, 2, b), t(l, 0, lf)],
        11 => vec![t(s, 0, f), t(c, 0, f), t(c, 1, b), t(s, 1, b), t(l, 0, lf)],
        12 => vec![t(s, 0, f), t(c, 0, f), t(c, 1, b), t(c, 2, b), t(l, 0, lf)],
        13 => vec![
            t(s, 0, f),
            t(c, 0, f),
            t(c, 1, f),
            t(c, 2, b),
            t(c, 3, b),
            t(s, 1, b),
            t(l, 0, lf),
            t(l, 1, lf),
            t(s, 2, f),
            t(c, 4, f),
            t(c, 5, si),
            t(s, 3, si),
            t(c, 6, b),
            t(s, 4, b),
            t(s, 5, f),
            t(c, 7, f),
        ],
        14 => vec![t(s, 0, f), t(c, 0, f), t(c, 1, b), t(l, 0, lf), t(c, 2, f)],
        _ => return None,
    };
    // ISO says configuration 7 is 7.1(wide) (a second FRONT pair); in practice
    // encoders use it for 7.1 with side/back surrounds, and FFmpeg decodes it
    // that way unless asked to be strict. Follow it, so outputs line up.
    if cc == 7 && !strict_71_wide {
        v[2].pos = b;
    }
    return Some(v);
}

/// The rows a PCE describes,
/// in bitstream order (front,
/// side,
/// back,
/// LFE,
/// CC),
/// rearranged by height layer when the comment carries the 0xAC height extension.
#[must_use]
pub fn pce_layout(p: &Pce) -> Vec<Tag> {
    let mut rows = Vec::new();
    for e in &p.front {
        rows.push(t(
            if e.is_cpe { TYPE_CPE } else { TYPE_SCE },
            e.tag,
            POS_FRONT,
        ));
    }
    for e in &p.side {
        rows.push(t(
            if e.is_cpe { TYPE_CPE } else { TYPE_SCE },
            e.tag,
            POS_SIDE,
        ));
    }
    for e in &p.back {
        rows.push(t(
            if e.is_cpe { TYPE_CPE } else { TYPE_SCE },
            e.tag,
            POS_BACK,
        ));
    }
    for &tag in &p.lfe {
        rows.push(t(TYPE_LFE, tag, POS_LFE));
    }
    for &(_, tag) in &p.cc {
        rows.push(t(TYPE_CCE, tag, POS_CC));
    }
    let (nf, ns, nb) = (p.front.len(), p.side.len(), p.back.len());
    if let Some(heights) = height_extension(&p.comment, nf + ns + nb) {
        let positional = &rows[..nf + ns + nb];
        let rest = rows[nf + ns + nb..].to_vec();
        let mut out = Vec::new();
        for layer in 0..3u8 {
            for (i, r) in positional.iter().enumerate() {
                if heights[i] == layer {
                    out.push(*r);
                }
            }
            if layer == 0 {
                out.extend_from_slice(&rest);
            }
        }
        return out;
    }
    return rows;
}

/// The PCE height extension carried in the comment field (ISO 14496-3,
/// PCE `height_extension_element`):
/// sync byte 0xAC,
/// 2 bits of height per front/side/back element (0 normal,
/// 1 top,
/// 2 bottom),
/// byte alignment,
/// then a CRC-8 (x^8+x^2+x+1,
/// init 0xFF) over the sync byte and the height bytes.
/// The heights are honoured only when the CRC verifies — a comment that merely
/// starts with 0xAC must not move speakers.
fn height_extension(
    c: &[u8],
    n: usize,
) -> Option<Vec<u8>> {
    let hbytes = (2 * n).div_ceil(8);
    if n == 0 || c.len() < 2 + hbytes || c[0] != 0xAC {
        return None;
    }
    let mut crc = 0xFFu8;
    for &b in &c[..=hbytes] {
        crc ^= b;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 {
                (crc << 1) ^ 0x07
            } else {
                crc << 1
            };
        }
    }
    if crc != c[1 + hbytes] {
        return None;
    }
    let mut heights = Vec::with_capacity(n);
    for i in 0..n {
        let byte = c[1 + i / 4];
        let h = (byte >> (6 - 2 * (i % 4))) & 3;
        if h > 2 {
            return None;
        }
        heights.push(h);
    }
    return Some(heights);
}

// AVChannel numbers (bit index in the channel mask).
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const FL: i16 = 0;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const FR: i16 = 1;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const FC: i16 = 2;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const LFE: i16 = 3;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const BL: i16 = 4;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const BR: i16 = 5;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const FLC: i16 = 6;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const FRC: i16 = 7;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const BC: i16 = 8;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const SL: i16 = 9;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const SR: i16 = 10;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const TC: i16 = 11;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const TFL: i16 = 12;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const TFC: i16 = 13;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const TFR: i16 = 14;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const TBL: i16 = 15;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const TBC: i16 = 16;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const TBR: i16 = 17;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const LFE2: i16 = 35;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const TSL: i16 = 36;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const TSR: i16 = 37;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const BFC: i16 = 38;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const BFL: i16 = 39;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const BFR: i16 = 40;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const NONE: i16 = -1;
/// What:
///     a named constant of this module.
/// Why:
///     it names a value the AAC syntax or tables use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = value;
/// ```
pub(super) const UNUSED: i16 = 0x400;

/// The resolved output configuration.
#[derive(Debug, Clone, Default)]
pub struct OutputConfig {
    /// The layout rows after sniffing (output order for the positional rows).
    pub map: Vec<Tag>,
    /// Output channels:
    /// (element type,
    /// element INSTANCE index,
    /// sub-channel).
    pub outputs: Vec<(u8, u8, u8)>,
    /// `tag_che_map`:
    /// (type,
    /// tag) -> instance index.
    pub tag_to_instance: [[Option<u8>; 16]; 4],
    /// Instances allocated per type (`che[type][iid]`).
    pub allocated: [[bool; 16]; 4],
    /// Channel mask of the sniffed layout (0 when the order is the PCE's own).
    pub mask: u64,
}

/// What:
///     the methods grouped on the type named on this `impl` line.
/// Why:
///     grouping methods on one type keeps its state and its operations together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class C { /* methods */ }
/// ```
impl OutputConfig {
    /// `ff_aac_output_configure`:
    /// allocate elements and fix the output order.
    /// `ps` = an SCE carries Parametric Stereo (two outputs per mono element).
    #[must_use]
    pub fn configure(
        mut map: Vec<Tag>,
        ps: bool,
    ) -> Self {
        let mut oc = Self::default();
        let mut id_map = [[0u8; 16]; 4];
        let mut counts = [0u8; 4];
        for r in &map {
            let ty = (r.syn_ele & 3) as usize;
            id_map[ty][(r.id & 15) as usize] = counts[ty];
            counts[ty] = counts[ty].saturating_add(1);
        }
        oc.mask = sniff_channel_order(&mut map);
        for r in &map {
            let ty = (r.syn_ele & 3) as usize;
            let iid = id_map[ty][(r.id & 15) as usize] & 15;
            if r.pos != POS_OFF {
                oc.allocated[ty][iid as usize] = true;
                if r.syn_ele != TYPE_CCE {
                    oc.outputs.push((r.syn_ele, iid, 0));
                    if r.syn_ele == TYPE_CPE || (r.syn_ele == TYPE_SCE && ps) {
                        oc.outputs.push((r.syn_ele, iid, 1));
                    }
                }
            }
            oc.tag_to_instance[ty][(r.id & 15) as usize] = Some(iid);
        }
        oc.map = map;
        return oc;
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
    #[must_use]
    pub fn channels(&self) -> usize {
        return self.outputs.len();
    }
}

/// What:
///     Unit tests for the channel layout tables and output configuration in this file.
/// Why:
///     The rule `rust/tests-in-sidecars` keeps test code out of the shipped layout module.
#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
