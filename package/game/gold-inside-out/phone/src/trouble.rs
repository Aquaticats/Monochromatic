//! A phone shows nothing when a game fails.
//! So what went wrong is kept in a file,
//! and the next
//! start shows it (see Main.java).
//! Nothing leaves the phone.
use bevy::log::tracing::field::{Field, Visit};
use bevy::log::tracing::{Event, Level, Subscriber};
use bevy::log::tracing_subscriber::{Layer, layer::Context};
use bevy::prelude::*;
use bevy::render::renderer::RenderAdapterInfo;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// Lines kept so far.
/// More than a few say nothing new.
static LINES: AtomicU32 = AtomicU32::new(0);

fn file() -> Option<PathBuf> {
    Some(bevy::android::ANDROID_APP.get()?.internal_data_path()?.join("trouble.txt"))
}
fn keep(line: &str) {
    if LINES.fetch_add(1, Relaxed) < 12
        && let Some(f) = file()
        && let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(f)
    {
        let _ = writeln!(f, "{}", line.chars().take(1500).collect::<String>());
    }
}

/// Call this before anything else.
/// The file stays if the start does not come to its end.
pub fn begin() {
    if let Some(f) = file() {
        let _ = std::fs::write(f, "The last start did not finish.\n");
    }
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        keep(&info.to_string());
        usual(info);
    }));
}

struct Errors;
struct Words(String);
impl Visit for Words {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            self.0 = format!("{value:?}");
        }
    }
}
impl<S: Subscriber> Layer<S> for Errors {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        let from = event.metadata().target();
        if *event.metadata().level() == Level::ERROR && ["bevy_render", "wgpu", "naga", "bevy_shader"].iter().any(|t| from.starts_with(t)) {
            let mut w = Words(String::new());
            event.record(&mut w);
            keep(&format!("{from}: {}", w.0));
        }
    }
}
pub fn layer(_: &mut App) -> Option<bevy::log::BoxedLayer> {
    Some(Box::new(Errors))
}

/// The game draws,
/// so the start is over.
/// Without trouble the file goes.
pub fn over(time: Res<Time<Real>>, chip: Option<Res<RenderAdapterInfo>>, (mut frames, mut done): (Local<u32>, Local<bool>)) {
    *frames += 1;
    if *frames == 1
        && let (Some(c), Some(f)) = (&chip, file())
        && let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(f)
    {
        let _ = writeln!(f, "Graphics: {} {}", c.name, c.driver_info);
    }
    if !*done && *frames >= 120 && time.elapsed_secs() > 3.0 {
        *done = true;
        if LINES.load(Relaxed) == 0 {
            file().map(std::fs::remove_file);
        }
    }
}
