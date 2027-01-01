//! What one AAC channel and one channel element remember between frames.
//!
//! What:
//!     `Sce` is one channel's state:
//!     its side information,
//!     its decoded spectrum and dequantised data,
//!     the previous frame's windowed output (`saved`) for overlap-add,
//!     this frame's output (`output`),
//!     the LTP prediction history and the AAC-Main predictor states.
//!     `Element` is one syntax element:
//!     up to two `Sce` channels,
//!     the coupling description,
//!     the M/S stereo mask and the SBR channel state.
//! Why:
//!     AAC is a lapped transform:
//!     each frame's first half is added to the previous frame's second half,
//!     so a channel must keep 1024 samples of overlap (`saved`) between packets.
//!     Keeping one `Element` per tag lets `Decoder::elements` find it again on the next packet.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Sce = { ics: Ics; data: ChannelData; saved: Float32Array; output: Float32Array; /* ... */ };
//! type Element = { ch: [Sce, Sce]; coup: Coupling; present: boolean; /* ... */ };
//! ```

/// What:
///     `ChannelData` holds one channel's per-frame decoded payload:
///     band types,
///     scalefactors,
///     TNS filters,
///     the dequantised spectrum (`coeffs`) and quantised scratch (`quant`).
/// Why:
///     The spectral tools and synthesis read these fields after the bitstream parser fills them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { ChannelData } from './channel.ts';
/// ```
use super::channel::ChannelData;
/// What:
///     `Ics` is one channel's side information:
///     window sequence and shape,
///     band table and prediction fields.
/// Why:
///     Every frame's spectrum is windowed and grouped according to this information.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Ics } from './channel.ts';
/// ```
use super::channel::Ics;
/// What:
///     `MAX_PREDICTORS` is the fixed count of AAC-Main predictor states (672 spectral lines).
/// Why:
///     The predictor vector is sized with this limit and indexed by coefficient number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { MAX_PREDICTORS } from './channel.ts';
/// ```
use super::channel::MAX_PREDICTORS;
/// What:
///     `Coupling` is the coupling-channel side information:
///     application point,
///     targets and gains.
/// Why:
///     A CCE element stores this and the coupling stage reads it for its target elements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Coupling } from './tools.ts';
/// ```
use super::tools::Coupling;
/// What:
///     `PredState` is one AAC-Main lattice predictor's filter state.
/// Why:
///     Main prediction updates one state per spectral line and carries it into the next frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { PredState } from './tools.ts';
/// ```
use super::tools::PredState;
/// What:
///     `aot` is the Audio Object Type constant table,
///     here its AAC Main and AAC-LTP values.
/// Why:
///     Only those two profiles allocate prediction history,
///     so the constructor checks them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { aot } from '../config.ts';
/// ```
use crate::config::aot;

/// What:
///     `Sce` is one channel's persistent decode state plus this frame's payload.
///     `ics` is the side information,
///     `data` the spectrum and band metadata,
///     `saved` the previous frame's second half
///     for overlap-add (1536 samples allow the 1024+512 long/start/stop overlap shapes),
///     `output` this frame's PCM
///     (2048 samples allow a double-length HE-AAC frame),
///     `ltp_state` the LTP history,
///     `pred` the Main predictors.
/// Why:
///     The filterbank and predictor states survive across packets,
///     and both channels of a CPE own one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// struct Sce { ics: Ics; data: ChannelData; saved: number[]; output: number[]; ltp_state: number[]; pred: PredState[]; pred_init: boolean }
/// ```
#[derive(Clone)]
pub(crate) struct Sce {
    /// What:
    ///     `ics` is this channel's side information for the current frame (and the previous window shape for overlap).
    /// Why:
    ///     Dequantisation,
    ///     TNS and synthesis read it,
    ///     and the next frame updates it in place.
    pub ics: Ics,
    /// What:
    ///     `data` holds the band types,
    ///     scalefactors,
    ///     TNS filters,
    ///     dequantised spectrum and quantised scratch.
    /// Why:
    ///     The payload of one channel frame lives here and is reused across frames to avoid allocations.
    pub data: ChannelData,
    /// What:
    ///     `saved` keeps the previous frame's second half of time samples for overlap-add with this frame's first half.
    /// Why:
    ///     An MDCT frame overlaps its neighbours by half a window,
    ///     so the samples cannot be emitted until the next frame adds to them.
    pub saved: Vec<f32>,
    /// What:
    ///     `output` is this frame's windowed time samples after overlap-add,
    ///     one channel's slice of the decoded audio.
    /// Why:
    ///     `collect_output` reads it to interleave the final PCM.
    pub output: Vec<f32>,
    /// What:
    ///     `ltp_state` is the three 1024-sample block history AAC-LTP prediction reads from previous frames.
    /// Why:
    ///     Long-term prediction predicts from time samples up to 2048 samples back.
    ///     It is allocated only for AAC-LTP because other profiles never read it.
    pub ltp_state: Vec<f32>,
    /// What:
    ///     `pred` holds one AAC-Main lattice predictor state per spectral line that may be predicted.
    /// Why:
    ///     Backward-adaptive prediction carries filter state from frame to frame.
    ///     It is allocated only for AAC Main because other profiles never call the predictor.
    pub pred: Vec<PredState>,
    /// What:
    ///     `pred_init` says whether `pred` already holds valid state or still needs its first-frame reset.
    /// Why:
    ///     The first frame of a Main channel initialises the predictors once instead of on every frame.
    pub pred_init: bool,
}

/// What:
///      groups the constructor of one channel state.
/// Why:
///     Keeps the allocation rules of one channel in one place.
///
/// In TS you'd write (pseudocode):
///
impl Sce {
    /// What:
    ///     `Sce::new(object_type)` builds a zeroed channel state sized for one audio object type.
    /// Why:
    ///     A new element starts with silence and default side information,
    ///     and allocates prediction history only
    ///     for the profile that reads it (the local change noted in the module doc).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(objectType: number): Sce {
    ///   return { ics: defaultIcs(), data: defaultChannelData(), saved: zeros(1536), output: zeros(2048),
    ///            ltp_state: objectType === AAC_LTP ? zeros(3072) : [], pred: objectType === AAC_MAIN ? Array(MAX_PREDICTORS).fill(defaultPred()) : [], pred_init: false };
    /// }
    /// ```
    pub(super) fn new(object_type: u8) -> Self {
        // What: `return Self { ... };` builds the struct with every field initialised;
        // `vec![0.0; 1536]` makes a heap list of 1536 floats, equivalent to `new Float32Array(1536).fill(0)`.
        // Why: Returning a fresh value moves it into the slot that owns it; no cleanup is needed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { ics: defaultIcs(), data: defaultChannelData(), saved: zeros(1536), output: zeros(2048), /* ... */ };
        // ```
        return Self {
            ics: Ics::default(),
            data: ChannelData::default(),
            saved: vec![0.0; 1536],
            output: vec![0.0; 2048],
            // The profile cannot change between packets. Only AAC-LTP
            // updates the three-block prediction history in synthesize.
            ltp_state: if object_type == aot::AAC_LTP {
                // What: `Vec::new()` makes an empty heap list; `vec![0.0; 3 * 1024]` fills 3072 floats.
                // Why: Non-LTP profiles decode no LTP history, so an empty vector costs no memory.
                vec![0.0; 3 * 1024]
            } else {
                Vec::new()
            },
            // Only AAC Main invokes apply_prediction in either channel path.
            pred: if object_type == aot::AAC_MAIN {
                // What: `PredState::default()` builds a reset predictor; `MAX_PREDICTORS` copies are stored.
                // Why: One state per possible predicted spectral line is the shape apply_prediction indexes.
                vec![PredState::default(); MAX_PREDICTORS]
            } else {
                Vec::new()
            },
            pred_init: false,
        };
    }
}

/// What:
///     `Element` is one channel element's persistent state:
///     two channel states,
///     coupling data,
///     the current frame's M/S mask and window-sharing fields,
///     the raw SBR payload and its SBR state.
///     SCE and LFE use `ch[0]`;
///     CPE uses both;
///     CCE uses `ch[0]` as the coupling channel plus `coup`.
/// Why:
///     AAC syntax describes audio as elements rather than channels,
///     and the shared window,
///     M/S decisions and coupling targets belong to the element,
///     not to one channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// struct Element { ch: [Sce, Sce]; coup: Coupling; present: boolean; ms_mask: boolean[]; ms_present: number; common_window: boolean; sbr_payload?: [number[], number, boolean]; sbr?: SbrChannelState }
/// ```
#[derive(Clone)]
pub(crate) struct Element {
    /// What:
    ///     `ch` holds the element's two channel states;
    ///     a single-channel element uses index 0 and ignores index 1.
    /// Why:
    ///     A CPE decodes two channels together under one window,
    ///     while SCE and LFE need only the first slot.
    pub ch: [Sce; 2],
    /// What:
    ///     `coup` stores a CCE element's coupling point,
    ///     targets and gains.
    /// Why:
    ///     The coupling stage reads it later to add this element's scaled spectrum into target channels.
    pub coup: Coupling,
    /// What:
    ///     `present` says whether this element appeared in the current frame and must be rendered.
    /// Why:
    ///     Elements absent from a frame must not be re-rendered from last frame's spectrum,
    ///     and `advance` clears stale flags after an error.
    pub present: bool,
    /// What:
    ///     `ms_mask` is the per-band mid/side stereo decision,
    ///     indexed by window group times band.
    /// Why:
    ///     The CPE parser fills it and `apply_ms` reads it for every band in a common-window pair.
    pub ms_mask: Vec<bool>,
    /// What:
    ///     `ms_present` is the 2-bit M/S mask mode:
    ///     0 none,
    ///     1 per-band mask in `ms_mask`,
    ///     2 all bands on.
    /// Why:
    ///     Intensity stereo reads it to invert its sign under M/S,
    ///     and the parser stores the raw mode.
    pub ms_present: u8,
    /// What:
    ///     `common_window` records whether the CPE's two channels shared one `ics_info` in this frame.
    /// Why:
    ///     Tools such as M/S and prediction depend on the shared window and on this frame's decision.
    pub common_window: bool,
    /// What:
    ///     `sbr_payload` holds the raw SBR fill bits seen in this frame:
    ///     payload bytes,
    ///     bit count and whether a CRC byte is present.
    /// Why:
    ///     The SBR stage runs after synthesis and needs the bits the fill element carried.
    ///     Raw SBR extension payloads seen this frame (consumed by the SBR stage).
    pub sbr_payload: Option<(Vec<u8>, usize, bool)>,
    /// What:
    ///     `sbr` is the SBR stage's per-element state when HE-AAC decoding is active.
    /// Why:
    ///     SBR filters and envelope history persist across frames,
    ///     so the state lives on the element it belongs to.
    pub sbr: Option<Box<crate::sbr::dec::SbrChannelState>>,
}

/// What:
///      groups the constructor of one channel element.
/// Why:
///     Keeps the empty-state rules of one element in one place.
///
/// In TS you'd write (pseudocode):
///
impl Element {
    /// What:
    ///     `Element::new(object_type)` builds one empty element with the given profile's channel allocation.
    /// Why:
    ///     `output_configure` and the layout-discovery path allocate a slot as soon as the layout needs it,
    ///     and both channels start from the same profile.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(objectType: number): Element {
    ///   return { ch: [Sce.new(objectType), Sce.new(objectType)], coup: defaultCoupling(), present: false,
    ///            ms_mask: Array(128).fill(false), ms_present: 0, common_window: false, sbr_payload: undefined, sbr: undefined };
    /// }
    /// ```
    pub(super) fn new(object_type: u8) -> Self {
        // What: `Some(...)`/`None` are the two `Option` variants (`T | undefined` in TS); here `None` means no payload yet.
        // Why: Fill and SBR payloads arrive later in the frame, so the slots start empty.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { ch: [Sce.new(objectType), Sce.new(objectType)], coup: defaultCoupling(), present: false, ms_mask: Array(128).fill(false), ms_present: 0, common_window: false, sbr_payload: undefined, sbr: undefined };
        // ```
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
