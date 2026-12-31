//! Per-channel SBR data,
//! the element-level state and the seek-phase snapshot.
use super::super::qmf::QmfSynthState;
use super::Cpx;
use super::work_scratch::Work;

/// Per-channel SBR data and filterbank state.
#[derive(Clone)]
pub struct SbrChannel {
    pub(super) bs_num_env: usize,
    pub(super) bs_freq_res: [u8; 7],
    pub(super) t_env: [usize; 7],
    pub(super) t_env_num_env_old: usize,
    pub(super) t_q: [usize; 3],
    pub(super) bs_num_noise: usize,
    pub(super) bs_amp_res: bool,
    pub(super) e_a: [i32; 2],
    pub(super) bs_df_env: [bool; 5],
    pub(super) bs_df_noise: [bool; 2],
    pub(super) bs_invf_mode: [[u8; 5]; 2],
    pub(super) env_facs_q: [[i32; 48]; 6],
    pub(super) env_facs: [[f32; 48]; 6],
    pub(super) noise_facs_q: [[i32; 5]; 3],
    pub(super) noise_facs: [[f32; 5]; 3],
    pub(super) bs_add_harmonic_flag: bool,
    pub(super) bs_add_harmonic: [bool; 48],
    pub(super) s_indexmapped: [[bool; 48]; 8],
    pub(super) bw_array: [f32; 5],
    /// QMF analysis input:
    /// 288 history samples,
    /// then room for a frame.
    pub(super) ana_buf: Vec<f32>,
    pub(super) w: Vec<[[Cpx; 32]; 32]>,
    pub(super) ypos: usize,
    pub(super) y: Vec<Vec<[Cpx; 64]>>,
    pub(super) syn_v: QmfSynthState,
    pub(super) g_temp: Vec<[f32; 48]>,
    pub(super) q_temp: Vec<[f32; 48]>,
    pub(super) f_indexnoise: usize,
    pub(super) f_indexsine: usize,
}

impl SbrChannel {
    fn new() -> Self {
        return Self {
            bs_num_env: 0,
            bs_freq_res: [0; 7],
            t_env: [0; 7],
            t_env_num_env_old: 0,
            t_q: [0; 3],
            bs_num_noise: 0,
            bs_amp_res: false,
            e_a: [-1, -1],
            bs_df_env: [false; 5],
            bs_df_noise: [false; 2],
            bs_invf_mode: [[0; 5]; 2],
            env_facs_q: [[0; 48]; 6],
            env_facs: [[0.0; 48]; 6],
            noise_facs_q: [[0; 5]; 3],
            noise_facs: [[0.0; 5]; 3],
            bs_add_harmonic_flag: false,
            bs_add_harmonic: [false; 48],
            s_indexmapped: [[false; 48]; 8],
            bw_array: [0.0; 5],
            ana_buf: vec![0.0; 288 + 1024],
            w: vec![[[[0.0; 2]; 32]; 32]; 2],
            ypos: 0,
            y: vec![vec![[[0.0; 2]; 64]; 38]; 2],
            syn_v: QmfSynthState::new(),
            g_temp: vec![[0.0; 48]; 42],
            q_temp: vec![[0.0; 48]; 42],
            f_indexnoise: 0,
            f_indexsine: 0,
        };
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Spectrum {
    pub(super) start_freq: i32,
    pub(super) stop_freq: i32,
    pub(super) xover_band: i32,
    pub(super) freq_scale: i32,
    pub(super) alter_scale: i32,
    pub(super) noise_bands: i32,
}

const SPECTRUM_UNSET: Spectrum = Spectrum {
    start_freq: -1,
    stop_freq: -1,
    xover_band: -1,
    freq_scale: -1,
    alter_scale: -1,
    noise_bands: -1,
};

/// Monochromatic:
/// the sequence indices just before hf_assemble.
/// A repeated header with unchanged spectrum preserves them in uninterrupted
/// playback.
/// A new decoder starts both channels at phase zero.
#[derive(Clone, Copy)]
pub struct SbrPhase {
    pub(super) spectrum: Spectrum,
    pub(super) positions: [(usize, usize); 2],
}

/// Element-level SBR state.
#[derive(Clone)]
pub struct SbrChannelState {
    /// The SBR rate (twice the core rate);
    /// 0 until the first SBR payload.
    pub(super) sample_rate: u32,
    pub(super) start: bool,
    pub(super) reset: bool,
    pub(super) ready_for_dequant: bool,
    pub(super) id_aac: u8,
    pub(super) spectrum: Spectrum,
    pub(super) bs_amp_res_header: bool,
    pub(super) bs_limiter_bands: i32,
    pub(super) bs_limiter_gains: usize,
    pub(super) bs_interpol_freq: bool,
    pub(super) bs_smoothing_mode: bool,
    pub(super) bs_coupling: bool,
    pub(super) k: [usize; 3],
    pub(super) kx: [usize; 2],
    pub(super) m: [usize; 2],
    pub(super) kx_and_m_pushed: bool,
    pub(super) n_master: usize,
    pub(super) n: [usize; 2],
    pub(super) n_q: usize,
    pub(super) n_lim: usize,
    pub(super) f_master: [i32; 49],
    pub(super) f_tablelow: [usize; 25],
    pub(super) f_tablehigh: [usize; 49],
    pub(super) f_tablenoise: [usize; 6],
    pub(super) f_tablelim: [usize; 30],
    pub(super) num_patches: usize,
    pub(super) patch_num_subbands: [usize; 6],
    pub(super) patch_start_subband: [usize; 6],
    pub(super) data: [SbrChannel; 2],
    pub(super) ps: Option<Box<super::super::ps::PsState>>,
    /// Processing scratch kept across frames:
    /// every read in a call hits a value
    /// written earlier in that call,
    /// so it never needs re-zeroing.
    pub(super) wk: Option<Box<Work>>,
    /// The synthesis inputs X[38][64] per output channel,
    /// reused across frames.
    pub(super) xs: Option<Box<[Vec<[Cpx; 64]>; 2]>>,
}

impl SbrChannelState {
    pub(crate) fn new(id_aac: u8) -> Self {
        let mut s = Self {
            sample_rate: 0,
            start: false,
            reset: false,
            ready_for_dequant: false,
            id_aac,
            spectrum: SPECTRUM_UNSET,
            bs_amp_res_header: false,
            bs_limiter_bands: 0,
            bs_limiter_gains: 0,
            bs_interpol_freq: false,
            bs_smoothing_mode: false,
            bs_coupling: false,
            k: [0; 3],
            kx: [0; 2],
            m: [0; 2],
            kx_and_m_pushed: false,
            n_master: 0,
            n: [0; 2],
            n_q: 0,
            n_lim: 0,
            f_master: [0; 49],
            f_tablelow: [0; 25],
            f_tablehigh: [0; 49],
            f_tablenoise: [0; 6],
            f_tablelim: [0; 30],
            num_patches: 0,
            patch_num_subbands: [0; 6],
            patch_start_subband: [0; 6],
            data: [SbrChannel::new(), SbrChannel::new()],
            ps: None,
            wk: None,
            xs: None,
        };
        s.turnoff();
        return s;
    }

    /// Pure-upsampling mode until the next valid header.
    pub(super) fn turnoff(&mut self) {
        self.start = false;
        self.ready_for_dequant = false;
        self.kx[1] = 32;
        self.m[1] = 0;
        self.data[0].e_a[1] = -1;
        self.data[1].e_a[1] = -1;
        self.spectrum = SPECTRUM_UNSET;
    }
}
