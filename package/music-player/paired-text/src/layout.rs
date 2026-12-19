//! Compose two measured columns.
//! The text origins are independent of both hit rectangles and the invisible bearings either side of the slash.

/// Candidate cut positions used when a name must wrap or shorten.
use crate::breaks::Breaks;
/// Shaped column that can be wrapped,
/// shortened and fitted to its share.
use crate::fitting::Block;
/// Shared layout types passed between the solver and its host renderer.
use crate::{
    Face,
    Line,
    Metrics,
    Pair,
    Space,
};

/// Width of the widest run in a column,
/// used as the column's visible extent.
/// All placement and centering compares visible ink rather than glyph advances.
fn widest(lines: &[Line]) -> i32 {
    let mut result = 0;
    for line in lines {
        result = result.max(line.ink.width());
    }
    return result;
}

/// Move a column so its visible left edge sits at the given boundary while the text origin stays free.
/// Side bearings differ per font,
/// so the origin is derived from the ink edge instead of assumed zero.
fn place(
    lines: &mut [Line],
    edge: i32,
) {
    for line in lines {
        line.x = edge - line.ink.left;
    }
}

/// Divide the space evenly only while both sides still need it.
/// A short name immediately yields its spare space.
/// With room to grow,
/// avoid stretching the shorter side simply to make the other side reach a guide.
fn share(
    room: i32,
    first: i32,
    second: i32,
) -> i32 {
    if first <= room / 2 {
        return first;
    }
    if second <= room - room / 2 {
        return room - second;
    }
    return room / 2;
}

/// Pick the first arrangement that fits both names before sacrificing content.
/// Tries one line,
/// tighter tracking and wrapping either or both sides,
/// and sets the cut flag only when a middle cut is needed.
fn choose<M: Metrics>(
    m: &mut M,
    first: &str,
    second: &str,
    room: i32,
    em: f32,
) -> Result<(Block, Block, bool), M::Error> {
    let mut a = Block::single(m, Face::First, first)?;
    let mut b = Block::single(m, Face::Second, second)?;
    if a.width().saturating_add(b.width()) <= room {
        return Ok((a, b, false));
    }
    a.tighten(m, em)?;
    b.tighten(m, em)?;
    if a.min().saturating_add(b.min()) <= room {
        return Ok((a, b, false));
    }

    // Only long strings need segmentation. Ask for advances once, not for
    // every prefix. Evaluate both ways of wrapping just one of the names.
    let fa = m.advances(Face::First, first)?;
    let fb = m.advances(Face::Second, second)?;
    let left = Breaks::new(first, &fa);
    let right = Breaks::new(second, &fb);
    // A longer neighbour must not force a split inside a short word.
    let two_a = if left.has_words() || a.min() > room / 2 {
        a.wrap(m, em, &left)?
    } else {
        a.clone()
    };
    let two_b = if right.has_words() || b.min() > room - room / 2 {
        b.wrap(m, em, &right)?
    } else {
        b.clone()
    };
    let wrap_first = two_a.min().saturating_add(b.min());
    let wrap_second = a.min().saturating_add(two_b.min());
    if wrap_second <= room
        && (wrap_first > room || two_b.width().max(a.width()) <= two_a.width().max(b.width()))
    {
        return Ok((a, two_b, false));
    }
    if wrap_first <= room {
        return Ok((two_a, b, false));
    }
    if two_a.min().saturating_add(two_b.min()) <= room {
        return Ok((two_a, two_b, false));
    }
    let split = share(room, two_a.min(), two_b.min());
    let mut clipped_a = two_a.shorten(m, em, &left, split)?;
    let mut clipped_b = two_b.shorten(m, em, &right, room - split)?;
    // One cut at a word may leave room for a whole extra word in the other.
    if clipped_a.min() < split && two_b.min() > room - split {
        clipped_b = two_b.shorten(m, em, &right, room - clipped_a.min())?;
    }
    if clipped_b.min() < room - split && two_a.min() > split {
        clipped_a = two_a.shorten(m, em, &left, room - clipped_b.min())?;
    }
    if two_a.min() <= split
        && two_b.min() > room - split
        && let Some((folder, title)) =
            two_b.restore_ending(m, em, room, &two_a, &clipped_b, &left, &right)?
    {
        return Ok((folder, title, true));
    }
    return Ok((clipped_a, clipped_b, true));
}

/// Pick a split near the natural widths.
/// If a wrapped title can end on the same pixel twice,
/// share space with the other column to do so.
fn adjust<M: Metrics>(
    m: &mut M,
    a: &Block,
    b: &Block,
    room: i32,
    em: f32,
    cut: bool,
) -> Result<(i32, i32, bool), M::Error> {
    let natural = a.width().saturating_add(b.width());
    let spare = room - natural;
    let lower = a.min().min(room);
    let upper = (room - b.min()).max(lower);
    if spare <= 0 && !cut {
        let first = (a.width() + spare / 2).clamp(lower, upper);
        return Ok((first, room - first, spare < 0));
    }
    let max_a = a.max(m, em)?;
    let max_b = b.max(m, em)?;
    if max_a.saturating_add(max_b) < room && !cut {
        return Ok((a.width(), b.width(), false));
    }
    let mut first = (a.width() + spare / 2).clamp(lower, upper);
    if max_a.saturating_add(max_b) >= room {
        first = first.clamp((room - max_b).max(lower), max_a.min(upper));
    }
    if let Some((lo, hi)) = b.shared_range(m, em)? {
        let best = room - (room - first).clamp(lo, hi);
        // The shared range has already been measured at both tracking limits.
        // It can admit a narrower title than the initial fit. Only shift the
        // slash when the other column can actually use the extra pixels.
        if best != first && best >= lower && widest(&a.lines(m, em, best, true)?) == best {
            first = best;
        }
    }
    return Ok((first, room - first, true));
}

/// Lay out a pair of single-line names.
/// The display uses a second row before sacrificing content.
/// If only one name exists it receives the whole area.
/// Return original data to accessibility clients,
/// separately from this plan.
pub fn layout<M: Metrics>(
    m: &mut M,
    space: Space,
    first: &str,
    second: &str,
) -> Result<Pair, M::Error> {
    let left = first.trim();
    let right = second.trim();
    if space.width <= 0
        || !space.em.is_finite()
        || space.em <= 0.0
        || (left.is_empty() && right.is_empty())
    {
        return Ok(Pair::default());
    }
    let gap = space.gap.max(0);
    let mut slash = None;
    let mut room = space.width;
    if !left.is_empty() && !right.is_empty() {
        let ink = m.ink(Face::Separator, "/", 0.0)?;
        room = room
            .saturating_sub(ink.width())
            .saturating_sub(gap.saturating_mul(2));
        if room <= 0 {
            return Ok(Pair::default());
        }
        slash = Some(Line {
            text: "/".to_owned(),
            tracking: 0.0,
            x: 0,
            ink,
        });
    }
    let (a, b, cut) = choose(m, left, right, room, space.em)?;
    let (wa, wb, fill) = adjust(m, &a, &b, room, space.em, cut)?;
    let mut first_lines = a.lines(m, space.em, wa, fill)?;
    let mut second_lines = b.lines(m, space.em, wb, fill)?;
    // A word boundary can make a column unable to use its entire allocation.
    // Offer those pixels to its peer before centering the pair.
    if fill && widest(&first_lines) + widest(&second_lines) < room {
        let title_room = room - widest(&first_lines);
        if title_room > wb {
            let trial = b.lines(m, space.em, title_room, true)?;
            if widest(&trial) > widest(&second_lines) {
                second_lines = trial;
            }
        }
        let folder_room = room - widest(&second_lines);
        if folder_room > wa {
            let trial = a.lines(m, space.em, folder_room, true)?;
            if widest(&trial) > widest(&first_lines) {
                first_lines = trial;
            }
        }
    }
    let first_width = widest(&first_lines);
    let second_width = widest(&second_lines);
    // The separator has meaning only between two visible runs.
    if first_width == 0 || second_width == 0 {
        slash = None;
        room = space.width;
    }
    let start = (room - first_width - second_width) / 2;
    place(&mut first_lines, start);
    let mut next = start + first_width;
    if let Some(separator) = &mut slash {
        next += gap;
        separator.x = next - separator.ink.left;
        next += separator.ink.width() + gap;
    }
    place(&mut second_lines, next);
    return Ok(Pair {
        first: first_lines,
        separator: slash,
        second: second_lines,
    });
}
