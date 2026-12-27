//! What:
//!     Clicking,
//!     dragging and drawing a box on the page.
//! Why:
//!     Selecting works as in the file view of Dolphin,
//!     KDE's file manager.
//!     Read from its source on 2026-12-25
//!     (`src/kitemviews/kitemlistcontroller.cpp` of commit 71e180d) and written anew here:
//!     a click selects one graph,
//!     Control or the mark in the corner adds and takes away,
//!     Shift reaches from the last one to this one,
//!     and a box starts between graphs.
//!     Dolphin has no moving and no resizing of single items,
//!     so those follow this program's own rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const press = ({ page, button, spot, held }: Args): void => ...;
//! export const move = ({ page, spot, held }: Args): void => ...;
//! export const release = ({ page, spot }: Args): void => ...;
//! ```

/// All graphs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Arrangement } from './arrangement.ts';
/// ```
use crate::arrangement::Arrangement;
/// Moving and resizing graphs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { moveTo, resize } from './arranging.ts';
/// ```
use crate::arranging::{
    move_to,
    resize,
};
/// What the pointer is in the middle of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Doing } from './doing.ts';
/// ```
use crate::doing::Doing;
/// The page and the keys held down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Held, type Page } from './page.ts';
/// ```
use crate::page::{
    Held,
    Page,
};
/// Places on the page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Area, landing, type Landing, type Spot } from './placing.ts';
/// ```
use crate::placing::{
    Area,
    Landing,
    Spot,
    landing,
};
/// What lies under the pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Under } from './under_the_pointer.ts';
/// ```
use crate::under_the_pointer::Under;
/// What:
///     `HashSet` remembers which numbers it holds,
///     like a `Set`.
/// Why:
///     A box adds to what was selected before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set<number>()`.
/// ```
use std::collections::HashSet;

/// How many dots a pressed pointer has to move before it drags,
/// across and down together.
/// Qt,
/// and with it Dolphin,
/// starts with 10.
const DRAG_STARTS_AFTER: f32 = 10.0;

/// The button of the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// Selects and drags.
    Left,
    /// Opens the menu.
    Right,
}

/// What the pointer does to the page.
impl Page {
    /// What:
    ///     A button goes down.
    ///     The right button selects as the left one does,
    ///     except that it never takes away and never starts a drag;
    ///     the window opens the menu after it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// press({ button, spot, held }: Args): void
    /// ```
    pub fn press(
        &mut self,
        button: Button,
        spot: Spot,
        held: Held,
    ) {
        let under: Under = self.under(spot);
        // While selecting is turned on, a click counts as one with Control.
        let adds: bool = held.control || self.is_selecting;
        let Some(id) = under.graph() else {
            if !held.shift && !adds {
                self.selection.clear();
            }
            if button == Button::Left {
                self.doing = Doing::Boxing {
                    from: spot,
                    to: spot,
                    earlier: self.selection.selected().into_iter().collect(),
                };
            }
            return;
        };
        if button == Button::Left
            && let Under::Mark(marked) = under
        {
            self.selection.toggle(marked);
            self.selection.set_current(marked);
            self.selection.begin_range(marked);
            self.doing = Doing::Pressed {
                at: spot,
                id: marked,
                is_only_this: false,
                is_mark: true,
            };
            return;
        }
        let was_selected: bool = self.selection.is_selected(id);
        let is_plain: bool = !held.shift && !adds;
        if is_plain && !was_selected {
            self.selection.clear();
        }
        if !held.shift {
            self.selection.end_range();
        }
        self.selection.set_current(id);
        if adds && !held.shift && button == Button::Left && !matches!(under, Under::Corner(_)) {
            self.selection.toggle(id);
            self.selection.begin_range(id);
        } else if !held.shift || !self.selection.has_range() {
            self.selection.select(id);
            self.selection.begin_range(id);
        }
        if button == Button::Right {
            return;
        }
        self.doing = match under {
            Under::Corner(_) => Doing::Resizing {
                id,
                size: self.size_in_twelfths(id),
            },
            _ => Doing::Pressed {
                at: spot,
                id,
                is_only_this: is_plain && was_selected,
                is_mark: false,
            },
        };
    }

    /// The width and height of a graph as they are now.
    fn size_in_twelfths(
        &self,
        id: i32,
    ) -> (u8, u8) {
        return match self.arrangement.graph(id) {
            Some(graph) => (graph.width, graph.height),
            None => (1, 1),
        };
    }

    /// What:
    ///     The pointer moves while a button is down.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// drag({ spot, held }: Args): void
    /// ```
    pub fn drag(
        &mut self,
        spot: Spot,
        held: Held,
    ) {
        // `take` leaves `Nothing` behind, and each branch puts back what goes on.
        self.doing = match std::mem::take(&mut self.doing) {
            Doing::Pressed {
                at,
                id,
                ..
            } if (spot.x - at.x).abs() + (spot.y - at.y).abs() >= DRAG_STARTS_AFTER => {
                // A click with Control or on the mark can have taken this graph out just now.
                if !self.selection.is_selected(id) {
                    self.selection.select(id);
                }
                Doing::Moving {
                    at: spot,
                }
            }
            Doing::Moving {
                ..
            } => Doing::Moving {
                at: spot,
            },
            Doing::Boxing {
                from,
                earlier,
                ..
            } => self.draw_box(from, spot, earlier, held),
            Doing::Resizing {
                id,
                size,
            } => Doing::Resizing {
                id,
                size: match self.area_of(id) {
                    Some(area) => self.size.twelfths(spot.x - area.x, spot.y - area.y),
                    None => size,
                },
            },
            other => other,
        };
    }

    /// What:
    ///     Selects what the box touches.
    ///     With Shift the graphs from before stay,
    ///     with Control the ones in the box change sides,
    ///     and without either only the box counts.
    fn draw_box(
        &mut self,
        from: Spot,
        to: Spot,
        earlier: HashSet<i32>,
        held: Held,
    ) -> Doing {
        let switches: bool = held.control || self.is_selecting;
        let kept: HashSet<i32> = if held.shift || switches {
            earlier
        } else {
            HashSet::new()
        };
        let drawn: Area = Area::between(from, to);
        let mut inside: HashSet<i32> = HashSet::new();
        for placed in self.places() {
            if self.size.area(placed).touches(&drawn) {
                inside.insert(placed.id);
            }
        }
        // `^` gives what is in exactly one of two sets and `|` what is in either.
        let chosen: HashSet<i32> = if switches {
            &kept ^ &inside
        } else {
            &kept | &inside
        };
        self.selection.replace(chosen);
        if let Some(id) = self.under(to).graph() {
            self.selection.set_current(id);
        }
        return Doing::Boxing {
            from,
            to,
            earlier: kept,
        };
    }

    /// What:
    ///     The button goes up.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// release(spot: Spot): void
    /// ```
    pub fn release(
        &mut self,
        spot: Spot,
    ) {
        match std::mem::take(&mut self.doing) {
            Doing::Pressed {
                id,
                is_mark: true,
                ..
            } if self.under(spot) != Under::Mark(id) => {
                self.selection.toggle(id);
            }
            Doing::Pressed {
                id,
                is_only_this: true,
                ..
            } if self.under(spot).graph() == Some(id) => {
                self.selection.clear();
                self.selection.select(id);
                self.selection.begin_range(id);
            }
            Doing::Moving {
                at,
            } => {
                if let Some(place) = landing(self.places(), self.size, at) {
                    let ids: Vec<i32> = self.selected();
                    let old: Arrangement = self.arrangement.clone();
                    move_to(&mut self.arrangement, &ids, place.before);
                    self.remember(old);
                }
            }
            Doing::Resizing {
                size,
                ..
            } => {
                let ids: Vec<i32> = self.selected();
                let old: Arrangement = self.arrangement.clone();
                resize(&mut self.arrangement, &ids, Some(size.0), Some(size.1));
                self.remember(old);
            }
            _ => {}
        }
    }

    /// What:
    ///     Ends whatever is being dragged without doing it.
    ///     The answer says whether there was anything.
    pub fn give_up(&mut self) -> bool {
        return match std::mem::take(&mut self.doing) {
            Doing::Nothing
            | Doing::Pressed {
                ..
            } => false,
            Doing::Boxing {
                earlier,
                ..
            } => {
                self.selection.replace(earlier);
                true
            }
            Doing::Moving {
                ..
            }
            | Doing::Resizing {
                ..
            } => true,
        };
    }

    /// The box that is being drawn.
    pub fn drawn_box(&self) -> Option<Area> {
        return match &self.doing {
            Doing::Boxing {
                from,
                to,
                ..
            } => Some(Area::between(*from, *to)),
            _ => None,
        };
    }

    /// Where the graphs that are being moved would go.
    pub fn landing(&self) -> Option<Landing> {
        return match &self.doing {
            Doing::Moving {
                at,
            } => landing(self.places(), self.size, *at),
            _ => None,
        };
    }

    /// The outline a graph that is being resized would have.
    pub fn new_outline(&self) -> Option<Area> {
        let Doing::Resizing {
            id,
            size,
        } = &self.doing
        else {
            return None;
        };
        let old: Area = self.area_of(*id)?;
        let new: Area = self.size.area(&crate::placing::Placed {
            id: *id,
            left: 0,
            top: 0,
            width: u32::from(size.0),
            height: u32::from(size.1),
        });
        return Some(Area {
            width: new.width,
            height: new.height,
            ..old
        });
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "what_the_pointer_does_tests.rs"]
mod tests;
