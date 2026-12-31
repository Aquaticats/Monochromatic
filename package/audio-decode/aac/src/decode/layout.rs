//! Output channel configuration:
//! which channel element feeds which output channel,
//! and in which order.
//!
//! What:
//!     AAC carries channels as elements (SCE single channel,
//!     CPE channel pair,
//!     LFE low-frequency channel,
//!     and CCE coupling channel),
//!     each named by a 4-bit tag in the frame.
//!     A program (a numbered `channelConfiguration`,
//!     or a program configuration element called a PCE) says where each element sits:
//!     front,
//!     side,
//!     back,
//!     LFE or coupling.
//!     `default_layout` gives the element rows for the numbered configurations,
//!     and `pce_layout` gives the rows a PCE describes.
//!     `OutputConfig::configure` turns either row list into the ordered output channel list the player reads:
//!     the rows are assigned speaker positions per height layer,
//!     sorted by the position's bit in the WAVE/FFmpeg channel mask,
//!     and each output channel names the element type,
//!     element instance and sub-channel to take.
//! Why:
//!     A stereo song expects left then right,
//!     and a 5.1 film expects FL FR FC LFE BL BR.
//!     Using FFmpeg's model for the speaker assignment and sort makes multichannel output
//!     comparable with FFmpeg sample for sample and puts each channel on the speaker the encoder meant.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function defaultLayout(cc: number, strict71Wide: boolean): Tag[] | undefined;
//! // function pceLayout(pce: Pce): Tag[];
//! // const oc = OutputConfig.configure(map, false);
//! // oc.outputs.forEach(([type, instance, sub], i) => speaker[i].play(element(type, instance).ch[sub]));
//! // ```

// Untrusted input: narrowing casts are lint-enforced here (H-17).
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

/// What:
///     `sniff_channel_order` is the step that gives each layout row a speaker-mask bit
///     and rewrites the rows into FFmpeg's output order.
/// Why:
///     `OutputConfig::configure` calls it on every layout map so a 5.1 or 22.2 program
///     leaves this file already ordered by speaker position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { sniff_channel_order } from './layout_channel_sniffing.ts';
/// ```
use super::layout_channel_sniffing::sniff_channel_order;
/// What:
///     `Pce` is a parsed program configuration element:
///     its front,
///     side,
///     back,
///     LFE and coupling element lists plus the comment bytes
///     that may carry a height extension.
/// Why:
///     `pce_layout` reads those lists to make the same `Tag` rows a numbered configuration uses.
///     Its sibling is the numbered `channelConfiguration` table in `default_layout`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Pce } from '../config.ts';
/// ```
use crate::config::Pce;

/// What:
///     `TYPE_SCE` is the 2-bit syntax element type of a single-channel element,
///     one audio channel in one element (0).
///     Its siblings are `TYPE_CPE` (1,
///     a stereo channel pair),
///     `TYPE_CCE` (2,
///     a coupling channel) and `TYPE_LFE` (3,
///     a low-frequency channel).
/// Why:
///     Every `Tag` row and every element table index needs one of these four type numbers;
///     naming them stops magic 0..3 from appearing at each use.
///     `u8` is enough for four values and matches the wire field;
///     its wider siblings `u16`/`u32`/`usize` would need casts when the table is indexed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const TYPE_SCE = 0;
/// ```
pub const TYPE_SCE: u8 = 0;
/// The 2-bit syntax element type of a channel pair (1).
pub const TYPE_CPE: u8 = 1;
/// The 2-bit syntax element type of a coupling channel (2).
pub const TYPE_CCE: u8 = 2;
/// The 2-bit syntax element type of a low-frequency effects channel (3).
pub const TYPE_LFE: u8 = 3;

/// What:
///     `POS_OFF` is the speaker-group code meaning an element has no audible speaker position (0).
///     Its siblings are `POS_FRONT` (1),
///     `POS_SIDE` (2),
///     `POS_BACK` (3),
///     `POS_LFE` (4) and `POS_CC` (5,
///     coupling channel).
/// Why:
///     The layout map stores a speaker group for every element;
///     `POS_OFF` marks a row that contributes no output channel,
///     such as a coupling element.
///     `u8` matches the four-bit size of the group code in the layout table;
///     wider siblings would cost a cast when indexing the four-entry group table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const POS_OFF = 0;
/// ```
pub const POS_OFF: u8 = 0;
/// Speaker group code for a front speaker (1).
pub const POS_FRONT: u8 = 1;
/// Speaker group code for a side speaker (2).
pub const POS_SIDE: u8 = 2;
/// Speaker group code for a back speaker (3).
pub const POS_BACK: u8 = 3;
/// Speaker group code for a low-frequency speaker (4).
pub const POS_LFE: u8 = 4;
/// Speaker group code for a coupling channel,
/// which is not a loudspeaker (5).
pub const POS_CC: u8 = 5;

/// What:
///     `Tag` is one row of a layout map:
///     `syn_ele` is the element type (SCE,
///     CPE,
///     CCE or LFE),
///     `id` is the element tag from the bitstream and `pos` is the speaker group (`POS_*`) the element belongs to.
///     `#[derive(Debug, Clone, Copy, PartialEq, Eq)]` generates printing,
///     copying,
///     equality and comparison so a row can be duplicated and compared in tests and tables.
/// Why:
///     Setup,
///     routing and layout all pass these rows around:
///     a stream describes its elements as tags,
///     and the output configuration keeps them after sorting.
///     `Copy` means a row can be passed without moving the list it came from,
///     and the four `u8` fields keep a row small.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Tag = { syn_ele: number; id: number; pos: number };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tag {
    /// What:
    ///     `syn_ele: u8` is the syntax element type:
    ///     SCE,
    ///     CPE,
    ///     CCE or LFE.
    ///     Its siblings `u16`,
    ///     `u32` and `usize` are wider than the two wire bits;
    ///     `i8` would be signed for a non-negative type code.
    /// Why:
    ///     Routing looks up the element table row with this type;
    ///     `OutputConfig::configure` also uses it to allocate one table row per type.
    pub syn_ele: u8,
    /// What:
    ///     `id: u8` is the 4-bit element tag from the bitstream,
    ///     shared between the frame's element header and `tag_to_instance` (0 to 15).
    /// Why:
    ///     Two elements of the same type need their tag to find their own state;
    ///     `u16`/`u32`/`usize` would not fit the four bits more cheaply.
    pub id: u8,
    /// What:
    ///     `pos: u8` is the speaker-group code (`POS_FRONT`,
    ///     `POS_SIDE`,
    ///     `POS_BACK`,
    ///     `POS_LFE`,
    ///     `POS_CC` or `POS_OFF`) saying where this element's sound belongs.
    /// Why:
    ///     The channel sniffing step assigns speaker bits from this group,
    ///     and `POS_OFF` rows are skipped as outputs.
    pub pos: u8,
}

/// What:
///     `t` is a tiny constructor that builds a `Tag` row from `syn_ele`,
///     `id` and `pos` in one expression.
/// Why:
///     `default_layout` and `pce_layout` write many rows by hand;
///     a three-letter constructor keeps those tables and loops readable instead of repeating
///     `Tag { ... }` braces on every entry.
///     `const fn` lets the compiler evaluate it inside constant tables and it costs nothing at run time.
///     It returns `Tag` by value;
///     the sibling `&Tag` borrow would force the caller to keep a temporary alive,
///     and `Box<Tag>` would need a heap allocation for a 3-byte row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // function t(syn_ele: number, id: number, pos: number): Tag { return { syn_ele, id, pos }; }
/// ```
const fn t(
    syn_ele: u8,
    id: u8,
    pos: u8,
) -> Tag {
    // What: `return Tag { syn_ele, id, pos };` constructs the three-field struct
    // using field shorthand (each field name matched by the local variable of the same name).
    // Why: The caller gets one row value without allocating or storing a reference.
    // In TS you'd write (pseudocode):
    // ```ts
    // return { syn_ele, id, pos };
    // ```
    return Tag {
        syn_ele,
        id,
        pos,
    };
}

/// What:
///     `default_layout(cc, strict_71_wide)` returns the element rows for one numbered
///     AAC `channelConfiguration` (`cc`,
///     1 to 7 or 11 to 14),
///     or `None` for any other number.
///     Each row names the element type,
///     its tag and the speaker group:
///     for example configuration 6 (5.1) gives an SCE at front centre,
///     a CPE at front,
///     a CPE at back and an LFE.
///     `strict_71_wide` keeps ISO's 7.1(wide) meaning for configuration 7 when true;
///     when false (the decoder's normal choice) the second front pair is placed in the back group,
///     matching FFmpeg's default reading.
/// Why:
///     A stream with `channelConfiguration` 1..7 or 11..14 carries no element map in the frame;
///     the table from ISO/IEC 14496-3 Table 1.19 (and ISO/IEC 23003-3 for the later ones)
///     is all the decoder has to know which element belongs to which speaker group.
///     `Option<Vec<Tag>>` says "unknown configuration" with `None`:
///     its sibling `Result<Vec<Tag>, Error>` would make an unsupported number an error object,
///     while this table reports a plain absence the caller turns into its own error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // function defaultLayout(cc: number, strict71Wide: boolean): Tag[] | undefined {
/// //   const s = TYPE_SCE, c = TYPE_CPE, l = TYPE_LFE, f = POS_FRONT, b = POS_BACK, si = POS_SIDE, lf = POS_LFE;
/// //   const table: Record<number, Tag[]> = { 1: [t(s,0,f)], 2: [t(c,0,f)], /* 3..14 */ };
/// //   const v = table[cc]; if (!v) return undefined;
/// //   if (cc === 7 && !strict71Wide) v[2].pos = b;
/// //   return v;
/// // }
/// ```
#[must_use]
pub fn default_layout(
    cc: u8,
    strict_71_wide: bool,
) -> Option<Vec<Tag>> {
    // What: `(s, c, l)` aliases the three element types and `(f, b, si, lf)` aliases the four groups
    // used in the table below, so each row reads as `t(c, 0, f)` instead of four long constant names.
    // Why: The rows repeat these short names dozens of times and the aliases keep the table compact.
    // In TS you'd write (pseudocode):
    // ```ts
    // const [s, c, l] = [TYPE_SCE, TYPE_CPE, TYPE_LFE];
    // const [f, b, si, lf] = [POS_FRONT, POS_BACK, POS_SIDE, POS_LFE];
    // ```
    let (s, c, l) = (TYPE_SCE, TYPE_CPE, TYPE_LFE);
    let (f, b, si, lf) = (POS_FRONT, POS_BACK, POS_SIDE, POS_LFE);
    // What: `let mut v = match cc { ... }` chooses the row list for the configuration number.
    // `1` is one front SCE (one channel),
    // `2` one front CPE (two channels),
    // `3` front SCE plus front CPE (three channels),
    // `4` adds a back SCE (four channels),
    // `5` adds a back CPE (five channels),
    // `6` adds an LFE (six channels, 5.1),
    // `7` has a front SCE, two front CPEs, a back CPE and LFE (eight channels, ISO 7.1 wide),
    // `11` has a front SCE, front and back CPEs, a back SCE and LFE (seven channels),
    // `12` has a front SCE, front CPE, two back CPEs and LFE (eight channels),
    // `13` has 16 rows covering the 22.2 layout,
    // `14` has a front SCE, front CPE, back CPE, LFE and a second front CPE (eight channels).
    // Why: These are the numbered configurations ISO defines; `mut` is needed only because
    // the configuration 7 adjustment below changes one row's position.
    // In TS you'd write (pseudocode):
    // ```ts
    // let v: Tag[];
    // switch (cc) { case 1: v = [t(s,0,f)]; break; /* ... */ default: return undefined; }
    // ```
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
        // What: `_ => return None` is the wildcard arm that returns `None` for an unknown configuration.
        // Why: The caller reports an unsupported channel configuration to the player.
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return undefined;
        // ```
        _ => return None,
    };
    // What: `if cc == 7 && !strict_71_wide` changes the second front CPE (row index 2)
    // to the back group when the caller uses FFmpeg's default 7.1 reading.
    // Why: ISO calls configuration 7 7.1(wide) with a second pair up front,
    // while encoder files in the wild use that pair for side/back surrounds;
    // FFmpeg decodes it that way unless asked for strict ISO, and this decoder follows it.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cc === 7 && !strict71Wide) v[2].pos = b;
    // ```
    if cc == 7 && !strict_71_wide {
        // What: `v[2].pos = b` overwrites the third row's speaker group with `POS_BACK`.
        // Why: That moves its channels into the back layer for speaker assignment,
        // matching FFmpeg's channel order for ordinary 7.1 files.
        v[2].pos = b;
    }
    // What: `return Some(v);` wraps the finished row list in `Some`, the present variant of `Option`.
    // Why: The caller knows the configuration was found and receives the rows by move.
    // In TS you'd write (pseudocode):
    // ```ts
    // return v;
    // ```
    return Some(v);
}

/// What:
///     `pce_layout` converts a parsed program configuration element into layout rows.
///     It first emits the front,
///     side,
///     back,
///     LFE and coupling lists in bitstream order,
///     then,
///     if the PCE comment carries a valid height extension,
///     regroups the positional (front,
///     side,
///     back) rows by height layer 0 then 1 then 2.
///     The LFE and coupling rows stay after layer 0,
///     before the top and bottom layers.
/// Why:
///     A PCE describes a custom speaker layout such as 22.2 in a stream with channel configuration 0;
///     `OutputConfig::configure` needs the same `Tag` row list the numbered configurations produce.
///     The height extension is where ISO 14496-3 puts top and bottom speakers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // function pceLayout(p: Pce): Tag[] {
/// //   const rows: Tag[] = [];
/// //   for (const e of p.front) rows.push(t(e.is_cpe ? TYPE_CPE : TYPE_SCE, e.tag, POS_FRONT));
/// //   /* side, back, lfe, cc similarly */
/// //   const positional = rows.slice(0, nf + ns + nb);
/// //   const heights = heightExtension(p.comment, nf + ns + nb);
/// //   if (heights) { /* emit by height layer with rest after layer 0 */ }
/// //   return rows;
/// // }
/// ```
#[must_use]
pub fn pce_layout(p: &Pce) -> Vec<Tag> {
    // What: `rows` is the growable list of layout rows built in PCE bitstream order.
    // Why: Each PCE list appends its elements in the order the bitstream carries them.
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows: Tag[] = [];
    // ```
    let mut rows = Vec::new();
    // What: `for e in &p.front` walks the PCE's front elements by reference.
    // Why: Each front element becomes a row with `POS_FRONT`;
    // `e.is_cpe` selects a two-channel CPE row or a one-channel SCE row.
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const e of p.front) { ... }
    // ```
    for e in &p.front {
        // What: `rows.push(t(...))` appends a row built by the helper;
        // `if e.is_cpe { TYPE_CPE } else { TYPE_SCE }` is an if-expression choosing the element type.
        // Why: A PCE front element is either a pair or a single channel, with its own tag.
        // In TS you'd write (pseudocode):
        // ```ts
        // rows.push(t(e.is_cpe ? TYPE_CPE : TYPE_SCE, e.tag, POS_FRONT));
        // ```
        rows.push(t(
            if e.is_cpe { TYPE_CPE } else { TYPE_SCE },
            e.tag,
            POS_FRONT,
        ));
    }
    // What: `for e in &p.side` does the same for side elements with `POS_SIDE`.
    // Why: Side elements occupy the side height layer and need their group code.
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const e of p.side) rows.push(t(e.is_cpe ? TYPE_CPE : TYPE_SCE, e.tag, POS_SIDE));
    // ```
    for e in &p.side {
        rows.push(t(
            if e.is_cpe { TYPE_CPE } else { TYPE_SCE },
            e.tag,
            POS_SIDE,
        ));
    }
    // What: `for e in &p.back` adds the back elements with `POS_BACK`.
    // Why: Back surround channels are part of the PCE's positional list.
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const e of p.back) rows.push(t(e.is_cpe ? TYPE_CPE : TYPE_SCE, e.tag, POS_BACK));
    // ```
    for e in &p.back {
        rows.push(t(
            if e.is_cpe { TYPE_CPE } else { TYPE_SCE },
            e.tag,
            POS_BACK,
        ));
    }
    // What: `for &tag in &p.lfe` adds one LFE row per LFE tag with `POS_LFE`.
    // Why: PCE LFE entries are plain tag numbers, not the `is_cpe`/tag records used for positional lists.
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const tag of p.lfe) rows.push(t(TYPE_LFE, tag, POS_LFE));
    // ```
    for &tag in &p.lfe {
        rows.push(t(TYPE_LFE, tag, POS_LFE));
    }
    // What: `for &(_, tag) in &p.cc` adds coupling rows with `POS_CC`,
    // discarding the `is_ind_sw` boolean because layout rows only need the type and tag.
    // Why: Coupling channels are not loudspeakers, but their elements still need to be routed;
    // `POS_CC` tells `OutputConfig::configure` not to emit output channels for them.
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [, tag] of p.cc) rows.push(t(TYPE_CCE, tag, POS_CC));
    // ```
    for &(_, tag) in &p.cc {
        rows.push(t(TYPE_CCE, tag, POS_CC));
    }
    // What: `(nf, ns, nb)` counts the front, side and back elements;
    // their sum is how many positional elements the height extension covers.
    // Why: The height extension assigns two bits per front/side/back element in PCE order
    // and does not cover LFE or coupling rows.
    // In TS you'd write (pseudocode):
    // ```ts
    // const [nf, ns, nb] = [p.front.length, p.side.length, p.back.length];
    // ```
    let (nf, ns, nb) = (p.front.len(), p.side.len(), p.back.len());
    // What: `if let Some(heights) = height_extension(&p.comment, nf + ns + nb)`
    // tries to decode a height byte array from the PCE comment;
    // `Some(heights)` means the extension was present and its CRC verified.
    // Why: Without a valid extension the PCE order stays as the bitstream wrote it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const heights = heightExtension(p.comment, nf + ns + nb);
    // if (heights) { ... }
    // ```
    if let Some(heights) = height_extension(&p.comment, nf + ns + nb) {
        // What: `positional` borrows the front/side/back part of `rows`,
        // and `rest` copies the remaining LFE and coupling rows into a new `Vec` so `rows`
        // can be rebuilt in layer order without holding two borrows of the same list.
        // Why: The extension only knows positional elements; LFE and coupling stay in place after layer 0.
        // Gotcha: `.to_vec()` clones the remaining `Tag` rows because `rows` will be rebuilt;
        // it is a small list and only runs when a height extension exists.
        // In TS you'd write (pseudocode):
        // ```ts
        // const positional = rows.slice(0, nf + ns + nb);
        // const rest = rows.slice(nf + ns + nb);
        // ```
        let positional = &rows[..nf + ns + nb];
        let rest = rows[nf + ns + nb..].to_vec();
        // What: `out` is the new row list in height-layer order.
        // Why: It replaces `rows` for the return below.
        let mut out = Vec::new();
        // What: `for layer in 0..3u8` loops over the three height layers:
        // 0 normal, 1 top, 2 bottom.
        // Why: The extension encodes each positional element's height as 0, 1 or 2.
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let layer = 0; layer < 3; layer++) { ... }
        // ```
        for layer in 0..3u8 {
            // What: `for (i, r) in positional.iter().enumerate()` walks each positional row
            // with its index so its height (`heights[i]`) can be looked up.
            // Why: Rows are emitted in their original order within each layer,
            // which keeps left/right pairs and tags stable.
            // In TS you'd write (pseudocode):
            // ```ts
            // positional.forEach((r, i) => { if (heights[i] === layer) out.push(r); });
            // ```
            for (i, r) in positional.iter().enumerate() {
                // What: `if heights[i] == layer` keeps only rows belonging to this layer;
                // `out.push(*r)` copies the row's three bytes into `out`.
                // Why: This is the grouping that puts normal speakers before top before bottom.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (heights[i] === layer) out.push(r);
                // ```
                if heights[i] == layer {
                    out.push(*r);
                }
            }
            // What: `if layer == 0 { out.extend_from_slice(&rest); }` inserts the LFE and coupling
            // rows directly after normal-layer positional rows, before top and bottom rows.
            // Why: The height extension's bitstream order places non-positional rows with the normal layer.
            // In TS you'd write (pseudocode):
            // ```ts
            // if (layer === 0) out.push(...rest);
            // ```
            if layer == 0 {
                out.extend_from_slice(&rest);
            }
        }
        // What: `return out;` hands the regrouped rows back and leaves the function early.
        // Why: The extension path has finished; the unextended `rows` below is not needed.
        // In TS you'd write (pseudocode):
        // ```ts
        // return out;
        // ```
        return out;
    }
    // What: `return rows;` returns the PCE rows in bitstream order when no height extension applies.
    // Why: Most PCE streams have no height extension and this is their layout as written.
    // In TS you'd write (pseudocode):
    // ```ts
    // return rows;
    // ```
    return rows;
}

/// What:
///     `height_extension(c, n)` decodes the PCE comment field that may carry
///     2 bits of height per positional element (`n` front/side/back elements):
///     sync byte `0xAC`,
///     `ceil(2*n / 8)` packed height bytes (two bits per element,
///     most significant bits first),
///     then a CRC-8 over the sync byte and height bytes.
///     It returns `Some(heights)` with one byte per element (0 normal,
///     1 top,
///     2 bottom) only when the sync byte,
///     the CRC and every height value (not the reserved 3) are valid.
///     Otherwise it returns `None`.
/// Why:
///     A PCE comment that merely starts with `0xAC` must not move speakers to the ceiling or floor;
///     validating the CRC and reserved value keeps a text comment such as "Encoded by" harmless.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // function heightExtension(c: Uint8Array, n: number): number[] | undefined {
/// //   const hbytes = Math.ceil((2 * n) / 8);
/// //   if (n === 0 || c.length < 2 + hbytes || c[0] !== 0xAC) return undefined;
/// //   let crc = 0xFF; for (const b of c.slice(0, hbytes + 1)) for (let k = 0; k < 8; k++) crc = (crc & 0x80) ? ((crc << 1) ^ 0x07) & 0xFF : (crc << 1) & 0xFF;
/// //   if (crc !== c[1 + hbytes]) return undefined;
/// //   const heights = []; for (let i = 0; i < n; i++) { const h = (c[1 + Math.floor(i / 4)] >> (6 - 2 * (i % 4))) & 3; if (h > 2) return undefined; heights.push(h); }
/// //   return heights;
/// // }
/// ```
fn height_extension(
    c: &[u8],
    n: usize,
) -> Option<Vec<u8>> {
    // What: `hbytes` is the number of bytes needed for `n` elements at two bits each,
    // rounded up: `(2 * n).div_ceil(8)` (for four elements that is one byte).
    // Why: The comment must be long enough for sync byte, height bytes and CRC byte.
    // In TS you'd write (pseudocode):
    // ```ts
    // const hbytes = Math.ceil((2 * n) / 8);
    // ```
    let hbytes = (2 * n).div_ceil(8);
    // What: `if n == 0 || c.len() < 2 + hbytes || c[0] != 0xAC` checks the minimum shape:
    // there must be at least one positional element, enough bytes for the header,
    // and the first comment byte must be the 0xAC sync byte.
    // Why: Any comment that does not begin with the sync byte, or is too short,
    // cannot be an extension and must not move speakers.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (n === 0 || c.length < 2 + hbytes || c[0] !== 0xAC) return undefined;
    // ```
    if n == 0 || c.len() < 2 + hbytes || c[0] != 0xAC {
        // What: `return None;` reports that no valid extension is present.
        // Why: `pce_layout` then keeps the original PCE row order.
        return None;
    }
    // What: `crc` is an 8-bit accumulator for the CRC-8 with polynomial x^8+x^2+x+1
    // (the low byte 0x07) and initial value 0xFF.
    // Why: The CRC lets a valid-looking sync byte be told from an accidental comment beginning with 0xAC.
    // In TS you'd write (pseudocode):
    // ```ts
    // let crc = 0xFF;
    // ```
    let mut crc = 0xFFu8;
    // What: `for &b in &c[..=hbytes]` iterates the sync byte and all height bytes,
    // including both ends of that slice.
    // Why: The CRC covers exactly those bytes and not the CRC byte itself.
    // Gotcha: `..=hbytes` is an inclusive range; with `hbytes` = 1 it covers indices 0 and 1.
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const b of c.slice(0, hbytes + 1)) { ... }
    // ```
    for &b in &c[..=hbytes] {
        // What: `crc ^= b` mixes the next message byte into the CRC register.
        // Why: A CRC processes each byte most-significant bit first.
        // In TS you'd write (pseudocode):
        // ```ts
        // crc ^= b;
        // ```
        crc ^= b;
        // What: `for _ in 0..8` runs one shift step per bit of that byte.
        // Why: Eight rounds of the LFSR polynomial divide complete one byte.
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let bit = 0; bit < 8; bit++) { ... }
        // ```
        for _ in 0..8 {
            // What: `crc = if crc & 0x80 != 0 { (crc << 1) ^ 0x07 } else { crc << 1 }`
            // shifts the register left and, when the shifted-out top bit was set,
            // XORs the polynomial 0x07 back in.
            // Why: This is the CRC-8 polynomial division rule; `crc << 1` wraps the u8 on overflow.
            // In TS you'd write (pseudocode):
            // ```ts
            // crc = ((crc & 0x80) ? ((crc << 1) ^ 0x07) : (crc << 1)) & 0xFF;
            // ```
            crc = if crc & 0x80 != 0 {
                (crc << 1) ^ 0x07
            } else {
                crc << 1
            };
        }
    }
    // What: `if crc != c[1 + hbytes]` compares the computed CRC with the byte after
    // the height bytes.
    // Why: A mismatch means the comment is not a valid extension, for example `0xAC 0x04 0x2E`
    // fails while `0xAC 0x04 0x2F` passes.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (crc !== c[1 + hbytes]) return undefined;
    // ```
    if crc != c[1 + hbytes] {
        // What: `return None;` rejects a bad CRC.
        // Why: `pce_layout` then leaves speakers in the normal positions.
        return None;
    }
    // What: `heights` is a heap list that will hold one height code per positional element.
    // `Vec::with_capacity(n)` allocates room for `n` bytes without zero-filling them first.
    // Why: The decoder returns exactly `n` bytes, so pre-sizing avoids reallocations.
    // In TS you'd write (pseudocode):
    // ```ts
    // const heights = new Uint8Array(n);
    // ```
    let mut heights = Vec::with_capacity(n);
    // What: `for i in 0..n` reads the two-bit height code for element `i`.
    // Why: Each front/side/back element has its own two bits packed in the height bytes.
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < n; i++) { ... }
    // ```
    for i in 0..n {
        // What: `let byte = c[1 + i / 4]` picks the height byte that holds element `i`
        // (four elements per byte); `let h = (byte >> (6 - 2 * (i % 4))) & 3` extracts
        // its two bits, first element in the most significant pair.
        // Why: The extension packs heights most-significant pair first;
        // for example with `n = 4` and byte `0x04` (00000100),
        // element 2 gets `(0x04 >> 2) & 3 = 1` (top) and the others get 0.
        // Gotcha: `>>` shifts a u8 in Rust without sign extension, and `& 3` keeps the low two bits.
        // In TS you'd write (pseudocode):
        // ```ts
        // const byte = c[1 + Math.floor(i / 4)];
        // const h = (byte >> (6 - 2 * (i % 4))) & 3;
        // ```
        let byte = c[1 + i / 4];
        let h = (byte >> (6 - 2 * (i % 4))) & 3;
        // What: `if h > 2` rejects the reserved height value 3.
        // Why: Only 0 (normal), 1 (top) and 2 (bottom) are defined; 3 cannot name a layer.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (h > 2) return undefined;
        // ```
        if h > 2 {
            // What: `return None;` rejects the extension.
            // Why: A reserved height must not silently place a speaker.
            return None;
        }
        // What: `heights.push(h)` stores this element's height code.
        // Why: `pce_layout` uses it to emit rows layer by layer.
        // In TS you'd write (pseudocode):
        // ```ts
        // heights.push(h);
        // ```
        heights.push(h);
    }
    // What: `return Some(heights);` wraps the decoded heights as a present `Option`.
    // Why: The caller can now regroup the PCE rows into height layers.
    // In TS you'd write (pseudocode):
    // ```ts
    // return heights;
    // ```
    return Some(heights);
}

// AVChannel numbers (bit index in the channel mask).
/// What:
///     `FL` is the speaker index of the left front loudspeaker,
///     used as bit position 0 in the WAVE/FFmpeg channel mask (mask value 1).
///     The full family of speaker indices is kept as `i16` constants here:
///     front,
///     centre,
///     LFE and surround speakers take bits 0 to 17,
///     while the 22.2 extension speakers take bits 35 to 40 (LFE2,
///     TSL,
///     TSR,
///     BFC,
///     BFL,
///     BFR).
///     `NONE` (-1) and `UNUSED` (0x400) are the two non-speaker markers.
/// Why:
///     Speaker masks are OR-ed from these bit positions;
///     naming them after the loudspeaker keeps the assignment table readable.
///     `i16` holds -1 for `NONE` as well as bit positions up to 40 and 0x400,
///     so the siblings `u8`,
///     `u32` and `usize` would either be too narrow or lose the negative sentinel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const FL = 0;
/// ```
pub(super) const FL: i16 = 0;
/// Right front loudspeaker,
/// bit 1 (mask value 2).
pub(super) const FR: i16 = 1;
/// Front centre loudspeaker,
/// bit 2 (mask value 4).
pub(super) const FC: i16 = 2;
/// First low-frequency effects loudspeaker,
/// bit 3 (mask value 8).
pub(super) const LFE: i16 = 3;
/// Left back loudspeaker,
/// bit 4 (mask value 16).
pub(super) const BL: i16 = 4;
/// Right back loudspeaker,
/// bit 5 (mask value 32).
pub(super) const BR: i16 = 5;
/// Left front wide loudspeaker,
/// bit 6 (mask value 64).
pub(super) const FLC: i16 = 6;
/// Right front wide loudspeaker,
/// bit 7 (mask value 128).
pub(super) const FRC: i16 = 7;
/// Back centre loudspeaker,
/// bit 8 (mask value 256).
pub(super) const BC: i16 = 8;
/// Left side loudspeaker,
/// bit 9 (mask value 512).
pub(super) const SL: i16 = 9;
/// Right side loudspeaker,
/// bit 10 (mask value 1024).
pub(super) const SR: i16 = 10;
/// Top centre loudspeaker,
/// bit 11 (mask value 2048).
pub(super) const TC: i16 = 11;
/// Top front left loudspeaker,
/// bit 12 (mask value 4096).
pub(super) const TFL: i16 = 12;
/// Top front centre loudspeaker,
/// bit 13 (mask value 8192).
pub(super) const TFC: i16 = 13;
/// Top front right loudspeaker,
/// bit 14 (mask value 16384).
pub(super) const TFR: i16 = 14;
/// Top back left loudspeaker,
/// bit 15 (mask value 32768).
pub(super) const TBL: i16 = 15;
/// Top back centre loudspeaker,
/// bit 16 (mask value 65536).
pub(super) const TBC: i16 = 16;
/// Top back right loudspeaker,
/// bit 17 (mask value 131072).
pub(super) const TBR: i16 = 17;
/// Second low-frequency effects loudspeaker,
/// bit 35 (22.2 extension).
pub(super) const LFE2: i16 = 35;
/// Top side left loudspeaker,
/// bit 36 (22.2 extension).
pub(super) const TSL: i16 = 36;
/// Top side right loudspeaker,
/// bit 37 (22.2 extension).
pub(super) const TSR: i16 = 37;
/// Bottom front centre loudspeaker,
/// bit 38 (22.2 extension).
pub(super) const BFC: i16 = 38;
/// Bottom front left loudspeaker,
/// bit 39 (22.2 extension).
pub(super) const BFL: i16 = 39;
/// Bottom front right loudspeaker,
/// bit 40 (22.2 extension).
pub(super) const BFR: i16 = 40;
/// What:
///     `NONE` is the negative speaker index (-1) meaning "no speaker can fill this slot".
/// Why:
///     `CHANNEL_MAP` uses it where a layer has no such loudspeaker (top LFE rows are all `NONE`);
///     `bit(NONE)` also returns `u64::MAX`,
///     which callers skip when building the layout mask.
///     Its sibling `UNUSED` means a slot exists in the table but is intentionally skipped,
///     while `NONE` makes the assignment fail.
/// Since the speakers are `i16`,
///     `u8` could not carry -1;
/// its signed sibling `i16` fits.
pub(super) const NONE: i16 = -1;
/// What:
///     `UNUSED` is the sentinel speaker index 0x400 (1024) marking a table slot
///     that this speaker group leaves empty without failing the layout.
/// Why:
///     Side and back rows start with it so the odd-channel loop breaks and sends the
///     leftover channel to the trailing slot instead of the centre slot;
///     its sibling `NONE` fails the assignment instead of skipping one slot.
pub(super) const UNUSED: i16 = 0x400;

/// What:
///     `OutputConfig` is the resolved speaker layout for one stream:
///     it turns element rows into an ordered list of output channels.
///     `map` is the layout rows after `sniff_channel_order` has put them in output order,
///     `outputs` is the list of `(element type, element instance, sub-channel)` tuples
///     the player reads in order (for example 6 tuples for 5.1),
///     `tag_to_instance` maps each `(type, bitstream tag)` to its dense instance index,
///     `allocated` marks which element table slots need an `Element`,
///     and `mask` is the channel mask `sniff_channel_order` returned (0 means program order kept).
/// Why:
///     Reading a frame routes elements by tag through `tag_to_instance`;
///     output interleaving walks `outputs` to pick `element.ch[sub].output`;
///     setup uses `allocated` to allocate only the elements the layout needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type OutputConfig = { map: Tag[]; outputs: [number, number, number][]; tag_to_instance: (number | undefined)[][]; allocated: boolean[][]; mask: bigint };
/// ```
#[derive(Debug, Clone, Default)]
pub struct OutputConfig {
    /// What:
    ///     `map: Vec<Tag>` holds the layout rows after sniffing,
    ///     in output order for positional rows;
    ///     rows with `POS_OFF` or coupling positions keep their place at the end.
    /// Why:
    ///     `configure` stores the sniffed map for later inspection,
    ///     and a decode of a new in-band PCE can rebuild output channels from it.
    ///     Its sibling `&[Tag]` would borrow from a temporary and could not outlive `configure`.
    pub map: Vec<Tag>,
    /// What:
    ///     `outputs: Vec<(u8, u8, u8)>` lists one tuple per output channel in speaker order:
    ///     element type,
    ///     dense element instance index,
    ///     and sub-channel (0 for an SCE or LFE channel,
    ///     0 and 1 for the left and right halves of a CPE,
    ///     or the two PS outputs of an SCE).
    /// Why:
    ///     This is the exact "which element feeds which loudspeaker" list the player reads;
    ///     a 5.1 layout gives FL,
    ///     FR,
    ///     FC,
    ///     LFE,
    ///     BL,
    ///     BR as six tuples in that order.
    ///     Its sibling `Vec<Tag>` cannot say sub-channel or instance,
    ///     so a tuple names all three needed pieces.
    pub outputs: Vec<(u8, u8, u8)>,
    /// What:
    ///     `tag_to_instance: [[Option<u8>; 16]; 4]` maps `[element type][bitstream tag]` to a dense instance index (0,
    ///     1, ... within that type) or `None` when that tag has no row.
    /// Why:
    ///     Routing an incoming element by its 4-bit tag must find its table slot in two array lookups
    ///     instead of searching `map`;
    ///     `Option<u8>` holds the absent case because tag 0 is a valid instance.
    ///     `u8` is enough for at most 16 instances of one type;
    ///     the sibling `usize` would widen the table and need casts.
    pub tag_to_instance: [[Option<u8>; 16]; 4],
    /// What:
    ///     `allocated: [[bool; 16]; 4]` marks each `[type][instance]` element table slot
    ///     that the layout needs.
    /// Why:
    ///     `output_configure` allocates an `Element` only where this is true,
    ///     so a mono stream does not allocate CPE/CCE/LFE state.
    ///     `bool` is enough for one bit per slot;
    ///     a bitset would need a wider type and shifts.
    pub allocated: [[bool; 16]; 4],
    /// What:
    ///     `mask: u64` is the WAVE/FFmpeg channel mask returned by `sniff_channel_order`,
    ///     or 0 when the layout had no speaker order (PCE order was kept).
    /// Why:
    ///     Callers can inspect which speakers the layout uses,
    ///     and 0 distinguishes an unsniffable layout from a real mask.
    ///     `u64` holds 22.2's bit 40;
    ///     the siblings `u32` and `u16` are too narrow.
    pub mask: u64,
}

/// What:
///     `impl OutputConfig` groups the operations that build and query one resolved layout map.
/// Why:
///     Configuration and channel count both belong to the layout object the decoder keeps in `oc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class OutputConfig { static configure(map: Tag[], ps: boolean): OutputConfig; channels(): number; }
/// ```
impl OutputConfig {
    /// What:
    ///     `configure(map, ps)` turns a layout row list into an `OutputConfig`.
    ///     It numbers the elements of each type in map order (a tag becomes a dense instance index),
    ///     runs `sniff_channel_order` to put positional rows in FFmpeg's speaker order and get the mask,
    ///     then walks the reordered rows to set `allocated`,
    ///     build `outputs`
    ///     and fill `tag_to_instance`.
    ///     When `ps` is true,
    ///     an SCE also yields a second output channel (Parametric Stereo).
    /// Why:
    ///     Every stream setup and every in-band layout change calls this once to decide
    ///     which elements exist and which loudspeaker each channel feeds.
    ///     The returned `OutputConfig` is owned,
    ///     so the decoder can store it for every frame of that layout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // static configure(map: Tag[], ps: boolean): OutputConfig {
    /// //   const oc = new OutputConfig();
    /// //   const idMap = Array.from({length: 4}, () => new Array(16).fill(0));
    /// //   const counts = [0, 0, 0, 0];
    /// //   for (const r of map) { const ty = r.syn_ele & 3; idMap[ty][r.id & 15] = counts[ty]; counts[ty]++; }
    /// //   oc.mask = sniffChannelOrder(map);
    /// //   for (const r of map) { /* set allocated[ty][iid], push outputs for CPE/ps, set tagToInstance */ }
    /// //   oc.map = map; return oc;
    /// // }
    /// ```
    #[must_use]
    pub fn configure(
        mut map: Vec<Tag>,
        ps: bool,
    ) -> Self {
        // What: `oc` is the fresh result; `Self::default()` zero-fills every field.
        // Why: `configure` fills the fields in a fixed order and needs empty `Vec`s and false arrays.
        // In TS you'd write (pseudocode):
        // ```ts
        // const oc = new OutputConfig();
        // ```
        let mut oc = Self::default();
        // What: `id_map` and `counts` are temporary lookup tables:
        // `id_map[type][tag]` holds the dense instance number assigned to a tag,
        // and `counts[type]` is how many elements of that type have been seen so far.
        // Why: Two rows with different 4-bit tags of the same type need separate element instances
        // (for example two CPEs in 5.1); numbering them in map order gives compact indices 0 and 1.
        // In TS you'd write (pseudocode):
        // ```ts
        // const id_map = [[0,16]...]; const counts = [0,0,0,0];
        // ```
        let mut id_map = [[0u8; 16]; 4];
        let mut counts = [0u8; 4];
        // What: `for r in &map` walks every row once to fill `id_map` and `counts`.
        // Why: The dense instance numbers must exist before the sniffed reordering,
        // because the rows themselves carry no instance index.
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const r of map) { ... }
        // ```
        for r in &map {
            // What: `ty` is the low two bits of `syn_ele` (0..3) and
            // `id_map[ty][(r.id & 15) as usize] = counts[ty]` stores this tag's dense instance.
            // `counts[ty] = counts[ty].saturating_add(1)` increments the per-type counter without
            // wrapping (the table has at most 16 rows per type).
            // Why: A saturated counter avoids debug overflow on malformed duplicate rows while
            // keeping the assigned index in range for the 16-slot tables.
            // In TS you'd write (pseudocode):
            // ```ts
            // const ty = r.syn_ele & 3; idMap[ty][r.id & 15] = counts[ty]; counts[ty] = Math.min(counts[ty] + 1, 255);
            // ```
            let ty = (r.syn_ele & 3) as usize;
            id_map[ty][(r.id & 15) as usize] = counts[ty];
            counts[ty] = counts[ty].saturating_add(1);
        }
        // What: `oc.mask = sniff_channel_order(&mut map)` reorders `map` in place by speaker
        // position and stores the returned channel mask.
        // Why: Output channels must follow FFmpeg's order, and the mask records the layout.
        // Gotcha: `&mut map` lends the vector so the sorter can swap rows in place.
        // In TS you'd write (pseudocode):
        // ```ts
        // oc.mask = sniffChannelOrder(map);
        // ```
        oc.mask = sniff_channel_order(&mut map);
        // What: `for r in &map` now walks the reordered rows to build allocated slots and outputs.
        // Why: Output channels are emitted in the sorted order just produced, so each tuple
        // lands at the loudspeaker position FFmpeg expects.
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const r of map) { ... }
        // ```
        for r in &map {
            // What: `ty` is the element type and `iid` is the dense instance index
            // looked up from the row's original tag via `id_map`, masked to four bits.
            // Why: `tag_to_instance` must map the tag to that instance, and the row itself only has the tag.
            // In TS you'd write (pseudocode):
            // ```ts
            // const ty = r.syn_ele & 3; const iid = idMap[ty][r.id & 15] & 15;
            // ```
            let ty = (r.syn_ele & 3) as usize;
            let iid = id_map[ty][(r.id & 15) as usize] & 15;
            // What: `if r.pos != POS_OFF` excludes rows with no audible speaker position.
            // Why: An off-position row still maps its tag to an instance below,
            // but it must not allocate an element or produce output channels.
            // In TS you'd write (pseudocode):
            // ```ts
            // if (r.pos !== POS_OFF) { ... }
            // ```
            if r.pos != POS_OFF {
                // What: `oc.allocated[ty][iid as usize] = true` marks the element slot
                // needed for this layout.
                // Why: `output_configure` uses this matrix to allocate each present element once.
                // In TS you'd write (pseudocode):
                // ```ts
                // oc.allocated[ty][iid] = true;
                // ```
                oc.allocated[ty][iid as usize] = true;
                // What: `if r.syn_ele != TYPE_CCE` skips emitting output channels for a coupling element.
                // Why: A CCE feeds other channels through gains and has no loudspeaker of its own.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (r.syn_ele !== TYPE_CCE) { ... }
                // ```
                if r.syn_ele != TYPE_CCE {
                    // What: `oc.outputs.push((r.syn_ele, iid, 0))` adds sub-channel 0:
                    // the only channel of an SCE or LFE, or the left channel of a CPE.
                    // Why: Every audible element contributes at least one output channel.
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // oc.outputs.push([r.syn_ele, iid, 0]);
                    // ```
                    oc.outputs.push((r.syn_ele, iid, 0));
                    // What: `if r.syn_ele == TYPE_CPE || (r.syn_ele == TYPE_SCE && ps)` adds sub-channel 1
                    // when the element carries a second channel: a CPE always has left and right,
                    // and an SCE has two when Parametric Stereo is on.
                    // Why: Those second channels must be interleaved to their own loudspeaker/output slot.
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (r.syn_ele === TYPE_CPE || (r.syn_ele === TYPE_SCE && ps)) oc.outputs.push([r.syn_ele, iid, 1]);
                    // ```
                    if r.syn_ele == TYPE_CPE || (r.syn_ele == TYPE_SCE && ps) {
                        oc.outputs.push((r.syn_ele, iid, 1));
                    }
                }
            }
            // What: `oc.tag_to_instance[ty][(r.id & 15) as usize] = Some(iid)` records
            // the tag-to-instance mapping even for `POS_OFF` rows.
            // Why: Frame routing looks an element up by its bitstream tag and needs its slot
            // whether or not that row produces a speaker output.
            // Gotcha: `Some(iid)` is the present variant of `Option<u8>`;
            // the sibling `None` marks a tag that has no row at all.
            // In TS you'd write (pseudocode):
            // ```ts
            // oc.tagToInstance[ty][r.id & 15] = iid;
            // ```
            oc.tag_to_instance[ty][(r.id & 15) as usize] = Some(iid);
        }
        // What: `oc.map = map` stores the sorted row list into the result.
        // Why: Later code can inspect the final map or rebuild an output configuration from it.
        oc.map = map;
        // What: `return oc;` hands the filled `OutputConfig` to the caller.
        // Why: The caller stores it as the decoder's current layout.
        // In TS you'd write (pseudocode):
        // ```ts
        // return oc;
        // ```
        return oc;
    }

    /// What:
    ///     `channels()` returns how many output channels the layout has,
    ///     which is the length of `outputs`.
    /// Why:
    ///     `Decoder::channels` and SBR's implicit PS check ask this count
    ///     to size the output and decide whether a stream is mono.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // channels(): number { return this.outputs.length; }
    /// ```
    #[must_use]
    pub fn channels(&self) -> usize {
        // What: `return self.outputs.len();` returns the number of output channel tuples.
        // Why: Each tuple is one interleaved output channel, so its length is the channel count.
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.outputs.length;
        // ```
        return self.outputs.len();
    }
}

/// What:
///     `tests` is the sidecar module holding layout table and configuration tests.
/// Why:
///     The repository rule `rust/tests-in-sidecars` keeps test code out of the shipped file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './layout_tests.ts';
/// ```
#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
