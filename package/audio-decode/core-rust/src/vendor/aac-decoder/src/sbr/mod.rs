// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! Spectral band replication (SBR,
//! ISO/IEC 14496-3,
//! 4.6.18),
//! of the high
//! quality SBR tool.

pub mod bitstream;
pub mod envelope;
pub mod frequency;
pub mod hf;
pub mod qmf;
pub mod tables;

use std::ops::Range;

use crate::Error;
use crate::bitstream::BitReader;
use crate::crc::crc10;

use bitstream::{ChannelData, ElementData, Header};
use envelope::{Dequantized, Previous, Scalefactors};
use frequency::BandTables;
use hf::{
    AdjusterState, FRAME_SUBSAMPLES, HIGH_SUBSAMPLES, High, LOW_SUBSAMPLES, Low, RATE, T_HF_ADJ,
    T_HF_GEN,
};
use qmf::{ANALYSIS_BANDS, Analysis, Complex, SYNTHESIS_BANDS, Synthesis};

use crate::ps::hybrid::{DELAY, SPLIT};
use crate::ps::{self, Stereo};

/// The QMF subsamples `X(k, l)` of a channel's frame.
type Matrix = [[Complex; SYNTHESIS_BANDS]; FRAME_SUBSAMPLES];

/// The samples of a channel's frame of core output.
pub const CORE_SAMPLES: usize = FRAME_SUBSAMPLES * ANALYSIS_BANDS;

/// An SBR payload of a `raw_data_block()`:
/// the bits of its
/// `extension_payload()` after the `extension_type`,
/// and whether that is
/// `EXT_SBR_DATA_CRC`.
#[derive(Clone, Copy, Debug)]
pub struct Payload<'a> {
    pub data: &'a [u8],
    pub bits: (usize, usize),
    pub crc: bool,
}

impl Payload<'_> {
    fn range(&self) -> Range<usize> {
        self.bits.0..self.bits.1
    }
}

/// The tables of a header.
#[derive(Clone, Debug)]
struct Tables {
    header: Header,
    bands: BandTables,
    /// The limiter band table of the header's `bs_limiter_bands`.
    limiter: Vec<usize>,
}

/// The SBR decoder of an element:
/// of a single channel element,
/// a channel
/// pair element,
/// an independently switched coupling channel,
/// or of a
/// low frequency enhancement channel,
/// which is only upsampled.
#[derive(Clone, Debug)]
pub struct Element {
    /// `FsSBR`,
    /// twice the core's sampling frequency,
    /// also where the
    /// output is downsampled to the core's:
    /// "the internal sampling rate of
    /// the SBR tool will be 96kHz" for a core of 48 kHz (ISO/IEC 14496-3,
    /// Table 1.11,
    /// note a).
    fs_sbr: u32,
    /// The tables of the last header,
    /// once one is received.
    tables: Option<Tables>,
    channels: Vec<Channel>,
    /// The parametric stereo decoder of a single channel element whose
    /// output is of two channels.
    stereo: Option<Box<Stereo>>,
}

impl Element {
    /// The decoder of an element of `channels` channels at the core's
    /// sampling frequency `fs_core`,
    /// whose output is at twice that,
    /// or at
    /// that where `downsampled`.
    pub fn new(channels: usize, fs_core: u32, downsampled: bool) -> Self {
        Self {
            fs_sbr: 2 * fs_core,
            tables: None,
            channels: vec![Channel::new(downsampled); channels],
            stereo: None,
        }
    }

    /// The decoder of a single channel element at the core's sampling
    /// frequency `fs_core` whose output is of two channels:
    /// by its
    /// parametric stereo,
    /// where it sends it,
    /// or of its mono signal in both.
    pub fn parametric(fs_core: u32, downsampled: bool) -> Self {
        let mut element = Self::new(1, fs_core, downsampled);
        element.stereo = Some(Box::new(Stereo::new(element.channels[0].synthesis.bands())));
        element
    }

    /// The channels of the element's output.
    pub fn channels(&self) -> usize {
        self.channels.len() + usize::from(self.stereo.is_some())
    }

    /// Whether parametric stereo gave the two channels of the last frame,
    /// rather than the mono signal in both.
    pub fn parametric_stereo(&self) -> bool {
        self.stereo.as_ref().is_some_and(|stereo| stereo.active())
    }

    /// Whether what the element keeps for the next frame is within
    /// `limit` of zero.
    pub fn within(&self, limit: f64) -> bool {
        self.channels.iter().all(|channel| channel.within(limit))
            && self
                .stereo
                .as_ref()
                .is_none_or(|stereo| stereo.within(limit))
    }

    /// Decodes a frame of the element:
    /// its channels' core output `input`,
    /// [`CORE_SAMPLES`] samples of each,
    /// into `output`,
    /// with the SBR
    /// payload sent with it,
    /// if one is,
    /// of `sbr_data(ID_CPE)` where the
    /// element is a pair and of `sbr_data(ID_SCE)` otherwise.
    pub fn decode(
        &mut self,
        payload: Option<Payload<'_>>,
        input: &[&[f64]],
        output: &mut [&mut [f64]],
    ) -> Result<(), Error> {
        let pair = self.channels.len() == 2;
        let frame = match payload {
            Some(payload) => self.read(payload, pair)?,
            None => None,
        };
        let ps = match (&mut self.stereo, &frame, payload) {
            (Some(stereo), Some((data, _)), Some(payload)) => match &data.ps {
                Some(bits) => stereo.read(&mut BitReader::bits(payload.data, bits.clone()))?,
                None => None,
            },
            _ => None,
        };
        let mut x: Box<Matrix> = Box::new([[Complex::ZERO; SYNTHESIS_BANDS]; FRAME_SUBSAMPLES]);
        let mut decoded = Vec::with_capacity(self.channels.len());
        match &frame {
            None => {
                for (channel, input) in self.channels.iter_mut().zip(input) {
                    decoded.push(channel.decode(input, None, &mut x));
                    if self.stereo.is_none() {
                        channel.synthesize(&x, output[decoded.len() - 1]);
                    }
                }
            }
            Some((data, reset)) => {
                let Some(tables) = &self.tables else {
                    unreachable!("a frame is read with the tables of a header");
                };
                let values = Self::values(&mut self.channels, data, &tables.bands);
                let channels = self.channels.iter_mut().zip(&data.channels).zip(&values);
                for (((channel, data), values), input) in channels.zip(input) {
                    let frame = Frame {
                        data,
                        values,
                        tables,
                        reset: *reset,
                    };
                    decoded.push(channel.decode(input, Some(frame), &mut x));
                    if self.stereo.is_none() {
                        channel.synthesize(&x, output[decoded.len() - 1]);
                    }
                }
            }
        }
        if let (Some(stereo), [channel], [(ahead, sbr_end)], [left, right]) = (
            &mut self.stereo,
            &mut self.channels[..],
            &decoded[..],
            output,
        ) {
            let subsamples = ps::Subsamples {
                x: &x,
                ahead: *ahead,
                sbr_end: *sbr_end,
            };
            stereo.decode(
                &subsamples,
                ps.as_ref(),
                &mut channel.synthesis,
                left,
                right,
            );
        }
        Ok(())
    }

    /// The dequantized envelopes and noise floors of each channel of
    /// `data`,
    /// decoded from those of the frame before.
    fn values(
        channels: &mut [Channel],
        data: &ElementData,
        bands: &BandTables,
    ) -> Vec<Dequantized> {
        if data.coupling {
            let [first, second] = channels else {
                unreachable!("only a pair is coupled");
            };
            let levels = Scalefactors::decode(&data.channels[0], bands, &first.previous, 1);
            let balances = Scalefactors::decode(&data.channels[1], bands, &second.previous, 2);
            first.previous = levels.last(&data.channels[0]);
            second.previous = balances.last(&data.channels[1]);
            return Dequantized::coupled(&levels, &balances, &data.channels[0]).to_vec();
        }
        let mut values = Vec::with_capacity(channels.len());
        for (channel, data_channel) in channels.iter_mut().zip(&data.channels) {
            let decoded = Scalefactors::decode(data_channel, bands, &channel.previous, 1);
            channel.previous = decoded.last(data_channel);
            values.push(Dequantized::single(&decoded, data_channel));
        }
        values
    }

    /// Reads `sbr_extension_data()` from `payload`,
    /// and returns its
    /// `sbr_data()`,
    /// and whether its header resets the decoder;
    /// or none
    /// where no header has been received to read it with.
    fn read(
        &mut self,
        payload: Payload<'_>,
        pair: bool,
    ) -> Result<Option<(ElementData, bool)>, Error> {
        let mut r = BitReader::bits(payload.data, payload.range());
        if payload.crc {
            let sent = r.read(10)? as u16;
            // Spec gap: the standard does not say which bits
            // bs_sbr_crc_bits protects. It is taken to protect the rest of
            // the payload, from bs_header_flag to the last of its
            // bs_fill_bits: the CRCs of ISO/IEC 14496-26's al_sbr_e_32 and
            // al_sbr_i_32 sequences match so, and not over the bits up to
            // the end of sbr_data() where fill bits follow it; the test is
            // `sbr_sequences_decode_to_their_reference_waveforms`.
            let start = r.position();
            let protected =
                (start..payload.bits.1).map(|i| (payload.data[i / 8] >> (7 - i % 8)) & 1 == 1);
            // Spec gap: nor does it say what a decoder does where the CRC
            // does not match. As with those of ADTS, the block is an error.
            if crc10(protected) != sent {
                return Err(Error::invalid("an SBR payload whose CRC does not match"));
            }
        }
        let mut reset = false;
        if r.read_bool()? {
            // bs_header_flag
            let header = Header::read(&mut r)?;
            // "If the reset flag is set to one the decoder ... recalculates
            // the frequency band tables" (4.6.18.3.1): where any of the
            // fields they are made of changes.
            let changed = self
                .tables
                .as_ref()
                .is_none_or(|t| t.header.bands != header.bands);
            if changed {
                let bands = BandTables::new(self.fs_sbr, header.bands).map_err(|_| {
                    Error::invalid(
                        "an SBR header whose frequency band tables break the requirements",
                    )
                })?;
                let limiter = bands.limiter(header.limiter_bands);
                self.tables = Some(Tables {
                    header,
                    bands,
                    limiter,
                });
                reset = true;
            } else if let Some(tables) = &mut self.tables {
                if tables.header.limiter_bands != header.limiter_bands {
                    tables.limiter = tables.bands.limiter(header.limiter_bands);
                }
                tables.header = header;
            }
        }
        let Some(tables) = &self.tables else {
            // Spec gap: an SBR payload before the first header cannot be
            // read. The frame is upsampled, as with no payload.
            return Ok(None);
        };
        let data = ElementData::read(&mut r, &tables.bands, tables.header.amp_res, pair)?;
        Ok(Some((data, reset)))
    }
}

/// The data of a channel's SBR frame.
struct Frame<'a> {
    data: &'a ChannelData,
    values: &'a Dequantized,
    tables: &'a Tables,
    reset: bool,
}

/// The SBR decoder of a channel.
#[derive(Clone, Debug)]
struct Channel {
    analysis: Analysis,
    synthesis: Synthesis,
    /// `W'`,
    /// of the last `tHFGen` QMF subsamples of the frame before.
    w: [[Complex; ANALYSIS_BANDS]; T_HF_GEN],
    /// `Y'` of the QMF subsamples of the frame before from `lf` on.
    y: [[Complex; SYNTHESIS_BANDS]; HIGH_SUBSAMPLES - FRAME_SUBSAMPLES],
    /// `kx'`,
    /// `M'` and `lTemp`.
    kx: usize,
    m: usize,
    l_temp: usize,
    /// The scalefactors of the last envelope and noise floor.
    previous: Previous,
    /// `bs_invf_mode'` and `bwArray'`.
    invf_mode: [u8; bitstream::MAX_NOISE_BANDS],
    bw: [f64; bitstream::MAX_NOISE_BANDS],
    adjuster: AdjusterState,
}

impl Channel {
    fn new(downsampled: bool) -> Self {
        let bands = if downsampled {
            ANALYSIS_BANDS
        } else {
            SYNTHESIS_BANDS
        };
        Self {
            analysis: Analysis::default(),
            synthesis: Synthesis::new(bands),
            w: [[Complex::ZERO; ANALYSIS_BANDS]; T_HF_GEN],
            y: [[Complex::ZERO; SYNTHESIS_BANDS]; HIGH_SUBSAMPLES - FRAME_SUBSAMPLES],
            // "At start-up lTemp, kx' and bsco' are set to zero" (4.6.18.5).
            kx: 0,
            m: 0,
            l_temp: 0,
            previous: Previous::default(),
            invf_mode: [0; bitstream::MAX_NOISE_BANDS],
            bw: [0.0; bitstream::MAX_NOISE_BANDS],
            adjuster: AdjusterState::default(),
        }
    }

    /// Whether what the channel keeps for the next frame is within `limit`
    /// of zero.
    fn within(&self, limit: f64) -> bool {
        let complex = |x: &Complex| x.re.abs() <= limit && x.im.abs() <= limit;
        let real = |x: &f64| x.abs() <= limit;
        self.analysis.within(limit)
            && self.synthesis.within(limit)
            && self.w.iter().flatten().all(complex)
            && self.y.iter().flatten().all(complex)
            && self.adjuster.g_temp.iter().flatten().all(real)
            && self.adjuster.q_temp.iter().flatten().all(real)
    }

    /// Decodes a frame of the channel,
    /// its core output `input` into `x`,
    /// its QMF subsamples for the synthesis bank,
    /// by the SBR `frame` sent
    /// for it,
    /// or upsampled where none is;
    /// and gives the lower subbands of
    /// the 6 subsamples after them,
    /// and `kx + M`.
    fn decode(
        &mut self,
        input: &[f64],
        frame: Option<Frame<'_>>,
        x: &mut Matrix,
    ) -> ([[Complex; SPLIT]; DELAY], usize) {
        let mut w = [[Complex::ZERO; ANALYSIS_BANDS]; FRAME_SUBSAMPLES];
        for (w, input) in w.iter_mut().zip(input.chunks_exact(ANALYSIS_BANDS)) {
            *w = self.analysis.analyze(input);
        }
        // XLow (4.6.18.5): the last tHFGen subsamples of the frame before,
        // then those of this one.
        let (kx_before, kx) = match &frame {
            Some(frame) => (self.kx, frame.tables.bands.kx()),
            // "If the SBR tool is used for pure upsampling without SBR
            // processing", every subband of the low band.
            None => (ANALYSIS_BANDS, ANALYSIS_BANDS),
        };
        let mut x_low: Low = [[Complex::ZERO; ANALYSIS_BANDS]; LOW_SUBSAMPLES];
        for (x, w) in x_low.iter_mut().zip(&self.w) {
            x[..kx_before].copy_from_slice(&w[..kx_before]);
        }
        for (x, w) in x_low[T_HF_GEN..].iter_mut().zip(&w) {
            x[..kx].copy_from_slice(&w[..kx]);
        }
        let mut y: High = [[Complex::ZERO; SYNTHESIS_BANDS]; HIGH_SUBSAMPLES];
        let (m, l_temp) = match &frame {
            Some(frame) => {
                let Frame {
                    data,
                    values,
                    tables,
                    reset,
                } = frame;
                let n_q = tables.bands.n_q();
                let bw = hf::chirp_factors(
                    &data.invf_mode[..n_q],
                    &self.invf_mode[..n_q],
                    &self.bw[..n_q],
                );
                let mut x_high: High = [[Complex::ZERO; SYNTHESIS_BANDS]; HIGH_SUBSAMPLES];
                hf::generate(&x_low, &tables.bands, &data.grid, &bw, &mut x_high);
                hf::adjust(
                    &x_high,
                    data,
                    values,
                    &tables.bands,
                    &tables.limiter,
                    &tables.header,
                    *reset,
                    &mut self.adjuster,
                    &mut y,
                );
                self.bw = bw;
                self.invf_mode = data.invf_mode;
                let grid = &data.grid;
                let end = RATE * grid.t_e[grid.envelopes];
                (tables.bands.m(), end.saturating_sub(FRAME_SUBSAMPLES))
            }
            None => (0, 0),
        };
        // X (4.6.18.5): the low band, and the SBR range of Y' then Y.
        for (l, x) in x.iter_mut().enumerate() {
            *x = [Complex::ZERO; SYNTHESIS_BANDS];
            let row = &x_low[l + T_HF_ADJ];
            if l < self.l_temp {
                x[..self.kx].copy_from_slice(&row[..self.kx]);
                let range = self.kx..self.kx + self.m;
                x[range.clone()].copy_from_slice(&self.y[l + T_HF_ADJ][range]);
            } else {
                x[..kx].copy_from_slice(&row[..kx]);
                x[kx..kx + m].copy_from_slice(&y[l + T_HF_ADJ][kx..kx + m]);
            }
        }
        // The lower subbands of XLow after the frame, which the hybrid
        // filters of parametric stereo look ahead to (Annex 8.A.3).
        let ahead = std::array::from_fn(|i| {
            std::array::from_fn(|k| x_low[FRAME_SUBSAMPLES + T_HF_ADJ + i][k])
        });
        self.w.copy_from_slice(&w[FRAME_SUBSAMPLES - T_HF_GEN..]);
        self.y.copy_from_slice(&y[FRAME_SUBSAMPLES..]);
        // Spec gap: the standard gives kx', M' and lTemp after a frame of
        // SBR, not after one upsampled. After one, the next frame's XLow
        // takes the whole low band of the frame before, as the upsampled
        // frame did, and X no SBR range of it.
        (self.kx, self.m, self.l_temp) = (kx, m, l_temp);
        (ahead, kx + m)
    }

    /// Synthesizes the subsamples `x` into `output`.
    fn synthesize(&mut self, x: &Matrix, output: &mut [f64]) {
        let bands = self.synthesis.bands();
        for (x, output) in x.iter().zip(output.chunks_exact_mut(bands)) {
            self.synthesis.synthesize(&x[..bands], output);
        }
    }
}
