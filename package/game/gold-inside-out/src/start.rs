//! Puts the parts of the game together,
//! for a computer and for a phone.
use crate::cards::Wanted;
use crate::game::{RulesPlugin, bot};
use crate::render::{DrawPlugin, Quality};
use crate::settings::{Auto, Full};
use bevy::ecs::schedule::{Schedules, SingleThreadedExecutor};
use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy::render::{RenderApp, RenderPlugin};
use bevy::render::settings::{MemoryHints, WgpuFeatures, WgpuLimits, WgpuSettings};

/// `plain`:
/// ask the graphics chip only for what every chip can do,
/// to try on a computer what a phone gets.
pub fn app(window: Window, quality: Quality, full: Full, auto: Auto, plain: bool, wanted: Wanted, log: LogPlugin) -> App {
    let mut app = App::new();
    // Take graphics memory in small pieces: big ones would stay half empty.
    let mut asked = WgpuSettings { memory_hints: MemoryHints::MemoryUsage, ..default() };
    if plain {
        asked.constrained_limits = Some(WgpuLimits::default());
        asked.disabled_features = Some(WgpuFeatures::all());
    }
    #[cfg(target_os = "linux")]
    let (creation, short) = crate::cards::prepare(asked, &wanted);
    #[cfg(not(target_os = "linux"))]
    let (creation, short) = {
        let _ = wanted;
        (asked.into(), false)
    };
    if short {
        app.insert_resource(crate::render::SmallPictures);
    }
    let graphics = RenderPlugin { render_creation: creation, ..default() };
    app.add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: Some(window), ..default() }).set(graphics).set(log))
        .insert_resource(quality)
        .insert_resource(full)
        .insert_resource(auto)
        .add_plugins((DrawPlugin, RulesPlugin, bot::BotPlugin, crate::show::ShowPlugin, crate::input::InputPlugin, crate::settings::SettingsPlugin, crate::frames::FramesPlugin, crate::ui::UiPlugin));
    crate::realtime::plug(&mut app);
    app.add_plugins(OneAfterTheOther);
    app
}

/// Runs the systems of a frame one after the other on the thread that they belong to,
/// instead of handing each
/// one to whichever thread is free.
/// They are short:
/// waking a sleeping thread takes longer than most of them
/// need,
/// and on a busy computer a woken thread may have to wait for its turn,
/// once for every system.
/// The game
/// and the orders for the graphics card still run at the same time,
/// and big jobs still share their work.
struct OneAfterTheOther;
impl Plugin for OneAfterTheOther {
    fn build(&self, _: &mut App) {}
    fn finish(&self, app: &mut App) {
        let all = |app: &mut SubApp| {
            for (_, s) in app.world_mut().resource_mut::<Schedules>().iter_mut() {
                s.set_executor(SingleThreadedExecutor::new());
            }
        };
        all(app.main_mut());
        if let Some(r) = app.get_sub_app_mut(RenderApp) {
            all(r);
        }
    }
}

/// Is there room on a phone for the pictures at full size?
/// `meminfo` is what the system says in
/// `/proc/meminfo`.
/// They take 360 MB,
/// and 620 for the moment in which they are unpacked.
pub fn roomy(meminfo: &str) -> bool {
    let mb = |name: &str| meminfo.lines().find_map(|l| l.strip_prefix(name)?.trim_start_matches(':').trim().strip_suffix("kB")?.trim().parse::<u64>().ok()).map(|kb| kb / 1024);
    mb("MemTotal").is_some_and(|all| all > 5000) && mb("MemAvailable").is_none_or(|free| free > 1500)
}

#[cfg(test)]
mod tests {
    use super::roomy;

    #[test]
    fn a_phone_with_little_memory_gets_small_pictures() {
        let says = |all: u32, free: u32| format!("MemTotal:        {all} kB\nMemFree:          200000 kB\nMemAvailable:    {free} kB\nBuffers: 1 kB\n");
        // A Pixel 6 with eight gigabytes, the same one crammed full, and a phone with four.
        assert!(roomy(&says(7_800_000, 3_500_000)));
        assert!(!roomy(&says(7_800_000, 900_000)));
        assert!(!roomy(&says(3_800_000, 1_900_000)));
        assert!(!roomy(""));
    }
}
