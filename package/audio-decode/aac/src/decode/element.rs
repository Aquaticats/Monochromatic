use super::channel::{
    ChannelData,
    Ics,
    MAX_PREDICTORS,
};
use super::tools::{
    Coupling,
    PredState,
};
use crate::config::aot;

/// One channel's persistent decode state + this frame's payload.
#[derive(Clone)]
pub(crate) struct Sce {
    pub ics: Ics,
    pub data: ChannelData,
    pub saved: Vec<f32>,
    pub output: Vec<f32>,
    pub ltp_state: Vec<f32>,
    pub pred: Vec<PredState>,
    pub pred_init: bool,
}

impl Sce {
    pub(super) fn new(object_type: u8) -> Self {
        return Self {
            ics: Ics::default(),
            data: ChannelData::default(),
            saved: vec![0.0; 1536],
            output: vec![0.0; 2048],
            // The profile cannot change between packets. Only AAC-LTP
            // updates the three-block prediction history in synthesize.
            ltp_state: if object_type == aot::AAC_LTP {
                vec![0.0; 3 * 1024]
            } else {
                Vec::new()
            },
            // Only AAC Main invokes apply_prediction in either channel path.
            pred: if object_type == aot::AAC_MAIN {
                vec![PredState::default(); MAX_PREDICTORS]
            } else {
                Vec::new()
            },
            pred_init: false,
        };
    }
}

/// A channel element (SCE/LFE use `ch[0]`;
/// CPE both;
/// CCE `ch[0]` + coupling).
#[derive(Clone)]
pub(crate) struct Element {
    pub ch: [Sce; 2],
    pub coup: Coupling,
    pub present: bool,
    pub ms_mask: Vec<bool>,
    pub ms_present: u8,
    pub common_window: bool,
    /// Raw SBR extension payloads seen this frame (consumed by the SBR stage).
    pub sbr_payload: Option<(Vec<u8>, usize, bool)>,
    pub sbr: Option<Box<crate::sbr::dec::SbrChannelState>>,
}

impl Element {
    pub(super) fn new(object_type: u8) -> Self {
        return Self {
            ch: [Sce::new(object_type), Sce::new(object_type)],
            coup: Coupling::default(),
            present: false,
            ms_mask: vec![false; 128],
            ms_present: 0,
            common_window: false,
            sbr_payload: None,
            sbr: None,
        };
    }
}
