//! Measure the winning fragments with their own shaping and side bearings.
//! The tracking limits come from the approved Android and desktop comparison
//! in ../design/HANDOFF.md (two lines and even slash spacing).

use crate::breaks::Breaks;
use crate::{
    Face,
    Ink,
    Line,
    Metrics,
};

/// Inter-letter adjustments in em. Justifying a shorter companion line may
/// take more space per letter than making the complete heading fit.
const CLOSE: f32 = -0.018;
const OPEN: f32 = 0.022;
const ALIGN_CLOSE: f32 = -0.03;
const ALIGN_OPEN: f32 = 0.088;
const MARK: &str = "…";

#[derive(Clone)]
struct Run {
    line: Line,
    tight: Ink,
}

#[derive(Clone)]
pub(super) struct Block {
    pub(super) face: Face,
    runs: Vec<Run>,
}

impl Run {
    fn new<M: Metrics>(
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

    fn tighten<M: Metrics>(
        &mut self,
        m: &mut M,
        face: Face,
        em: f32,
    ) -> Result<(), M::Error> {
        self.tight = m.ink(face, &self.line.text, em * CLOSE)?;
        return Ok(());
    }

    /// Change spacing only when it helps. If a genuinely short line cannot
    /// reach the guide, keep its natural spacing rather than stranding letters.
    fn fit<M: Metrics>(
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

impl Block {
    pub(super) fn single<M: Metrics>(
        m: &mut M,
        face: Face,
        text: &str,
    ) -> Result<Self, M::Error> {
        let mut runs = Vec::new();
        if !text.is_empty() {
            runs.push(Run::new(m, face, text)?);
        }
        return Ok(Self {
            face,
            runs,
        });
    }

    pub(super) fn width(&self) -> i32 {
        let mut width = 0;
        for run in &self.runs {
            width = width.max(run.line.ink.width());
        }
        return width;
    }

    pub(super) fn min(&self) -> i32 {
        let mut width = 0;
        for run in &self.runs {
            width = width.max(run.line.ink.width().min(run.tight.width()));
        }
        return width;
    }

    pub(super) fn tighten<M: Metrics>(
        &mut self,
        m: &mut M,
        em: f32,
    ) -> Result<(), M::Error> {
        for run in &mut self.runs {
            run.tighten(m, self.face, em)?;
        }
        return Ok(());
    }

    pub(super) fn wrap<M: Metrics>(
        &self,
        m: &mut M,
        em: f32,
        cuts: &Breaks<'_>,
    ) -> Result<Self, M::Error> {
        let Some((a, b)) = cuts.split() else {
            return Ok(self.clone());
        };
        let mut wrapped = Self {
            face: self.face,
            runs: vec![Run::new(m, self.face, a)?, Run::new(m, self.face, b)?],
        };
        wrapped.tighten(m, em)?;
        if wrapped.min() >= self.min() {
            return Ok(self.clone());
        }
        return Ok(wrapped);
    }

    /// Keep both ends. The estimates select a nearby boundary in linear time.
    /// Recheck each chosen fragment with the renderer because kerning and
    /// shaping can change at the cut. Prefer the ends of words over fragments.
    pub(super) fn shorten<M: Metrics>(
        &self,
        m: &mut M,
        em: f32,
        cuts: &Breaks<'_>,
        width: i32,
    ) -> Result<Self, M::Error> {
        if self.min() <= width {
            return Ok(self.clone());
        }
        let mark = Run::new(m, self.face, MARK)?;
        if mark.line.ink.width() > width {
            return Ok(Self {
                face: self.face,
                runs: Vec::new(),
            });
        }
        let mut runs = Vec::new();
        for head in [true, false] {
            let reserve = if head { mark.line.ink.width() } else { 0 };
            let mut budget = (width - reserve) as f32;
            let mut selected = None;
            // Natural advances sometimes discard a complete suffix that fits
            // at the tightest tracking. Shape the adjacent word first.
            let adjacent = cuts.adjacent_word(head, budget);
            if !adjacent.is_empty() {
                let mut value = adjacent.to_owned();
                if head {
                    value.push('…');
                }
                let mut candidate = Run::new(m, self.face, &value)?;
                candidate.tight = m.ink(self.face, &value, em * ALIGN_CLOSE)?;
                if candidate.tight.width() <= width {
                    runs.push(candidate);
                    continue;
                }
            }
            // The remaining choices bound work even for arbitrarily long names.
            for words in [true, false] {
                let piece = cuts.edge(head, budget, words);
                if piece.is_empty() {
                    continue;
                }
                let mut value = piece.to_owned();
                if head {
                    value.push('…');
                }
                let mut run = Run::new(m, self.face, &value)?;
                if run.line.ink.width() > width {
                    run.tighten(m, self.face, em)?;
                }
                let excess = run.tight.width() - width;
                if excess <= 0 {
                    selected = Some(run);
                    break;
                }
                budget -= excess as f32;
            }
            if let Some(run) = selected {
                runs.push(run);
            } else {
                let mut fragment = if head {
                    cuts.first_grapheme()
                } else {
                    cuts.last_grapheme()
                }
                .to_owned();
                if head {
                    fragment.push('…');
                }
                let run = Run::new(m, self.face, &fragment)?;
                if run.line.ink.width() <= width {
                    runs.push(run);
                } else if head {
                    runs.push(mark.clone());
                }
            }
        }
        if let [head, tail] = runs.as_slice()
            && let Some(prefix) = head.line.text.strip_suffix(MARK)
        {
            if let Some((first, last)) = cuts.reunited(prefix, &tail.line.text) {
                let mut whole = Vec::new();
                for text in [first, last] {
                    if !text.is_empty() {
                        let mut run = Run::new(m, self.face, text)?;
                        run.tight = m.ink(self.face, text, em * ALIGN_CLOSE)?;
                        whole.push(run);
                    }
                }
                runs = whole;
            } else {
                let mut prefix_text = prefix.trim_end_matches(['-', '_', '‐']).to_owned();
                if let Some(opener) = cuts.opener_after(prefix) {
                    prefix_text.push(opener);
                }
                if prefix_text != prefix && !prefix_text.is_empty() {
                    prefix_text.push('…');
                    let mut kept = Run::new(m, self.face, &prefix_text)?;
                    kept.tight = m.ink(self.face, &prefix_text, em * ALIGN_CLOSE)?;
                    if kept.tight.width() <= width {
                        runs[0] = kept;
                    }
                }
            }
        }
        return Ok(Self {
            face: self.face,
            runs,
        });
    }

    /// A complete folder can occupy nearly half the row while only a few
    /// letters of the title's ending remain. Try one narrower whole-word cut.
    /// Never trade away more graphemes than the title ending recovers.
    pub(super) fn restore_ending<M: Metrics>(
        &self,
        m: &mut M,
        em: f32,
        room: i32,
        folder: &Self,
        current: &Self,
        left: &Breaks<'_>,
        right: &Breaks<'_>,
    ) -> Result<Option<(Self, Self)>, M::Error> {
        let ([top, bottom], [head, tail]) = (folder.runs.as_slice(), current.runs.as_slice())
        else {
            return Ok(None);
        };
        let Some(prefix) = head.line.text.strip_suffix(MARK) else {
            return Ok(None);
        };
        if tail.line.ink.width() >= head.line.ink.width() {
            return Ok(None);
        }
        let Some((compact, lost)) = left.compact(top.line.ink.width() >= bottom.line.ink.width())
        else {
            return Ok(None);
        };
        let mut short = Self::single(m, Face::First, &compact)?;
        short.tighten(m, em)?;
        if short.min() >= folder.min() {
            return Ok(None);
        }
        let longer = self.shorten(m, em, right, room - short.min())?;
        let [start, end] = longer.runs.as_slice() else {
            return Ok(None);
        };
        let Some(gain) = end.line.text.strip_suffix(tail.line.text.as_str()) else {
            return Ok(None);
        };
        if start.line.text.starts_with(prefix) && crate::breaks::graphemes(gain.trim()) >= lost {
            return Ok(Some((short, longer)));
        }
        return Ok(None);
    }

    pub(super) fn max<M: Metrics>(
        &self,
        m: &mut M,
        em: f32,
    ) -> Result<i32, M::Error> {
        let mut largest = self.width();
        for run in &self.runs {
            largest = largest.max(m.ink(self.face, &run.line.text, em * OPEN)?.width());
        }
        return Ok(largest);
    }

    /// Widths at which the two lines can share both their beginning and end.
    pub(super) fn shared_range<M: Metrics>(
        &self,
        m: &mut M,
        em: f32,
    ) -> Result<Option<(i32, i32)>, M::Error> {
        if self.runs.len() != 2 {
            return Ok(None);
        }
        let mut lo = 0;
        let mut hi = i32::MAX;
        for run in &self.runs {
            lo = lo.max(m.ink(self.face, &run.line.text, em * ALIGN_CLOSE)?.width());
            hi = hi.min(m.ink(self.face, &run.line.text, em * ALIGN_OPEN)?.width());
        }
        return Ok((lo <= hi).then_some((lo, hi)));
    }

    pub(super) fn lines<M: Metrics>(
        &self,
        m: &mut M,
        em: f32,
        goal: i32,
        stretch: bool,
    ) -> Result<Vec<Line>, M::Error> {
        let mut result = Vec::new();
        for run in &self.runs {
            let actual = run.line.ink.width();
            if goal == actual || (!stretch && actual <= goal) {
                result.push(run.line.clone());
            } else {
                let align = self.runs.len() > 1 || actual < goal;
                result.push(run.fit(m, self.face, em, goal, align)?);
            }
        }
        return Ok(result);
    }
}
