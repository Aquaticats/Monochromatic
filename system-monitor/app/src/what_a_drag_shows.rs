//! What:
//!     What the page shows while something is dragged:
//!     the box,
//!     the place where moved graphs would go,
//!     and the new outline of a resized one.
//! Why:
//!     A person sees what letting go would do before they do it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const drawnBox = (page: Page): Area | undefined => ...;
//! export const landing = (page: Page): Landing | undefined => ...;
//! export const newOutline = (page: Page): Area | undefined => ...;
//! ```

/// What the pointer is in the middle of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Doing } from './doing.ts';
/// ```
use crate::doing::Doing;
/// The page whose drag is shown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Page } from './page.ts';
/// ```
use crate::page::Page;
/// Rectangles on the page,
/// and the place between two graphs that is closest to the pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Area, type Landing, landing, type Placed } from './placing.ts';
/// ```
use crate::placing::{
    Area,
    Landing,
    Placed,
    landing,
};

/// What a drag shows.
impl Page {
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
                ..
            } => landing(self.places(), self.size, *at),
            _ => None,
        };
    }

    /// The outline a graph that is being resized would have.
    pub fn new_outline(&self) -> Option<Area> {
        let Doing::Resizing {
            id,
            size,
            ..
        } = &self.doing
        else {
            return None;
        };
        let old: Area = self.area_of(*id)?;
        let new: Area = self.size.area(&Placed {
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
