use super::PsState;
use super::cached_codebooks::books;
use super::ps_data_bitstream::Par;
use crate::Result;
use crate::bits::BitReader;

impl PsState {
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn read_extension(
        &mut self,
        r: &mut BitReader,
        id: u32,
    ) -> Result<usize> {
        if id != 0 {
            return Ok(0);
        }
        let start = r.position();
        let bk = books();
        self.enable_ipdopd = r.read_bool()?;
        if self.enable_ipdopd {
            for e in 0..self.num_env {
                let dt = r.read_bool()?;
                self.read_par(r, Par::Ipd, if dt { &bk.ipd_dt } else { &bk.ipd_df }, e, dt)?;
                let dt_opd = r.read_bool()?;
                self.read_par(
                    r,
                    Par::Opd,
                    if dt_opd { &bk.opd_dt } else { &bk.opd_df },
                    e,
                    dt_opd,
                )?;
            }
        }
        r.skip(1)?; // reserved_ps
        return Ok(r.position() - start);
    }
}
