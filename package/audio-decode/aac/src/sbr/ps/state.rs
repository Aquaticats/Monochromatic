use super::{
    AP_LINKS,
    MAX_AP_DELAY,
    MAX_DELAY,
    MAX_ENV,
    MAX_PAR,
    MAX_SSB,
    PsState,
    QMF_SLOTS,
};

impl PsState {
    pub(crate) fn new() -> Self {
        return Self {
            start: false,
            enable_iid: false,
            iid_quant: 0,
            nr_iid_par: 0,
            nr_ipdopd_par: 0,
            enable_icc: false,
            icc_mode: 0,
            nr_icc_par: 0,
            enable_ext: false,
            num_env_old: 0,
            num_env: 0,
            enable_ipdopd: false,
            border_position: [0; MAX_ENV + 1],
            iid_par: [[0; MAX_PAR]; MAX_ENV],
            icc_par: [[0; MAX_PAR]; MAX_ENV],
            ipd_par: [[0; MAX_PAR]; MAX_ENV],
            opd_par: [[0; MAX_PAR]; MAX_ENV],
            is34bands: false,
            is34bands_old: false,
            slots: QMF_SLOTS,
            in_buf: vec![[[0.0; 2]; 44]; 5],
            delay: vec![[[0.0; 2]; QMF_SLOTS + MAX_DELAY]; MAX_SSB],
            ap_delay: vec![[[[0.0; 2]; QMF_SLOTS + MAX_AP_DELAY]; AP_LINKS]; 50],
            lbuf: vec![[[0.0; 2]; 32]; MAX_SSB],
            rbuf: vec![[[0.0; 2]; 32]; MAX_SSB],
            gain: vec![[0.0; 32]; 34],
            peak_decay_nrg: [0.0; 34],
            power_smooth: [0.0; 34],
            peak_decay_diff_smooth: [0.0; 34],
            h: [[[[0.0; MAX_PAR]; MAX_ENV + 1]; 2]; 4],
            opd_hist: [0; MAX_PAR],
            ipd_hist: [0; MAX_PAR],
        };
    }

    pub(crate) fn started(&self) -> bool {
        return self.start;
    }
}
