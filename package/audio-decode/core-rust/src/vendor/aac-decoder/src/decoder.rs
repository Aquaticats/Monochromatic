// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The decoding of a stream's `raw_data_block()`s into PCM samples.

use crate::adts::{Frame, Header};
use crate::channel_configuration::Speaker;
use crate::coupling::{self, Coupled};
use crate::filterbank::Filterbank;
use crate::layout::Layout;
use crate::noise::Noise;
use crate::raw_data_block::ics::{COEFFICIENTS, ChannelStream};
use crate::raw_data_block::{Config, CouplingChannel, Element, RawDataBlock, adts_blocks};
use crate::sampling_frequency::SamplingFrequency;
use crate::sbr::{self, CORE_SAMPLES};
use crate::{AudioSpecificConfig, Error, Ps, Sbr, quantization, stereo, tns};

/// The samples of a channel's full scale.
//
// Spec reading: the gains are "scaled such that the integer part of the
// output of the IMDCT can be used directly as a 16-bit PCM audio output"
// (clause 8.3.6), whose full scale is 32768, and ISO/IEC 14496-26 measures
// a decoder's output "normalized to be in the range between -1.0 and +1.0"
// (clause 7.1.2.2). The output after the overlap and add is taken as that
// of the IMDCT, and scaled from the one to the other.
const FULL_SCALE: f64 = 32_768.0;

/// The largest magnitude of a sample,
/// and of what a filterbank keeps for
/// the next block to overlap,
/// before its scaling to full scale:
/// half of
/// `f32::MAX` after it,
/// so that what one block leaves to overlap never by
/// itself puts the next out of range.
const LIMIT: f64 = f32::MAX as f64 / 2.0 * FULL_SCALE;

/// The samples of each channel in a `raw_data_block()` of AAC LC alone.
/// One of SBR at twice its core's sampling frequency gives twice as many.
pub const BLOCK_SAMPLES: usize = COEFFICIENTS;

/// A decoder of one stream of AAC.
///
/// It decodes the stream's `raw_data_block()`s in order,
/// each into
/// [`BLOCK_SAMPLES`] samples of each channel,
/// or twice as many where SBR
/// doubles the sampling frequency.
/// Each block's samples depend on the
/// blocks before it.
///
/// Where the [`AudioSpecificConfig`] does not say whether the stream
/// carries SBR,
/// as in ADTS,
/// the first `raw_data_block()` decoded says it:
/// if it carries SBR,
/// the stream's output is at twice the sampling
/// frequency of its AAC LC,
/// unless that is above 48 kHz,
/// when the SBR
/// keeps it.
///
/// A stream of one single channel element with SBR gives two channels:
/// those of its parametric stereo,
/// where it carries it,
/// and its mono signal
/// in both otherwise;
/// unless its [`AudioSpecificConfig`] says that it
/// carries no parametric stereo,
/// when it gives one.
///
/// The first block is decoded as if silence came before it.
/// The caller
/// removes the samples that the container says an encoder put before the
/// signal,
/// if it says.
///
/// A stream of MPEG-4 audio in ADTS frames of channel configuration 0 gives
/// no samples until a `program_config_element()` gives its channels;
/// one of
/// MPEG-2 AAC,
/// or one [without a configuration](Self::from_raw),
/// takes the
/// channels of its first `raw_data_block()` until then.
///
/// The samples are within half of `f32::MAX` of zero.
/// A block whose
/// samples would not be is an error.
///
/// After an error,
/// the decoder is as it was before the block or frame that
/// gave it:
/// the next one decodes as if that one had been left out of the
/// stream.
//
// A block that leaves the next more than half of `f32::MAX` to overlap is
// an error too (see `LIMIT`).
#[derive(Clone, Debug)]
pub struct Decoder {
    config: Config,
    sample_rate: u32,
    /// Where the channels of each block's elements go,
    /// once the stream's
    /// configuration,
    /// or a block,
    /// gives it.
    layout: Option<Layout>,
    /// Whether a `program_config_element()` in the stream gives its
    /// channels:
    /// in ADTS of channel configuration 0.
    program_configs: bool,
    /// Whether,
    /// until a `program_config_element()` gives the channels,
    /// the
    /// first block's elements give them.
    implicit_layout: bool,
    /// The fields of the ADTS headers that describe the stream.
    adts: Option<AdtsStream>,
    /// The filterbank of each channel of the layout.
    filterbanks: Vec<Filterbank>,
    /// The filterbank of each independently switched coupling channel,
    /// by
    /// its `element_instance_tag`.
    couplings: Vec<(u8, Filterbank)>,
    /// The generator of perceptual noise substitution's noise.
    noise: Noise,
    /// Whether the stream carries SBR.
    sbr: SbrMode,
    /// Whether the configuration says that the stream carries parametric
    /// stereo,
    /// or not,
    /// or leaves it to the stream.
    ps: Ps,
    /// The SBR decoder of each element of the layout,
    /// at its first
    /// channel.
    sbr_elements: Vec<Option<sbr::Element>>,
    /// The SBR decoder of each independently switched coupling channel,
    /// by
    /// its `element_instance_tag`.
    sbr_couplings: Vec<(u8, sbr::Element)>,
    /// The samples of the last block or frame,
    /// interleaved.
    output: Vec<f32>,
    /// Whether parametric stereo gave the two channels of the last block,
    /// or of any block of the last frame.
    parametric_stereo: bool,
}

/// Whether a stream carries SBR.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SbrMode {
    /// Its first block will tell.
    Implicit,
    Off,
    /// It does,
    /// and its output is at twice the sampling frequency of its
    /// AAC LC,
    /// or at that frequency where `downsampled`.
    On {
        downsampled: bool,
    },
}

/// What an ADTS header says of the stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AdtsStream {
    mpeg4: bool,
    sample_rate: u32,
    channel_configuration: u8,
}

/// Samples that a [`Decoder`] gives,
/// of each of its channels in turn,
/// interleaved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Samples<'a> {
    samples: &'a [f32],
    channels: usize,
    speakers: Option<&'a [Speaker]>,
    sample_rate: u32,
    sbr: bool,
    ps: bool,
}

impl<'a> Samples<'a> {
    /// The samples,
    /// of each channel in turn,
    /// at full scale 1.0.
    /// They may
    /// exceed it,
    /// where the stream does.
    pub fn interleaved(&self) -> &'a [f32] {
        self.samples
    }

    /// The channels,
    /// in the order of the stream's configuration:
    /// that of
    /// its channel configuration,
    /// or of its `program_config_element()`,
    /// the
    /// front channels,
    /// the side,
    /// the back,
    /// and then the low frequency
    /// enhancement channels,
    /// as each lists them.
    /// Where neither gives them,
    /// they are in the order of the elements of the first
    /// `raw_data_block()`.
    /// A single channel element with parametric stereo
    /// gives the left channel,
    /// then the right.
    pub fn channels(&self) -> usize {
        self.channels
    }

    /// The speaker of each channel,
    /// in the order of the channels,
    /// where the
    /// stream places every channel;
    /// `None` where it does not.
    ///
    /// - A channel configuration names its speakers (Table 42,
    ///   and Table
    ///   1.23 of ISO/IEC 14496-3).
    /// - Of a `program_config_element()`,
    ///   the front channels are a center
    ///   speaker,
    ///   then the left and right front speakers,
    ///   and of a second
    ///   pair,
    ///   the left and right front center speakers inside them.
    ///   The
    ///   side channels are one pair,
    ///   the side surround speakers.
    ///   The back
    ///   channels are,
    ///   from the outside in,
    ///   the surround speakers and the
    ///   rear surround speakers,
    ///   then the rear center speaker;
    ///   beside side
    ///   channels,
    ///   or of two single channel elements,
    ///   the back pair is that
    ///   of the rear surround speakers.
    ///   One low frequency enhancement
    ///   channel is the low frequency speaker.
    ///   Elements that its height
    ///   extension puts at the top or the bottom are the top or bottom
    ///   speakers of their group:
    ///   a center and a pair in front,
    ///   a pair at
    ///   the sides,
    ///   a pair and a center at the back,
    ///   and only in front at
    ///   the bottom.
    /// - Where the first `raw_data_block()` gives the channels,
    ///   a single
    ///   channel element before the others is the center speaker,
    ///   one pair
    ///   is the left and right front speakers,
    ///   a single channel element
    ///   after the pairs is the rear center speaker,
    ///   and one low frequency
    ///   enhancement channel is the low frequency speaker.
    ///
    /// It is `None` for a program or a first block of other elements:
    /// more
    /// pairs in a group,
    /// or of a first block,
    /// than these,
    /// a single channel
    /// element at the sides,
    /// more than one low frequency enhancement
    /// channel,
    /// elements in an order that the standard does not have,
    /// or of
    /// a reserved height.
    /// The two channels of a single
    /// channel element with SBR are the left and right front speakers.
    pub fn speakers(&self) -> Option<&'a [Speaker]> {
        self.speakers
    }

    /// The samples of each channel.
    pub fn len(&self) -> usize {
        self.samples.len().checked_div(self.channels).unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    /// The sampling frequency,
    /// in Hz.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Whether spectral band replication (SBR) gave the samples:
    /// at twice
    /// the sampling frequency of the stream's AAC LC,
    /// or at that frequency
    /// where SBR is downsampled.
    /// Once a stream's first `raw_data_block()`
    /// is decoded,
    /// it is the same for each of its blocks,
    /// also those that
    /// carry no SBR data.
    pub fn sbr(&self) -> bool {
        self.sbr
    }

    /// Whether parametric stereo (PS) gave the two channels of a single
    /// channel element with SBR,
    /// in the block or in any block of the ADTS
    /// frame,
    /// rather than its mono signal in both.
    /// It does in each block
    /// that carries PS data,
    /// from the first whose PS data can start its
    /// decoding (ISO/IEC 14496-3,
    /// clause 8.6.6.2).
    pub fn ps(&self) -> bool {
        self.ps
    }
}

impl Decoder {
    /// A decoder of the `raw_data_block()`s of the stream that `config`
    /// describes,
    /// as a container gives them.
    pub fn new(config: &AudioSpecificConfig) -> Self {
        // The program_config_element()s in the stream are left alone: their
        // channel configuration "is evaluated only, if no channel
        // configuration is given outside the AAC payload" (ISO/IEC
        // 14496-3, clause 4.5.1.2).
        let layout = match config.program_config() {
            Some(program_config) => Layout::program(program_config),
            // The configuration is read only with the elements of its
            // channel configuration or with a program_config_element().
            None => Layout::configuration(u32::from(config.channel_configuration()))
                .unwrap_or_else(Layout::empty),
        };
        let sbr = match config.sbr() {
            Sbr::Unsignalled => SbrMode::Implicit,
            Sbr::Absent => SbrMode::Off,
            // Spec reading: an extensionSamplingFrequency that is the
            // core's is that of the downsampled SBR tool (ISO/IEC 14496-3,
            // Table 1.11, note a); any other is taken as twice the core's,
            // the only other that SBR gives.
            Sbr::Present { sample_rate } => SbrMode::On {
                downsampled: sample_rate == config.sample_rate(),
            },
        };
        let mut decoder = Self::with(
            Config {
                frequency: SamplingFrequency::for_rate(config.sample_rate()),
            },
            config.sample_rate(),
            Some(layout),
            false,
            None,
        );
        decoder.sbr = sbr;
        decoder.ps = config.ps();
        decoder
    }

    /// A decoder of the stream of ADTS frames whose first frame has the
    /// header `header`.
    pub fn from_adts(header: &Header) -> Self {
        let stream = AdtsStream {
            mpeg4: header.mpeg4(),
            sample_rate: header.sample_rate(),
            channel_configuration: header.channel_configuration(),
        };
        // The 3 bits of channel_configuration give 0 to 7, each of which
        // is either 0, which the stream's program_config_element()s
        // replace, or has its elements.
        let layout = Layout::configuration(u32::from(stream.channel_configuration));
        let program_configs = layout.is_none();
        let mut decoder = Self::with(
            Config {
                frequency: SamplingFrequency::for_rate(stream.sample_rate),
            },
            stream.sample_rate,
            layout,
            program_configs,
            Some(stream),
        );
        // Spec reading: before the first program_config_element() of ADTS
        // of channel configuration 0, the implicit channel mapping (clause
        // 8.5.3.3) is taken for MPEG-2 AAC, which MPEG-4 audio does not
        // permit (ISO/IEC 14496-3, clause 4.5.1.2.1.3). Its informative ADTS
        // clause says so: "An MPEG-4 ADTS decoder should not generate any
        // output until it received a program_config_element(), while an
        // MPEG-2 ADTS decoder may assume an implicit channel configuration"
        // (clause 1.A.4.3).
        decoder.implicit_layout = !stream.mpeg4;
        decoder
    }

    /// A decoder of the `raw_data_block()`s of a stream of AAC LC at
    /// `sample_rate` Hz,
    /// of channel configuration `channel_configuration`,
    /// where no [`AudioSpecificConfig`] describes it:
    /// for example those of
    /// ADTS frames whose headers a demuxer has removed.
    ///
    /// The channel configuration is one that ISO/IEC 14496-3 lists,
    /// 1 to 7
    /// or 11 to 14,
    /// or 0.
    /// Of 0,
    /// a `program_config_element()` in the stream
    /// gives the channels,
    /// and until one does,
    /// the elements of the first
    /// block give them,
    /// in the order received.
    /// As in ADTS,
    /// the first block
    /// says whether the stream carries SBR.
    ///
    /// Fails with [`Error::Invalid`] for a `sample_rate` of 0,
    /// or above the
    /// 16 777 215 Hz that an [`AudioSpecificConfig`] can give,
    /// and for a
    /// reserved channel configuration.
    pub fn from_raw(sample_rate: u32, channel_configuration: u8) -> Result<Self, Error> {
        // Spec gap: nothing bounds the sampling frequency of a stream that
        // no configuration describes. That of an AudioSpecificConfig, whose
        // samplingFrequency has 24 bits (ISO/IEC 14496-3, Table 1.19), is
        // taken.
        if !(1..=0xFF_FFFF).contains(&sample_rate) {
            return Err(Error::invalid(
                "a sampling frequency outside 1 to 2^24 - 1 Hz",
            ));
        }
        let layout = match channel_configuration {
            0 => None,
            configuration => Some(
                Layout::configuration(u32::from(configuration))
                    .ok_or(Error::invalid("a reserved channelConfiguration"))?,
            ),
        };
        let program_configs = layout.is_none();
        let mut decoder = Self::with(
            Config {
                frequency: SamplingFrequency::for_rate(sample_rate),
            },
            sample_rate,
            layout,
            program_configs,
            None,
        );
        // Spec gap: without an ADTS header's ID, or an AudioSpecificConfig,
        // the stream may be of MPEG-2 AAC or of MPEG-4 audio. Before its
        // first program_config_element(), the implicit channel mapping that
        // MPEG-2 AAC permits (clause 8.5.3.3) is taken, rather than no
        // output, as MPEG-4 audio has it (ISO/IEC 14496-3, clause
        // 1.A.4.3): a stream that carries none still decodes.
        decoder.implicit_layout = true;
        Ok(decoder)
    }

    fn with(
        config: Config,
        sample_rate: u32,
        layout: Option<Layout>,
        program_configs: bool,
        adts: Option<AdtsStream>,
    ) -> Self {
        let channels = layout.as_ref().map_or(0, Layout::channels);
        Self {
            config,
            sample_rate,
            layout,
            program_configs,
            implicit_layout: false,
            adts,
            filterbanks: vec![Filterbank::default(); channels],
            couplings: Vec::new(),
            noise: Noise::default(),
            sbr: SbrMode::Implicit,
            ps: Ps::Unsignalled,
            sbr_elements: vec![None; channels],
            sbr_couplings: Vec::new(),
            output: Vec::new(),
            parametric_stereo: false,
        }
    }

    /// Decodes the `raw_data_block()` that `data` starts with into
    /// [`BLOCK_SAMPLES`] samples of each channel.
    /// Bytes after the block are
    /// ignored.
    //
    // Spec gap: as of an ADTS frame (see `adts_blocks`), the payload that a
    // container gives delimits the block, and what a decoder does with
    // bytes after it is not said.
    pub fn decode(&mut self, data: &[u8]) -> Result<Samples<'_>, Error> {
        let block = RawDataBlock::read(data, self.config, None)?;
        self.decode_blocks(&[block])
    }

    /// Decodes the `raw_data_block()`s of the ADTS frame `frame`,
    /// in
    /// order,
    /// into [`BLOCK_SAMPLES`] samples of each channel for each.
    ///
    /// The CRCs of a protected frame must match,
    /// and bytes after a block,
    /// within where the frame says that the block ends,
    /// are ignored.
    /// A
    /// frame whose header describes another stream than the frame before,
    /// by its MPEG version,
    /// sampling frequency or channel configuration,
    /// starts that stream:
    /// the decoder decodes it as a decoder
    /// [made](Self::from_adts) from its header would.
    pub fn decode_adts(&mut self, frame: &Frame<'_>) -> Result<Samples<'_>, Error> {
        let blocks = adts_blocks(frame)?;
        let header = frame.header();
        let stream = AdtsStream {
            mpeg4: header.mpeg4(),
            sample_rate: header.sample_rate(),
            channel_configuration: header.channel_configuration(),
        };
        if self.adts != Some(stream) {
            let mut decoder = Self::from_adts(header);
            decoder.decode_blocks(&blocks)?;
            *self = decoder;
            return Ok(self.samples());
        }
        self.decode_blocks(&blocks)
    }

    /// Decodes `blocks`,
    /// in order,
    /// or none of them.
    fn decode_blocks(&mut self, blocks: &[RawDataBlock<'_>]) -> Result<Samples<'_>, Error> {
        // Every block is checked, and placed in the output, before any
        // changes the decoder.
        let mut layout = self.layout.clone();
        let mut placements = Vec::with_capacity(blocks.len());
        for block in blocks {
            if self.program_configs {
                // "The configuration indicated by the PCE takes effect at
                // the raw_data_block() containing the PCE" (clause 8.5.3.2),
                // and in MPEG-4 audio "only one program may be configured at
                // a certain time" (ISO/IEC 14496-3, clause 4.5.1.2).
                // Spec gap: neither says which of several in a block, each
                // of a program, configures the decoder. The first is taken.
                if let Some(program_config) = block.program_configs.first() {
                    let program = Layout::program(program_config);
                    if placements.iter().any(Option::is_some) && layout.as_ref() != Some(&program) {
                        // The samples of a frame have one set of channels.
                        return Err(Error::invalid(
                            "a program_config_element() that changes the channels within a frame",
                        ));
                    }
                    layout = Some(program);
                }
            }
            for element in &block.elements {
                if let Element::Coupling(coupling) = element {
                    targets(block, coupling)?;
                }
            }
            if layout.is_none() && self.implicit_layout {
                // The implicit channel mapping (clause 8.5.3.3).
                layout = Some(Layout::implicit(block));
            }
            placements.push(match &layout {
                Some(layout) => Some(layout.place(block)?),
                None => None,
            });
        }
        let Some(layout) = layout else {
            self.output.clear();
            self.parametric_stereo = false;
            return Ok(self.samples());
        };
        let channels = layout.channels();
        if channels == 0 {
            return Err(Error::invalid("a raw_data_block() without channels"));
        }
        // What decoding changes, to restore if it fails.
        let before = (
            self.layout.clone(),
            self.filterbanks.clone(),
            self.couplings.clone(),
            self.noise.clone(),
            self.sbr,
            self.sbr_elements.clone(),
            self.sbr_couplings.clone(),
        );
        if self.layout.as_ref() != Some(&layout) {
            // "At any time when a given PCE ... defines a new (as opposed to
            // repeated) program, the decoder is not obliged to provide
            // audio signal continuity" (clause 8.5.3.2): the channels start
            // anew.
            self.filterbanks = vec![Filterbank::default(); channels];
            self.couplings.clear();
            self.sbr_elements = vec![None; channels];
            self.sbr_couplings.clear();
            self.layout = Some(layout);
        }
        let placed: Vec<_> = (blocks.iter().zip(&placements))
            .filter_map(|(block, placement)| Some((block, placement.as_ref()?)))
            .collect();
        if let (SbrMode::Implicit, Some((block, _))) = (self.sbr, placed.first()) {
            // "Check for the presence of SBR data in the bitstream payload
            // prior to decoding" (ISO/IEC 14496-3, clause 1.6.5.3).
            // Spec reading: the output sampling frequency is decided once,
            // by the first block, and kept for the stream. The SBR tool
            // keeps that of a core above 48 kHz, where twice it would exceed
            // 96 kHz, the highest output of SBR in any level of the High
            // Efficiency AAC Profile (Table 1.11), as "the down sampled SBR
            // Tool shall be used when needed to ensure that the output
            // sample rate does not exceed the maximum allowed sample rate"
            // (clause 1.6.5.3).
            self.sbr = match block.sbr.is_empty() {
                true => SbrMode::Off,
                false => SbrMode::On {
                    downsampled: 2 * self.sample_rate > 96_000,
                },
            };
        }
        let channels = self.channels();
        let block_samples = self.block_samples();
        let mut output = std::mem::take(&mut self.output);
        output.clear();
        output.resize(placed.len() * channels * block_samples, 0.0);
        let outputs = output.chunks_exact_mut(channels * block_samples);
        let mut result = Ok(true);
        let mut parametric_stereo = false;
        for ((block, placement), output) in placed.into_iter().zip(outputs) {
            result = self.decode_block(block, placement, output, channels);
            if !matches!(result, Ok(true)) {
                break;
            }
            parametric_stereo |=
                (self.sbr_elements.iter().flatten()).any(sbr::Element::parametric_stereo);
        }
        let filterbanks = self
            .filterbanks
            .iter()
            .chain(self.couplings.iter().map(|(_, f)| f));
        let sbr =
            (self.sbr_elements.iter().flatten()).chain(self.sbr_couplings.iter().map(|(_, e)| e));
        let within = filterbanks.into_iter().all(|f| f.overlap_within(LIMIT))
            && sbr.into_iter().all(|e| e.within(LIMIT));
        self.output = output;
        let error = match result {
            Ok(true) if within => {
                self.parametric_stereo = parametric_stereo;
                return Ok(self.samples());
            }
            Ok(_) => Error::invalid("a raw_data_block() whose samples are out of range"),
            Err(error) => error,
        };
        (
            self.layout,
            self.filterbanks,
            self.couplings,
            self.noise,
            self.sbr,
            self.sbr_elements,
            self.sbr_couplings,
        ) = before;
        Err(error)
    }

    /// The channels of the output:
    /// those of the layout,
    /// or two of a single
    /// channel element with SBR,
    /// which parametric stereo may give,
    /// unless
    /// the configuration says that the stream carries none.
    //
    // Spec reading: "the HE AAC v2 Profile decoder shall assume that PS data
    // is available and decide the number of output channels to be two for a
    // single channel element containing SBR data" (ISO/IEC 14496-3, clause
    // 1.6.6.3), of a stream whose configuration does not say, as with
    // psPresentFlag 1. It is taken of a layout of one single channel
    // element, "a mono stream using a single channel element" (clause
    // 1.6.6.1.2), as parametric stereo makes two channels "based on the
    // single channel element" of channelConfiguration 1 (clause 1.6.6.2);
    // and of a stream with SBR, whose SBR payloads carry it.
    fn channels(&self) -> usize {
        let Some(layout) = &self.layout else {
            return 0;
        };
        match self.parametric() {
            true => 2,
            false => layout.channels(),
        }
    }

    /// The speaker of each channel of the output,
    /// where the configuration
    /// names them.
    //
    // Parametric stereo gives "the left and right channel" (ISO/IEC
    // 14496-3, clause 8.6.5.7), and so does the mono signal in two channels
    // in its place.
    fn speakers(&self) -> Option<&[Speaker]> {
        match self.parametric() {
            true => Some(&[Speaker::FrontLeft, Speaker::FrontRight]),
            false => self.layout.as_ref()?.speakers(),
        }
    }

    /// Whether the output is of the parametric stereo of a single channel
    /// element,
    /// or of its mono signal in two channels.
    fn parametric(&self) -> bool {
        matches!(self.sbr, SbrMode::On { .. })
            && self.ps != Ps::Absent
            && self.layout.as_ref().is_some_and(Layout::is_single)
    }

    /// The samples of each channel of a block.
    fn block_samples(&self) -> usize {
        match self.sbr {
            SbrMode::On { downsampled: false } => 2 * CORE_SAMPLES,
            _ => CORE_SAMPLES,
        }
    }

    /// The sampling frequency of the output.
    fn output_rate(&self) -> u32 {
        match self.sbr {
            SbrMode::On { downsampled: false } => 2 * self.sample_rate,
            _ => self.sample_rate,
        }
    }

    /// Decodes `block`,
    /// whose elements' channels start at `placement` in
    /// the output,
    /// into `output`,
    /// the samples of its `channels` channels,
    /// interleaved,
    /// and returns whether they are within [`LIMIT`].
    fn decode_block(
        &mut self,
        block: &RawDataBlock<'_>,
        placement: &[Option<usize>],
        output: &mut [f32],
        channels: usize,
    ) -> Result<bool, Error> {
        let frequency = self.config.frequency;
        // The spectral coefficients of each channel of each element, those
        // of element i from first[i] on: reconstructed, with their noise
        // substituted and a pair's joint coding decoded. Figure 4.2 of
        // ISO/IEC 14496-3 decodes M/S before PNS and intensity after it;
        // as M/S leaves bands of noise or intensity alone, and intensity
        // and the noise of both channels change only the right channel's,
        // the order of the three makes no difference.
        let mut first = Vec::with_capacity(block.elements.len());
        let mut spectra: Vec<[f64; COEFFICIENTS]> = Vec::new();
        for element in &block.elements {
            first.push(spectra.len());
            for stream in streams(element) {
                let mut spec = [0.0; COEFFICIENTS];
                quantization::reconstruct(stream, frequency, &mut spec);
                self.noise.substitute(stream, frequency, &mut spec);
                if let Element::Coupling(_) = element {
                    // Spec gap: clause 12.3.3 says to "decode spectral
                    // coefficients of embedded single_channel_element into
                    // buffer "cc_spectrum[]"", and that a dependently
                    // switched coupling channel "only needs to be decoded
                    // as far as the frequency domain"; ISO/IEC 14496-3 adds
                    // "(no pseudo code is given for this task)" (clause
                    // 4.6.8.3.3). Neither says whether the frequency domain
                    // is before or after the channel's TNS, which, where it
                    // is coupled before the target's TNS, would filter its
                    // coefficients a second time, by the target's filters.
                    // It is after: the coupling channel is decoded as a
                    // single_channel_element() up to the filterbank before
                    // it is coupled, in either domain, as the reference
                    // waveforms of ISO/IEC 14496-26's al07 sequences need;
                    // the test is
                    // `al_sequences_decode_to_their_reference_waveforms`.
                    tns::decode(stream, frequency, &mut spec);
                }
                spectra.push(spec);
            }
            if let Element::Pair(pair) = element {
                let [.., left, right] = &mut spectra[..] else {
                    continue;
                };
                stereo::decode(pair, frequency, left, right);
            }
        }
        // Dependently switched coupling before TNS, TNS, and dependently
        // switched coupling after it.
        self.couple_spectra(block, &first, &mut spectra, false);
        for (element, &first) in block.elements.iter().zip(&first) {
            // A coupling channel's own TNS is decoded above.
            if let Element::Coupling(_) = element {
                continue;
            }
            for (stream, spec) in streams(element).zip(&mut spectra[first..]) {
                tns::decode(stream, frequency, spec);
            }
        }
        self.couple_spectra(block, &first, &mut spectra, true);
        // The filterbank of each channel of the layout.
        let mut core = vec![[0.0; CORE_SAMPLES]; self.filterbanks.len()];
        for ((element, &first), &c) in block.elements.iter().zip(&first).zip(placement) {
            let Some(c) = c else { continue };
            let streams = streams(element).zip(&spectra[first..]);
            for ((stream, spec), c) in streams.zip(c..) {
                // The layout placed the element within its channels.
                let (Some(filterbank), Some(out)) = (self.filterbanks.get_mut(c), core.get_mut(c))
                else {
                    continue;
                };
                let info = &stream.info;
                filterbank.synthesize(spec, info.window_sequence, info.window_shape, out);
            }
        }
        // Independently switched coupling channels, in the time domain.
        let mut independent = Vec::new();
        for (i, (element, &first)) in block.elements.iter().zip(&first).enumerate() {
            let Element::Coupling(coupling) = element else {
                continue;
            };
            if !coupling.independently_switched {
                continue;
            }
            let at = match self
                .couplings
                .iter()
                .position(|(tag, _)| *tag == coupling.tag)
            {
                Some(at) => at,
                None => {
                    self.couplings.push((coupling.tag, Filterbank::default()));
                    self.couplings.len() - 1
                }
            };
            let info = &coupling.channel.info;
            let mut out = [0.0; CORE_SAMPLES];
            let filterbank = &mut self.couplings[at].1;
            filterbank.synthesize(
                &spectra[first],
                info.window_sequence,
                info.window_shape,
                &mut out,
            );
            independent.push((i, coupling.as_ref(), out.to_vec()));
        }
        let mut samples = match self.sbr {
            SbrMode::On { downsampled } => self.decode_sbr(
                block,
                placement,
                &core,
                &mut independent,
                downsampled,
                channels,
            )?,
            _ => core.iter().map(|samples| samples.to_vec()).collect(),
        };
        // "The time domain mix of an independently switched CCE is done
        // after SBR decoding" (ISO/IEC 14496-3, clause 4.5.2.8.2.2).
        for (_, coupling, out) in &independent {
            for coupled in coupling::coupled(coupling) {
                let Some(c) = output_channel(block, placement, coupled) else {
                    continue;
                };
                // Spec gap: the standard does not say where an
                // independently switched coupling channel goes of a single
                // channel element whose output is of two channels. It goes
                // to both.
                let targets = match self.parametric() {
                    true => &mut samples[..],
                    false => &mut samples[c..=c],
                };
                let gain = coupling::common_gain(coupling, coupled);
                for target in targets {
                    for (sample, &x) in target.iter_mut().zip(out) {
                        *sample += gain * x;
                    }
                }
            }
        }
        for (c, samples) in samples.iter().enumerate() {
            let interleaved = output.iter_mut().skip(c).step_by(channels);
            for (output, &sample) in interleaved.zip(samples) {
                *output = (sample / FULL_SCALE) as f32;
            }
        }
        // Neither infinite nor NaN.
        Ok(samples.iter().flatten().all(|x| x.abs() <= LIMIT))
    }

    /// Decodes the SBR of `block`,
    /// whose elements' channels start at
    /// `placement`,
    /// from the core's output `samples` of each channel,
    /// and
    /// `independent`,
    /// that of each independently switched coupling
    /// channel,
    /// which it replaces;
    /// and returns the output of each channel.
    fn decode_sbr(
        &mut self,
        block: &RawDataBlock<'_>,
        placement: &[Option<usize>],
        samples: &[[f64; CORE_SAMPLES]],
        independent: &mut [(usize, &CouplingChannel, Vec<f64>)],
        downsampled: bool,
        channels: usize,
    ) -> Result<Vec<Vec<f64>>, Error> {
        let (rate, len) = (self.sample_rate, self.block_samples());
        let parametric = self.parametric();
        let mut output = vec![vec![0.0; len]; channels];
        for (i, (element, &c)) in block.elements.iter().zip(placement).enumerate() {
            let Some(c) = c else { continue };
            let (payload, count) = match element {
                Element::Single { .. } if parametric => (payload(block, i), 2),
                Element::Single { .. } => (payload(block, i), 1),
                Element::Pair(_) => (payload(block, i), 2),
                // "LFE elements are decoded according to standard AAC
                // procedures but shall be delay adjusted and re-sampled to
                // match the output sample rate" (ISO/IEC 14496-3, clause
                // 4.5.2.8.2.2).
                // Spec reading: they are, through the QMF banks of SBR
                // with no SBR, as the SBR tool "for pure upsampling"
                // (clause 4.6.18.5) delays and resamples the other
                // channels where they carry no SBR data.
                Element::Lfe { .. } => (None, 1),
                Element::Coupling(_) => continue,
            };
            let inputs = if parametric { 1 } else { count };
            let (Some(slot), Some(input), Some(out)) = (
                self.sbr_elements.get_mut(c),
                samples.get(c..c + inputs),
                output.get_mut(c..c + count),
            ) else {
                continue;
            };
            let sbr = match slot {
                Some(sbr) if sbr.channels() == count => sbr,
                _ if parametric => slot.insert(sbr::Element::parametric(rate, downsampled)),
                _ => slot.insert(sbr::Element::new(count, rate, downsampled)),
            };
            let input: Vec<&[f64]> = input.iter().map(|samples| &samples[..]).collect();
            let mut out: Vec<&mut [f64]> = out.iter_mut().map(Vec::as_mut_slice).collect();
            sbr.decode(payload, &input, &mut out)?;
        }
        for (i, coupling, samples) in independent {
            let at = match (self.sbr_couplings.iter()).position(|(tag, _)| *tag == coupling.tag) {
                Some(at) => at,
                None => {
                    let element = sbr::Element::new(1, rate, downsampled);
                    self.sbr_couplings.push((coupling.tag, element));
                    self.sbr_couplings.len() - 1
                }
            };
            let mut out = vec![0.0; len];
            let sbr = &mut self.sbr_couplings[at].1;
            sbr.decode(
                payload(block, *i),
                &[samples.as_slice()],
                &mut [out.as_mut_slice()],
            )?;
            *samples = out;
        }
        Ok(output)
    }

    /// Adds the coefficients of `block`'s dependently switched coupling
    /// channels,
    /// of those coupled after TNS where `after_tns` and before
    /// it otherwise,
    /// to their targets' in `spectra`.
    fn couple_spectra(
        &self,
        block: &RawDataBlock<'_>,
        first: &[usize],
        spectra: &mut [[f64; COEFFICIENTS]],
        after_tns: bool,
    ) {
        for (element, &at) in block.elements.iter().zip(first) {
            let Element::Coupling(coupling) = element else {
                continue;
            };
            if coupling.independently_switched || coupling.after_tns != after_tns {
                continue;
            }
            let source = spectra[at];
            for coupled in coupling::coupled(coupling) {
                // The block was checked to hold every target.
                let Some(target) = target(block, coupled) else {
                    continue;
                };
                let Some(dest) = spectra.get_mut(first[target] + coupled.channel) else {
                    continue;
                };
                coupling::couple(coupling, coupled, self.config.frequency, &source, dest);
            }
        }
    }

    fn samples(&self) -> Samples<'_> {
        Samples {
            samples: &self.output,
            channels: self.channels(),
            speakers: self.speakers(),
            sample_rate: self.output_rate(),
            sbr: matches!(self.sbr, SbrMode::On { .. }),
            ps: self.parametric_stereo,
        }
    }
}

/// The SBR payload of `block` for its element `i`:
/// that of the first
/// `fill_element()` after it.
//
// Spec gap: "Each AAC SCE, CPE or independently switched CCE shall be
// succeeded by a corresponding SBR element" (ISO/IEC 14496-3, clause
// 4.5.2.8.2.2), and the standard says nothing of payloads that follow
// another element, or of several after one. A payload is taken to be for
// the element just before its fill_element(), and only the first after an
// element; others are left alone.
fn payload<'a>(block: &RawDataBlock<'a>, i: usize) -> Option<sbr::Payload<'a>> {
    let payload = block.sbr.iter().find(|payload| payload.after == i + 1)?;
    Some(sbr::Payload {
        data: block.data(),
        bits: (payload.bits.start, payload.bits.end),
        crc: payload.crc,
    })
}

/// The channel streams of `element`,
/// in order.
fn streams(element: &Element) -> impl Iterator<Item = &ChannelStream> {
    let streams: &[ChannelStream] = match element {
        Element::Single { channel, .. } | Element::Lfe { channel, .. } => {
            std::slice::from_ref(channel)
        }
        Element::Pair(pair) => &pair.channels,
        Element::Coupling(coupling) => std::slice::from_ref(&coupling.channel),
    };
    streams.iter()
}

/// The index in `block` of the element whose channel `coupled` is.
fn target(block: &RawDataBlock<'_>, coupled: Coupled) -> Option<usize> {
    block.elements.iter().position(|element| match element {
        Element::Single { tag, .. } => !coupled.is_cpe && *tag == coupled.tag,
        Element::Pair(pair) => coupled.is_cpe && pair.tag == coupled.tag,
        _ => false,
    })
}

/// The output channel of the channel `coupled`,
/// of an element of `block`
/// whose elements' channels start at `placement`.
fn output_channel(
    block: &RawDataBlock<'_>,
    placement: &[Option<usize>],
    coupled: Coupled,
) -> Option<usize> {
    Some((*placement.get(target(block, coupled)?)?)? + coupled.channel)
}

/// Checks that `block` holds the channels that `coupling` is coupled to,
/// whose windows are its own where it is dependently switched.
fn targets(block: &RawDataBlock<'_>, coupling: &CouplingChannel) -> Result<(), Error> {
    for coupled in coupling::coupled(coupling) {
        // "cc_target_tag_select: shall only be encoded with a binary value
        // equal to the element_instance_tag of a single_channel_element or
        // a channel_pair_element of the current frame" (ISO/IEC 14496-26,
        // clause 7.4.1.2.2.6).
        let target = (target(block, coupled).and_then(|i| block.elements.get(i)))
            .and_then(|element| streams(element).nth(coupled.channel))
            .ok_or(Error::invalid(
                "a coupling_channel_element() whose target is not in its raw_data_block()",
            ))?;
        // "A dependently switched CCE ... must have a window state that
        // matches all of the target SCE and CPE channels that it is coupled
        // onto" (clause 12.3.3): their coefficients are added window by
        // window.
        // Spec reading: of the window state, "window_sequence and
        // window_shape", only the window_sequence is required to match:
        // the coefficients of the same windows add whatever the shapes,
        // which only the target's filterbank uses.
        let info = &coupling.channel.info;
        if !coupling.independently_switched && target.info.window_sequence != info.window_sequence {
            return Err(Error::invalid(
                "a dependently switched coupling_channel_element() of other windows than its target's",
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::f64::consts::PI;

    use super::*;
    use crate::program_config::tests::bytes;
    use crate::raw_data_block::ics::tests::book6;

    /// A silent long `individual_channel_stream()` of no bands.
    const SILENT: &str = "01100100 0 00 0 000000 0 0 0 0";

    /// A long sine window,
    /// global gain 180,
    /// one band of codebook 6 and
    /// scalefactor 180,
    /// whose first coefficients are `y` and `z`.
    fn pair(y: i32, z: i32) -> String {
        let ics = "10110100 0 00 0 000001 0 0110 00001 0 0 0 0";
        [ics, &book6(y, z), &book6(0, 0)].concat()
    }

    /// The bytes of a block of `elements`,
    /// each the digits of one,
    /// and
    /// `ID_END`.
    fn block(elements: &[String]) -> Vec<u8> {
        bytes(&(elements.concat() + "111"))
    }

    fn sce(tag: u8, ics: &str) -> String {
        format!("000 {tag:04b} {ics} ")
    }

    /// A silent channel pair element.
    fn cpe(tag: u8) -> String {
        format!("001 {tag:04b} 0 {SILENT} {SILENT} ")
    }

    /// A silent LFE channel element.
    fn lfe(tag: u8) -> String {
        format!("011 {tag:04b} {SILENT} ")
    }

    /// A configuration of AAC LC in mono at 48 kHz.
    fn mono() -> AudioSpecificConfig {
        AudioSpecificConfig::parse(&bytes("00010 0011 0001 000")).unwrap()
    }

    /// A line of the first long window,
    /// through the IMDCT (clause 15.3.1),
    /// the sine window,
    /// and the overlap and add,
    /// written from the formulas:
    /// the two blocks of output that its window sequence gives,
    /// at full
    /// scale 1.0.
    fn expected(spec: &[(usize, f64)]) -> Vec<f64> {
        let n_len = 2048.0;
        let n0 = (n_len / 2.0 + 1.0) / 2.0;
        (0..2048)
            .map(|n| {
                let x: f64 = (spec.iter())
                    .map(|&(k, s)| {
                        s * (2.0 * PI / n_len * (n as f64 + n0) * (k as f64 + 0.5)).cos()
                    })
                    .sum::<f64>()
                    * 2.0
                    / n_len;
                let w = (PI / n_len * (n as f64 + 0.5)).sin();
                x * w / 32768.0
            })
            .collect()
    }

    #[test]
    fn decodes_lines_into_samples() {
        let mut decoder = Decoder::new(&mono());
        let mut output = Vec::new();
        for elements in [[sce(0, &pair(1, -1))], [sce(0, SILENT)]] {
            let samples = decoder.decode(&block(&elements)).unwrap();
            assert_eq!((samples.channels(), samples.len()), (1, BLOCK_SAMPLES));
            assert_eq!(samples.speakers(), Some(&[Speaker::FrontCenter][..]));
            assert_eq!(samples.sample_rate(), 48_000);
            assert_eq!((samples.sbr(), samples.ps()), (false, false));
            output.extend_from_slice(samples.interleaved());
        }
        // 1 and -1, inverse quantized and scaled by a gain of 2^20.
        let gain = 2f64.powi(20);
        let expected = expected(&[(0, gain), (1, -gain)]);
        for (n, (&x, &y)) in output.iter().zip(&expected).enumerate() {
            assert!((f64::from(x) - y).abs() < 1e-8, "{n}: {x} against {y}");
        }
        assert!(expected.iter().any(|y| y.abs() > 0.01));
    }

    /// SBR at 48 kHz of a single channel element of AAC LC at 24 kHz,
    /// as
    /// the `audioObjectType` `object_type` signals it:
    /// of SBR,
    /// or of PS.
    fn sbr_mono(object_type: &str) -> AudioSpecificConfig {
        AudioSpecificConfig::parse(&bytes(&format!("{object_type} 0110 0001 0011 00010 000")))
            .unwrap()
    }

    #[test]
    fn sbr_without_its_data_upsamples_the_mono_signal_into_two_channels() {
        // Of PS too, where the configuration says that the stream carries
        // it: no block does here.
        for object_type in ["00101", "11101"] {
            let mut decoder = Decoder::new(&sbr_mono(object_type));
            for _ in 0..2 {
                let samples = decoder.decode(&block(&[sce(0, SILENT)])).unwrap();
                assert_eq!((samples.channels(), samples.len()), (2, 2 * BLOCK_SAMPLES));
                assert_eq!(samples.sample_rate(), 48_000);
                assert_eq!(
                    (samples.sbr(), samples.ps()),
                    (true, false),
                    "{object_type}"
                );
            }
        }
    }

    #[test]
    fn bytes_after_a_block_are_ignored() {
        let first = block(&[sce(0, &pair(3, 2))]);
        let mut decoder = Decoder::new(&mono());
        let expected = decoder.decode(&first).unwrap().interleaved().to_vec();
        let longer = [first, vec![0, 0x55]].concat();
        let mut decoder = Decoder::new(&mono());
        assert_eq!(decoder.decode(&longer).unwrap().interleaved(), expected);
    }

    #[test]
    fn an_error_leaves_the_decoder_as_it_was() {
        let first = block(&[sce(0, &pair(3, 2))]);
        let second = block(&[sce(0, &pair(-1, 0))]);
        let mut decoder = Decoder::new(&mono());
        decoder.decode(&first).unwrap();
        let expected = decoder.decode(&second).unwrap().interleaved().to_vec();

        let mut decoder = Decoder::new(&mono());
        decoder.decode(&first).unwrap();
        // Truncated, and of two channels.
        assert_eq!(decoder.decode(&first[..3]), Err(Error::Truncated));
        let two = block(&[sce(0, &pair(1, 1)), sce(1, SILENT)]);
        assert_eq!(
            decoder.decode(&two),
            Err(Error::invalid(
                "a raw_data_block() whose elements differ from the configuration's"
            ))
        );
        // Six bands of noise, global gain 255, the first of noise energy
        // 255 - 90 - 256 + 511, each after 60 more: out of range.
        let difference_60 = "1111111111111110011 ";
        let loud = format!(
            "11111111 0 00 0 000110 0 1101 00110 111111111 {} 0 0 0",
            difference_60.repeat(5)
        );
        assert_eq!(
            decoder.decode(&block(&[sce(0, &loud)])),
            Err(Error::invalid(
                "a raw_data_block() whose samples are out of range"
            ))
        );
        assert_eq!(decoder.decode(&second).unwrap().interleaved(), expected);
    }

    /// A configuration of AAC LC in stereo at 48 kHz.
    fn stereo() -> AudioSpecificConfig {
        AudioSpecificConfig::parse(&bytes("00010 0011 0010 000")).unwrap()
    }

    #[test]
    fn a_pair_decodes_its_middle_and_side() {
        // A common long window of one band, M/S in every band: a middle
        // of (1, 0) and a side of (1, -1).
        let common = "0 00 0 000001 0 10";
        let stream = |y: i32, z: i32| {
            format!(
                "10110100 0110 00001 0 0 0 0 {} {}",
                book6(y, z),
                book6(0, 0)
            )
        };
        let cpe = format!("001 0000 1 {common} {} {} ", stream(1, 0), stream(1, -1));
        let mut decoder = Decoder::new(&stereo());
        let mut output = Vec::new();
        for elements in [[cpe], [format!("001 0000 0 {SILENT} {SILENT} ")]] {
            let samples = decoder.decode(&block(&elements)).unwrap();
            assert_eq!((samples.channels(), samples.len()), (2, BLOCK_SAMPLES));
            output.extend_from_slice(samples.interleaved());
        }
        // Left (2, -1), right (0, 1).
        let gain = 2f64.powi(20);
        let left = expected(&[(0, 2.0 * gain), (1, -gain)]);
        let right = expected(&[(1, gain)]);
        for (n, (frame, (&l, &r))) in output
            .chunks_exact(2)
            .zip(left.iter().zip(&right))
            .enumerate()
        {
            assert!(
                (f64::from(frame[0]) - l).abs() < 1e-8,
                "{n}: {} against {l}",
                frame[0]
            );
            assert!(
                (f64::from(frame[1]) - r).abs() < 1e-8,
                "{n}: {} against {r}",
                frame[1]
            );
        }
    }

    /// A coupling channel element of tag 0 coupled onto the SCE of tag
    /// `target`,
    /// at the gain of the first list,
    /// 1,
    /// of the stream `ics`.
    fn cce(target: u8, independently_switched: bool, after_tns: bool, ics: &str) -> String {
        let (ind, domain) = (u8::from(independently_switched), u8::from(after_tns));
        format!("010 0000 {ind} 000 0 {target:04b} {domain} 0 00 {ics} ")
    }

    #[test]
    fn coupling_channels_are_added_to_their_targets() {
        // A silent SCE with a coupling channel of the lines (1, -1) decodes
        // as an SCE of those lines, however the channel is coupled.
        let mut alone = Decoder::new(&mono());
        let mut expected = Vec::new();
        for ics in [pair(1, -1), SILENT.to_owned()] {
            expected
                .extend_from_slice(alone.decode(&block(&[sce(0, &ics)])).unwrap().interleaved());
        }
        for (independently_switched, after_tns) in [(false, false), (false, true), (true, false)] {
            let mut decoder = Decoder::new(&mono());
            let mut output = Vec::new();
            for ics in [pair(1, -1), SILENT.to_owned()] {
                let elements = [
                    cce(0, independently_switched, after_tns, &ics),
                    sce(0, SILENT),
                ];
                output.extend_from_slice(decoder.decode(&block(&elements)).unwrap().interleaved());
            }
            for (n, (&x, &y)) in output.iter().zip(&expected).enumerate() {
                assert!(
                    (x - y).abs() < 1e-7,
                    "{independently_switched} {after_tns}, {n}: {x} against {y}"
                );
            }
        }
    }

    #[test]
    fn coupling_channels_need_their_targets() {
        let mut decoder = Decoder::new(&mono());
        assert_eq!(
            decoder.decode(&block(&[sce(0, SILENT), cce(1, false, false, SILENT)])),
            Err(Error::invalid(
                "a coupling_channel_element() whose target is not in its raw_data_block()"
            ))
        );
        // Short windows coupled onto a long one.
        let short = "01100100 0 10 0 0000 0000000 0 0 0";
        assert_eq!(
            decoder.decode(&block(&[sce(0, SILENT), cce(0, false, false, short)])),
            Err(Error::invalid(
                "a dependently switched coupling_channel_element() of other windows than its target's"
            ))
        );
        // Independently switched, they may have any.
        assert!(
            decoder
                .decode(&block(&[sce(0, SILENT), cce(0, true, false, short)]))
                .is_ok()
        );
    }

    /// An ADTS frame of AAC LC at 48 kHz,
    /// of MPEG-4 audio or MPEG-2 AAC and
    /// of channel configuration `configuration`,
    /// of one block,
    /// `block`.
    fn frame(mpeg4: bool, configuration: u8, block: &[u8]) -> Vec<u8> {
        let header = format!(
            "111111111111 {} 00 1 01 0011 0 {configuration:03b} 0 0 0 0 {:013b} 11111111111 00",
            u8::from(!mpeg4),
            7 + block.len(),
        );
        [bytes(&header), block.to_vec()].concat()
    }

    #[test]
    fn adts_of_channel_configuration_0_waits_for_a_program_in_mpeg_4() {
        // A program of one front SCE of tag 0, aligned and without a
        // comment.
        let pce = "101 0000 01 0011 0001 0000 0000 00 000 0000 0 0 0 0 0000 000000 00000000 ";
        let without = block(&[sce(0, SILENT)]);
        let with = block(&[pce.to_owned(), sce(0, SILENT)]);
        for mpeg4 in [true, false] {
            let first = frame(mpeg4, 0, &without);
            let first = Frame::parse(&first).unwrap();
            let mut decoder = Decoder::from_adts(first.header());
            let samples = decoder.decode_adts(&first).unwrap();
            match mpeg4 {
                true => assert_eq!((samples.channels(), samples.len()), (0, 0)),
                false => assert_eq!((samples.channels(), samples.len()), (1, BLOCK_SAMPLES)),
            }
            let center = Some(&[Speaker::FrontCenter][..]);
            assert_eq!(samples.speakers(), if mpeg4 { None } else { center });
            let second = frame(mpeg4, 0, &with);
            let samples = decoder
                .decode_adts(&Frame::parse(&second).unwrap())
                .unwrap();
            assert_eq!((samples.channels(), samples.len()), (1, BLOCK_SAMPLES));
            assert_eq!(samples.speakers(), center);
        }
    }

    #[test]
    fn a_program_names_the_speakers_of_its_channels() {
        use crate::program_config::tests::digits;
        use Speaker::*;
        // At the start of a block, after its 3 bits of ID_PCE.
        let pce = |front: &[bool], back: &[bool], lfe| {
            format!("101 {} ", digits(3, front, &[], back, lfe, b""))
        };
        // 5.1 as a program: front center, front pair, back pair, LFE.
        let five_one = block(&[
            pce(&[false, true], &[true], 1),
            sce(0, SILENT),
            cpe(1),
            cpe(2),
            lfe(0),
        ]);
        let stereo = block(&[pce(&[true], &[], 0), cpe(0)]);
        let cases: [(&[u8], &[Speaker]); 2] = [
            (
                &five_one,
                &[
                    FrontCenter,
                    FrontLeft,
                    FrontRight,
                    SurroundLeft,
                    SurroundRight,
                    LowFrequency,
                ],
            ),
            (&stereo, &[FrontLeft, FrontRight]),
        ];
        for (block, expected) in cases {
            let frame = frame(true, 0, block);
            let frame = Frame::parse(&frame).unwrap();
            let mut decoder = Decoder::from_adts(frame.header());
            let samples = decoder.decode_adts(&frame).unwrap();
            assert_eq!(samples.channels(), expected.len());
            assert_eq!(samples.speakers(), Some(expected));
        }
        // A program of three pairs in front has no speakers.
        let wide = block(&[pce(&[true, true, true], &[], 0), cpe(0), cpe(1), cpe(2)]);
        let mut decoder = Decoder::from_raw(48_000, 0).unwrap();
        let samples = decoder.decode(&wide).unwrap();
        assert_eq!((samples.channels(), samples.speakers()), (6, None));
    }

    #[test]
    fn without_a_configuration_a_stream_decodes_from_its_rate_and_channels() {
        let first = block(&[sce(0, &pair(1, -1))]);
        let mut configured = Decoder::new(&mono());
        let expected = configured.decode(&first).unwrap().interleaved().to_vec();
        let mut decoder = Decoder::from_raw(48_000, 1).unwrap();
        let samples = decoder.decode(&first).unwrap();
        assert_eq!(samples.speakers(), Some(&[Speaker::FrontCenter][..]));
        assert_eq!(samples.interleaved(), expected);
        // The first block says whether the stream carries SBR.
        let mut decoder = Decoder::from_raw(24_000, 1).unwrap();
        let sbr = block(&[sce(0, SILENT), "110 0001 1101 0000 ".to_owned()]);
        let samples = decoder.decode(&sbr).unwrap();
        assert_eq!((samples.channels(), samples.sample_rate()), (2, 48_000));
        assert!(samples.sbr());
    }

    #[test]
    fn without_a_configuration_or_a_program_the_first_block_gives_the_channels() {
        let pce = "101 0000 01 0011 0001 0000 0000 00 000 0000 0 0 0 0 0000 000000 00000000 ";
        let mut decoder = Decoder::from_raw(48_000, 0).unwrap();
        let samples = decoder.decode(&block(&[sce(3, SILENT)])).unwrap();
        assert_eq!((samples.channels(), samples.len()), (1, BLOCK_SAMPLES));
        assert_eq!(samples.speakers(), Some(&[Speaker::FrontCenter][..]));
        // Those of two pairs, which the implicit mapping does not place,
        // have no speakers.
        let mut decoder = Decoder::from_raw(48_000, 0).unwrap();
        let samples = decoder.decode(&block(&[cpe(0), cpe(1)])).unwrap();
        assert_eq!((samples.channels(), samples.speakers()), (4, None));
        // A program in the first block gives them.
        let mut decoder = Decoder::from_raw(48_000, 0).unwrap();
        let with = block(&[pce.to_owned(), sce(0, SILENT)]);
        assert_eq!(decoder.decode(&with).unwrap().channels(), 1);
        assert!(decoder.decode(&block(&[sce(1, SILENT)])).is_err());
    }

    #[test]
    fn without_a_configuration_rates_and_configurations_are_checked() {
        for (rate, configuration) in [
            (0, 1),
            (1 << 24, 1),
            (u32::MAX, 1),
            (48_000, 8),
            (48_000, 15),
        ] {
            assert!(
                matches!(
                    Decoder::from_raw(rate, configuration),
                    Err(Error::Invalid(_))
                ),
                "{rate} {configuration}"
            );
        }
        for configuration in [0, 1, 7, 11, 14] {
            assert!(Decoder::from_raw((1 << 24) - 1, configuration).is_ok());
        }
        // The highest rate, with SBR.
        let mut decoder = Decoder::from_raw((1 << 24) - 1, 1).unwrap();
        let sbr = block(&[sce(0, SILENT), "110 0001 1101 0000 ".to_owned()]);
        let _ = decoder.decode(&sbr);
    }

    #[test]
    fn an_adts_header_of_another_stream_starts_it() {
        let mono = frame(true, 1, &block(&[sce(0, &pair(2, 2))]));
        let mono = Frame::parse(&mono).unwrap();
        let mut decoder = Decoder::from_adts(mono.header());
        decoder.decode_adts(&mono).unwrap();
        // The same block, in MPEG-2 AAC: decoded as by a new decoder.
        let mpeg2 = frame(false, 1, &block(&[sce(0, &pair(2, 2))]));
        let mpeg2 = Frame::parse(&mpeg2).unwrap();
        let samples = decoder.decode_adts(&mpeg2).unwrap().interleaved().to_vec();
        let mut fresh = Decoder::from_adts(mpeg2.header());
        assert_eq!(fresh.decode_adts(&mpeg2).unwrap().interleaved(), samples);
    }
}
