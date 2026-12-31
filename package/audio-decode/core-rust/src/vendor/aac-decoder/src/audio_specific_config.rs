// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The `AudioSpecificConfig()` of ISO/IEC 14496-3 (Table 1.19),
//! with its
//! `GASpecificConfig()` (Table 4.1).

use crate::bitstream::BitReader;
use crate::program_config::ProgramConfig;
use crate::{Error, Unsupported, channel_configuration, sampling_frequency};

/// `audioObjectType` of AAC LC (ISO/IEC 14496-3,
/// Table 1.21).
const AAC_LC: u32 = 2;

/// `audioObjectType` of SBR.
const SBR: u32 = 5;

/// `audioObjectType` of PS.
const PS: u32 = 29;

/// The `extensionIdentifier` that starts the backward compatible signalling
/// of SBR (ISO/IEC 14496-3,
/// clause 1.6.5.2).
const SBR_SYNC: u32 = 0x2b7;

/// The `extensionIdentifier` that starts the backward compatible signalling
/// of PS (clause 1.6.6.2).
const PS_SYNC: u32 = 0x548;

/// The configuration of an MPEG-4 audio stream,
/// as a container gives it
/// beside the stream's `raw_data_block()`s:
/// the `AudioSpecificConfig()` of
/// ISO/IEC 14496-3.
///
/// It describes AAC LC,
/// alone or with SBR,
/// or with SBR and PS,
/// in frames of
/// 1024 samples.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioSpecificConfig {
    sample_rate: u32,
    channel_configuration: u8,
    program_config: Option<ProgramConfig>,
    channels: usize,
    sbr: Sbr,
    ps: Ps,
}

/// What an [`AudioSpecificConfig`] says of spectral band replication (SBR).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sbr {
    /// It does not say:
    /// the stream may carry SBR data,
    /// which doubles the
    /// sampling frequency of the output,
    /// or may not.
    Unsignalled,
    /// The stream carries no SBR data.
    Absent,
    /// The stream carries SBR data,
    /// and the output has this sampling
    /// frequency.
    Present { sample_rate: u32 },
}

/// What an [`AudioSpecificConfig`] says of parametric stereo (PS).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ps {
    /// It does not say:
    /// a stream that carries SBR data in one channel may
    /// carry PS data,
    /// which makes it two,
    /// or may not.
    Unsignalled,
    /// The stream carries no PS data.
    Absent,
    /// The stream carries PS data.
    Present,
}

impl AudioSpecificConfig {
    /// Reads the `AudioSpecificConfig()` that `data` holds,
    /// all of it:
    /// the
    /// signalling of SBR and PS that may follow the configuration of AAC is
    /// read where `data` has room for it.
    ///
    /// Fails with [`Error::Unsupported`] for an audio object type other than
    /// AAC LC,
    /// or SBR or PS over it,
    /// and for frames of 960 samples.
    pub fn parse(data: &[u8]) -> Result<Self, Error> {
        let mut r = BitReader::new(data);
        let mut object_type = audio_object_type(&mut r)?;
        let sample_rate = sampling_frequency(&mut r)?;
        let channel_configuration = r.read(4)?;
        let default_channels = channel_configuration::channels(channel_configuration);
        if channel_configuration != 0 && default_channels.is_none() {
            return Err(Error::invalid("a reserved channelConfiguration"));
        }
        let mut sbr = Sbr::Unsignalled;
        let mut ps = Ps::Unsignalled;
        // Hierarchical signalling, 2.A, where extensionAudioObjectType is
        // set to SBR's.
        let hierarchical = object_type == SBR || object_type == PS;
        if hierarchical {
            if object_type == PS {
                ps = Ps::Present;
            }
            sbr = Sbr::Present {
                // extensionSamplingFrequencyIndex
                sample_rate: sampling_frequency(&mut r)?,
            };
            object_type = audio_object_type(&mut r)?;
        }
        if object_type != AAC_LC {
            return Err(Error::Unsupported(Unsupported::ObjectType(
                object_type as u8,
            )));
        }
        // GASpecificConfig()
        if r.read_bool()? {
            // frameLengthFlag
            return Err(Error::Unsupported(Unsupported::FrameLength(960)));
        }
        if r.read_bool()? {
            // dependsOnCoreCoder
            //
            // Spec reading: ISO/IEC 14496-3 describes the core coder, and the
            // coreCoderDelay that would follow, only for a scalable
            // configuration (clause 4.5.1.1), which AAC LC is not. A stream
            // that sets it is taken to need a core coder that this decoder
            // does not have, rather than decoded without one.
            return Err(Error::Unsupported(Unsupported::CoreCoder));
        }
        if r.read_bool()? {
            // extensionFlag: "Shall be '0' for audio object types 1, 2, 3,
            // 4, 6, 7" (clause 4.5.1.1).
            return Err(Error::invalid("extensionFlag of AAC LC"));
        }
        let program_config = match channel_configuration {
            0 => Some(ProgramConfig::read(&mut r)?),
            _ => None,
        };
        let channels = match &program_config {
            Some(program_config) => program_config.channels(),
            None => default_channels.unwrap_or(0),
        };
        // AAC LC has neither layerNr nor epConfig.
        //
        // Backward compatible signalling, 2.B. bits_to_decode() is what is
        // left of `data`, whose length is the length that a system conveys
        // (clause 1.6.3.10).
        //
        // Spec reading: Table 1.19 guards only the extensionAudioObjectType
        // by the bits left, not the fields of SBR after it. Where `data`
        // ends within them, the signalling is cut short, and the
        // configuration is refused as truncated rather than read as if it
        // did not signal SBR.
        if r.remaining() >= 11 && r.read(11)? == SBR_SYNC && !hierarchical && r.remaining() >= 5 {
            // extensionAudioObjectType.
            //
            // Spec reading: Table 1.19 reads further fields after that of ER
            // BSAC, 22, the SBR of ER BSAC (clause 1.6.3.16). They do not
            // apply to AAC LC, and are not read, nor anything after them.
            if audio_object_type(&mut r)? == SBR {
                sbr = match r.read_bool()? {
                    // sbrPresentFlag
                    true => Sbr::Present {
                        // extensionSamplingFrequencyIndex
                        sample_rate: sampling_frequency(&mut r)?,
                    },
                    false => Sbr::Absent,
                };
                if r.remaining() >= 12 && r.read(11)? == PS_SYNC {
                    // psPresentFlag
                    ps = if r.read_bool()? {
                        Ps::Present
                    } else {
                        Ps::Absent
                    };
                }
            }
        }
        // What may follow is the configuration of MPEG Surround or SAOC,
        // which "Decoders that do not support the extension tool can ignore"
        // (clause 1.6.3.11).
        if ps == Ps::Present && sbr == Sbr::Absent {
            // Spec gap: the syntax lets psPresentFlag be 1 where
            // sbrPresentFlag is 0, but PS data is carried in SBR data
            // (clause 1.6.6.2): the two contradict each other.
            return Err(Error::invalid("psPresentFlag 1 with sbrPresentFlag 0"));
        }
        Ok(Self {
            sample_rate,
            channel_configuration: channel_configuration as u8,
            program_config,
            channels,
            sbr,
            ps,
        })
    }

    /// The sampling frequency of the AAC LC,
    /// in Hz:
    /// that of the output,
    /// unless SBR raises it.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// The `channelConfiguration`:
    /// the number of a configuration of
    /// channels that ISO/IEC 14496-3 lists,
    /// or 0,
    /// where the
    /// [`program_config`](Self::program_config) gives them.
    pub fn channel_configuration(&self) -> u8 {
        self.channel_configuration
    }

    /// The `program_config_element()` that gives the channels where the
    /// [`channel_configuration`](Self::channel_configuration) is 0.
    pub fn program_config(&self) -> Option<&ProgramConfig> {
        self.program_config.as_ref()
    }

    /// The channels of the AAC LC,
    /// low frequency enhancement channels among
    /// them:
    /// those of the output,
    /// unless PS makes one channel two.
    pub fn channels(&self) -> usize {
        self.channels
    }

    pub fn sbr(&self) -> Sbr {
        self.sbr
    }

    pub fn ps(&self) -> Ps {
        self.ps
    }
}

/// Reads `GetAudioObjectType()` (Table 1.20).
fn audio_object_type(r: &mut BitReader<'_>) -> Result<u32, Error> {
    match r.read(5)? {
        31 => Ok(32 + r.read(6)?), // audioObjectTypeExt
        object_type => Ok(object_type),
    }
}

/// Reads a `samplingFrequencyIndex`,
/// and the `samplingFrequency` that
/// follows its escape value,
/// and gives the sampling frequency in Hz:
/// as
/// `extensionSamplingFrequencyIndex` and `extensionSamplingFrequency` too.
fn sampling_frequency(r: &mut BitReader<'_>) -> Result<u32, Error> {
    match r.read(4)? {
        0xf => match r.read(24)? {
            // Spec gap: ISO/IEC 14496-3 does not bound samplingFrequency.
            // A frequency of 0 Hz has no samples to decode, and is taken as
            // invalid.
            0 => Err(Error::invalid("a samplingFrequency of 0")),
            hz => Ok(hz),
        },
        index => sampling_frequency::mpeg4(index)
            .ok_or(Error::invalid("a reserved samplingFrequencyIndex")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program_config::tests::bytes;

    fn parse(digits: &str) -> Result<AudioSpecificConfig, Error> {
        AudioSpecificConfig::parse(&bytes(digits))
    }

    #[test]
    fn reads_aac_lc() {
        // audioObjectType, samplingFrequencyIndex, channelConfiguration,
        // frameLengthFlag, dependsOnCoreCoder, extensionFlag.
        let config = parse("00010 0011 0010 0 0 0").unwrap();
        assert_eq!(config.sample_rate(), 48_000);
        assert_eq!(config.channel_configuration(), 2);
        assert_eq!(config.channels(), 2);
        assert_eq!(config.program_config(), None);
        assert_eq!(config.sbr(), Sbr::Unsignalled);
        assert_eq!(config.ps(), Ps::Unsignalled);
    }

    #[test]
    fn reads_an_escaped_sampling_frequency_and_type() {
        let config = parse("00010 1111 000000000000011111010000 0001 000").unwrap();
        assert_eq!(config.sample_rate(), 2_000);
        assert_eq!(config.channels(), 1);
        assert_eq!(
            parse("00010 1111 000000000000000000000000 0001 000"),
            Err(Error::invalid("a samplingFrequency of 0"))
        );
        // AAC ELD, 39, through audioObjectTypeExt.
        assert_eq!(
            parse("11111 000111 0011 0001 000"),
            Err(Error::Unsupported(Unsupported::ObjectType(39)))
        );
    }

    #[test]
    fn reads_hierarchical_signalling() {
        // SBR: extensionSamplingFrequencyIndex, then AAC LC's object type.
        let config = parse("00101 0110 0010 0011 00010 000").unwrap();
        assert_eq!(config.sample_rate(), 24_000);
        assert_eq!(
            config.sbr(),
            Sbr::Present {
                sample_rate: 48_000
            }
        );
        assert_eq!(config.ps(), Ps::Unsignalled);
        let config = parse("11101 0110 0001 0011 00010 000").unwrap();
        assert_eq!(
            config.sbr(),
            Sbr::Present {
                sample_rate: 48_000
            }
        );
        assert_eq!(config.ps(), Ps::Present);
        assert_eq!(config.channels(), 1);
        // Over AAC Main.
        assert_eq!(
            parse("00101 0110 0010 0011 00001 000"),
            Err(Error::Unsupported(Unsupported::ObjectType(1)))
        );
    }

    #[test]
    fn reads_backward_compatible_signalling() {
        let lc = "00010 0110 0001 000";
        let sync = "01010110111";
        // sbrPresentFlag 1 and its extensionSamplingFrequencyIndex.
        let config = parse(&[lc, sync, "00101 1 0011"].concat()).unwrap();
        assert_eq!(
            config.sbr(),
            Sbr::Present {
                sample_rate: 48_000
            }
        );
        assert_eq!(config.ps(), Ps::Unsignalled);
        let config = parse(&[lc, sync, "00101 0"].concat()).unwrap();
        assert_eq!(config.sbr(), Sbr::Absent);
        assert_eq!(config.ps(), Ps::Unsignalled);
        // Then PS's extensionIdentifier and psPresentFlag.
        let ps_sync = "10101001000";
        let config = parse(&[lc, sync, "00101 1 0011", ps_sync, "1"].concat()).unwrap();
        assert_eq!(
            config.sbr(),
            Sbr::Present {
                sample_rate: 48_000
            }
        );
        assert_eq!(config.ps(), Ps::Present);
        let config = parse(&[lc, sync, "00101 1 0011", ps_sync, "0"].concat()).unwrap();
        assert_eq!(config.ps(), Ps::Absent);
        assert_eq!(
            parse(&[lc, sync, "00101 0", ps_sync, "1"].concat()),
            Err(Error::invalid("psPresentFlag 1 with sbrPresentFlag 0"))
        );
        // Another extensionIdentifier, of MPEG Surround, is ignored.
        let config = parse(&[lc, "11101101010 1"].concat()).unwrap();
        assert_eq!(config.sbr(), Sbr::Unsignalled);
    }

    /// Each extension is read only where the bits left can hold it.
    #[test]
    fn reads_extensions_where_bits_to_decode_has_room() {
        // 16 bits: the 3 after the configuration are padding.
        let config = parse("00010 0110 0001 000 101").unwrap();
        assert_eq!(config.sbr(), Sbr::Unsignalled);
        // 11 bits after the extensionSamplingFrequencyIndex: no PS sync,
        // as 12 are needed.
        let config = parse("00010 0110 0001 000 01010110111 00101 1 0011 10101001000").unwrap();
        assert_eq!(
            config.sbr(),
            Sbr::Present {
                sample_rate: 48_000
            }
        );
        assert_eq!(config.ps(), Ps::Unsignalled);
        // The extensionAudioObjectType of ER BSAC.
        let config = parse("00010 0110 0001 000 01010110111 10110").unwrap();
        assert_eq!(config.sbr(), Sbr::Unsignalled);
        // Hierarchical signalling reads no SBR sync.
        let config = parse("00101 0110 0001 0011 00010 000 01010110111 00101 0 000").unwrap();
        assert_eq!(
            config.sbr(),
            Sbr::Present {
                sample_rate: 48_000
            }
        );
    }

    #[test]
    fn reads_a_program_config_aligned_from_the_start() {
        // channelConfiguration 0 and a PCE of two SCEs in front, aligned at
        // bit 64, with a comment of one byte.
        let config = parse(concat!(
            "00010 0011 0000 000",
            "0000 01 0011 0010 0000 0000 00 000 0000 0 0 0",
            "0 0000 0 0001",
            "0000",
            "00000001 01011010",
        ))
        .unwrap();
        assert_eq!(config.channel_configuration(), 0);
        assert_eq!(config.channels(), 2);
        assert_eq!(config.program_config().unwrap().comment(), [0x5A]);
    }

    #[test]
    fn rejects_what_it_does_not_decode() {
        let cases = [
            (
                "00001 0011 0010 000",
                Error::Unsupported(Unsupported::ObjectType(1)),
            ),
            (
                "00010 0011 0010 100",
                Error::Unsupported(Unsupported::FrameLength(960)),
            ),
            (
                "00010 0011 0010 010 00000000000000 0",
                Error::Unsupported(Unsupported::CoreCoder),
            ),
            (
                "00010 0011 0010 001 0",
                Error::invalid("extensionFlag of AAC LC"),
            ),
            (
                "00010 1101 0010 000",
                Error::invalid("a reserved samplingFrequencyIndex"),
            ),
            (
                "00010 0011 1000 000",
                Error::invalid("a reserved channelConfiguration"),
            ),
            (
                "00010 0011 1111 000",
                Error::invalid("a reserved channelConfiguration"),
            ),
            ("00010 0011", Error::Truncated),
        ];
        for (digits, error) in cases {
            assert_eq!(parse(digits), Err(error), "{digits}");
        }
        for value in [1..=7, 11..=14].into_iter().flatten() {
            let config = parse(&format!("00010 0011 {value:04b} 000")).unwrap();
            assert_eq!(
                config.channels(),
                channel_configuration::channels(value).unwrap()
            );
        }
    }
}
