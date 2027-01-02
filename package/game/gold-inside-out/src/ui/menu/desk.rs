//! What the menu holds between frames.
//!
//! What:
//!     `desk.rs` holds the `Desk` resource:
//!     the stack of open pages,
//!     the picked row,
//!     the last sheet shown,
//!     the queued actions,
//!     the mouse,
//!     the finger and the scroll,
//!     the `Finger` enum of what a finger on a touched page does,
//!     and `keep_plan`,
//!     which keeps the loading plan in step with the shop.
//! Why:
//!     The menu systems run in a chain each frame and share this one state;
//!     the plan lives here so it survives page changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Desk = { pages: Page[]; pick: number; sheet?: Sheet; todo: [Act, number][]; /* ... */ };
//! type Finger = 'Rests' | 'Slides' | 'Holds';
//! function keepPlan(world: World): void;
//! ```
/// What:
///     `use super::*;` brings every name that `src/ui/menu.rs` holds or imports:
///     the parent `ui` module's colours and its `words`,
///     `plate`,
///     `icon`,
///     `track` and `write` helpers,
///     the names taken from `crate::game`,
///     `crate::render`,
///     `crate::settings`,
///     `crate::show`,
///     `crate::tuning` and Bevy,
///     and the menu types and sibling parts that `menu.rs` passes on.
/// Why:
///     This file needs no import list of its own;
///     the parent already names every type and helper the menu pages share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // See the import block at the top of src/ui/menu.rs.
/// ```
use super::*;

/// The open pages,
/// last on top,
/// and the row that is picked.
#[derive(Resource, Default)]
pub(super) struct Desk {
    /// The open pages,
    /// the top one last.
    pub(super) pages: Vec<Page>,
    /// Index of the picked row in the top page's sheet.
    pub(super) pick: usize,
    /// The sheet the top page showed last,
    /// or none before the first page.
    pub(super) sheet: Option<Sheet>,
    /// Presses count only after this,
    /// so a fire button still held buys nothing.
    pub(super) wait: f32,
    /// The actions `press` queued,
    /// each with the direction it was pressed in.
    pub(super) todo: Vec<(Act, i32)>,
    /// The last cursor point seen in the window,
    /// so a pick changes only when the mouse moves.
    pub(super) mouse: Option<Vec2>,
    /// Whether the current mode has been seen once,
    /// so `turn` opens the first page.
    pub(super) seen: bool,
    /// The loading plan that follows what happens in the shop.
    pub(super) plan: Plan,
    /// A place on a bar that the mouse holds:
    /// the row,
    /// and the share.
    pub(super) set: Option<(usize, f32)>,
    /// The page just left,
    /// so that its row is picked again.
    pub(super) from: Option<Page>,
    /// How long left or right has been held.
    pub(super) held: f32,
    /// What the finger on the page does.
    pub(super) finger: Finger,
    /// How far the list has been dragged up.
    pub(super) slid: f32,
}

/// What:
///     `enum Finger` says what the finger on a touched page is doing:
///     resting,
///     sliding the list,
///     or holding a load bar.
/// Why:
///     `press` picks between sliding the list and dragging a bar from where the touch started,
///     and remembers which it chose until the finger lifts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Finger = 'Rests' | 'Slides' | 'Holds';
/// ```
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub(super) enum Finger {
    /// Up,
    /// or not yet clear what it wants.
    #[default]
    Rests,
    /// It moves the list.
    Slides,
    /// It holds a bar.
    Holds,
}
/// The plan follows what happens in the shop:
/// planes that are bought,
/// gold that is spent.
pub(super) fn keep_plan(world: &mut World) {
    let mode = *world.resource::<State<Mode>>().get();
    let mut plan = std::mem::take(&mut world.resource_mut::<Desk>().plan);
    if mode == Mode::Shop {
        let list = here(world);
        let (up, gold) = (*world.resource::<Upgrades>(), world.resource::<Wallet>().gold);
        let out = world.query::<&Plane>().iter(world).filter(|p| p.status != Status::Lost).count() > 1;
        let auto = world.contains_resource::<Bot>();
        let fresh = plan.loads.is_empty();
        if fresh || auto {
            plan = Plan { first: 0, second: if out || list.len() < 2 { None } else { Some(1) }, loads: list.iter().map(|p| p.load()).collect() };
            if !auto {
                let fly: Vec<usize> = std::iter::once(0).chain(plan.second).collect();
                plan.loads = fill(&list, &fly, &up, gold, 1.0);
            }
        }
        while plan.loads.len() < list.len() {
            // Just bought. It flies along if there is room, with what the gold is good for.
            let i = plan.loads.len();
            plan.loads.push(list[i].load());
            if !out && plan.second.is_none() {
                plan.second = Some(i);
                let mut fly = fill(&list[..=i], &[i], &up, gold.saturating_sub(plan.cost(&list)), 1.0);
                plan.loads[i] = fly.pop().unwrap();
            }
        }
        plan.loads.truncate(list.len());
        // Never more than you can pay, and never less hull than there is.
        for i in 0..list.len() {
            plan.loads[i].hull = plan.loads[i].hull.max(list[i].load().hull);
        }
        for i in [2, 3, 1, 0] {
            for who in (0..list.len()).rev() {
                if plan.cost(&list) > gold {
                    let mut now = list[who].load();
                    let least = (*part(&mut now, i)).min(*part(&mut plan.loads[who], i));
                    plan.trim_part(&list, gold, who, i, least);
                }
            }
        }
    } else if !plan.loads.is_empty() {
        plan = Plan::default();
    }
    world.resource_mut::<Desk>().plan = plan;
}
