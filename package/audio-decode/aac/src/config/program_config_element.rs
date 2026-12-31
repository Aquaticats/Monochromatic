//! What:
//!     The program config element of ISO/IEC 14496-3 section 4.4.1.1:
//!     the list of channel elements and mixdowns a stream uses when its channel configuration is 0.
//!     A CPE element counts as two channels and an SCE as one,
//!     so a front list of one CPE and one SCE gives three channels.
//! Why:
//!     Streams with non-standard speaker layouts describe them here instead of by a channel configuration number.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Pce = { front: PceElement[]; /* ... */ };
//! ```

/// What:
///     `Error` and `Result` are the crate error enum and its result alias.
/// Why:
///      A truncated element returns `InvalidData`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Error, Result } from '../error.ts';
/// ```
use crate::Result;
/// What:
///     `BitReader` is the MSB-first bit cursor the element parser pulls fields from.
/// Why:
///      The element is a packed bit record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BitReader } from '../bits.ts';
/// ```
use crate::bits::BitReader;

/// What:
///     `PceElement` is one channel element slot of a program config:
///     whether it is a two-channel CPE pair and its instance tag.
/// Why:
///     A program config lists the speaker elements in order so the decoder knows how many channels and which tags they use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PceElement = { isCpe: boolean; tag: number };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PceElement {
    /// What:
    ///     `is_cpe` is true for a CPE pair of two channels and false for a single SCE channel.
    /// Why:
    ///      The channel count adds two for a CPE and one for an SCE.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isCpe: boolean
    /// ```
    pub is_cpe: bool,
    /// What:
    ///     `tag` is the four-bit element instance tag the bitstream uses to address this element.
    /// Why:
    ///      In-band elements and the config must agree on the tag.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tag: number
    /// ```
    pub tag: u8,
}

/// What:
///     `Position` names the four speaker groups a program config element can sit in:
///     front,
///     side,
///     back or low-frequency effects.
/// Why:
///     The parser keeps each list separate because the channel order follows those groups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Position = "front" | "side" | "back" | "lfe";
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    /// What:
    ///     `Front` is the front speaker group.
    /// Why:
    ///      The speaker layout keeps this group separate from the others.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'front'
    /// ```
    Front,
    /// What:
    ///     `Side` is the side speaker group.
    /// Why:
    ///      The speaker layout keeps this group separate from the others.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'side'
    /// ```
    Side,
    /// What:
    ///     `Back` is the back speaker group.
    /// Why:
    ///      The speaker layout keeps this group separate from the others.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'back'
    /// ```
    Back,
    /// What:
    ///     `Lfe` is the low-frequency effects channel.
    /// Why:
    ///      The speaker layout keeps this group separate from the others.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'lfe'
    /// ```
    Lfe,
}

/// What:
///     `Pce` is the parsed program config element of ISO/IEC 14496-3 section 4.4.1.1,
///     listing the channel elements,
///     mixdowns and comment.
/// Why:
///     When a stream sets channelConfiguration to 0,
///     this structure is how it names its channels and layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pce = { /* element lists and optional mixdowns */ };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Pce {
    /// What:
    ///     `element_instance_tag` is the four-bit tag naming this program config element.
    /// Why:
    ///      The parser stores it so channel layout,
    /// mixdown and comment survive parsing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// element_instance_tag: unknown
    /// ```
    pub element_instance_tag: u8,
    /// What:
    ///     `object_type` is the two-bit core object type the program uses.
    /// Why:
    ///      The parser stores it so channel layout,
    /// mixdown and comment survive parsing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// object_type: unknown
    /// What:     `object_type` is the core audio object type, with hierarchical SBR and PS unwrapped to what they extend.
    /// Why:      The decoder reads it to configure parsing, synthesis or SBR.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// object_type: unknown
    /// ```
    pub object_type: u8,
    /// What:
    ///     `sf_index` is the four-bit sampling-frequency index of the program.
    /// Why:
    ///      The parser stores it so channel layout,
    /// mixdown and comment survive parsing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sf_index: unknown
    /// What:     `sf_index` is the core sampling-frequency index used for table lookups.
    /// Why:      The decoder reads it to configure parsing, synthesis or SBR.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sf_index: unknown
    /// ```
    pub sf_index: u8,
    /// What:
    ///     `front` is the front-channel element slots.
    /// Why:
    ///      The parser stores it so channel layout,
    /// mixdown and comment survive parsing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// front: unknown
    /// ```
    pub front: Vec<PceElement>,
    /// What:
    ///     `side` is the side-channel element slots.
    /// Why:
    ///      The parser stores it so channel layout,
    /// mixdown and comment survive parsing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// side: unknown
    /// ```
    pub side: Vec<PceElement>,
    /// What:
    ///     `back` is the back-channel element slots.
    /// Why:
    ///      The parser stores it so channel layout,
    /// mixdown and comment survive parsing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// back: unknown
    /// ```
    pub back: Vec<PceElement>,
    /// What:
    ///     `lfe` is the four-bit tags of low-frequency-effect elements,
    /// one per channel.
    /// Why:
    ///      The parser stores it so channel layout,
    /// mixdown and comment survive parsing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lfe: unknown
    /// ```
    pub lfe: Vec<u8>,
    /// What:
    ///     `assoc_data` is the four-bit tags of associated-data elements.
    /// Why:
    ///      The parser stores it so channel layout,
    /// mixdown and comment survive parsing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// assoc_data: unknown
    /// ```
    pub assoc_data: Vec<u8>,
    /// Coupling channel elements:
    /// (`is_ind_sw`,
    /// What:
    ///     `cc` is the coupling-channel elements as (is_ind_sw,
    /// tag) pairs.
    /// Why:
    ///      The parser stores it so channel layout,
    /// mixdown and comment survive parsing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cc: unknown
    /// ```
    pub cc: Vec<(bool, u8)>,
    /// What:
    ///     `mono_mixdown` is the optional four-bit mono mixdown element number.
    /// Why:
    ///      The parser stores it so channel layout,
    /// mixdown and comment survive parsing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mono_mixdown: unknown
    /// ```
    pub mono_mixdown: Option<u8>,
    /// What:
    ///     `stereo_mixdown` is the optional four-bit stereo mixdown element number.
    /// Why:
    ///      The parser stores it so channel layout,
    /// mixdown and comment survive parsing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stereo_mixdown: unknown
    /// ```
    pub stereo_mixdown: Option<u8>,
    /// (`matrix_mixdown_idx`,
    /// What:
    ///     `matrix_mixdown` is the optional (matrix_mixdown_idx,
    /// pseudo_surround_enable) pair.
    /// Why:
    ///      The parser stores it so channel layout,
    /// mixdown and comment survive parsing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// matrix_mixdown: unknown
    /// ```
    pub matrix_mixdown: Option<(u8, bool)>,
    /// What:
    ///     `comment` is the zero-to-255 comment bytes the element carries.
    /// Why:
    ///      The parser stores it so channel layout,
    /// mixdown and comment survive parsing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// comment: unknown
    /// ```
    pub comment: Vec<u8>,
}

/// What:
///     `impl Pce` holds the channel count and the two parse entry points for a program config element.
/// Why:
///     The parser needs the same logic both inside a config and from an in-band element header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Pce { /* parse and channels */ }
/// ```
impl Pce {
    /// What:
    ///     `channels()` counts output channels:
    ///     a SCE adds one,
    ///     a CPE adds two,
    ///     the side and back lists add the same way,
    ///     and each LFE adds one.
    /// Why:
    ///     The decoder allocates and interleaves by this total channel count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels(): number { /* count CPE pairs and LFE */ }
    /// What:
    ///     `channels()` returns the channel count from the PCE when present or from the channel configuration table otherwise.
    /// Why:
    ///     The decoder allocates channel state from this answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels(): number { return this.pce ? this.pce.channels() : channelsForConfig(this.channelConfig); }
    /// ```
    #[must_use]
    pub fn channels(&self) -> usize {
        let pairs = |v: &[PceElement]| {
            return v
                .iter()
                .map(|e| return 1 + usize::from(e.is_cpe))
                .sum::<usize>();
        };
        return pairs(&self.front) + pairs(&self.side) + pairs(&self.back) + self.lfe.len();
    }

    /// Parse a PCE.
    /// `align_base` is the bit position `byte_alignment()` is
    /// relative to (the start of the enclosing config or access unit).
    ///
    /// # Errors
    ///
    /// What:
    ///     `parse(r, align_base)` reads the four-bit element tag then delegates the rest of the program config element.
    /// Why:
    ///     A config with channelConfiguration 0 calls this entry point.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function parsePce(r: BitReader, alignBase: number): Pce { /* ... */ }
    /// ```
    pub fn parse(
        r: &mut BitReader,
        align_base: usize,
    ) -> Result<Self> {
        let tag = r.read_u8(4)?;
        return Self::parse_after_tag(r, tag, align_base);
    }

    /// Parse a PCE whose `element_instance_tag` was already read (the in-band form,
    /// where the tag rides in the `raw_data_block` element header).
    ///
    /// # Errors
    ///
    /// What:
    ///     `parse_after_tag(r, tag, align_base)` reads the rest of a program config element whose tag was already read from an in-band element header.
    /// Why:
    ///     The in-band raw data block carries the tag before the PCE fields,
    ///     so the shared parser starts after it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function parsePceAfterTag(r: BitReader, tag: number, alignBase: number): Pce { /* ... */ }
    /// ```
    pub fn parse_after_tag(
        r: &mut BitReader,
        tag: u8,
        align_base: usize,
    ) -> Result<Self> {
        let mut p = Self {
            element_instance_tag: tag,
            object_type: r.read_u8(2)?,
            sf_index: r.read_u8(4)?,
            ..Default::default()
        };
        let nf = r.read_bits(4)? as usize;
        let ns = r.read_bits(4)? as usize;
        let nb = r.read_bits(4)? as usize;
        let nl = r.read_bits(2)? as usize;
        let na = r.read_bits(3)? as usize;
        let nc = r.read_bits(4)? as usize;
        if r.read_bool()? {
            p.mono_mixdown = Some(r.read_u8(4)?);
        }
        if r.read_bool()? {
            p.stereo_mixdown = Some(r.read_u8(4)?);
        }
        if r.read_bool()? {
            let idx = r.read_u8(2)?;
            p.matrix_mixdown = Some((idx, r.read_bool()?));
        }
        let list = |reader: &mut BitReader, n: usize| -> Result<Vec<PceElement>> {
            return (0..n)
                .map(|_| {
                    return Ok(PceElement {
                        is_cpe: reader.read_bool()?,
                        tag: reader.read_u8(4)?,
                    });
                })
                .collect();
        };
        p.front = list(r, nf)?;
        p.side = list(r, ns)?;
        p.back = list(r, nb)?;
        for _ in 0..nl {
            p.lfe.push(r.read_u8(4)?);
        }
        for _ in 0..na {
            p.assoc_data.push(r.read_u8(4)?);
        }
        for _ in 0..nc {
            let ind = r.read_bool()?;
            p.cc.push((ind, r.read_u8(4)?));
        }
        // byte_alignment() relative to the enclosing structure's start.
        let used = r.position() - align_base;
        if used % 8 != 0 {
            r.skip(8 - used % 8)?;
        }
        let n = r.read_bits(8)? as usize;
        for _ in 0..n {
            p.comment.push(r.read_u8(8)?);
        }
        return Ok(p);
    }
}
