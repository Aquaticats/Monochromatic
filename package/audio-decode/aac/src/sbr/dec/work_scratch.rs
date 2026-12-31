//! Scratch arrays reused across frames by one SBR element.
use super::Cpx;

/// Scratch shared by one element's processing.
#[derive(Clone)]
pub(super) struct Work {
    pub(super) x_low: Vec<[Cpx; 40]>,
    /// Rows of `x_low` at and above this are all zero (see `lf_gen`).
    pub(super) x_low_rows: usize,
    pub(super) x_high: Vec<[Cpx; 40]>,
    pub(super) alpha0: [Cpx; 64],
    pub(super) alpha1: [Cpx; 64],
    pub(super) e_origmapped: [[f32; 48]; 7],
    pub(super) q_mapped: [[f32; 48]; 7],
    pub(super) s_mapped: [[bool; 48]; 7],
    pub(super) e_curr: [[f32; 48]; 7],
    pub(super) q_m: [[f32; 48]; 7],
    pub(super) s_m: [[f32; 48]; 7],
    pub(super) gain: [[f32; 48]; 7],
}

impl Work {
    pub(super) fn new() -> Self {
        return Self {
            x_low: vec![[[0.0; 2]; 40]; 32],
            x_low_rows: 0,
            x_high: vec![[[0.0; 2]; 40]; 64],
            alpha0: [[0.0; 2]; 64],
            alpha1: [[0.0; 2]; 64],
            e_origmapped: [[0.0; 48]; 7],
            q_mapped: [[0.0; 48]; 7],
            s_mapped: [[false; 48]; 7],
            e_curr: [[0.0; 48]; 7],
            q_m: [[0.0; 48]; 7],
            s_m: [[0.0; 48]; 7],
            gain: [[0.0; 48]; 7],
        };
    }
}
