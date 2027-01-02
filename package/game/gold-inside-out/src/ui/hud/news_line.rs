//! The line of news at the top of the screen.
//!
//! What:
//!     `news_line.rs` holds the `News` resource,
//!     `hear`,
//!     which turns this frame's messages into a queue of news lines and fades the current one,
//!     and `make_room`,
//!     which moves the news and advice lines clear of the touch controls and the shop.
//! Why:
//!     The player must hear about running dry without waiting behind older messages,
//!     and the first landing,
//!     firing and bombing hints must not repeat once done.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class News { line = ''; age = 0; queue: string[] = []; part = 0; /* ... */ }
//! function hear(time, mode, fx, news, ...): void;
//! function makeRoom(hand, mode, lines): void;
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
///     The line of news on screen,
///     and what the player has already done once.
///     `News` is a Bevy resource that holds the current line,
///     the waiting lines,
///     the announced part of the valley,
///     and the first-time hints already seen.
/// Why:
///     Several systems add messages,
///     and one system shows them one at a time and remembers which hints are no longer needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class News {
///   line = ''; age = 0; queue: string[] = []; part = 0;
///   flown = 0; fired = false; bombed = false; landed = false; swapped = false;
/// }
/// ```
#[derive(Resource, Default)]
pub(super) struct News {
    /// Text of the news line being shown,
    /// or an empty string when nothing is shown.
    pub(super) line: String,
    /// Seconds the current line has been on screen,
    /// used to fade it in,
    /// keep it a while and fade it out.
    pub(super) age: f32,
    /// Messages waiting to be shown in order,
    /// with the newest added at the end.
    pub(super) queue: Vec<String>,
    /// How many named parts of the valley have already been announced.
    pub(super) part: usize,
    /// Seconds the lead plane has flown in this game,
    /// used to decide when the first controls hint is due.
    pub(super) flown: f32,
    /// True once the player has fired the guns while flying.
    pub(super) fired: bool,
    /// True once the player has dropped a bomb while flying.
    pub(super) bombed: bool,
    /// True once the player has landed on a pad and taken it.
    pub(super) landed: bool,
    /// True once the player has swapped planes by key or by a shop order.
    pub(super) swapped: bool,
}

/// What:
///     `make_room` moves the news and advice lines to suit the controls in use and the current mode.
///     On a touched screen the news line sits 74 pixels from the top instead of 14,
///     and during the shop the advice line moves left of the shop panel with 40 pixels of padding.
///     On a touched screen outside the shop the advice line has 280 pixels of horizontal padding,
///     while a desktop screen has none.
/// Why:
///     The touch controls live at the screen edges,
///     and the shop covers the middle,
///     so news and advice must not hide under them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeRoom(hand: Hand, mode: Mode, lines: Query<[Lines, Node]>): void {
///   for (const [line, node] of lines) { ... }
/// }
/// ```
pub(super) fn make_room(hand: Res<Hand>, mode: Res<State<Mode>>, mut lines: Query<(&Lines, &mut Node)>) {
    let touch = *hand == Hand::Touch;
    for (l, mut n) in &mut lines {
        let mut to = n.clone();
        match l {
            Lines::News => to.top = px(if touch { 74 } else { 14 }),
            Lines::Tip => {
                let aside = touch && *mode.get() == Mode::Shop;
                to.justify_content = if aside { JustifyContent::FlexStart } else { JustifyContent::Center };
                to.padding = if aside { UiRect::left(px(40)) } else { UiRect::horizontal(px(if touch { 280 } else { 0 })) };
            }
        }
        n.set_if_neq(to);
    }
}

/// What:
///     `hear` reads this frame's `Fx` messages and keeps the news line and its queue up to date.
///     It queues short messages from the rules,
///     urgent fuel and shots warnings ahead of older news,
///     pad count lines when a pad shuts,
///     the valley part names as the player passes them,
///     and the message that the valley is broken once the goal is met.
///     It also fades the line and its plate in and out.
///     A line stays for 1.6 seconds plus 0.045 seconds per character,
///     or 1.6 seconds when another line waits,
///     fades in over 0.2 seconds,
///     fades out over 0.4 seconds,
///     and its plate peaks at 0.66 alpha.
///     An urgent fuel warning raises the current line's age to at least 9 seconds so the warning comes next,
///     and while the game is under 5 seconds old a pad message explains that each pad takes one landing.
/// Why:
///     The player must hear about running dry without waiting behind older messages,
///     and the first landing,
///     firing and bombing hints must not repeat once done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hear(time: Time, mode: State<Mode>, fx: MessageReader<Fx>, news: ResMut<News>, ...): void {
///   for (const f of fx.read()) { ... }
/// }
/// ```
pub(super) fn hear(
    time: Res<Time>,
    mode: Res<State<Mode>>,
    mut fx: MessageReader<Fx>,
    mut news: ResMut<News>,
    hand: Res<Hand>,
    stage: Res<crate::game::Stage>,
    scroll: Res<Scroll>,
    goals: Res<Goals>,
    mut was_met: Local<bool>,
    mut plate: Query<&mut Visibility, With<NewsPlate>>,
    mut text: Query<(&Word, &mut Text, &mut TextColor)>,
    mut back: Query<&mut BackgroundColor, With<NewsPlate>>,
) {
    for f in fx.read() {
        match f {
            Fx::Say(s) => news.queue.push(s.clone()),
            Fx::Low { kind, lead, what } => {
                let name = kind.name();
                let swap = hand.word("Tab", "Y", "Swap plane");
                // Running dry cannot wait for older news.
                let line = match (what, lead) {
                    (Short::Fuel, true) => "Fuel is low. Head for a pad and buy some.".to_string(),
                    (Short::Fuel, false) => format!("The {name} is low on fuel. Take over with {swap} and land it."),
                    (Short::FuelNow, true) => "Just enough fuel for the nearest pad. Land now.".into(),
                    (Short::FuelNow, false) => format!("The {name} has just enough fuel for the nearest pad. {swap}, then land it."),
                    (Short::NoFuel, true) => "No fuel. Keep your speed and glide to a pad.".into(),
                    (Short::NoFuel, false) => format!("The {name} is out of fuel and gliding for a pad. {swap}!"),
                    (Short::Shots, true) => "Shots are running low.".into(),
                    (Short::Shots, false) => format!("The {name} is saving its last shots."),
                    (Short::Leak, true) => "You are leaking fuel. Only repairs on a pad stop it.".into(),
                    (Short::Leak, false) => format!("The {name} is leaking fuel. Only repairs on a pad stop it."),
                    (Short::NoShots, true) => "No shots left. Use bombs, or buy more on a pad.".into(),
                    (Short::NoShots, false) => format!("The {name} has no shots left."),
                };
                if matches!(what, Short::FuelNow | Short::NoFuel) {
                    news.queue.insert(0, line);
                    news.age = news.age.max(9.0);
                } else {
                    news.queue.push(line);
                }
            }
            Fx::Capture { .. } => news.landed = true,
            Fx::Shut { left, .. } => {
                let line = match left {
                    0 => String::new(),
                    1 => "That pad is used up. One is left: keep it for the end.".into(),
                    n if goals.seconds < 5.0 => format!("Each pad takes one landing. {n} are left."),
                    n => format!("That pad is used up. {n} are left."),
                };
                if !line.is_empty() {
                    news.queue.push(line);
                }
            }
            _ => {}
        }
    }
    if *mode.get() == Mode::Title {
        *news = News::default();
        *was_met = false;
        return;
    }
    let part = stage.0.parts.iter().rposition(|p| scroll.y >= p.0).map_or(0, |i| i + 1);
    if part > news.part {
        news.part = part;
        news.queue.push(stage.0.parts[part - 1].1.to_string());
    }
    if goals.met() && !*was_met {
        news.queue.push("The valley is broken".into());
    }
    *was_met = goals.met();
    news.age += time.delta_secs();
    let long = 1.6 + news.line.len() as f32 * 0.045;
    if (news.line.is_empty() || news.age > if news.queue.is_empty() { long } else { 1.6 }) && *mode.get() == Mode::Fly {
        news.line = if news.queue.is_empty() { String::new() } else { news.queue.remove(0) };
        news.age = 0.0;
    }
    let a = if news.line.is_empty() || *mode.get() != Mode::Fly { 0.0 } else { (news.age * 5.0).min((long - news.age) * 2.5).clamp(0.0, 1.0) };
    for mut v in &mut plate {
        v.set_if_neq(if a > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
    }
    for mut b in &mut back {
        b.0 = INK.with_alpha(0.66 * a);
    }
    for (w, mut t, mut c) in &mut text {
        if *w == Word::News && !news.line.is_empty() {
            write(&mut t, &news.line);
            c.0 = CREAM.with_alpha(a);
        }
    }
}
