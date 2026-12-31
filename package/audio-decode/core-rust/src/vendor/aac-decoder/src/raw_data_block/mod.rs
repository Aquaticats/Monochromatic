// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The `raw_data_block()` (Table 12,
//! and Table 4.4 of ISO/IEC 14496-3):
//! the
//! syntactic elements of a block of 1024 samples,
//! read and checked against
//! the standards,
//! with the channels' scalefactors and quantized spectral
//! coefficients decoded from their Huffman codewords;
//! and the bits of it
//! that an ADTS CRC protects.

pub mod ics;

use std::ops::Range;

use crate::adts::{Frame, RawDataBlocks};
use crate::bitstream::BitReader;
use crate::program_config::ProgramConfig;
use crate::sampling_frequency::SamplingFrequency;
use crate::scalefactor_bands::MAX_BANDS;
use crate::{Error, crc, huffman};
use ics::{Allowed, ChannelStream, Codebook, IcsInfo, MAX_WINDOWS};

/// `id_syn_ele` (Table 36).
const ID_SCE: u32 = 0x0;
const ID_CPE: u32 = 0x1;
const ID_CCE: u32 = 0x2;
const ID_LFE: u32 = 0x3;
const ID_DSE: u32 = 0x4;
const ID_PCE: u32 = 0x5;
const ID_FIL: u32 = 0x6;
const ID_END: u32 = 0x7;

/// `extension_type` (Table 40,
/// and Table 4.127 of ISO/IEC 14496-3).
const EXT_SBR_DATA: u32 = 0b1101;
const EXT_SBR_DATA_CRC: u32 = 0b1110;

/// The bits of an audio channel element that an ADTS CRC protects:
/// its
/// first 192 (clause 8.1.3.2.1).
const ELEMENT_PROTECTED_BITS: usize = 192;

/// The bits of the second `individual_channel_stream()` of a
/// `channel_pair_element()` that an ADTS CRC protects:
/// its first 128
/// (clause 8.1.3.2.1).
const SECOND_ICS_PROTECTED_BITS: usize = 128;

/// What a `raw_data_block()` is read with,
/// beside its bits:
/// what its
/// stream's configuration says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    /// The sampling frequency whose tables decode the stream (see
    /// [`SamplingFrequency::for_rate`]).
    pub frequency: SamplingFrequency,
}

/// A `raw_data_block()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawDataBlock<'a> {
    /// The bytes the block was read from,
    /// which may run on after it.
    data: &'a [u8],
    /// The audio channel elements,
    /// in order.
    pub elements: Vec<Element>,
    /// The `program_config_element()`s,
    /// in order.
    pub program_configs: Vec<ProgramConfig>,
    /// The `extension_payload()`s of SBR,
    /// in order.
    pub sbr: Vec<SbrPayload>,
    /// The bytes of the block,
    /// up to its `byte_alignment()`.
    pub len: usize,
    /// The state of the CRC register after the bits that an ADTS CRC
    /// protects,
    /// where the block was read with one.
    pub crc: Option<u16>,
}

/// An audio channel element:
/// a `single_channel_element()`,
/// `channel_pair_element()`,
/// `coupling_channel_element()` or
/// `lfe_channel_element()` (Tables 13,
/// 14,
/// 22 and 23).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Element {
    Single {
        tag: u8,
        channel: Box<ChannelStream>,
    },
    Pair(Box<ChannelPair>),
    Coupling(Box<CouplingChannel>),
    Lfe {
        tag: u8,
        channel: Box<ChannelStream>,
    },
}

impl Element {
    /// The `element_instance_tag`.
    pub fn tag(&self) -> u8 {
        match self {
            Self::Single { tag, .. } | Self::Lfe { tag, .. } => *tag,
            Self::Pair(pair) => pair.tag,
            Self::Coupling(coupling) => coupling.tag,
        }
    }
}

/// A `channel_pair_element()` (Table 14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelPair {
    pub tag: u8,
    /// `common_window`:
    /// whether the channels share an `ics_info()`.
    pub common_window: bool,
    pub ms_mask: MsMask,
    /// The left channel and the right one.
    pub channels: [ChannelStream; 2],
}

/// `ms_mask_present` and `ms_used[g][sfb]` (clause 12.1.2.1).
// In a boxed ChannelPair, whose channels are larger still.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum MsMask {
    /// `00`:
    /// M/S is used in no band,
    /// as where the channels do not share
    /// their windows.
    #[default]
    None,
    /// `01`:
    /// `ms_used[g][sfb]` of each band of each window group.
    Used([[bool; MAX_BANDS]; MAX_WINDOWS]),
    /// `10`:
    /// M/S is used in every band.
    All,
}

/// A `coupling_channel_element()` (Table 22).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CouplingChannel {
    pub tag: u8,
    /// `ind_sw_cce_flag`:
    /// whether the element is independently switched.
    pub independently_switched: bool,
    /// The elements the channel is coupled onto:
    /// `num_coupled_elements + 1`
    /// of them.
    pub targets: Vec<CouplingTarget>,
    /// `cc_domain`:
    /// whether the coupling is after the TNS decoding of the
    /// targets (1),
    /// rather than before (0).
    pub after_tns: bool,
    pub gain_element_sign: bool,
    pub gain_element_scale: u8,
    pub channel: ChannelStream,
    /// The gain element lists from the second,
    /// `num_gain_element_lists - 1`
    /// of them:
    /// the first is not sent,
    /// its gain elements being 0 (clause
    /// 12.3.3).
    pub gain_lists: Vec<GainList>,
}

/// A target of a [`CouplingChannel`] (Table 22).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CouplingTarget {
    /// `cc_target_is_cpe`.
    pub is_cpe: bool,
    /// `cc_target_tag_select`.
    pub tag: u8,
    /// `cc_l` and `cc_r`,
    /// of a pair.
    pub cc_l: bool,
    pub cc_r: bool,
}

/// A list of gain elements of a [`CouplingChannel`] (Table 22),
/// each
/// value the difference that `hcod_sf[]` codes (Table 58).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GainList {
    /// `common_gain_element[c]`.
    Common(i32),
    /// `dpcm_gain_element[c][g][sfb]` of each band of each window group of
    /// the coupling channel,
    /// 0 in those of `ZERO_HCB`,
    /// which send none.
    Bands(Box<[[i32; MAX_BANDS]; MAX_WINDOWS]>),
}

/// An `extension_payload()` of SBR:
/// `sbr_extension_data()` (ISO/IEC
/// 14496-3,
/// Table 4.67).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SbrPayload {
    /// The audio channel elements of the block before the payload's
    /// `fill_element()`.
    pub after: usize,
    /// Whether the `extension_type` is `EXT_SBR_DATA_CRC`.
    pub crc: bool,
    /// The bits of the payload after its `extension_type`,
    /// in the block.
    pub bits: Range<usize>,
}

impl<'a> RawDataBlock<'a> {
    /// Reads the `raw_data_block()` at the start of `data`,
    /// up to its
    /// `byte_alignment()`:
    /// bytes after it are left alone.
    /// Where `crc` is the
    /// state of an ADTS CRC register,
    /// the bits of the block that the CRC
    /// protects are clocked through it (clause 8.1.3.2.1).
    pub fn read(data: &'a [u8], config: Config, crc: Option<u16>) -> Result<Self, Error> {
        let mut block = Self {
            data,
            elements: Vec::new(),
            program_configs: Vec::new(),
            sbr: Vec::new(),
            len: 0,
            crc,
        };
        let mut r = BitReader::new(data);
        // The element_instance_tags of each kind of element read, by
        // id_syn_ele.
        let mut tags = [0u16; ID_PCE as usize + 1];
        let mut only_program_configs = true;
        loop {
            let id = r.read(3)?; // id_syn_ele
            if id == ID_END {
                break;
            }
            let start = r.position();
            if id != ID_DSE && id != ID_FIL {
                // Spec reading: clause 8.2.2 says that elements with tags
                // "must have a unique element_instance_tag in each
                // raw_data_block()", which could be read across kinds, so
                // that an SCE and a CPE could not both have tag 0. It is
                // read within each kind, as clause 8.2.1.1 puts it:
                // "several instances of the same syntactic element may
                // occur, but must have a different 4 bit
                // element_instance_tag. Therefore, in one raw_data_block(),
                // there can be from 0 to at most 16 instances of any
                // syntactic element".
                let tag = r.clone().read(4)?;
                let seen = &mut tags[id as usize];
                if *seen & (1 << tag) != 0 {
                    return Err(Error::invalid(
                        "an element_instance_tag repeated in a block",
                    ));
                }
                *seen |= 1 << tag;
            }
            match id {
                ID_SCE | ID_LFE => {
                    let tag = r.read(4)? as u8;
                    let mut channel = Box::<ChannelStream>::default();
                    channel.read(&mut r, config.frequency, None, config.allowed(false))?;
                    block.protect(start..r.position(), Some(ELEMENT_PROTECTED_BITS));
                    block.elements.push(match id {
                        ID_SCE => Element::Single { tag, channel },
                        _ => Element::Lfe { tag, channel },
                    });
                }
                ID_CPE => {
                    let (pair, second) = ChannelPair::read(&mut r, config)?;
                    let end = r.position();
                    block.protect(start..end, Some(ELEMENT_PROTECTED_BITS));
                    block.protect(second..end, Some(SECOND_ICS_PROTECTED_BITS));
                    block.elements.push(Element::Pair(pair));
                }
                ID_CCE => {
                    let coupling = CouplingChannel::read(&mut r, config)?;
                    block.protect(start..r.position(), Some(ELEMENT_PROTECTED_BITS));
                    block.elements.push(Element::Coupling(coupling));
                }
                ID_DSE => {
                    read_data_stream_element(&mut r)?;
                    block.protect(start..r.position(), None);
                }
                ID_PCE => {
                    // "PCE's must come before all other syntactic elements
                    // in a raw_data_block()" (clause 8.2.1.1).
                    if !only_program_configs {
                        return Err(Error::invalid(
                            "a program_config_element() after other elements",
                        ));
                    }
                    let program_config = ProgramConfig::read(&mut r)?;
                    block.protect(start..r.position(), None);
                    block.program_configs.push(program_config);
                    continue;
                }
                _ => {
                    // ID_FIL
                    let after = block.elements.len();
                    if let Some(payload) = read_fill_element(&mut r, after)? {
                        block.sbr.push(payload);
                    }
                }
            }
            only_program_configs = false;
        }
        r.byte_align();
        block.len = r.position() / 8;
        Ok(block)
    }

    /// Clocks the bits `bits` of the block through the CRC register,
    /// if
    /// the block has one:
    /// cut to `len` of them,
    /// or zero padded to it,
    /// where
    /// `len` is given.
    fn protect(&mut self, bits: Range<usize>, len: Option<usize>) {
        // Spec reading: clause 8.1.3.2.1 lists the bits that an ADTS CRC
        // protects, and the list is taken as whole: the fill elements, which
        // it does not name, are not protected, nor is `ID_END`, nor the bits
        // that align the block. The clause's "The id_syn_ele bits shall be
        // excluded from CRC protection" follows its sentences on the channel
        // elements, but is not limited to them: the `id_syn_ele` of a data
        // stream or program configuration element is excluded too.
        //
        // Spec reading: the 192 bits of an audio channel element are counted
        // from its first bit after its `id_syn_ele`, `element_instance_tag`,
        // where its syntax starts (Tables 13 and 14), rather than from the
        // `id_syn_ele`, whose bits would then be left out of them: the
        // clause's example counts the bits "of CPE", and "the 190th bit of
        // CPE" leaves 3 bits of 192 after it.
        //
        // Spec reading: the clause feeds the bits it protects "in order of
        // their appearance", and a pair's second stream, whose first 128
        // bits are protected apart from the element's first 192, appears
        // within them or after them. They are fed element by element, each
        // element's 192 bits and then a pair's 128, each part in order, which
        // the clause says of the bits it protects twice: "if the first ICS of
        // the CPE ends at the Nth bit (N<192), the first (192 – N) bits of the
        // second ICS are protected twice, each time in order of their
        // appearance"; rather than the 192 bits of every element before the
        // 128 of any pair, an order of the clause's list rather than of the
        // bits' appearance.
        //
        // Spec gap: where the first stream ends at the Nth bit with N below
        // 64, the element's 192 bits hold 192 - N bits of the second stream,
        // more than the 128 of its own pass, and the clause's "the first (192
        // – N) bits of the second ICS are protected twice" would protect all
        // of them twice; its example, of the 190th bit, fits either. The rules
        // of 192 and 128 bits are taken as what is protected, and the
        // sentence as their consequence where N is 64 or more: the second
        // pass is 128 bits, so that only they are protected twice.
        let Some(register) = self.crc else {
            return;
        };
        let len = len.unwrap_or(bits.len());
        let data = self.data;
        let bit = |i: usize| bits.contains(&i) && (data[i / 8] >> (7 - i % 8)) & 1 == 1;
        self.crc = Some(crc::update_bits(
            register,
            (bits.start..bits.start + len).map(bit),
        ));
    }

    /// The bytes the block was read from:
    /// the block,
    /// and any bytes after
    /// it.
    pub fn data(&self) -> &'a [u8] {
        self.data
    }
}

impl Config {
    /// What the `individual_channel_stream()`s of an element may hold,
    /// where `intensity` allows the intensity codebooks.
    fn allowed(self, intensity: bool) -> Allowed {
        Allowed { intensity }
    }
}

impl ChannelPair {
    /// Reads a `channel_pair_element()` after its `id_syn_ele`,
    /// and gives
    /// it with the position of its second `individual_channel_stream()`.
    fn read(r: &mut BitReader<'_>, config: Config) -> Result<(Box<Self>, usize), Error> {
        let mut pair = Box::new(Self {
            tag: r.read(4)? as u8,
            common_window: r.read_bool()?,
            ms_mask: MsMask::None,
            channels: Default::default(),
        });
        let mut common = None;
        if pair.common_window {
            let info = IcsInfo::read(r, config.frequency)?;
            pair.ms_mask = match r.read(2)? {
                0 => MsMask::None,
                1 => {
                    let mut ms_used = [[false; MAX_BANDS]; MAX_WINDOWS];
                    for group in &mut ms_used[..info.group_lengths().len()] {
                        for used in &mut group[..info.max_sfb] {
                            *used = r.read_bool()?;
                        }
                    }
                    MsMask::Used(ms_used)
                }
                2 => MsMask::All,
                _ => return Err(Error::invalid("a reserved ms_mask_present")),
            };
            common = Some(info);
        }
        let [left, right] = &mut pair.channels;
        left.read(r, config.frequency, common.as_ref(), config.allowed(false))?;
        let second = r.position();
        let intensity = config.allowed(pair.common_window);
        right.read(r, config.frequency, common.as_ref(), intensity)?;
        Ok((pair, second))
    }
}

impl CouplingChannel {
    /// Reads a `coupling_channel_element()` after its `id_syn_ele`.
    fn read(r: &mut BitReader<'_>, config: Config) -> Result<Box<Self>, Error> {
        let tag = r.read(4)? as u8;
        let independently_switched = r.read_bool()?;
        let num_coupled_elements = r.read(3)? as usize;
        let mut num_gain_element_lists = 0;
        let mut targets = Vec::with_capacity(num_coupled_elements + 1);
        for _ in 0..=num_coupled_elements {
            num_gain_element_lists += 1;
            let mut target = CouplingTarget {
                is_cpe: r.read_bool()?,
                tag: r.read(4)? as u8,
                cc_l: false,
                cc_r: false,
            };
            if target.is_cpe {
                target.cc_l = r.read_bool()?;
                target.cc_r = r.read_bool()?;
                if target.cc_l && target.cc_r {
                    num_gain_element_lists += 1;
                }
            }
            targets.push(target);
        }
        let mut coupling = Box::new(Self {
            tag,
            independently_switched,
            targets,
            after_tns: r.read_bool()?,
            gain_element_sign: r.read_bool()?,
            gain_element_scale: r.read(2)? as u8,
            channel: ChannelStream::default(),
            gain_lists: Vec::with_capacity(num_gain_element_lists - 1),
        });
        let channel = &mut coupling.channel;
        channel.read(r, config.frequency, None, config.allowed(false))?;
        for _ in 1..num_gain_element_lists {
            // common_gain_element_present[c], but in an independently
            // switched element, which sends only common gains.
            let common = independently_switched || r.read_bool()?;
            let list = if common {
                GainList::Common(huffman::scalefactor(r)?)
            } else {
                // Spec reading: Table 22 prints `if (sfb_cb[g][sfb] !=
                // ZERO_HCB);`, whose semicolon would read a gain element
                // in every band. The semicolon is taken as a misprint, as
                // Table 4.9 of ISO/IEC 14496-3 prints the condition
                // without it, and clause 12.3.3 decodes no gain element
                // in a band of ZERO_HCB.
                let mut gains = Box::new([[0; MAX_BANDS]; MAX_WINDOWS]);
                let info = &channel.info;
                let groups = channel.band_types.iter().zip(gains.iter_mut());
                for (types, gains) in groups.take(info.group_lengths().len()) {
                    let bands = types.iter().zip(gains.iter_mut()).take(info.max_sfb);
                    for (_, gain) in bands.filter(|&(&cb, _)| cb != Codebook::ZERO) {
                        *gain = huffman::scalefactor(r)?;
                    }
                }
                GainList::Bands(gains)
            };
            coupling.gain_lists.push(list);
        }
        Ok(coupling)
    }
}

/// Reads a `data_stream_element()` (Table 24) after its `id_syn_ele`,
/// and
/// skips its bytes,
/// which carry no audio.
fn read_data_stream_element(r: &mut BitReader<'_>) -> Result<(), Error> {
    r.skip(4)?; // element_instance_tag
    let data_byte_align_flag = r.read_bool()?;
    let mut cnt = r.read(8)? as usize; // count
    if cnt == 255 {
        cnt += r.read(8)? as usize; // esc_count
    }
    if data_byte_align_flag {
        r.byte_align();
    }
    r.skip(8 * cnt) // data_stream_byte
}

/// Reads a `fill_element()` (Table 26) after its `id_syn_ele`,
/// and gives
/// its `extension_payload()` where it is SBR's,
/// `after` the audio channel
/// elements of the block before it.
/// Others are skipped,
/// as this decoder
/// uses none.
fn read_fill_element(r: &mut BitReader<'_>, after: usize) -> Result<Option<SbrPayload>, Error> {
    // Spec reading: the standard gives two lengths for a `count` of 15.
    // Table 26 reads `cnt = count; if (cnt == 15) cnt += esc_count - 1;`,
    // as does Table 4.13 of ISO/IEC 14496-3; but clause 8.7.2, and clause
    // 4.5.2.1.5.3 of ISO/IEC 14496-3, say that `count` "is incremented with
    // the value of esc_count if count equals 15", one more. The tables'
    // is taken. Settled by decoding with ffmpeg and FAAD2 (black box), in
    // chelys: both decode streams whose SBR payloads take esc_count so, and
    // the band SBR reconstructs from them at the original's energies;
    // chelys's conformance test
    // `ffmpeg_and_faad_read_the_escaped_length_of_sbr_payloads`.
    let mut cnt = r.read(4)? as usize; // count
    if cnt == 15 {
        // cnt += esc_count - 1, from a count of 15: never below 14.
        cnt = 14 + r.read(8)? as usize; // esc_count
    }
    // Spec reading: the element is `cnt` bytes after its count, which ISO/IEC
    // 14496-3 defines as the total length in bytes of all its
    // extension_payload()s (clause 4.5.2.1.5.2), as each payload returns
    // the bytes it reads; and a payload of SBR is all of its element,
    // which "shall not contain any other extension_payload" (the same
    // clause, and clause 8.8.4). So the first extension_type tells whether
    // the element is SBR's, and the element is skipped by its length
    // otherwise.
    let start = r.position();
    let end = start + 8 * cnt;
    if end - start > r.remaining() {
        return Err(Error::Truncated);
    }
    let mut payload = None;
    if cnt > 0 {
        let extension_type = r.read(4)?;
        if extension_type == EXT_SBR_DATA || extension_type == EXT_SBR_DATA_CRC {
            payload = Some(SbrPayload {
                after,
                crc: extension_type == EXT_SBR_DATA_CRC,
                bits: r.position()..end,
            });
        }
    }
    r.skip(end - r.position())?;
    Ok(payload)
}

/// Reads the `raw_data_block()`s of an ADTS frame,
/// and checks the CRCs
/// that protect them,
/// if any.
/// Bytes after a block,
/// before where the frame
/// says that the next block or the frame ends,
/// are ignored.
pub fn adts_blocks<'a>(frame: &Frame<'a>) -> Result<Vec<RawDataBlock<'a>>, Error> {
    let header = frame.header();
    let config = Config {
        frequency: SamplingFrequency::for_rate(header.sample_rate()),
    };
    // Spec gap: the frame's syntax holds nothing after a block (Table 5),
    // whose bytes end where aac_frame_length, or a raw_data_block_position,
    // says, but the standard does not say what a decoder does with bytes
    // between the two. They are ignored, as the frame delimits the block.
    // Settled by decoding with ffmpeg and FAAD2 (black box): both give the
    // samples of frames as they give them without such bytes; the test is
    // `ffmpeg_and_faad_ignore_bytes_after_a_block`.
    match frame.raw_data_blocks() {
        RawDataBlocks::Single { block, crc_check } => {
            // adts_error_check() protects the header first.
            let register = crc_check.map(|_| crc::crc16(frame.header_bytes().iter().copied()));
            let read = RawDataBlock::read(block, config, register)?;
            if read.crc != *crc_check {
                return Err(Error::invalid("the crc_check of adts_error_check()"));
            }
            Ok(vec![read])
        }
        RawDataBlocks::Delimited(blocks) => (blocks.iter())
            .map(|(block, crc_check)| {
                let read = RawDataBlock::read(block, config, Some(crc::INITIAL))?;
                if read.crc != Some(crc_check) {
                    return Err(Error::invalid(
                        "the crc_check of adts_raw_data_block_error_check()",
                    ));
                }
                Ok(read)
            })
            .collect(),
        RawDataBlocks::Contiguous { data, blocks } => {
            let mut read = Vec::with_capacity(*blocks);
            let mut rest = *data;
            for _ in 0..*blocks {
                let block = RawDataBlock::read(rest, config, None)?;
                rest = &rest[block.len..];
                read.push(block);
            }
            Ok(read)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program_config::tests::bytes;

    const CONFIG: Config = Config {
        frequency: SamplingFrequency::Hz48000,
    };

    fn read(digits: &str) -> Result<RawDataBlock<'static>, Error> {
        let data = bytes(digits).leak();
        RawDataBlock::read(data, CONFIG, None)
    }

    /// An `individual_channel_stream()` of a silent long window,
    /// of global
    /// gain 100 and no bands.
    const SILENT: &str = "01100100 0 00 0 000000 0 0 0 0";

    #[test]
    fn reads_elements_up_to_the_end_and_its_alignment() {
        // SCE tag 1, CPE tag 1 with its own windows, LFE tag 0, END.
        let digits = [
            "000 0001",
            SILENT,
            "001 0001 0",
            SILENT,
            SILENT,
            "011 0000",
            SILENT,
            "111",
        ]
        .concat();
        let block = read(&[&digits, "11111111"].concat()).unwrap();
        let tags: Vec<_> = block.elements.iter().map(Element::tag).collect();
        assert_eq!(tags, [1, 1, 0]);
        assert!(matches!(block.elements[0], Element::Single { .. }));
        assert!(matches!(block.elements[2], Element::Lfe { .. }));
        let Element::Pair(pair) = &block.elements[1] else {
            panic!();
        };
        assert!(!pair.common_window);
        assert_eq!(pair.ms_mask, MsMask::None);
        assert_eq!(block.len, (digits.replace(' ', "").len()).div_ceil(8));
        assert_eq!(read(&digits[..digits.len() - 1]), Err(Error::Truncated));
    }

    #[test]
    fn a_common_window_carries_the_ms_mask() {
        // CPE tag 0, common_window, ics_info of 2 long bands, then
        // ms_mask_present 1 and two ms_used; each channel with sections of
        // zero.
        let common = "0 00 0 000010 0";
        let channel = "01100100 0000 00010 0 0 0";
        let digits = ["001 0000 1", common, "01 10", channel, channel, "111"].concat();
        let block = read(&digits).unwrap();
        let Element::Pair(pair) = &block.elements[0] else {
            panic!();
        };
        assert!(pair.common_window);
        let MsMask::Used(ms_used) = &pair.ms_mask else {
            panic!("{:?}", pair.ms_mask);
        };
        assert_eq!(ms_used[0][..3], [true, false, false]);
        assert_eq!(pair.channels[1].info.max_sfb, 2);
        let all = ["001 0000 1", common, "10", channel, channel, "111"].concat();
        let Element::Pair(pair) = &read(&all).unwrap().elements[0] else {
            panic!();
        };
        assert_eq!(pair.ms_mask, MsMask::All);
        let reserved = ["001 0000 1", common, "11", channel, channel, "111"].concat();
        assert_eq!(
            read(&reserved),
            Err(Error::invalid("a reserved ms_mask_present"))
        );
        // Intensity, in the right channel of a common window, and not in
        // the left.
        let intensity = "01100100 1111 00010 0 0 0 0 0";
        let right = ["001 0000 1", common, "00", channel, intensity, "111"].concat();
        let Element::Pair(pair) = &read(&right).unwrap().elements[0] else {
            panic!();
        };
        assert_eq!(pair.channels[1].band_types[0][1], Codebook::INTENSITY);
        let left = ["001 0000 1", common, "00", intensity, channel, "111"].concat();
        assert!(read(&left).is_err());
    }

    #[test]
    fn tags_are_unique_within_each_kind() {
        let sce = |tag: &str| ["000 ", tag, " ", SILENT].concat();
        assert!(read(&[sce("0000"), sce("0001"), "111".into()].concat()).is_ok());
        assert_eq!(
            read(&[sce("0011"), sce("0011"), "111".into()].concat()),
            Err(Error::invalid(
                "an element_instance_tag repeated in a block"
            ))
        );
        // An LFE may share an SCE's tag.
        let lfe = ["011 0011 ", SILENT].concat();
        assert!(read(&[sce("0011"), lfe, "111".into()].concat()).is_ok());
    }

    /// A program_config_element() at bit `position` of a block,
    /// of one SCE:
    /// 39 bits after its id_syn_ele,
    /// its alignment,
    /// and an empty comment.
    fn pce(position: usize) -> String {
        let fields = "0000 01 0011 0001 0000 0000 00 000 0000 0 0 0 0 0000";
        let align = (8 - (position + 3 + 39) % 8) % 8;
        ["101 ", fields, &"0".repeat(align), " 00000000"].concat()
    }

    #[test]
    fn program_configs_come_first() {
        let first = [pce(0), "000 0000".into(), SILENT.into(), "111".into()].concat();
        let block = read(&first).unwrap();
        assert_eq!(block.program_configs.len(), 1);
        assert_eq!(block.program_configs[0].channels(), 1);
        let sce = ["000 0000 ", SILENT].concat();
        let after = sce.replace(' ', "").len();
        let late = [sce, pce(after), "111".into()].concat();
        assert_eq!(
            read(&late),
            Err(Error::invalid(
                "a program_config_element() after other elements"
            ))
        );
    }

    #[test]
    fn data_streams_are_skipped_aligned_to_the_block() {
        // After an empty fill element of 7 bits, a DSE of tag 2,
        // data_byte_align_flag, count 2: 23 bits, then 1 to align, two
        // bytes, and an SCE.
        let digits = ["110 0000", "100 0010 1 00000010", "0", "10100101 00111100"].concat();
        let block = read(&[&digits, " 000 0000 ", SILENT, " 111"].concat()).unwrap();
        assert_eq!(block.elements.len(), 1);
        // count 255 and an esc_count of 1: 256 bytes, unaligned.
        let long = ["100 0010 0 11111111 00000001", &"0".repeat(8 * 256), "111"].concat();
        assert_eq!(
            read(&long).unwrap().len,
            (3 + 4 + 1 + 16 + 2048 + 3usize).div_ceil(8)
        );
    }

    #[test]
    fn fill_elements_give_their_sbr_payloads() {
        // An SCE, then a fill element of 3 bytes of EXT_SBR_DATA_CRC; a
        // fill element of EXT_FILL_DATA; and one of no bytes.
        let sce = ["000 0000 ", SILENT].concat();
        let start = sce.replace(' ', "").len() + 3 + 4;
        let digits = [
            sce.as_str(),
            "110 0011 1110 0101 10100101 11110000",
            "110 0010 0001 0000 10100101",
            "110 0000",
            "111",
        ]
        .concat();
        let block = read(&digits).unwrap();
        assert_eq!(
            block.sbr,
            [SbrPayload {
                after: 1,
                crc: true,
                bits: start + 4..start + 24,
            }]
        );
        // count 15 and an esc_count of 2: 16 bytes.
        let escaped = ["110 1111 00000010 1101", &"0".repeat(8 * 16 - 4), "111"].concat();
        let block = read(&escaped).unwrap();
        assert_eq!(block.sbr[0].bits, 3 + 4 + 8 + 4..3 + 4 + 8 + 128);
        assert_eq!(block.sbr[0].after, 0);
        // An esc_count of 0: 14 bytes.
        let zero = ["110 1111 00000000 1101", &"0".repeat(8 * 14 - 4), "111"].concat();
        assert_eq!(read(&zero).unwrap().sbr[0].bits.end, 3 + 4 + 8 + 112);
        assert_eq!(read("110 0011 1101 0000"), Err(Error::Truncated));
    }

    #[test]
    fn coupling_channels_read_their_gain_lists() {
        // CCE tag 0, dependently switched, two targets: an SCE of tag 1,
        // and a CPE of tag 2 with cc_l and cc_r: three lists. cc_domain,
        // gain_element_sign, gain_element_scale 3. A channel of one band of
        // codebook 1, then for lists 1 and 2: a common gain of +1, and a
        // band's gain of -1.
        let digits = [
            "010 0000 0 001",
            "0 0001",
            "1 0010 1 1",
            "1 0 11",
            "01100100 0 00 0 000001 0 0001 00001 0 0 0 0 0",
            "1 1010",
            "0 100",
            "111",
        ]
        .concat();
        let block = read(&digits).unwrap();
        let Element::Coupling(coupling) = &block.elements[0] else {
            panic!();
        };
        assert_eq!(coupling.targets.len(), 2);
        assert!(coupling.targets[1].cc_l && coupling.targets[1].cc_r);
        assert!(coupling.after_tns && !coupling.gain_element_sign);
        assert_eq!(coupling.gain_element_scale, 3);
        assert_eq!(coupling.gain_lists.len(), 2);
        assert_eq!(coupling.gain_lists[0], GainList::Common(1));
        let GainList::Bands(gains) = &coupling.gain_lists[1] else {
            panic!();
        };
        assert_eq!(gains[0][..2], [-1, 0]);
    }

    /// The CRC of a string of binary digits,
    /// from the initial state.
    fn crc_of(digits: &str) -> u16 {
        crc::update_bits(crc::INITIAL, digits.chars().map(|c| c == '1'))
    }

    #[test]
    fn crcs_protect_elements_by_clause_8_1_3_2_1() {
        // A silent SCE is 26 bits after its id_syn_ele, padded to 192; the
        // fill element after it is not protected.
        let sce = ["0000", SILENT].concat().replace(' ', "");
        let digits = ["000", &sce, "110 0001 0001 0000", "111"].concat();
        let data = bytes(&digits);
        let block = RawDataBlock::read(&data, CONFIG, Some(crc::INITIAL)).unwrap();
        let protected = [sce.as_str(), &"0".repeat(192 - sce.len())].concat();
        assert_eq!(block.crc, Some(crc_of(&protected)));
        // A pair of silent channels without a common window is 49 bits,
        // padded to 192, its second stream from its 28th, whose 22 bits
        // are protected again, padded to 128. A data stream element is
        // protected whole, but its id_syn_ele.
        let ics = SILENT.replace(' ', "");
        let cpe = ["0000 0", &ics, &ics].concat().replace(' ', "");
        let dse = "0010 0 00000001 11001100";
        let digits = ["001", &cpe, "100", dse, "111"].concat();
        let data = bytes(&digits);
        let block = RawDataBlock::read(&data, CONFIG, Some(crc::INITIAL)).unwrap();
        let protected = [
            cpe.as_str(),
            &"0".repeat(192 - cpe.len()),
            &ics,
            &"0".repeat(128 - ics.len()),
            &dse.replace(' ', ""),
        ]
        .concat();
        assert_eq!(block.crc, Some(crc_of(&protected)));
        // Without a register, none.
        assert_eq!(RawDataBlock::read(&data, CONFIG, None).unwrap().crc, None);
    }

    /// Where a pair's first stream ends before bit 64 of the element,
    /// the
    /// second stream's 128 bits are fed after the element's 192,
    /// though
    /// they lie within them.
    #[test]
    fn a_second_stream_within_the_first_192_bits_is_fed_again() {
        // A silent first stream, then a second of global gain 100 and three
        // long bands of codebook 11 coding 6 pairs of (16, 16) and escapes
        // of 8191: the element runs well past 192 bits.
        let first = SILENT.replace(' ', "");
        let escape = "111111110111111111111";
        let pair = "00100 00".to_owned() + escape + escape; // index 288
        let second = [
            "01100100 0 00 0 000011 0",
            "1011 00011",
            "000",
            "0 0 0",
            &pair.repeat(6),
        ]
        .concat()
        .replace(' ', "");
        let cpe = ["00000", &first, &second].concat();
        assert!(cpe.len() > 192 + 64);
        let data = bytes(&["001", &cpe, "111"].concat());
        let block = RawDataBlock::read(&data, CONFIG, Some(crc::INITIAL)).unwrap();
        let protected = [&cpe[..192], &second[..128]].concat();
        assert_eq!(block.crc, Some(crc_of(&protected)));
    }

    /// The bytes of an ADTS frame of MPEG-4 AAC LC in mono at 48 kHz,
    /// with
    /// `protection_absent` as given,
    /// of `blocks` blocks,
    /// followed by
    /// `rest`,
    /// the frame's length counting them.
    fn frame(protection_absent: bool, blocks: usize, rest: &[u8]) -> Vec<u8> {
        let header = format!(
            "111111111111 0 00 {} 01 0011 0 001 0 0 0 0 {:013b} 11111111111 {:02b}",
            u8::from(protection_absent),
            7 + rest.len(),
            blocks - 1,
        );
        [bytes(&header), rest.to_vec()].concat()
    }

    /// A block of a silent SCE of tag `tag`:
    /// 32 bits,
    /// so 4 whole bytes.
    fn silent_block(tag: u8) -> Vec<u8> {
        bytes(&format!("000 {tag:04b} {SILENT} 111"))
    }

    #[test]
    fn adts_frames_give_their_blocks() {
        let block = silent_block(0);
        let data = frame(true, 1, &block);
        let blocks = adts_blocks(&Frame::parse(&data).unwrap()).unwrap();
        assert_eq!(blocks.len(), 1);
        assert_eq!((blocks[0].len, blocks[0].crc), (4, None));
        // Bytes after the block are ignored.
        let data = frame(true, 1, &[&block[..], &[0, 0x55]].concat());
        let blocks = adts_blocks(&Frame::parse(&data).unwrap()).unwrap();
        assert_eq!((blocks.len(), blocks[0].len), (1, 4));
        // Two blocks one after the other, whose tags tell them apart.
        let data = frame(true, 2, &[silent_block(1), silent_block(2)].concat());
        let blocks = adts_blocks(&Frame::parse(&data).unwrap()).unwrap();
        let tags: Vec<_> = blocks.iter().map(|b| b.elements[0].tag()).collect();
        assert_eq!(tags, [1, 2]);
        let data = frame(
            true,
            2,
            &[silent_block(1), silent_block(2), vec![0]].concat(),
        );
        let blocks = adts_blocks(&Frame::parse(&data).unwrap()).unwrap();
        let tags: Vec<_> = blocks.iter().map(|b| b.elements[0].tag()).collect();
        assert_eq!(tags, [1, 2]);
    }

    #[test]
    fn adts_crcs_protect_the_header_and_the_block() {
        let block = silent_block(0);
        // The header, then the 26 bits of the SCE after its id_syn_ele,
        // padded to 192.
        let header = &frame(false, 1, &[0; 6])[..7];
        let sce: Vec<bool> = (3..29)
            .map(|i| (block[i / 8] >> (7 - i % 8)) & 1 == 1)
            .chain(std::iter::repeat_n(false, 192 - 26))
            .collect();
        let crc = crc::update_bits(crc::crc16(header.iter().copied()), sce.iter().copied());
        let data = frame(false, 1, &[&crc.to_be_bytes()[..], &block].concat());
        let blocks = adts_blocks(&Frame::parse(&data).unwrap()).unwrap();
        assert_eq!(blocks[0].crc, Some(crc));
        let wrong = frame(false, 1, &[&(crc ^ 1).to_be_bytes()[..], &block].concat());
        assert_eq!(
            adts_blocks(&Frame::parse(&wrong).unwrap()),
            Err(Error::invalid("the crc_check of adts_error_check()"))
        );
        // Two blocks, at 0 and 6, each followed by the CRC of its SCE
        // alone, after a header whose CRC covers it and the position.
        let crc = crc::update_bits(crc::INITIAL, sce.iter().copied());
        let delimited = |crc_check: u16| {
            let mut rest = vec![0, 6];
            let header = frame(false, 2, &[0; 2 + 2 + 12]);
            let header_crc = crc::crc16(header[..7].iter().chain(&rest).copied());
            rest.extend(header_crc.to_be_bytes());
            for _ in 0..2 {
                rest.extend(&block);
                rest.extend(crc_check.to_be_bytes());
            }
            frame(false, 2, &rest)
        };
        let data = delimited(crc);
        assert_eq!(adts_blocks(&Frame::parse(&data).unwrap()).unwrap().len(), 2);
        let data = delimited(crc ^ 0x8000);
        assert_eq!(
            adts_blocks(&Frame::parse(&data).unwrap()),
            Err(Error::invalid(
                "the crc_check of adts_raw_data_block_error_check()"
            ))
        );
    }
}
