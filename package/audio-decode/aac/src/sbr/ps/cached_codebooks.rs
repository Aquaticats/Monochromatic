use super::super::dec::SbrBook;
use super::parameter_codebooks::{
    HUFF_ICC_DF,
    HUFF_ICC_DT,
    HUFF_IID_DF0,
    HUFF_IID_DF1,
    HUFF_IID_DT0,
    HUFF_IID_DT1,
    HUFF_IPD_DF,
    HUFF_IPD_DT,
    HUFF_OPD_DF,
    HUFF_OPD_DT,
};
use std::sync::OnceLock;

pub(super) struct PsBooks {
    pub(super) iid_df: [SbrBook; 2], // [iid_quant]
    pub(super) iid_dt: [SbrBook; 2],
    pub(super) icc_df: SbrBook,
    pub(super) icc_dt: SbrBook,
    pub(super) ipd_df: SbrBook,
    pub(super) ipd_dt: SbrBook,
    pub(super) opd_df: SbrBook,
    pub(super) opd_dt: SbrBook,
}

pub(super) fn books() -> &'static PsBooks {
    static B: OnceLock<PsBooks> = OnceLock::new();
    return B.get_or_init(|| {
        return PsBooks {
            iid_df: [SbrBook::new(&HUFF_IID_DF0), SbrBook::new(&HUFF_IID_DF1)],
            iid_dt: [SbrBook::new(&HUFF_IID_DT0), SbrBook::new(&HUFF_IID_DT1)],
            icc_df: SbrBook::new(&HUFF_ICC_DF),
            icc_dt: SbrBook::new(&HUFF_ICC_DT),
            ipd_df: SbrBook::new(&HUFF_IPD_DF),
            ipd_dt: SbrBook::new(&HUFF_IPD_DT),
            opd_df: SbrBook::new(&HUFF_OPD_DF),
            opd_dt: SbrBook::new(&HUFF_OPD_DT),
        };
    });
}
