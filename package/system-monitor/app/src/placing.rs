//! What:
//!     Where each graph stands on the page.
//! Why:
//!     The program has to know the places to tell what a pointer touches,
//!     so it tells them to the window too.
//!     A layout in the window would work out the same once more,
//!     and did so again for each graph while the window was made,
//!     which took half of the time of a launch.
//!     Sizes are twelfths of the page,
//!     so whole numbers are enough:
//!     a row is full at twelve.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Placed = { id: number; left: number; top: number; width: number; height: number };
//! export const place = (graphs: Graph[]): Placed[] => ...;
//! ```

/// One graph and the width of a full row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Graph, WHOLE_PAGE } from './arrangement.ts';
/// ```
use crate::arrangement::{
    Graph,
    WHOLE_PAGE,
};

/// What:
///     A graph with its place in twelfths of the page.
///     `u32` is a whole number that cannot be negative.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Placed = { id: number; left: number; top: number; width: number; height: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placed {
    /// The graph.
    pub id: i32,
    /// Twelfths from the left edge.
    pub left: u32,
    /// Twelfths from the top of the first row.
    pub top: u32,
    /// Its width.
    pub width: u32,
    /// The height of its row,
    /// which it fills.
    pub height: u32,
}

/// What:
///     Lays graphs in rows.
///     A graph that does not fit in the rest of a row starts the next one,
///     and a row is as high as its highest graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const place = (graphs: Graph[]): Placed[] => ...;
/// ```
pub fn place<'a>(graphs: impl IntoIterator<Item = &'a Graph>) -> Vec<Placed> {
    let mut places: Vec<Placed> = Vec::new();
    // Where the row starts in the list, where the next graph goes, and where the row stands.
    let mut row_start: usize = 0;
    let mut left: u32 = 0;
    let mut top: u32 = 0;
    for graph in graphs {
        let width: u32 = u32::from(graph.width);
        if left + width > u32::from(WHOLE_PAGE) {
            top += places[row_start].height;
            left = 0;
            row_start = places.len();
        }
        places.push(Placed {
            id: graph.id,
            left,
            top,
            width,
            height: u32::from(graph.height),
        });
        left += width;
        let mut highest: u32 = 0;
        for placed in &places[row_start..] {
            highest = highest.max(placed.height);
        }
        for placed in &mut places[row_start..] {
            placed.height = highest;
        }
    }
    return places;
}

/// A place on the page in dots.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spot {
    /// Dots from the left edge of the page.
    pub x: f32,
    /// Dots from its top.
    pub y: f32,
}

/// A rectangle on the page in dots.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Area {
    /// Its left edge.
    pub x: f32,
    /// Its top.
    pub y: f32,
    /// Its width.
    pub width: f32,
    /// Its height.
    pub height: f32,
}

/// The methods of a rectangle.
impl Area {
    /// The rectangle between two corners,
    /// in whichever order they come.
    pub fn between(
        one: Spot,
        other: Spot,
    ) -> Self {
        return Self {
            x: one.x.min(other.x),
            y: one.y.min(other.y),
            width: (one.x - other.x).abs(),
            height: (one.y - other.y).abs(),
        };
    }

    /// Whether a place is inside.
    pub fn holds(
        &self,
        spot: Spot,
    ) -> bool {
        return (self.x..self.x + self.width).contains(&spot.x)
            && (self.y..self.y + self.height).contains(&spot.y);
    }

    /// Whether two rectangles share a place.
    pub fn touches(
        &self,
        other: &Self,
    ) -> bool {
        return self.x < other.x + other.width
            && other.x < self.x + self.width
            && self.y < other.y + other.height
            && other.y < self.y + self.height;
    }
}

/// What:
///     The size of the page in dots:
///     the part of it a person sees at once,
///     without the space around it.
/// Why:
///     The gaps come out of the shares:
///     twelve graphs of a twelfth and their eleven gaps fill a row exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PageSize = { width: number; height: number; gap: number };
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PageSize {
    /// From the left edge of the first graph to the right edge of the last one.
    pub width: f32,
    /// From the top of the first row to the bottom of the last one that fits.
    pub height: f32,
    /// Between two graphs,
    /// and around all of them.
    pub gap: f32,
}

/// The methods of the size.
impl PageSize {
    /// What:
    ///     A twelfth of the page with its gap,
    ///     across and down.
    fn twelfth(&self) -> (f32, f32) {
        let whole: f32 = f32::from(WHOLE_PAGE);
        return (
            (self.width + self.gap) / whole,
            (self.height + self.gap) / whole,
        );
    }

    /// Where a graph stands in dots.
    pub fn area(
        &self,
        placed: &Placed,
    ) -> Area {
        let (across, down) = self.twelfth();
        return Area {
            x: self.gap + placed.left as f32 * across,
            y: self.gap + placed.top as f32 * down,
            width: placed.width as f32 * across - self.gap,
            height: placed.height as f32 * down - self.gap,
        };
    }

    /// What:
    ///     The size in twelfths that comes closest to one in dots.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// twelfths({ width, height }: Size): [number, number]
    /// ```
    pub fn twelfths(
        &self,
        width: f32,
        height: f32,
    ) -> (u8, u8) {
        let (across, down) = self.twelfth();
        return (
            closest_twelfths((width + self.gap) / across),
            closest_twelfths((height + self.gap) / down),
        );
    }
}

/// What:
///     Where graphs would go when they are let go here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Landing = { before?: number; mark: Area };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landing {
    /// The graph they would stand in front of,
    /// or `None` for the end.
    pub before: Option<i32>,
    /// The bar that shows it,
    /// in the gap.
    pub mark: Area,
}

/// How thick the bar is.
const THICKNESS_OF_THE_MARK: f32 = 4.0;

/// A number of twelfths as a whole one between a twelfth and the whole page.
fn closest_twelfths(twelfths: f32) -> u8 {
    // `as u8` stops at 0 and 255, also for numbers beyond them.
    return (twelfths.round() as u8).clamp(1, WHOLE_PAGE);
}

/// How far the pointer is from a graph:
/// nothing inside it,
/// and otherwise the way to its closest edge.
/// Down counts more than across,
/// so the pointer stays in its row.
fn way_to(
    area: Area,
    spot: Spot,
) -> f32 {
    /// A way that is longer than any across.
    const ANOTHER_ROW: f32 = 100_000.0;
    let across: f32 = (area.x - spot.x).max(spot.x - area.x - area.width).max(0.0);
    let down: f32 = (area.y - spot.y)
        .max(spot.y - area.y - area.height)
        .max(0.0);
    return down * ANOTHER_ROW + across;
}

/// What:
///     Finds the place between two graphs that is closest to the pointer:
///     in front of the graph under it when the pointer is in its left half,
///     and behind it in its right half.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const landing = ({ places, size, spot }: Args): Landing | undefined => ...;
/// ```
pub fn landing(
    places: &[Placed],
    size: PageSize,
    spot: Spot,
) -> Option<Landing> {
    let mut position: usize = 0;
    let mut least: f32 = f32::MAX;
    for (at, placed) in places.iter().enumerate() {
        let way: f32 = way_to(size.area(placed), spot);
        if way < least {
            least = way;
            position = at;
        }
    }
    let closest: &Placed = places.get(position)?;
    let area: Area = size.area(closest);
    let is_behind: bool = spot.x > area.x + area.width / 2.0;
    let edge: f32 = if is_behind {
        area.x + area.width
    } else {
        area.x - size.gap
    };
    let mut before: Option<i32> = None;
    if !is_behind {
        before = Some(closest.id);
    } else if let Some(next) = places.get(position + 1) {
        before = Some(next.id);
    }
    return Some(Landing {
        before,
        mark: Area {
            x: edge + (size.gap - THICKNESS_OF_THE_MARK) / 2.0,
            y: area.y,
            width: THICKNESS_OF_THE_MARK,
            height: area.height,
        },
    });
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "placing_tests.rs"]
mod tests;
