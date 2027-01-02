//! The gamepad,
//! the mouse and fingers on a screen,
//! from the press to what the plane does.
mod common;
use bevy::ecs::message::Messages;
use bevy::input::gamepad::*;
use bevy::input::InputPlugin as Buttons;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use gold_inside_out::game::planes::Plane;
use gold_inside_out::game::*;
use gold_inside_out::input::{Hand, InputPlugin};
use gold_inside_out::render::View;
use gold_inside_out::settings::Auto;
use gold_inside_out::touch::Layout;
use gold_inside_out::game::foes::{Foe, FoeKind};
use gold_inside_out::render::ScreenCamera;
use bevy::input::touch::{TouchInput, TouchPhase};

struct Table {
    app: App,
    pad: Entity,
}
impl Table {
    fn new() -> Self {
        let mut app = App::new();
        app.insert_resource(common::land()).init_resource::<View>().init_resource::<Auto>().init_resource::<UiScale>().add_message::<bevy::window::CursorMoved>().add_message::<bevy::window::AppLifecycle>();
        app.add_plugins((MinimalPlugins, StatesPlugin, Buttons, RulesPlugin, InputPlugin)).insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
        app.update();
        app.world_mut().resource_mut::<NextState<Mode>>().set(Mode::Fly);
        app.update();
        let pad = app.world_mut().spawn_empty().id();
        let mut t = Table { app, pad };
        t.send(RawGamepadEvent::Connection(GamepadConnectionEvent::new(pad, GamepadConnection::Connected { name: "a test".into(), vendor_id: None, product_id: None })));
        t.app.update();
        return t
    }
    fn send(&mut self, e: RawGamepadEvent) {
        // Bevy hears of a connection apart from the rest.
        if let RawGamepadEvent::Connection(c) = &e {
            self.app.world_mut().write_message(c.clone());
        }
        self.app.world_mut().resource_mut::<Messages<RawGamepadEvent>>().write(e);
    }
    fn stick(&mut self, a: GamepadAxis, v: f32) {
        let e = RawGamepadAxisChangedEvent::new(self.pad, a, v);
        self.send(RawGamepadEvent::Axis(e));
    }
    fn button(&mut self, b: GamepadButton, v: f32) {
        let e = RawGamepadButtonChangedEvent::new(self.pad, b, v);
        self.send(RawGamepadEvent::Button(e));
    }
    fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds * 60.0) as u32 {
            self.app.update();
        }
    }
    fn lead(&mut self) -> (Plane, Vec3) {
        let w = self.app.world_mut();
        return w.query::<(&Plane, &Body)>().iter(w).find(|(p, _)| return p.lead).map(|(p, b)| return (p.clone(), b.pos)).unwrap()
    }
    fn pilot(&self) -> Pilot {
        return *self.app.world().resource::<Pilot>()
    }
    fn mode(&self) -> Mode {
        return *self.app.world().resource::<State<Mode>>().get()
    }
}

#[test]
fn the_sticks_fly_the_plane() {
    let mut t = Table::new();
    let (_, from) = t.lead();
    t.stick(GamepadAxis::LeftStickX, 1.0);
    t.stick(GamepadAxis::LeftStickY, 1.0);
    t.run(1.0);
    let (_, to) = t.lead();
    assert!(to.x > from.x + 8.0 && to.z > from.z + 4.0, "from {from} to {to}");
    assert_eq!(*t.app.world().resource::<Hand>(), Hand::Gamepad);
    t.stick(GamepadAxis::LeftStickX, -1.0);
    t.stick(GamepadAxis::LeftStickY, -1.0);
    t.run(1.0);
    let (_, back) = t.lead();
    assert!(back.x < to.x && back.z < to.z, "from {to} to {back}");
    // A stick that rests a little off its middle does nothing.
    t.stick(GamepadAxis::LeftStickX, 0.12);
    t.stick(GamepadAxis::LeftStickY, -0.12);
    t.run(0.1);
    assert_eq!((t.pilot().steer, t.pilot().climb), (0.0, 0.0));
}

#[test]
fn the_triggers_set_the_speed() {
    let mut t = Table::new();
    let speed = |table: &Table| return table.app.world().resource::<Scroll>().speed;
    t.run(0.5);
    let easy = speed(&t);
    t.button(GamepadButton::RightTrigger2, 1.0);
    t.run(1.5);
    let fast = speed(&t);
    assert!(fast > easy + 10.0, "{easy} to {fast}");
    t.button(GamepadButton::RightTrigger2, 0.0);
    t.button(GamepadButton::LeftTrigger2, 1.0);
    t.run(4.0);
    assert!(speed(&t) < 0.0, "the brake ends in flying backwards: {}", speed(&t));
}

#[test]
fn the_buttons_fire_and_bomb() {
    let mut t = Table::new();
    // The game begins on the ground: off you go.
    t.stick(GamepadAxis::LeftStickY, 1.0);
    t.run(1.0);
    t.stick(GamepadAxis::LeftStickY, 0.0);
    t.run(0.2);
    let (before, _) = t.lead();
    assert!(before.flying());
    t.button(GamepadButton::RightTrigger, 1.0);
    t.run(0.6);
    let (fired, _) = t.lead();
    assert!(fired.ammo < before.ammo && fired.bombs == before.bombs);
    t.button(GamepadButton::RightTrigger, 0.0);
    t.run(0.3);
    let still = t.lead().0.ammo;
    t.button(GamepadButton::LeftTrigger, 1.0);
    t.run(0.6);
    let (bombed, _) = t.lead();
    assert!(bombed.bombs < before.bombs && bombed.ammo == still);
}

#[test]
fn the_right_stick_turns_the_guns_to_their_limit_and_no_further() {
    let mut t = Table::new();
    t.stick(GamepadAxis::RightStickX, 1.0);
    t.stick(GamepadAxis::RightStickY, 1.0);
    t.run(0.1);
    let up = *t.app.world().resource::<Upgrades>();
    let cone = t.lead().0.kind.arm().cone(&up);
    let aim = t.pilot().aim.expect("the stick aims");
    assert!(aim.x > 0.0 && aim.y > 0.0 && (aim.length() - cone).abs() < 0.2, "{aim} of {cone}");
    t.stick(GamepadAxis::RightStickX, 0.0);
    t.stick(GamepadAxis::RightStickY, 0.0);
    t.run(0.1);
    assert_eq!(t.pilot().aim, None);
}

#[test]
fn start_pauses_and_select_calls_the_computer() {
    let mut t = Table::new();
    t.button(GamepadButton::Select, 1.0);
    t.run(0.1);
    assert!(t.app.world().resource::<Auto>().0);
    t.button(GamepadButton::Select, 0.0);
    t.run(0.1);
    t.button(GamepadButton::Select, 1.0);
    t.run(0.1);
    assert!(!t.app.world().resource::<Auto>().0);
    t.button(GamepadButton::Start, 1.0);
    t.run(0.1);
    assert_eq!(t.mode(), Mode::Paused);
}

/// Its battery is empty,
/// or its cable came out.
#[test]
fn losing_the_gamepad_pauses_the_game() {
    let mut t = Table::new();
    t.stick(GamepadAxis::LeftStickX, 1.0);
    t.run(0.2);
    t.send(RawGamepadEvent::Connection(GamepadConnectionEvent::new(t.pad, GamepadConnection::Disconnected)));
    t.run(0.1);
    assert_eq!(t.mode(), Mode::Paused);
    // Not when you fly with the keys and a gamepad lies beside them.
    let mut keyboard = Table::new();
    keyboard.app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyW);
    keyboard.run(0.1);
    keyboard.send(RawGamepadEvent::Connection(GamepadConnectionEvent::new(keyboard.pad, GamepadConnection::Disconnected)));
    keyboard.run(0.1);
    assert_eq!(keyboard.mode(), Mode::Fly);
}

/// B closes the pause page and drops bombs.
/// The press that closes the page must not drop one.
#[test]
fn the_press_that_closes_a_menu_fires_nothing() {
    let mut t = Table::new();
    t.stick(GamepadAxis::LeftStickY, 1.0);
    t.run(1.0);
    t.app.world_mut().resource_mut::<NextState<Mode>>().set(Mode::Paused);
    t.run(0.1);
    t.button(GamepadButton::East, 1.0);
    t.app.world_mut().resource_mut::<NextState<Mode>>().set(Mode::Fly);
    let before = t.lead().0.bombs;
    t.run(0.5);
    assert_eq!(t.lead().0.bombs, before);
    t.button(GamepadButton::East, 0.0);
    t.run(0.1);
    t.button(GamepadButton::East, 1.0);
    t.run(0.3);
    assert!(t.lead().0.bombs < before);
}

/// A phone held sideways,
/// and fingers on it.
/// Places are in the units of the interface.
struct Phone(Table, Layout, Vec2);
const PHONE: Vec2 = Vec2::new(2400.0, 1080.0);
const DENSE: f32 = 2.625;
impl Phone {
    fn new() -> Self {
        let mut t = Table::new();
        let unit = 1080.0 / 560.0;
        let w = t.app.world_mut();
        w.insert_resource(UiScale(unit / DENSE));
        let mut window = Window { resolution: bevy::window::WindowResolution::new(PHONE.x as u32, PHONE.y as u32), ..default() };
        window.resolution.set_scale_factor(DENSE);
        w.spawn((window, bevy::window::PrimaryWindow));
        // The picture has narrow bars beside it.
        let wide = PHONE.y * gold_inside_out::tuning::WIDEST;
        let from = ((PHONE.x - wide) * 0.5).max(0.0).round();
        let size = Vec2::new(PHONE.x - 2.0 * from, PHONE.y);
        w.spawn((Camera { viewport: Some(bevy::camera::Viewport { physical_position: UVec2::new(from as u32, 0), physical_size: size.as_uvec2(), ..default() }), ..default() }, ScreenCamera));
        w.insert_resource(View::at(0.0, size.y / size.x));
        let mut p = Phone(t, Layout::of(size / unit), Vec2::new(from, unit));
        // Off the ground.
        let stick = p.1.stick;
        p.finger(9, TouchPhase::Started, stick);
        p.finger(9, TouchPhase::Moved, stick - Vec2::Y * 80.0);
        p.run(1.2);
        p.finger(9, TouchPhase::Ended, stick);
        p.run(0.2);
        assert!(p.0.lead().0.flying());
        return p
    }
    fn finger(&mut self, id: u64, phase: TouchPhase, at: Vec2) {
        let w = self.0.app.world_mut();
        let window = w.query_filtered::<Entity, With<Window>>().single(w).expect("the phone test opens one window");
        w.write_message(TouchInput { phase, position: (at * self.2.y + Vec2::new(self.2.x, 0.0)) / DENSE, window, force: None, id });
    }
    fn frame(&mut self) {
        let w = self.0.app.world_mut();
        let (y, aspect) = (w.resource::<Scroll>().y, w.resource::<View>().aspect);
        w.insert_resource(View::at(y, aspect));
        self.0.app.update();
    }
    fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds * 60.0).round() as u32 {
            self.frame();
        }
    }
    /// Where on the screen a place in the valley is.
    fn spot(&mut self, at: Vec3) -> Vec2 {
        let w = self.0.app.world();
        let v = View::at(w.resource::<Scroll>().y, w.resource::<View>().aspect);
        let size = Vec2::new(1.0, v.aspect) * (PHONE.x - 2.0 * self.2.x) / self.2.y;
        return (v.project(at).0 * Vec2::new(0.5, -0.5) + 0.5) * size
    }
    /// One enemy,
    /// and nobody else.
    fn enemy(&mut self, off: Vec3) -> (Entity, Vec3) {
        let at = self.0.lead().1 + off;
        let w = self.0.app.world_mut();
        for e in w.query_filtered::<Entity, With<Foe>>().iter(w).collect::<Vec<_>>() {
            w.despawn(e);
        }
        w.resource_mut::<gold_inside_out::game::works::Works>().list.clear();
        return (w.spawn((Foe::new(FoeKind::Mine), Body::at(at))).id(), at)
    }
    fn speed(&self) -> f32 {
        return self.0.app.world().resource::<Scroll>().speed
    }
}

#[test]
fn a_thumb_on_the_stick_flies_the_plane() {
    let mut p = Phone::new();
    let (_, from) = p.0.lead();
    let stick = p.1.stick;
    p.finger(1, TouchPhase::Started, stick + Vec2::new(10.0, 5.0));
    p.finger(1, TouchPhase::Moved, stick + Vec2::new(100.0, 5.0));
    p.run(1.0);
    let (_, to) = p.0.lead();
    assert!(to.x > from.x + 8.0, "from {from} to {to}");
    assert_eq!(*p.0.app.world().resource::<Hand>(), Hand::Touch);
    // It never fires or bombs, and lets go when the thumb lifts.
    assert!(!p.0.pilot().guns && !p.0.pilot().bombs && p.0.pilot().steer == 1.0);
    p.finger(1, TouchPhase::Ended, stick + Vec2::new(100.0, 5.0));
    p.run(0.1);
    assert_eq!((p.0.pilot().steer, p.0.pilot().climb), (0.0, 0.0));
}

#[test]
fn the_lever_sets_a_speed_and_the_plane_keeps_it() {
    let mut p = Phone::new();
    let l = p.1.lever;
    // High up, with nobody around.
    p.enemy(Vec3::new(0.0, 900.0, 0.0));
    let w = p.0.app.world_mut();
    let mut body = w.query_filtered::<&mut Body, With<Plane>>().single_mut(w).expect("the phone test has one plane");
    let at = body.pos.with_z(gold_inside_out::tuning::CEILING - 4.0);
    body.jump(at);
    for (y, least, most) in [(l.min.y + 0.35 * l.height(), 36.0, 46.0), (l.max.y - 0.24 * l.height(), -0.5, 0.5), (l.max.y - 0.05 * l.height(), -26.0, -20.0), (l.min.y + 0.6 * l.height(), 12.0, 21.0)] {
        p.finger(2, TouchPhase::Started, Vec2::new(l.center().x, l.center().y));
        p.finger(2, TouchPhase::Moved, Vec2::new(l.center().x - 40.0, y));
        p.run(0.1);
        p.finger(2, TouchPhase::Ended, Vec2::new(l.center().x - 40.0, y));
        p.run(6.0);
        assert!((least..most).contains(&p.speed()), "{} is not from {least} to {most}", p.speed());
        p.run(1.5);
        assert!((least..most).contains(&p.speed()), "later {}", p.speed());
    }
}

#[test]
fn a_finger_on_an_enemy_fires_at_it_for_as_long_as_it_is_down() {
    let mut p = Phone::new();
    let (foe, at) = p.enemy(Vec3::new(9.0, 70.0, 2.0));
    let spot = p.spot(at);
    let before = p.0.lead().0.ammo;
    // Not quite on it: a finger is wide.
    p.finger(3, TouchPhase::Started, spot + Vec2::new(22.0, 14.0));
    p.run(0.5);
    let pilot = p.0.pilot();
    let here = p.0.lead().1;
    let there = p.0.app.world().get::<Body>(foe).map(|b| return b.pos);
    assert!(pilot.guns);
    if let Some(enemy_at) = there {
        let want = gold_inside_out::game::sights::angles_of((enemy_at - here).normalize());
        assert!(pilot.aim.unwrap().distance(want) < 2.0, "{:?} and not {want}", pilot.aim);
        // It moves, the finger does not.
        p.0.app.world_mut().get_mut::<Body>(foe).unwrap().jump(enemy_at + Vec3::new(-6.0, 0.0, 0.0));
        p.frame();
        assert!(p.0.pilot().aim.unwrap().x < pilot.aim.unwrap().x - 1.0);
    }
    let fired = p.0.lead().0.ammo;
    assert!(fired < before);
    // Nothing fires without a finger.
    p.finger(3, TouchPhase::Ended, spot);
    p.frame();
    let last = p.0.lead().0.ammo;
    p.run(1.0);
    assert!(!p.0.pilot().guns);
    assert_eq!(p.0.lead().0.ammo, last);
}

#[test]
fn the_bomb_button_drops_bombs_and_fires_nothing() {
    let mut p = Phone::new();
    let (plane, _) = p.0.lead();
    let at = p.1.bombs;
    p.finger(4, TouchPhase::Started, at);
    p.run(0.3);
    p.finger(4, TouchPhase::Ended, at);
    p.run(0.3);
    let (now, _) = p.0.lead();
    assert!(now.bombs < plane.bombs && now.ammo == plane.ammo);
}

/// A tap can begin and end between two looks at the screen.
/// It still costs exactly one shot,
/// however
/// many steps the rules take for that frame,
/// or none at all.
#[test]
fn the_quickest_tap_is_one_shot() {
    for rate in [60.0, 15.0, 144.0] {
        let mut p = Phone::new();
        let (_, at) = p.enemy(Vec3::new(4.0, 90.0, 0.0));
        p.0.app.insert_resource(TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(1.0 / rate)));
        for _ in 0..3 {
            let (was, _) = p.0.lead();
            let spot = p.spot(at);
            p.finger(5, TouchPhase::Started, spot);
            p.finger(5, TouchPhase::Ended, spot);
            for _ in 0..12 {
                p.frame();
            }
            let bomb = p.1.bombs;
            p.finger(6, TouchPhase::Started, bomb);
            p.finger(6, TouchPhase::Ended, bomb);
            for _ in 0..12 {
                p.frame();
            }
            let (now, _) = p.0.lead();
            assert_eq!((was.ammo - now.ammo, was.bombs - now.bombs), (1, 1), "at {rate} frames a second");
            p.run(rate as f32 / 40.0);
        }
    }
}

/// The same for the mouse.
#[test]
fn the_quickest_click_is_one_shot() {
    use bevy::input::{ButtonState, mouse::MouseButtonInput};
    let mut t = Table::new();
    t.stick(GamepadAxis::LeftStickY, 1.0);
    t.run(1.0);
    let was = t.lead().0.ammo;
    for state in [ButtonState::Pressed, ButtonState::Released] {
        t.app.world_mut().write_message(MouseButtonInput { button: MouseButton::Left, state, window: Entity::PLACEHOLDER });
    }
    t.run(0.3);
    assert_eq!(was - t.lead().0.ammo, 1);
}

#[test]
fn the_buttons_on_top_work_and_a_finger_from_a_menu_does_nothing() {
    let mut p = Phone::new();
    let [_, computer, pause] = p.1.top.map(|b| return b.center());
    for on in [true, false] {
        p.finger(1, TouchPhase::Started, computer);
        p.finger(1, TouchPhase::Ended, computer);
        p.frame();
        assert_eq!(p.0.app.world().resource::<Auto>().0, on);
    }
    p.finger(1, TouchPhase::Started, pause);
    p.finger(1, TouchPhase::Ended, pause);
    p.run(0.1);
    assert_eq!(p.0.mode(), Mode::Paused);
    // The finger that presses "Go on" is still down when the flight goes on.
    let (was, _) = p.0.lead();
    let middle = Vec2::new(p.1.top[0].min.x - 100.0, 200.0);
    p.finger(2, TouchPhase::Started, middle);
    p.frame();
    p.0.app.world_mut().resource_mut::<NextState<Mode>>().set(Mode::Fly);
    p.run(0.5);
    assert!(!p.0.pilot().guns && p.0.lead().0.ammo == was.ammo);
}

/// Take off,
/// come back tail first,
/// stop over the pad and sink onto it,
/// all with two thumbs.
#[test]
fn two_thumbs_land_a_plane() {
    let mut p = Phone::new();
    let (stick, l) = (p.1.stick, p.1.lever);
    let pad = p.0.app.world().resource::<gold_inside_out::world::terrain::Terrain>().sites.iter().find(|s| return s.kind == gold_inside_out::world::buildings::Kind::Pad).unwrap().pos;
    let at = |k: f32| return Vec2::new(l.center().x, l.max.y - k * l.height());
    // As if nobody had used the pad at home yet.
    let home = &mut p.0.app.world_mut().resource_mut::<gold_inside_out::game::sites::Sites>().list[0];
    (home.mine, home.used) = (false, false);
    p.finger(1, TouchPhase::Started, at(0.24));
    p.finger(2, TouchPhase::Started, stick);
    let mut left = 40 * 60;
    while p.0.mode() == Mode::Fly && left > 0 {
        let (_, here) = p.0.lead();
        let off = pad - here.truncate();
        // Slower the nearer it is, and down only over the pad.
        p.finger(1, TouchPhase::Moved, at((0.24 + (off.y + p.speed() * -0.8) * 0.02).clamp(0.02, 0.5)));
        let down = if off.length() < 5.0 { 45.0 } else { 0.0 };
        p.finger(2, TouchPhase::Moved, stick + Vec2::new((off.x * 12.0).clamp(-80.0, 80.0), down));
        p.frame();
        left -= 1;
    }
    assert_eq!(p.0.mode(), Mode::Shop, "{:?}", p.0.lead());
}
