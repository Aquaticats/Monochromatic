//! Measure the winning fragments with their own shaping and side bearings.
//! The tracking limits come from the approved Android and desktop comparison
//! in ../design/HANDOFF.md (two lines and even slash spacing).

/// Safe locations for wrapping and middle cuts supplied by the break finder.
use crate::breaks::Breaks;
/// Shared layout types the caller's renderer fills in.
use crate::{
    Face,
    Line,
    Metrics,
};

/// Shaped line with its tight width,
/// kept in its own file to stay within the code-line budget.
mod run;
/// One shaped line and its tight width,
/// used for every candidate fragment.
use run::Run;

/// Inter-letter adjustments in em.
/// Justifying a shorter companion line may take more space per letter than making the complete heading fit.
const CLOSE: f32 = -0.018;
/// Extra tracking in em when a line grows toward its guide without alignment.
const OPEN: f32 = 0.022;
/// Tighter limit in em when aligning the edges of two wrapped lines.
const ALIGN_CLOSE: f32 = -0.03;
/// Wider limit in em when aligning the edges of two wrapped lines to the same slash gap.
const ALIGN_OPEN: f32 = 0.088;
/// Ellipsis placed between the kept start and end of a shortened name.
const MARK: &str = "…";

/// One column of a pair:
/// its face and the runs chosen for each line.
/// Keeping both together lets every wrap,
/// cut and fit measure with the same host style.
#[derive(Clone)]
pub(super) struct Block {
    /// Font style the host shapes this column with.
    pub(super) face: Face,
    /// Chosen lines from top to bottom,
    /// empty when the name has no visible ink.
    runs: Vec<Run>,
}

/// Build and reshape one column's lines while preserving its face and readable ends.
impl Block {
    /// Shape one unchanged name as a single line,
    /// leaving an empty block for an empty name.
    /// Empty names keep a zero-width column so the slash and its gaps stay out.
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

    /// Natural width of the widest run in this column,
    /// compared against the room the layout offers.
    pub(super) fn width(&self) -> i32 {
        let mut width = 0;
        for run in &self.runs {
            width = width.max(run.line.ink.width());
        }
        return width;
    }

    /// Narrowest width the column can reach at tight tracking,
    /// used to decide whether wrapping or cutting is still needed.
    pub(super) fn min(&self) -> i32 {
        let mut width = 0;
        for run in &self.runs {
            width = width.max(run.line.ink.width().min(run.tight.width()));
        }
        return width;
    }

    /// Refresh each run's tight width at the given em so later minimum checks use the caller's text size.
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

    /// Replace the column with a two-line wrap at the best word boundary when that leaves more room.
    /// Wrapping keeps whole words visible and only wins when it actually reduces the minimum width.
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

    /// Keep both ends.
    /// The estimates select a nearby boundary in linear time.
    /// Recheck each chosen fragment with the renderer because kerning and shaping can change at the cut.
    /// Prefer the ends of words over fragments.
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

    /// A complete folder can occupy nearly half the row while only a few letters of the title's ending remain.
    /// Try one narrower whole-word cut.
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

    /// Widest width the column can reach at the open tracking limit,
    /// bounding how much room it may take.
    /// Adjusting the slash needs both extremes before it trusts a shared range.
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

    /// Turn the chosen runs into drawable lines fitted to the goal width,
    /// stretching only when allowed.
    /// The renderer receives exact origins and ink for every line,
    /// so fitting happens once here.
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
