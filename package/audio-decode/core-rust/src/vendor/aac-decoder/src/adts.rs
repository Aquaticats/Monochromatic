// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The Audio Data Transport Stream,
//! ADTS (clauses 6.2 and 8.1.3):
//! frames of
//! `raw_data_block()`s,
//! each after a header that a decoder can start from.

use crate::bitstream::BitReader;
use crate::{Error, Unsupported, crc, sampling_frequency};

/// The bytes of `adts_fixed_header()` (Table 8) and `adts_variable_header()`
/// (Table 9) together.
pub const HEADER_LEN: usize = 7;

/// The bytes of a `crc_check`.
const CRC_LEN: usize = 2;

/// The fewest bytes of a `raw_data_block()`:
/// its `ID_END` and
/// `byte_alignment()`.
const MIN_BLOCK_LEN: usize = 1;

/// The most `raw_data_block()`s of a frame,
/// by the 2 bits of
/// `number_of_raw_data_blocks_in_frame`.
const MAX_BLOCKS: usize = 4;

/// The header of an ADTS frame:
/// `adts_fixed_header()` and
/// `adts_variable_header()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    mpeg4: bool,
    protected: bool,
    sample_rate: u32,
    channel_configuration: u8,
    frame_length: usize,
    buffer_fullness: u16,
    raw_data_blocks: usize,
}

impl Header {
    /// Reads the header at the start of `data`,
    /// of [`HEADER_LEN`] bytes.
    ///
    /// Fails with [`Error::Unsupported`] for a profile or audio object type
    /// other than AAC LC.
    pub fn parse(data: &[u8]) -> Result<Self, Error> {
        let mut r = BitReader::new(data.get(..HEADER_LEN).ok_or(Error::Truncated)?);
        // adts_fixed_header()
        if r.read(12)? != 0xFFF {
            return Err(Error::invalid("syncword"));
        }
        // Spec reading: ISO/IEC 13818-7 sets `ID` to 1 (clause 8.1.3.2.2).
        // ISO/IEC 14496-3, in its informative Annex 1.A, sets it to 0 for
        // MPEG-4 audio, gives `profile_ObjectType` the audio object type
        // less 1, and `sampling_frequency_index` the frequencies of its
        // Table 1.22 (clause 1.A.4.3). Both are read, each so, as the ADTS
        // test sequences of ISO/IEC 14496-26 have `ID` 0.
        let mpeg4 = r.read(1)? == 0;
        if r.read(2)? != 0 {
            return Err(Error::invalid("layer"));
        }
        let protected = r.read(1)? == 0; // protection_absent
        let profile = r.read(2)?;
        match (mpeg4, profile) {
            (false, 1) | (true, 1) => {}
            (false, 3) => return Err(Error::invalid("a reserved profile")),
            (false, profile) => {
                return Err(Error::Unsupported(Unsupported::Profile(profile as u8)));
            }
            (true, profile) => {
                return Err(Error::Unsupported(Unsupported::ObjectType(
                    profile as u8 + 1,
                )));
            }
        }
        let index = r.read(4)?;
        let sample_rate = if mpeg4 {
            // "The escape value is not permitted" (clause 1.A.4.3).
            sampling_frequency::mpeg4(index)
        } else {
            sampling_frequency::mpeg2(index)
        }
        .ok_or(Error::invalid("a reserved sampling_frequency_index"))?;
        r.skip(1)?; // private_bit
        let channel_configuration = r.read(3)? as u8;
        r.skip(1 + 1)?; // original_copy, home
        // adts_variable_header()
        r.skip(1 + 1)?; // copyright_identification_bit, _start
        let frame_length = r.read(13)? as usize; // aac_frame_length
        let buffer_fullness = r.read(11)? as u16; // adts_buffer_fullness
        let raw_data_blocks = r.read(2)? as usize + 1; // number_of_raw_data_blocks_in_frame
        let header = Self {
            mpeg4,
            protected,
            sample_rate,
            channel_configuration,
            frame_length,
            buffer_fullness,
            raw_data_blocks,
        };
        let block_len = match header.delimits_blocks() {
            true => MIN_BLOCK_LEN + CRC_LEN,
            false => MIN_BLOCK_LEN,
        };
        if frame_length < header.len() + raw_data_blocks * block_len {
            return Err(Error::invalid(
                "an aac_frame_length too short for its raw_data_block()s",
            ));
        }
        Ok(header)
    }

    /// Whether the frame is of MPEG-4 audio (`ID` 0) rather than MPEG-2
    /// AAC.
    pub fn mpeg4(&self) -> bool {
        self.mpeg4
    }

    /// Whether CRCs protect the frame:
    /// `protection_absent` 0.
    pub fn protected(&self) -> bool {
        self.protected
    }

    /// The sampling frequency of the AAC LC,
    /// in Hz.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// The `channel_configuration`:
    /// the number of a configuration of
    /// channels that the standards list,
    /// or 0,
    /// where a
    /// `program_config_element()` in the frame gives them.
    pub fn channel_configuration(&self) -> u8 {
        self.channel_configuration
    }

    /// The bytes of the frame,
    /// its header included:
    /// `aac_frame_length`.
    pub fn frame_length(&self) -> usize {
        self.frame_length
    }

    /// The `adts_buffer_fullness`:
    /// the bits in the encoder's bit reservoir,
    /// per channel,
    /// in units of 32,
    /// or 0x7FF in a stream of variable rate.
    pub fn buffer_fullness(&self) -> u16 {
        self.buffer_fullness
    }

    /// The `raw_data_block()`s of the frame,
    /// from 1 to 4.
    pub fn raw_data_blocks(&self) -> usize {
        self.raw_data_blocks
    }

    /// Whether the frame gives the position of each of its blocks:
    /// whether
    /// it has several,
    /// and CRCs.
    fn delimits_blocks(&self) -> bool {
        self.protected && self.raw_data_blocks > 1
    }

    /// The bytes before the first `raw_data_block()`:
    /// the header and its
    /// error check.
    fn len(&self) -> usize {
        match (self.protected, self.raw_data_blocks) {
            (false, _) => HEADER_LEN,
            // adts_error_check()
            (true, 1) => HEADER_LEN + CRC_LEN,
            // adts_header_error_check(): a raw_data_block_position for each
            // block but the first, and a crc_check.
            (true, blocks) => HEADER_LEN + CRC_LEN * (blocks - 1) + CRC_LEN,
        }
    }
}

/// An ADTS frame:
/// `adts_frame()` (Table 5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame<'a> {
    header: Header,
    /// The bytes of the frame.
    data: &'a [u8],
    blocks: RawDataBlocks<'a>,
}

/// The `raw_data_block()`s of a [`Frame`],
/// as far as the frame delimits
/// them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RawDataBlocks<'a> {
    /// The frame's one block,
    /// and the `crc_check` of its `adts_error_check()`
    /// where the frame is protected,
    /// which covers the header and parts of
    /// the block.
    Single {
        block: &'a [u8],
        crc_check: Option<u16>,
    },
    /// Several blocks,
    /// each with the `crc_check` of its
    /// `adts_raw_data_block_error_check()`,
    /// which covers parts of it.
    /// The
    /// CRC of the header and of the positions of the blocks has been
    /// checked.
    Delimited(DelimitedBlocks<'a>),
    /// Several blocks without CRCs,
    /// one after the other,
    /// of which only
    /// reading each one finds the end.
    Contiguous { data: &'a [u8], blocks: usize },
}

/// The blocks of [`RawDataBlocks::Delimited`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DelimitedBlocks<'a> {
    blocks: [&'a [u8]; MAX_BLOCKS],
    crc_checks: [u16; MAX_BLOCKS],
    len: usize,
}

impl<'a> DelimitedBlocks<'a> {
    /// The number of blocks.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Never:
    /// a frame delimits its blocks where it has several.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Each block,
    /// and the `crc_check` that follows it.
    pub fn iter(&self) -> impl Iterator<Item = (&'a [u8], u16)> + '_ {
        (self.blocks.iter().copied())
            .zip(self.crc_checks)
            .take(self.len)
    }
}

impl<'a> Frame<'a> {
    /// Reads the frame at the start of `data`:
    /// its header,
    /// and the
    /// `raw_data_block()`s and error checks that its `aac_frame_length` holds,
    /// which `data` must hold whole.
    /// Bytes after the frame are left alone.
    ///
    /// Where the frame has several blocks and CRCs,
    /// the CRC of its header
    /// is checked;
    /// the other CRCs cover parts of the blocks.
    pub fn parse(data: &'a [u8]) -> Result<Self, Error> {
        let header = Header::parse(data)?;
        let frame = data.get(..header.frame_length).ok_or(Error::Truncated)?;
        let payload = &frame[header.len()..];
        let crc_check = |at: usize| u16::from_be_bytes([frame[at], frame[at + 1]]);
        let blocks = match (header.protected, header.raw_data_blocks) {
            (protected, 1) => RawDataBlocks::Single {
                block: payload,
                crc_check: protected.then(|| crc_check(HEADER_LEN)),
            },
            (false, blocks) => RawDataBlocks::Contiguous {
                data: payload,
                blocks,
            },
            (true, len) => {
                // raw_data_block_position[i], from the start of the first
                // block, for each block but the first.
                let positions = frame[HEADER_LEN..header.len() - CRC_LEN].chunks_exact(CRC_LEN);
                let header_crc = crc::crc16(frame[..header.len() - CRC_LEN].iter().copied());
                if header_crc != crc_check(header.len() - CRC_LEN) {
                    return Err(Error::invalid("the crc_check of adts_header_error_check()"));
                }
                let mut starts = [0; MAX_BLOCKS + 1];
                for (i, position) in positions.enumerate() {
                    starts[i + 1] = usize::from(u16::from_be_bytes([position[0], position[1]]));
                }
                starts[len] = payload.len();
                // Each block is followed by its crc_check, and then by the
                // next block, or the end of the frame.
                let spans = starts[..=len].windows(2);
                if spans
                    .clone()
                    .any(|span| span[1] < span[0] + MIN_BLOCK_LEN + CRC_LEN)
                {
                    return Err(Error::invalid("raw_data_block_position"));
                }
                let mut delimited = DelimitedBlocks {
                    blocks: [&[]; MAX_BLOCKS],
                    crc_checks: [0; MAX_BLOCKS],
                    len,
                };
                for (i, span) in spans.enumerate() {
                    let (start, end) = (span[0], span[1]);
                    delimited.blocks[i] = &payload[start..end - CRC_LEN];
                    delimited.crc_checks[i] =
                        u16::from_be_bytes([payload[end - CRC_LEN], payload[end - 1]]);
                }
                RawDataBlocks::Delimited(delimited)
            }
        };
        Ok(Self {
            header,
            data: frame,
            blocks,
        })
    }

    pub fn header(&self) -> &Header {
        &self.header
    }

    pub fn raw_data_blocks(&self) -> &RawDataBlocks<'a> {
        &self.blocks
    }

    /// The bytes of `adts_fixed_header()` and `adts_variable_header()`.
    pub(crate) fn header_bytes(&self) -> &'a [u8] {
        &self.data[..HEADER_LEN]
    }
}

/// Finds the next header in `data`:
/// the offset,
/// from 1 on,
/// of the first
/// syncword that starts a valid [`Header`],
/// or of the first that starts
/// what may be one but which `data` ends within.
///
/// After an error,
/// a stream recovers by dropping the bytes before the
/// offset this gives,
/// or all of them if it gives none but the last,
/// which
/// may start a syncword.
/// The header found may be a false one,
/// in data that
/// happens to look like it;
/// it does not check that a frame follows.
pub fn resync(data: &[u8]) -> Option<usize> {
    (1..data.len()).find(|&i| {
        let rest = &data[i..];
        match Header::parse(rest) {
            Ok(_) => true,
            // A syncword, as far as `data` goes.
            Err(Error::Truncated) => {
                rest[0] == 0xFF && rest.get(1).is_none_or(|&b| b & 0xF0 == 0xF0)
            }
            Err(_) => false,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program_config::tests::bytes;

    /// The digits of a header of MPEG-4 AAC LC at 48 kHz in stereo,
    /// `protection_absent` as given,
    /// of `frame_length` bytes and `blocks`
    /// blocks.
    fn header(protection_absent: bool, frame_length: usize, blocks: usize) -> String {
        format!(
            "111111111111 0 00 {} 01 0011 0 010 0 0 0 0 {frame_length:013b} 11111111111 {:02b}",
            u8::from(protection_absent),
            blocks - 1,
        )
    }

    #[test]
    fn reads_the_fields_of_the_header() {
        let data = bytes(&format!(
            "111111111111 1 00 1 01 0100 1 111 1 1 1 1 {:013b} {:011b} 00",
            0x1ABC, 0x123
        ));
        let header = Header::parse(&data).unwrap();
        assert!(!header.mpeg4());
        assert!(!header.protected());
        assert_eq!(header.sample_rate(), 44_100);
        assert_eq!(header.channel_configuration(), 7);
        assert_eq!(header.frame_length(), 0x1ABC);
        assert_eq!(header.buffer_fullness(), 0x123);
        assert_eq!(header.raw_data_blocks(), 1);
        assert_eq!(Header::parse(&data[..6]), Err(Error::Truncated));
    }

    #[test]
    fn reads_the_profile_and_index_by_the_id() {
        let header = |id: &str, profile: &str, index: &str| {
            let digits = format!(
                "111111111111 {id} 00 1 {profile} {index} 0 001 0 0 0 0 0000000001000 11111111111 00"
            );
            Header::parse(&bytes(&digits))
        };
        assert_eq!(header("0", "01", "1100").unwrap().sample_rate(), 7_350);
        assert_eq!(
            header("1", "01", "1100"),
            Err(Error::invalid("a reserved sampling_frequency_index"))
        );
        assert_eq!(
            header("0", "01", "1111"),
            Err(Error::invalid("a reserved sampling_frequency_index"))
        );
        assert_eq!(
            header("1", "00", "0011"),
            Err(Error::Unsupported(Unsupported::Profile(0)))
        );
        assert_eq!(
            header("1", "10", "0011"),
            Err(Error::Unsupported(Unsupported::Profile(2)))
        );
        assert_eq!(
            header("1", "11", "0011"),
            Err(Error::invalid("a reserved profile"))
        );
        assert_eq!(
            header("0", "00", "0011"),
            Err(Error::Unsupported(Unsupported::ObjectType(1)))
        );
        assert_eq!(
            header("0", "11", "0011"),
            Err(Error::Unsupported(Unsupported::ObjectType(4)))
        );
    }

    #[test]
    fn rejects_a_bad_syncword_or_layer_or_length() {
        let good = header(true, 8, 1);
        let mut bad = bytes(&good);
        bad[1] &= 0x7F;
        assert_eq!(Header::parse(&bad), Err(Error::invalid("syncword")));
        let mut bad = bytes(&good);
        bad[1] |= 0x02;
        assert_eq!(Header::parse(&bad), Err(Error::invalid("layer")));
        let too_short = Err(Error::invalid(
            "an aac_frame_length too short for its raw_data_block()s",
        ));
        // The header and a block of 1 byte, ID_END and its alignment.
        assert!(Header::parse(&bytes(&header(true, 8, 1))).is_ok());
        assert_eq!(Header::parse(&bytes(&header(true, 7, 1))), too_short);
        assert!(Header::parse(&bytes(&header(true, 9, 2))).is_ok());
        assert_eq!(Header::parse(&bytes(&header(true, 8, 2))), too_short);
        // Then a crc_check.
        assert!(Header::parse(&bytes(&header(false, 10, 1))).is_ok());
        assert_eq!(Header::parse(&bytes(&header(false, 9, 1))), too_short);
        // Three positions and a crc_check, and four blocks of 1 byte and a
        // crc_check each.
        assert!(Header::parse(&bytes(&header(false, 15 + 12, 4))).is_ok());
        assert_eq!(Header::parse(&bytes(&header(false, 15 + 11, 4))), too_short);
    }

    #[test]
    fn a_single_block_follows_the_header_or_its_crc() {
        let mut data = bytes(&header(false, 10, 1));
        data.extend([0x12, 0x34, 0xE0, 0xAA]);
        let frame = Frame::parse(&data).unwrap();
        assert_eq!(
            frame.raw_data_blocks(),
            &RawDataBlocks::Single {
                block: &[0xE0],
                crc_check: Some(0x1234)
            }
        );
        assert_eq!(Frame::parse(&data[..9]), Err(Error::Truncated));
        let mut data = bytes(&header(true, 9, 1));
        data.extend([0xE0, 0x00]);
        assert_eq!(
            Frame::parse(&data).unwrap().raw_data_blocks(),
            &RawDataBlocks::Single {
                block: &[0xE0, 0x00],
                crc_check: None
            }
        );
    }

    #[test]
    fn unprotected_blocks_are_contiguous() {
        let mut data = bytes(&header(true, 10, 3));
        data.extend([0xE0, 0xE0, 0xE0]);
        assert_eq!(
            Frame::parse(&data).unwrap().raw_data_blocks(),
            &RawDataBlocks::Contiguous {
                data: &[0xE0, 0xE0, 0xE0],
                blocks: 3
            }
        );
    }

    /// A frame of `blocks`,
    /// each followed by a crc_check of 0xC0 and its
    /// index,
    /// with the positions and the header's CRC as they should be.
    fn delimited(blocks: &[&[u8]]) -> Vec<u8> {
        let crcs: Vec<Vec<u8>> = (0..blocks.len()).map(|i| vec![0xC0, i as u8]).collect();
        let len = 7 + 2 * blocks.len() + blocks.iter().map(|b| b.len() + 2).sum::<usize>();
        let mut data = bytes(&header(false, len, blocks.len()));
        let mut position = 0;
        for block in &blocks[..blocks.len() - 1] {
            position += block.len() + 2;
            data.extend((position as u16).to_be_bytes());
        }
        let crc = crc::crc16(data.iter().copied());
        data.extend(crc.to_be_bytes());
        for (block, crc) in blocks.iter().zip(&crcs) {
            data.extend(*block);
            data.extend(crc);
        }
        data
    }

    #[test]
    fn protected_blocks_are_delimited_after_the_crc_of_the_header() {
        let blocks: [&[u8]; 3] = [&[0x11, 0xE0], &[0xE0], &[0x22, 0x33, 0xE0]];
        let data = delimited(&blocks);
        let frame = Frame::parse(&data).unwrap();
        let RawDataBlocks::Delimited(delimited) = frame.raw_data_blocks() else {
            panic!("{frame:?}");
        };
        assert_eq!(delimited.len(), 3);
        let read: Vec<_> = delimited.iter().collect();
        assert_eq!(
            read,
            [
                (blocks[0], 0xC000),
                (blocks[1], 0xC001),
                (blocks[2], 0xC002)
            ]
        );
        // Any bit of the header from the channel configuration on, or of
        // the positions, changed fails the CRC, but those that change the
        // frame's length or its blocks.
        for bit in (23..30).chain(43..54).chain(56..88) {
            let mut data = data.clone();
            data[bit / 8] ^= 0x80 >> (bit % 8);
            assert!(Frame::parse(&data).is_err(), "bit {bit}");
        }
    }

    #[test]
    fn positions_must_leave_each_block_its_bytes() {
        // The positions as given, and a CRC that matches them.
        let frame = |positions: [u16; 2]| {
            let mut data = bytes(&header(false, 13 + 9, 3));
            for position in positions {
                data.extend(position.to_be_bytes());
            }
            let crc = crc::crc16(data.iter().copied());
            data.extend(crc.to_be_bytes());
            data.extend([0; 9]);
            Frame::parse(&data).map(|_| ())
        };
        assert!(frame([3, 6]).is_ok());
        let invalid = Err(Error::invalid("raw_data_block_position"));
        assert_eq!(frame([2, 6]), invalid);
        assert_eq!(frame([3, 5]), invalid);
        assert_eq!(frame([3, 7]), invalid);
        assert_eq!(frame([6, 3]), invalid);
        assert_eq!(frame([3, 0xFFFF]), invalid);
    }

    #[test]
    fn resync_finds_the_next_header() {
        let frame = bytes(&header(true, 8, 1));
        let mut data = vec![0xFF, 0xF1, 0x00, 0xFF, 0x00];
        data.extend(&frame);
        assert_eq!(resync(&data), Some(5));
        // A syncword that the data ends within, from its first byte.
        assert_eq!(resync(&[0x00, 0xFF]), Some(1));
        assert_eq!(resync(&[0x00, 0xFF, 0xF0]), Some(1));
        assert_eq!(resync(&[0x00, 0xFF, 0xE0]), None);
        assert_eq!(resync(&frame[..1]), None);
        assert_eq!(resync(&data[5..]), None);
    }
}
