//! The Huffman codebooks that read SBR envelope and noise levels from bits.
use super::super::tables::{
    HUFF_ENV_1_5DB_F,
    HUFF_ENV_1_5DB_T,
    HUFF_ENV_3_0DB_F,
    HUFF_ENV_3_0DB_T,
    HUFF_ENV_BAL_1_5DB_F,
    HUFF_ENV_BAL_1_5DB_T,
    HUFF_ENV_BAL_3_0DB_F,
    HUFF_ENV_BAL_3_0DB_T,
    HUFF_NOISE_3_0DB_T,
    HUFF_NOISE_BAL_3_0DB_T,
};
use crate::Result;
use crate::bits::BitReader;
use std::sync::OnceLock;

pub struct SbrBook {
    /// (code,
    /// len,
    /// value),
    /// in canonical order.
    pub(super) entries: Vec<(u32, u8, i32)>,
    /// Index into `entries` + 1 (0 = longer than the table),
    /// by the next bits.
    pub(super) lut: Vec<u16>,
}

const SBR_LUT_BITS: u32 = 9;

impl SbrBook {
    pub(in crate::sbr) fn new(tab: &(&[(u8, u8)], i32)) -> Self {
        let (syms, off) = *tab;
        let mut acc: u64 = 0;
        let mut entries = Vec::with_capacity(syms.len());
        for &(s, l) in syms {
            let code = (acc >> (32 - u32::from(l))) as u32;
            entries.push((code, l, i32::from(s) + off));
            acc += 1u64 << (32 - u32::from(l));
        }
        let mut lut = vec![0u16; 1 << SBR_LUT_BITS];
        for (i, &(c, l, _)) in entries.iter().enumerate() {
            if u32::from(l) <= SBR_LUT_BITS {
                let span = 1usize << (SBR_LUT_BITS - u32::from(l));
                let base = (c as usize) << (SBR_LUT_BITS - u32::from(l));
                lut[base..base + span]
                    .iter_mut()
                    .for_each(|e| *e = i as u16 + 1);
            }
        }
        return Self {
            entries,
            lut,
        };
    }

    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(in crate::sbr) fn decode(
        &self,
        r: &mut BitReader,
    ) -> Result<i32> {
        let i = self.lut[r.peek_bits(SBR_LUT_BITS) as usize];
        if i != 0 {
            let (_, l, v) = self.entries[i as usize - 1];
            r.skip(l as usize)?;
            return Ok(v);
        }
        let peek = r.peek_bits(24);
        for &(c, l, v) in &self.entries {
            if u32::from(l) > SBR_LUT_BITS && (peek >> (24 - u32::from(l))) == c {
                r.skip(l as usize)?;
                return Ok(v);
            }
        }
        return Err(crate::Error::invalid("sbr: invalid Huffman codeword"));
    }
}

pub(super) struct Books {
    pub(super) env_1_5_t: SbrBook,
    pub(super) env_1_5_f: SbrBook,
    pub(super) bal_1_5_t: SbrBook,
    pub(super) bal_1_5_f: SbrBook,
    pub(super) env_3_0_t: SbrBook,
    pub(super) env_3_0_f: SbrBook,
    pub(super) bal_3_0_t: SbrBook,
    pub(super) bal_3_0_f: SbrBook,
    pub(super) noise_t: SbrBook,
    pub(super) noise_bal_t: SbrBook,
}

pub(super) fn books() -> &'static Books {
    static B: OnceLock<Books> = OnceLock::new();
    return B.get_or_init(|| {
        return Books {
            env_1_5_t: SbrBook::new(&HUFF_ENV_1_5DB_T),
            env_1_5_f: SbrBook::new(&HUFF_ENV_1_5DB_F),
            bal_1_5_t: SbrBook::new(&HUFF_ENV_BAL_1_5DB_T),
            bal_1_5_f: SbrBook::new(&HUFF_ENV_BAL_1_5DB_F),
            env_3_0_t: SbrBook::new(&HUFF_ENV_3_0DB_T),
            env_3_0_f: SbrBook::new(&HUFF_ENV_3_0DB_F),
            bal_3_0_t: SbrBook::new(&HUFF_ENV_BAL_3_0DB_T),
            bal_3_0_f: SbrBook::new(&HUFF_ENV_BAL_3_0DB_F),
            noise_t: SbrBook::new(&HUFF_NOISE_3_0DB_T),
            noise_bal_t: SbrBook::new(&HUFF_NOISE_BAL_3_0DB_T),
        };
    });
}
