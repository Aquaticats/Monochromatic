//! The Android app:
//! the same game,
//! started the way Android does it.
use bevy::prelude::*;
#[cfg(target_os = "android")]
mod trouble;

#[bevy_main]
fn main() {
    #[cfg(target_os = "android")]
    trouble::begin();
    let (quality, full, auto) = gold_inside_out::settings::load();
    let window = Window { title: "Gold Inside Out".into(), present_mode: bevy::window::PresentMode::Fifo, ..default() };
    let log = bevy::log::LogPlugin {
        #[cfg(target_os = "android")]
        custom_layer: trouble::layer,
        ..default()
    };
    let mut app = gold_inside_out::start::app(window, quality, full, auto, false, gold_inside_out::cards::Wanted::default(), log);
    if !gold_inside_out::start::roomy(&std::fs::read_to_string("/proc/meminfo").unwrap_or_default()) {
        app.insert_resource(gold_inside_out::render::SmallPictures);
    }
    #[cfg(target_os = "android")]
    app.add_systems(Update, (awake.run_if(state_changed::<gold_inside_out::game::Mode>), trouble::over)).add_systems(First, whole_screen);
    app.run();
}

/// Android tells of a new size when it likes.
/// The screen itself always knows.
#[cfg(target_os = "android")]
fn whole_screen(mut window: Query<(Entity, &mut Window)>, mut out: MessageWriter<bevy::window::WindowResized>) {
    let Some(screen) = bevy::android::ANDROID_APP.get().and_then(|a| a.native_window()) else { return };
    let (w, h) = (screen.width().max(0) as u32, screen.height().max(0) as u32);
    for (e, mut win) in &mut window {
        if w > 0 && h > 0 && (win.physical_width(), win.physical_height()) != (w, h) {
            win.resolution.set_physical_resolution(w, h);
            out.write(bevy::window::WindowResized { window: e, width: win.width(), height: win.height() });
        }
    }
}

/// The screen stays on in flight and in the shop,
/// where you may only watch,
/// and sleeps in the menus.
#[cfg(target_os = "android")]
fn awake(mode: Res<State<gold_inside_out::game::Mode>>) {
    use bevy::android::android_activity::WindowManagerFlags as Flags;
    use gold_inside_out::game::Mode;
    let Some(app) = bevy::android::ANDROID_APP.get() else { return };
    let (add, drop) = if matches!(mode.get(), Mode::Fly | Mode::Shop) { (Flags::KEEP_SCREEN_ON, Flags::empty()) } else { (Flags::empty(), Flags::KEEP_SCREEN_ON) };
    app.set_window_flags(add, drop);
}
