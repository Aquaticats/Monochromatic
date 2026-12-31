// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The syntax of `ps_data()` (ISO/IEC 14496-3,
//! 8.4.2,
//! Tables 8.9 to 8.14),
//! and the indices of its parameters (8.5.2).

use crate::Error;
use crate::bitstream::BitReader;

use super::tables::{
    Codebook, ICC_DF, ICC_DT, IID_DF, IID_DF_FINE, IID_DT, IID_DT_FINE, IPD_DF, IPD_DT, OPD_DF,
    OPD_DT,
};

/// The most stereo bands of a kind of parameter.
pub const MAX_BANDS: usize = 34;

/// The QMF subsamples of a frame,
/// `numQMFSlots`,
/// with SBR of 1024-sample
/// frames (Annex 8.A.3).
pub const SLOTS: usize = 32;

/// The configuration that a PS header sends,
/// which holds until the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    /// `iid_mode` where `enable_iid`.
    pub iid_mode: Option<u8>,
    /// `icc_mode` where `enable_icc`.
    pub icc_mode: Option<u8>,
    /// `enable_ext`.
    pub ext: bool,
}

impl Header {
    fn read(r: &mut BitReader<'_>) -> Result<Self, Error> {
        let mode = |r: &mut BitReader<'_>| -> Result<Option<u8>, Error> {
            if !r.read_bool()? {
                return Ok(None);
            }
            match r.read(3)? as u8 {
                mode @ 0..=5 => Ok(Some(mode)),
                _ => Err(Error::invalid("a reserved iid_mode or icc_mode")),
            }
        };
        let iid_mode = mode(r)?;
        let icc_mode = mode(r)?;
        let ext = r.read_bool()?;
        Ok(Self {
            iid_mode,
            icc_mode,
            ext,
        })
    }

    /// `nr_iid_par`,
    /// or 0 where IID is not enabled (Table 8.24).
    pub fn iid_bands(&self) -> usize {
        self.iid_mode.map_or(0, bands)
    }

    /// `nr_icc_par`,
    /// or 0 where ICC is not enabled (Table 8.27).
    pub fn icc_bands(&self) -> usize {
        self.icc_mode.map_or(0, bands)
    }

    /// `nr_ipdopd_par`,
    /// or 0 where IID is not enabled (Table 8.24).
    pub fn ipdopd_bands(&self) -> usize {
        match self.iid_bands() {
            10 => 5,
            20 => 11,
            34 => 17,
            _ => 0,
        }
    }

    /// Whether IID is quantized on the fine grid,
    /// `iid_quant` (Table 8.24).
    pub fn fine(&self) -> bool {
        self.iid_mode.is_some_and(|mode| mode >= 3)
    }

    /// Whether ICC is mixed by procedure Rb,
    /// rather than Ra (Table 8.27).
    pub fn rb(&self) -> bool {
        // Spec gap: where ICC is not enabled, no icc_mode chooses the
        // mixing procedure. Ra is taken; with every ICC 1, the default,
        // both give the same coefficients.
        self.icc_mode.is_some_and(|mode| mode >= 3)
    }
}

/// `nr_iid_par_tab` and `nr_icc_par_tab` of a mode (Tables 8.24 and 8.27).
fn bands(mode: u8) -> usize {
    [10, 20, 34][usize::from(mode % 3)]
}

/// The indices of each kind of parameter of an envelope,
/// in its stereo
/// bands;
/// 0,
/// the default,
/// in those above the bands sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Indices {
    pub iid: [i8; MAX_BANDS],
    pub icc: [i8; MAX_BANDS],
    pub ipd: [i8; MAX_BANDS],
    pub opd: [i8; MAX_BANDS],
}

impl Default for Indices {
    fn default() -> Self {
        Self {
            iid: [0; MAX_BANDS],
            icc: [0; MAX_BANDS],
            ipd: [0; MAX_BANDS],
            opd: [0; MAX_BANDS],
        }
    }
}

/// A frame of parametric stereo:
/// the configuration in force,
/// and the
/// indices of each envelope at the QMF subsample of its border.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub header: Header,
    /// `enable_ipdopd`.
    pub ipdopd: bool,
    /// The QMF subsample `n_e` of each envelope's parameters,
    /// of
    /// `num_env` envelopes:
    /// none where the parameters before hold.
    pub borders: Vec<usize>,
    pub envelopes: Vec<Indices>,
    /// The indices that hold where there are no envelopes:
    /// those of the
    /// last envelope before,
    /// of each kind enabled,
    /// and the default of the
    /// others.
    pub held: Indices,
}

/// The reader of a stream's `ps_data()`s,
/// which keeps what the next one is
/// read with:
/// the header in force,
/// and the indices of the last envelope.
#[derive(Clone, Debug, Default)]
pub struct Reader {
    header: Option<Header>,
    last: Indices,
    /// Whether a `ps_data()` has started the decoding.
    started: bool,
}

impl Reader {
    /// Reads a `ps_data()`,
    /// and gives its frame,
    /// or none before the frame
    /// that starts the decoding:
    /// "A conformant decoder that receives PS
    /// data shall output the mono signal in the two output channels until a
    /// first ps_data() element with enable_ps_header==1 is received and in
    /// which for all enabled parameters frequency differential coding is
    /// employed and num_env>0" (ISO/IEC 14496-3,
    /// 8.6.6.2).
    pub fn read(&mut self, r: &mut BitReader<'_>) -> Result<Option<Frame>, Error> {
        let sent = r.read_bool()?; // enable_ps_header
        if sent {
            self.header = Some(Header::read(r)?);
        } else if !self.started {
            // Read only once a header has started the decoding.
            return Ok(None);
        }
        let Some(header) = self.header else {
            unreachable!("a header is read before a frame is");
        };
        let var_borders = r.read_bool()?; // frame_class
        let num_env_idx = r.read(2)? as usize;
        let num_env = match var_borders {
            false => [0, 1, 2, 4][num_env_idx],
            true => num_env_idx + 1,
        };
        let borders = match var_borders {
            false => (0..num_env)
                .map(|e| SLOTS * (e + 1) / num_env - 1)
                .collect(),
            true => {
                let mut borders = Vec::with_capacity(num_env);
                for _ in 0..num_env {
                    borders.push(r.read(5)? as usize); // border_position[e]
                }
                // Spec gap: the standard interpolates between borders that
                // follow one another, and says nothing of others. Borders
                // that do not increase are an error.
                if borders.windows(2).any(|pair| pair[1] <= pair[0]) {
                    return Err(Error::invalid("PS borders that do not increase"));
                }
                borders
            }
        };
        let start = !self.started;
        let mut frequency = true;
        let mut envelopes = vec![Indices::default(); num_env];
        let (iid_bands, icc_bands) = (header.iid_bands(), header.icc_bands());
        let (iid_df, iid_dt, iid_range) = match header.fine() {
            true => (&IID_DF_FINE, &IID_DT_FINE, 15),
            false => (&IID_DF, &IID_DT, 7),
        };
        for e in 0..num_env * usize::from(iid_bands > 0) {
            let before = if e == 0 {
                &self.last
            } else {
                &envelopes[e - 1]
            }
            .iid;
            let dt = r.read_bool()?; // iid_dt[e]
            frequency &= e > 0 || !dt;
            let iid = &mut envelopes[e].iid;
            read(
                r,
                dt,
                (iid_df, iid_dt),
                &before,
                &mut iid[..iid_bands],
                None,
            )?;
            if iid.iter().any(|&i| i.abs() > iid_range) {
                // Spec gap: an index beyond the grid has no IID.
                return Err(Error::invalid("an IID index beyond the grid"));
            }
        }
        for e in 0..num_env * usize::from(icc_bands > 0) {
            let before = if e == 0 {
                &self.last
            } else {
                &envelopes[e - 1]
            }
            .icc;
            let dt = r.read_bool()?; // icc_dt[e]
            frequency &= e > 0 || !dt;
            let icc = &mut envelopes[e].icc;
            read(
                r,
                dt,
                (&ICC_DF, &ICC_DT),
                &before,
                &mut icc[..icc_bands],
                None,
            )?;
            if icc.iter().any(|&i| !(0..=7).contains(&i)) {
                // Spec gap: as of IID.
                return Err(Error::invalid("an ICC index beyond the grid"));
            }
        }
        let mut ipdopd = false;
        if header.ext {
            let mut cnt = r.read(4)? as usize; // ps_extension_size
            if cnt == 15 {
                cnt += r.read(8)? as usize; // esc_count
            }
            let end = r.position() + 8 * cnt;
            if end > r.position() + r.remaining() {
                return Err(Error::Truncated);
            }
            while end.saturating_sub(r.position()) > 7 {
                if r.read(2)? != 0 {
                    // ps_extension_id: a reserved one has no syntax.
                    continue;
                }
                ipdopd = r.read_bool()?; // enable_ipdopd
                if ipdopd && iid_bands == 0 {
                    // "In the case enable_iid==%0, enable_ipdopd shall not
                    // be set to %1", whose parameters' number follows the
                    // IID's.
                    return Err(Error::invalid("IPD and OPD without IID"));
                }
                let bands = header.ipdopd_bands();
                for e in 0..num_env * usize::from(ipdopd) {
                    let (ipd_before, opd_before) = match e {
                        0 => (self.last.ipd, self.last.opd),
                        _ => (envelopes[e - 1].ipd, envelopes[e - 1].opd),
                    };
                    let dt = r.read_bool()?; // ipd_dt[e]
                    frequency &= e > 0 || !dt;
                    let ipd = &mut envelopes[e].ipd[..bands];
                    read(r, dt, (&IPD_DF, &IPD_DT), &ipd_before, ipd, Some(8))?;
                    let dt = r.read_bool()?; // opd_dt[e]
                    frequency &= e > 0 || !dt;
                    let opd = &mut envelopes[e].opd[..bands];
                    read(r, dt, (&OPD_DF, &OPD_DT), &opd_before, opd, Some(8))?;
                }
                r.read_bool()?; // reserved_ps
            }
            // A ps_extension() that reads past its ps_extension_size is
            // an error.
            let Some(fill) = end.checked_sub(r.position()) else {
                return Err(Error::invalid("a ps_extension() longer than its size"));
            };
            r.skip(fill)?;
        }
        if start {
            // Spec reading: "for all enabled parameters frequency
            // differential coding is employed" is taken of each kind's
            // first envelope, whose differences in time would be from
            // parameters the decoder does not have, "ensuring that the PS
            // data can be decoded correctly".
            if !sent || num_env == 0 || !frequency {
                return Ok(None);
            }
            self.started = true;
        }
        match envelopes.last() {
            Some(last) => self.last = *last,
            // Tables 8.50 to 8.52: with no envelopes, the parameters of each
            // kind enabled are held, and those of a kind not enabled are
            // set to the default.
            None => {
                if header.iid_mode.is_none() {
                    self.last.iid = [0; MAX_BANDS];
                }
                if header.icc_mode.is_none() {
                    self.last.icc = [0; MAX_BANDS];
                }
                if !ipdopd {
                    (self.last.ipd, self.last.opd) = ([0; MAX_BANDS], [0; MAX_BANDS]);
                }
            }
        }
        Ok(Some(Frame {
            header,
            ipdopd,
            borders,
            envelopes,
            held: self.last,
        }))
    }
}

/// Reads the parameters of a kind of an envelope into `indices`:
/// their
/// differences in time from `before`,
/// those of the envelope before,
/// where
/// `dt`,
/// and in frequency otherwise,
/// coded in `(df, dt)`,
/// and modulo
/// `modulo` where one is given,
/// as of IPD and OPD (8.5.2).
//
// Spec gap: differences in time from an envelope of another iid_mode or
// icc_mode, which "shall" not be sent, are taken from the index of the
// same stereo band.
fn read(
    r: &mut BitReader<'_>,
    dt: bool,
    (df_book, dt_book): (&Codebook, &Codebook),
    before: &[i8; MAX_BANDS],
    indices: &mut [i8],
    modulo: Option<i32>,
) -> Result<(), Error> {
    let book = if dt { dt_book } else { df_book };
    let mut previous = 0;
    for (b, index) in indices.iter_mut().enumerate() {
        let base = if dt { i32::from(before[b]) } else { previous };
        let value = base + book.read(r)?;
        previous = modulo.map_or(value, |m| value.rem_euclid(m));
        // Beyond any grid where it does not fit, which the caller rejects.
        *index = previous.clamp(-128, 127) as i8;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program_config::tests::bytes;

    fn read(reader: &mut Reader, digits: &str) -> Result<Option<Frame>, Error> {
        reader.read(&mut BitReader::new(&bytes(digits)))
    }

    /// A header of IID in 10 bands on the default grid,
    /// and of no ICC or
    /// extension.
    const HEADER: &str = "1 1 000 0 0";

    #[test]
    fn a_header_of_differences_in_frequency_starts_the_decoding() {
        let mut reader = Reader::default();
        // No header: not read.
        assert_eq!(read(&mut reader, "0 0 01 0 0000000000"), Ok(None));
        // A header, but differences in time.
        let dt = [HEADER, "0 01 1 0000000000"].concat();
        assert_eq!(read(&mut reader, &dt), Ok(None));
        // A header and differences in frequency: 1, 0, -1, then 0s.
        let df = [HEADER, "0 01 0 100 0 101 0000000"].concat();
        let frame = read(&mut reader, &df).unwrap().unwrap();
        assert_eq!(frame.borders, [31]);
        assert_eq!(
            &frame.envelopes[0].iid[..10],
            &[1, 1, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        // Then, without a header, differences in time from those: 1, then
        // 0s; of two envelopes, the second's from the first's.
        let frame = read(&mut reader, "0 0 10 1 110 000000000 1 0000000000")
            .unwrap()
            .unwrap();
        assert_eq!(frame.borders, [15, 31]);
        assert_eq!(&frame.envelopes[0].iid[..3], &[2, 1, 0]);
        assert_eq!(frame.envelopes[1], frame.envelopes[0]);
        // No envelopes: the parameters before hold.
        let frame = read(&mut reader, "0 0 00").unwrap().unwrap();
        assert!(frame.borders.is_empty() && frame.envelopes.is_empty());
    }

    #[test]
    fn borders_must_increase() {
        let mut reader = Reader::default();
        let frame = [HEADER, "1 01 01010 01010"].concat();
        assert_eq!(
            read(&mut reader, &frame),
            Err(Error::invalid("PS borders that do not increase"))
        );
    }

    #[test]
    fn indices_beyond_the_grid_are_an_error() {
        let mut reader = Reader::default();
        // 2, 4, 6, 8: past 7.
        let frame = [HEADER, "0 01 0 1100 1100 1100 1100 000000"].concat();
        assert_eq!(
            read(&mut reader, &frame),
            Err(Error::invalid("an IID index beyond the grid"))
        );
    }
}
