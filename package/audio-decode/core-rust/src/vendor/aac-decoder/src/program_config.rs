// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The `program_config_element()` (Table 25),
//! which gives the channels of a
//! program where no channel configuration number does.

use crate::Error;
use crate::bitstream::BitReader;
use crate::crc::crc8;

/// A `program_config_element()`:
/// the audio channel elements of a program,
/// in the groups that place their speakers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramConfig {
    front: Vec<ChannelElement>,
    side: Vec<ChannelElement>,
    back: Vec<ChannelElement>,
    lfe: Vec<u8>,
    comment: Vec<u8>,
    /// The `*_element_height_info` of each front,
    /// side and back element,
    /// in
    /// that order,
    /// where a `height_extension_element()` gives them.
    heights: Option<Vec<u8>>,
}

/// The height of a front,
/// side or back element (ISO/IEC 14496-3,
/// Table
/// 4.90).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Height {
    Normal,
    Top,
    Bottom,
}

/// An audio channel element that a [`ProgramConfig`] lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChannelElement {
    /// Whether it is a `channel_pair_element()` of two channels,
    /// rather than
    /// a `single_channel_element()` of one.
    pub pair: bool,
    /// The `element_instance_tag` of the element.
    pub tag: u8,
}

impl ProgramConfig {
    /// Reads a `program_config_element()` from `r`,
    /// whose slice starts where
    /// its `byte_alignment()` counts from:
    /// the start of the
    /// `raw_data_block()` it is in,
    /// or of the `AudioSpecificConfig()` (ISO/IEC
    /// 14496-3,
    /// Table 4.2).
    pub(crate) fn read(r: &mut BitReader<'_>) -> Result<Self, Error> {
        r.skip(4)?; // element_instance_tag
        // profile, or object_type in ISO/IEC 14496-3 (Table 4.88): the
        // stream's own object type is what the decoder decodes.
        r.skip(2)?;
        // sampling_frequency_index
        //
        // Spec reading: a nominal frequency, which ISO/IEC 14496-3 lets
        // differ from the stream's (clause 4.5.1.2), and which decoding
        // does not use: the header or the AudioSpecificConfig() gives the
        // frequency the stream is decoded at. It is not checked, so that a
        // reserved or escape value, which no frequency is taken from, does
        // not refuse a stream that can be decoded.
        r.skip(4)?;
        let num_front_channel_elements = r.read(4)?;
        let num_side_channel_elements = r.read(4)?;
        let num_back_channel_elements = r.read(4)?;
        let num_lfe_channel_elements = r.read(2)?;
        let num_assoc_data_elements = r.read(3)?;
        let num_valid_cc_elements = r.read(4)?;
        // The mixdowns, which this decoder does not apply.
        if r.read_bool()? {
            r.skip(4)?; // mono_mixdown_element_number
        }
        if r.read_bool()? {
            r.skip(4)?; // stereo_mixdown_element_number
        }
        if r.read_bool()? {
            r.skip(2 + 1)?; // matrix_mixdown_idx, pseudo_surround_enable
        }
        let front = channel_elements(r, num_front_channel_elements)?;
        let side = channel_elements(r, num_side_channel_elements)?;
        let back = channel_elements(r, num_back_channel_elements)?;
        let lfe = (0..num_lfe_channel_elements)
            .map(|_| Ok(r.read(4)? as u8)) // lfe_element_tag_select
            .collect::<Result<_, Error>>()?;
        // assoc_data_element_tag_select
        r.skip(4 * num_assoc_data_elements as usize)?;
        // cc_element_is_ind_sw, valid_cc_element_tag_select
        r.skip(5 * num_valid_cc_elements as usize)?;
        r.byte_align();
        let comment_field_bytes = r.read(8)?;
        let comment: Vec<u8> = (0..comment_field_bytes)
            .map(|_| Ok(r.read(8)? as u8))
            .collect::<Result<_, Error>>()?;
        let elements = front.len() + side.len() + back.len();
        let heights = height_extension(&comment, elements);
        Ok(Self {
            front,
            side,
            back,
            lfe,
            comment,
            heights,
        })
    }

    /// The elements of the front channels,
    /// from the front centre outwards.
    pub fn front(&self) -> &[ChannelElement] {
        &self.front
    }

    /// The elements of the side channels,
    /// from front to back.
    pub fn side(&self) -> &[ChannelElement] {
        &self.side
    }

    /// The elements of the back channels,
    /// from the outside in.
    pub fn back(&self) -> &[ChannelElement] {
        &self.back
    }

    /// The `element_instance_tag`s of the low frequency enhancement channel
    /// elements.
    pub fn lfe(&self) -> &[u8] {
        &self.lfe
    }

    /// The program's channels:
    /// those of its front,
    /// side and back elements,
    /// and its low frequency enhancement channels.
    pub fn channels(&self) -> usize {
        let elements = self.front.iter().chain(&self.side).chain(&self.back);
        elements.map(|e| if e.pair { 2 } else { 1 }).sum::<usize>() + self.lfe.len()
    }

    /// The bytes of its comment field,
    /// a `height_extension_element()` in it
    /// included.
    pub fn comment(&self) -> &[u8] {
        &self.comment
    }

    /// The height of each front,
    /// side and back element,
    /// in that order:
    /// `None` for an element of a reserved height.
    pub(crate) fn heights(&self) -> Vec<Option<Height>> {
        let elements = self.front.len() + self.side.len() + self.back.len();
        // "If no height extension element is transmitted, height
        // information is set to "Normal height"" (ISO/IEC 14496-3, clause
        // 4.5.1.3.1.1).
        let Some(heights) = &self.heights else {
            return vec![Some(Height::Normal); elements];
        };
        (heights.iter())
            .map(|&height| match height {
                0 => Some(Height::Normal),
                1 => Some(Height::Top),
                2 => Some(Height::Bottom),
                _ => None,
            })
            .collect()
    }
}

/// The `*_element_height_info` of the `elements` front,
/// side and back
/// elements,
/// where `comment` holds a `height_extension_element()` whose
/// CRC matches (ISO/IEC 14496-3,
/// Table 4.3).
//
// Spec gap: the height_extension_element() "may be embedded in
// comment_field_data[i]" (ISO/IEC 14496-3, Table 4.3, note 1), and where in
// it is not said. It is taken at the start of the comment, and may be
// followed by other bytes of it.
//
// Spec gap: what a decoder does with a height_extension_element() whose CRC
// does not match is not said. The comment is then taken as a comment
// without one, as is one that only starts with the sync word by chance,
// and its elements are of normal height.
//
// Spec reading: the height_extension_element() is of ISO/IEC 14496-3, and
// is read in a program_config_element() of MPEG-2 AAC too, where a comment
// that holds one by chance, sync word and CRC both, is as rare as anywhere.
fn height_extension(comment: &[u8], elements: usize) -> Option<Vec<u8>> {
    const PCE_HEIGHT_EXTENSION_SYNC: u8 = 0xAC;
    // The sync word, two bits of each element, byte_alignment(), and the
    // CRC, which protects all but itself (clause 4.5.1.3.1.2).
    let protected = 1 + (2 * elements).div_ceil(8);
    let (&crc, protected) = comment.get(..=protected)?.split_last()?;
    if protected[0] != PCE_HEIGHT_EXTENSION_SYNC || crc8(protected.iter().copied()) != crc {
        return None;
    }
    let bits = &protected[1..];
    let heights = (0..elements)
        .map(|i| (bits[i / 4] >> (6 - 2 * (i % 4))) & 0b11)
        .collect();
    Some(heights)
}

/// Reads `count` pairs of an `is_cpe` and a `tag_select`.
fn channel_elements(r: &mut BitReader<'_>, count: u32) -> Result<Vec<ChannelElement>, Error> {
    (0..count)
        .map(|_| {
            Ok(ChannelElement {
                pair: r.read_bool()?,
                tag: r.read(4)? as u8,
            })
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The bytes of a string of binary digits,
    /// which may hold spaces,
    /// zero
    /// padded to a whole byte.
    pub fn bytes(digits: &str) -> Vec<u8> {
        let bits: Vec<u8> = (digits.bytes())
            .filter(|&c| c != b' ')
            .map(|c| c - b'0')
            .collect();
        (bits.chunks(8))
            .map(|chunk| {
                (0..8).fold(0, |byte, i| {
                    (byte << 1) | chunk.get(i).copied().unwrap_or(0)
                })
            })
            .collect()
    }

    /// The bits of a `program_config_element()` of these front,
    /// side and
    /// back elements,
    /// each by whether it is a pair,
    /// `lfe` LFEs,
    /// and
    /// `comment`,
    /// aligned from `before` bits before its start.
    pub fn digits(
        before: usize,
        front: &[bool],
        side: &[bool],
        back: &[bool],
        lfe: usize,
        comment: &[u8],
    ) -> String {
        let mut digits = format!(
            "0000 01 0011 {:04b} {:04b} {:04b} {lfe:02b} 000 0000 0 0 0",
            front.len(),
            side.len(),
            back.len()
        );
        let elements = front.iter().chain(side).chain(back);
        for (tag, &pair) in elements.enumerate() {
            digits += &format!(" {} {:04b}", u8::from(pair), tag % 16);
        }
        for tag in 0..lfe {
            digits += &format!(" {tag:04b}");
        }
        let bits = before + digits.bytes().filter(|&c| c != b' ').count();
        digits += " ";
        digits += &"0".repeat(bits.next_multiple_of(8) - bits);
        digits += &format!(" {:08b}", comment.len());
        for byte in comment {
            digits += &format!(" {byte:08b}");
        }
        digits
    }

    /// A `program_config_element()` of these front,
    /// side and back elements,
    /// `lfe` LFEs and `comment` (see [`digits`]).
    pub fn program(
        front: &[bool],
        side: &[bool],
        back: &[bool],
        lfe: usize,
        comment: &[u8],
    ) -> ProgramConfig {
        let data = bytes(&digits(0, front, side, back, lfe, comment));
        ProgramConfig::read(&mut BitReader::new(&data)).unwrap()
    }

    /// A `height_extension_element()` of `heights`,
    /// with its CRC.
    pub fn height_extension(heights: &[u8]) -> Vec<u8> {
        let mut bytes = vec![0xAC];
        for chunk in heights.chunks(4) {
            let byte =
                (chunk.iter().enumerate()).fold(0, |byte, (i, &h)| byte | (h << (6 - 2 * i)));
            bytes.push(byte);
        }
        bytes.push(crc8(bytes.iter().copied()));
        bytes
    }

    #[test]
    fn a_height_extension_gives_the_heights_of_the_elements() {
        use Height::*;
        let (front, back) = ([false, true, true], [true]);
        let extension = height_extension(&[0, 0, 1, 2]);
        let pce = program(&front, &[], &back, 0, &extension);
        assert_eq!(pce.comment(), extension);
        assert_eq!(
            pce.heights(),
            [Some(Normal), Some(Normal), Some(Top), Some(Bottom)]
        );
        // Other bytes may follow it in the comment.
        let comment = [&extension[..], b"text"].concat();
        let pce = program(&front, &[], &back, 0, &comment);
        assert_eq!(pce.heights()[2], Some(Top));
        // A reserved height.
        let pce = program(&front, &[], &back, 0, &height_extension(&[0, 3, 0, 0]));
        assert_eq!(pce.heights()[1], None);
    }

    #[test]
    fn a_comment_without_a_height_extension_leaves_the_normal_height() {
        let front = [false, true, true, true, true];
        let normal = vec![Some(Height::Normal); 5];
        let extension = height_extension(&[0, 0, 1, 1, 2]);
        // Two bytes of heights: the sync word, then 10 bits and 6 of
        // alignment, then the CRC.
        assert_eq!(extension.len(), 4);
        let mut wrong = extension.clone();
        wrong[3] ^= 1;
        for comment in [&b""[..], b"\xAC", &extension[..3], &wrong, b"no heights"] {
            let pce = program(&front, &[], &[], 0, comment);
            assert_eq!(pce.heights(), normal, "{comment:?}");
        }
        assert_ne!(program(&front, &[], &[], 0, &extension).heights(), normal);
    }

    /// 5.1 with a mixdown of each kind,
    /// a data stream and a coupling
    /// channel,
    /// and a comment.
    const FIVE_ONE: &str = concat!(
        "0101 01 0011", // element_instance_tag, profile, sampling_frequency_index
        "0010 0000 0001 01 001 0001", // front, side, back, lfe, assoc data, cc
        "1 0001",       // mono_mixdown_present, mono_mixdown_element_number
        "1 0010",       // stereo_mixdown_present, stereo_mixdown_element_number
        "1 11 1",       // matrix_mixdown_idx_present, matrix_mixdown_idx, pseudo_surround_enable
        "0 0000 1 0001", // front: an SCE of tag 0, a CPE of tag 1
        "1 0010",       // back: a CPE of tag 2
        "0011",         // lfe_element_tag_select
        "0100",         // assoc_data_element_tag_select
        "1 0101",       // cc_element_is_ind_sw, valid_cc_element_tag_select
        "0000000",      // byte_alignment(): 73 bits so far
        "00000010 01000001 01000010", // comment_field_bytes, "AB"
    );

    #[test]
    fn reads_the_elements_of_each_group() {
        let data = bytes(FIVE_ONE);
        let mut r = BitReader::new(&data);
        let pce = ProgramConfig::read(&mut r).unwrap();
        assert_eq!(r.remaining(), 0);
        let element = |pair, tag| ChannelElement { pair, tag };
        assert_eq!(pce.front(), [element(false, 0), element(true, 1)]);
        assert_eq!(pce.side(), []);
        assert_eq!(pce.back(), [element(true, 2)]);
        assert_eq!(pce.lfe(), [3]);
        assert_eq!(pce.channels(), 6);
        assert_eq!(pce.comment(), b"AB");
    }

    /// The alignment counts from the start of the reader's slice.
    #[test]
    fn aligns_from_the_start_of_the_slice() {
        // 3 bits before it, then 39 bits of a PCE of one SCE, aligned at
        // bit 48, where its comment starts.
        let data = bytes(concat!(
            "101",
            "0000 01 0100 0001 0000 0000 00 000 0000 0 0 0",
            "0 0000",
            "111111",
            "00000001 11111111",
        ));
        let mut r = BitReader::new(&data);
        r.skip(3).unwrap();
        let pce = ProgramConfig::read(&mut r).unwrap();
        assert_eq!(pce.channels(), 1);
        assert_eq!(pce.comment(), [0xFF]);
    }

    #[test]
    fn a_short_comment_is_truncated() {
        let data = bytes(FIVE_ONE);
        for len in 0..data.len() {
            assert_eq!(
                ProgramConfig::read(&mut BitReader::new(&data[..len])),
                Err(Error::Truncated),
                "{len}"
            );
        }
    }
}
