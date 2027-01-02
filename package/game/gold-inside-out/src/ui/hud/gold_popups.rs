//! Floating "+gold" texts over the place a payout happened.
//!
//! What:
//!     `gold_popups.rs` holds the `Pop` component,
//!     the `POP_TIME` constant,
//!     and `pops`,
//!     which turns `Fx::Coins` messages into floating texts and moves and fades them.
//! Why:
//!     The player sees what each wreck or pad paid at the place it happened.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Pop = { at: Vec3; age: number };
//! const POP_TIME = 1.3;
//! function pops(commands, time, mode, view, fx, list): void;
//! ```

/// What:
///     `use super::*;` brings every name that `src/ui/hud.rs` holds or imports:
///     the parent `ui` module's colours and `words`,
///     `plate`,
///     `icon`,
///     `track` and `write` helpers,
///     the names it takes from `crate::game`,
///     `crate::tuning` and `crate::world`,
///     Bevy's prelude,
///     and the HUD node types and sibling parts that `hud.rs` passes on.
/// Why:
///     This file needs no import list of its own;
///     the parent already names every type and helper the instruments share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // See the import block at the top of src/ui/hud.rs.
/// ```
use super::*;

/// What:
///     Gold that something paid,
///     rising from where it broke.
///     `Pop` is the component on a floating gold text,
///     holding the world point where it started and its age in seconds.
/// Why:
///     `pops` can move and fade the text from the world point without storing a screen position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pop = { at: Vec3; age: number };
/// ```
#[derive(Component)]
pub(super) struct Pop {
    /// World point where the gold was paid,
    /// at the height the popup starts from.
    at: Vec3,
    /// Seconds since the popup appeared,
    /// frozen while the game pauses.
    age: f32,
}
/// What:
///     `POP_TIME` is the number of seconds a gold popup stays on screen.
/// Why:
///     Each payout shows long enough to read and then frees its text entity,
///     with the last 0.45 seconds used to fade it out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POP_TIME = 1.3;
/// ```
pub(super) const POP_TIME: f32 = 1.3;

/// What:
///     `pops` turns `Fx::Coins` messages into floating "+gold" texts and moves them up as they age.
///     A payout under 60 gold uses 20 pixel text and a larger one 27 pixel text,
///     the text starts with a left margin of 0.8 times its size,
///     and it rises 9 world units per second.
///     It fades over its last 0.45 seconds,
///     hides when its projected point is not in front of the camera,
///     and is removed after `POP_TIME` or when the game leaves fly and pause.
/// Why:
///     The player sees what each wreck or pad paid at the place it happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pops(commands, time, mode, view, fx, list): void {
///   for (const f of fx.read()) if (f.kind === 'Coins') commands.spawn(...);
///   for (const [e, p, node, colour, shadow] of list) { ... }
/// }
/// ```
pub(super) fn pops(mut commands: Commands, time: Res<Time>, mode: Res<State<Mode>>, view: Res<crate::render::View>, mut fx: MessageReader<Fx>, mut list: Query<(Entity, &mut Pop, &mut Node, &mut TextColor, &mut TextShadow)>) {
    let live = *mode.get() == Mode::Fly;
    let place = |at: Vec3, age: f32| {
        let (p, z) = view.project(at + Vec3::Z * age * 9.0);
        (percent((p.x * 0.5 + 0.5) * 100.0), percent((0.5 - p.y * 0.5) * 100.0), z > 1.0)
    };
    for f in fx.read() {
        if let Fx::Coins { at, gold } = f {
            let (left, top, _) = place(*at, 0.0);
            let size = if *gold < 60 { 20.0 } else { 27.0 };
            commands.spawn((Pop { at: *at, age: 0.0 }, words(format!("+{gold}"), size, GOLD), Node { position_type: PositionType::Absolute, left, top, margin: UiRect::left(px(-size * 0.8)), ..default() }, GlobalZIndex(-1)));
        }
    }
    for (e, mut p, mut n, mut c, mut s) in &mut list {
        if !matches!(mode.get(), Mode::Fly | Mode::Paused) {
            commands.entity(e).despawn();
            continue;
        }
        if live {
            p.age += time.delta_secs();
        }
        if p.age > POP_TIME {
            commands.entity(e).despawn();
            continue;
        }
        let (left, top, seen) = place(p.at, p.age);
        (n.left, n.top) = (left, top);
        n.display = if seen { Display::Flex } else { Display::None };
        let a = ((POP_TIME - p.age) / 0.45).min(1.0);
        c.0 = GOLD.with_alpha(a);
        s.color = Color::srgba(0.02, 0.0, 0.06, 0.75 * a);
    }
}
