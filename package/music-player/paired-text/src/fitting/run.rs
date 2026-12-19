//! Shape one line and fit its letter spacing to a goal width without stranding its letters.

/// Painted bounds the host reports for one shaped text run.
use crate::Ink;
/// Line data and the host metrics interface shared with the parent fitting module.
use crate::{
    Face,
    Line,
    Metrics,
};

/// Tracking limits shared with the parent fitting module so candidates use the same bounds.
use super::{
    ALIGN_CLOSE,
    ALIGN_OPEN,
    CLOSE,
    OPEN,
};

/// One shaped line and the tightest width it can reach,
/// measured together so shortening can compare them.
#[derive(Clone)]
pub(super) struct Run {
    /// Text,
    /// origin,
    /// tracking and painted ink at the line's natural spacing.
    pub(super) line: Line,
    /// Measured ink at the tightest allowed tracking,
    /// used as the lower bound before shaping more candidates.
    pub(super) tight: Ink,
}

/// Shape one run once and fit its tracking to a target width without pasting its letters apart.
impl Run {
    /// Shape text once at natural tracking and remember both the drawable line and its tight width.
    /// Starting from both measurements lets tightening and shortening reuse them instead of reshaping.
    pub(super) fn new<M: Metrics>(
        m: &mut M,
        face: Face,
        text: &str,
    ) -> Result<Self, M::Error> {
        let ink = m.ink(face, text, 0.0)?;
        let line = Line {
            text: text.to_owned(),
            ink,
            x: 0,
            tracking: 0.0,
        };
        return Ok(Self {
            line,
            tight: ink,
        });
    }

    /// Record the narrowest width this line can reach at the tight tracking limit.
    /// Every later comparison of candidate columns then uses one consistent lower bound.
    pub(super) fn tighten<M: Metrics>(
        &mut self,
        m: &mut M,
        face: Face,
        em: f32,
    ) -> Result<(), M::Error> {
        self.tight = m.ink(face, &self.line.text, em * CLOSE)?;
        return Ok(());
    }

    /// Change spacing only when it helps.
    /// If a genuinely short line cannot reach the guide,
    /// keep its natural spacing rather than stranding letters.
    pub(super) fn fit<M: Metrics>(
        &self,
        m: &mut M,
        face: Face,
        em: f32,
        goal: i32,
        align: bool,
    ) -> Result<Line, M::Error> {
        let raw = self.line.ink.width();
        if raw == goal || self.line.text.is_empty() {
            return Ok(self.line.clone());
        }
        let grow = raw < goal;
        let limit = em
            * match (grow, align) {
                (true, true) => ALIGN_OPEN,
                (true, false) => OPEN,
                (false, true) => ALIGN_CLOSE,
                (false, false) => CLOSE,
            };
        let extreme = if !grow && !align && self.tight.width() < raw {
            self.tight
        } else {
            m.ink(face, &self.line.text, limit)?
        };
        if grow && extreme.width() < goal {
            return Ok(self.line.clone());
        }
        let mut answer = self.line.clone();
        if !grow && extreme.width() >= goal {
            if extreme.width() < raw {
                answer.ink = extreme;
                answer.tracking = limit;
            }
            return Ok(answer);
        }
        let (mut low, mut lower, mut high, mut upper) = if grow {
            (0.0, self.line.ink, limit, extreme)
        } else {
            (limit, extreme, 0.0, self.line.ink)
        };
        // Interpolate in pixel widths. Once a measurement cannot refine a
        // bracket, take its midpoint. Never search below one font subpixel.
        while lower.width() < goal && upper.width() > goal && high - low > 1.0 / 64.0 {
            let ratio = (goal - lower.width()) as f32 / (upper.width() - lower.width()) as f32;
            let step = low + (high - low) * ratio.clamp(0.25, 0.75);
            if step <= low || step >= high {
                break;
            }
            let ink = m.ink(face, &self.line.text, step)?;
            if ink.width() <= goal {
                lower = ink;
                low = step;
            } else {
                upper = ink;
                high = step;
            }
        }
        if upper.width() == goal {
            answer.ink = upper;
            answer.tracking = high;
        } else {
            answer.ink = lower;
            answer.tracking = low;
        }
        return Ok(answer);
    }
}
