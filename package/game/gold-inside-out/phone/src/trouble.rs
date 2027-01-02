//! A phone shows nothing when a game fails.
//! So what went wrong is kept in a file,
//! and the next start shows it (see Main.java).
//! Nothing leaves the phone.
//!
//! What:
//!     A small logging layer for the Android app.
//!     It writes the note that the last start did not finish,
//!     the graphics card's name and driver and the graphics errors into `trouble.txt` in the app's private folder,
//!     keeps the panic message of a crash,
//!     and deletes the file again when a start runs cleanly.
//! Why:
//!     Android has no terminal to read a failure from,
//!     so the next start reads this file and shows it in a dialog (see `Main.java`),
//!     and nothing leaves the phone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // writes trouble.txt in the app's own folder on Android and reads it in Main.java on the next start
//! ```

/// What:
///     `tracing` is the structured logging library Bevy uses to write its logs.
///     `Field` names one field of a log event,
///     and `Visit` is the trait a visitor implements to walk the fields of an event,
///     one method per kind of value.
/// Why:
///     `Words` visits an event's fields to pull out the `message` field,
///     and `record_debug` is the method `Visit` calls for each field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Field = { name(): string };
/// interface Visit { recordDebug(field: Field, value: unknown): void; }
/// ```
use bevy::log::tracing::field::{Field, Visit};
/// What:
///     Three more names of the `tracing` logging library:
///     `Event` is one log line with its fields,
///     `Level` is its severity such as `ERROR` or `WARN`,
///     and `Subscriber` is the sink that receives events.
/// Why:
///     `Errors` is a layer that looks at each `Event`'s `Level` and target,
///     and the `Layer` impl names its subscriber type parameter as `Subscriber`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Event = { metadata(): { target(): string; level(): Level } };
/// type Level = 'ERROR' | 'WARN' | 'INFO';
/// interface Subscriber { ... }
/// ```
use bevy::log::tracing::{Event, Level, Subscriber};
/// What:
///     `tracing_subscriber` is the crate that builds a logging subscriber out of layers.
///     `Layer` is one part of that stack that may inspect every event,
///     and `Context` gives a layer access to the subscriber it sits in.
/// Why:
///     `Errors` implements `Layer` to keep the graphics errors that Bevy and the graphics libraries log,
///     and `on_event` receives the subscriber context the trait passes along.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Layer<S> { onEvent(event: Event, context: Context<S>): void; }
/// ```
use bevy::log::tracing_subscriber::{Layer, layer::Context};
/// What:
///     `bevy` is the game engine and app framework this game is built on,
///     built as an entity-component-system.
///     `bevy::prelude::*` brings the most used engine names:
///     `App`,
///     `Res`,
///     `Local`,
///     `Time` and the real-time `Time<Real>` resource.
/// Why:
///     `begin`,
///     `layer` and `over` are Bevy systems and plugin functions that take an `App` or read resources,
///     and the app needs the standard plugin names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { App, Res, Local, Time } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `RenderAdapterInfo` is Bevy's record of the graphics card the renderer chose:
///     its name and the driver version the driver reports.
/// Why:
///     `over` writes that line into the trouble file once,
///     so a report from a phone says which chip and driver drew the picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RenderAdapterInfo = { name: string; driver_info: string };
/// ```
use bevy::render::renderer::RenderAdapterInfo;
/// What:
///     `std::io::Write` is Rust's standard trait for anything that bytes can be written into.
///     It brings the `write!` and `writeln!` methods,
///     and its sibling is `Read` for reading.
/// Why:
///     `writeln!(f, ...)` on the opened file needs this trait in scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.appendFileSync(path, line + '\n')
/// ```
use std::io::Write;
/// What:
///     `std::path::PathBuf` is a path to a file that owns its text,
///     and its sibling `&Path` is a borrowed view of one.
/// Why:
///     `file` builds the path to `trouble.txt` in the app's private folder and returns it to its callers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// What:
///     `AtomicU32` is an unsigned 32-bit integer that several threads may change and read safely,
///     and `Ordering::Relaxed` says only the number's own value is guaranteed to be whole.
/// Why:
///     `LINES` counts how many lines were kept across threads,
///     and a single counter needs no stronger ordering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JS workers: Atomics.add(sharedUint32, 0, 1)
/// ```
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// What:
///     Lines kept so far.
///     More than a few say nothing new.
///     `LINES` is a counter of how many times `keep` was called,
///     in a number that threads may change safely.
/// Why:
///     Only the first 12 lines are written,
///     so one repeated error cannot fill the phone's storage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let LINES = 0;
/// ```
static LINES: AtomicU32 = AtomicU32::new(0);

/// What:
///     `file` gives the path of `trouble.txt` inside the Android app's private data folder,
///     or nothing when the app handle or that path is not there,
///     as on any other system.
/// Why:
///     All the functions here write and delete that one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function file(): string | undefined {
///   return androidApp?.internalDataPath + '/trouble.txt';
/// }
/// ```
fn file() -> Option<PathBuf> {
    return Some(bevy::android::ANDROID_APP.get()?.internal_data_path()?.join("trouble.txt"))
}
/// What:
///     `keep` adds one line to the trouble file,
///     cut to at most 1500 characters,
///     but only while fewer than 12 lines have been kept before.
///     A missing file or a failed write is ignored.
/// Why:
///     It records the panic message and the graphics errors,
///     and the limit keeps a repeated error from filling the phone's storage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keep(line: string): void {
///   if (LINES++ < 12) appendFileSync(file(), line.slice(0, 1500) + '\n');
/// }
/// ```
fn keep(line: &str) {
    if LINES.fetch_add(1, Relaxed) < 12
        && let Some(f) = file()
        && let Ok(mut out) = std::fs::OpenOptions::new().create(true).append(true).open(f)
    {
        let _ = writeln!(out, "{}", line.chars().take(1500).collect::<String>());
    }
}

/// What:
///     Call this before anything else.
///     The file stays if the start does not come to its end.
///     `begin` writes a first line saying the last start did not finish into the trouble file,
///     then wraps the current panic hook so a panic message is kept before the usual hook runs.
/// Why:
///     Android shows nothing when the game dies,
///     so a file left behind tells the next start that something went wrong;
///     `over` deletes it again when this start turns out clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function begin(): void {
///   writeFileSync(file(), 'The last start did not finish.\n');
///   const usual = takeHook();
///   setHook((info) => { keep(info.toString()); usual(info); });
/// }
/// ```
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

/// What:
///     `Errors` is an empty marker type that implements the logging `Layer` trait.
/// Why:
///     Bevy's log plugin takes a type that implements `Layer` to add to its subscriber,
///     and this layer keeps no values of its own between events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Errors implements Layer<Subscriber> { onEvent(event: Event): void { ... } }
/// ```
struct Errors;
/// What:
///     `Words` is a visitor that collects the `message` field of one log event into its one `String` field.
/// Why:
///     `on_event` reads the sentence of an error by visiting every field of the event,
///     and this type holds the text found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Words implements Visit { message = ''; }
/// ```
struct Words(/** The message field of one log event as text. */ String);
/// What:
///     `impl Visit for Words` gives `Words` the method that walks the fields of an event.
/// Why:
///     `event.record(&mut w)` asks a visitor for each field,
///     so `Words` must implement `Visit` to receive them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Words { recordDebug(field: Field, value: unknown): void { ... } }
/// ```
impl Visit for Words {
    /// What:
    ///     `record_debug` is called for each field of an event that is recorded as debug output.
    ///     When the field is named `message` it formats the value into `self.0`,
    ///     and every other field is ignored.
    /// Why:
    ///     Only the message sentence is shown in the trouble file;
    ///     the other fields of a Bevy log event would add noise.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordDebug(field: Field, value: unknown): void {
    ///   if (field.name() === 'message') this.message = String(value);
    /// }
    /// ```
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            self.0 = format!("{value:?}");
        }
    }
}
/// What:
///     `impl Layer<S> for Errors` makes `Errors` a layer of any logging subscriber `S`,
///     which is the shape the `Layer` trait has.
/// Why:
///     Bevy's `LogPlugin` builds one subscriber from layers,
///     and `Errors` needs to be one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Errors implements Layer<S> { onEvent(event: Event, context: Context<S>): void { ... } }
/// ```
impl<S: Subscriber> Layer<S> for Errors {
    /// What:
    ///     `on_event` is called for every log event.
    ///     For an event of level `ERROR` whose target starts with `bevy_render`,
    ///     `wgpu`,
    ///     `naga` or `bevy_shader`,
    ///     it collects the message and keeps it as `target: message`.
    /// Why:
    ///     The picture on a phone is drawn by the graphics card and its shaders,
    ///     and errors from those four targets are the ones a listener cannot see anywhere else.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// onEvent(event: Event, context: Context<S>): void {
    ///   const from = event.metadata().target();
    ///   const graphics = ['bevy_render', 'wgpu', 'naga', 'bevy_shader'];
    ///   if (event.level() === Level.ERROR && graphics.some(t => from.startsWith(t))) {
    ///     keep(`${from}: ${message}`);
    ///   }
    /// }
    /// ```
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        let from = event.metadata().target();
        if *event.metadata().level() == Level::ERROR && ["bevy_render", "wgpu", "naga", "bevy_shader"].iter().any(|t| return from.starts_with(t)) {
            let mut w = Words(String::new());
            event.record(&mut w);
            keep(&format!("{from}: {}", w.0));
        }
    }
}
/// What:
///     `layer` returns the trouble layer boxed as a `BoxedLayer` for Bevy's log plugin.
///     It is a function that takes and ignores the `App`,
///     which is the shape `LogPlugin::custom_layer` asks for.
/// Why:
///     The Android `main` in `phone/src/lib.rs` passes this function as the custom log layer,
///     so the graphics errors reach the trouble file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layer(app: App): BoxedLayer {
///   return new Errors();
/// }
/// ```
pub fn layer(_: &mut App) -> Option<bevy::log::BoxedLayer> {
    return Some(Box::new(Errors))
}

/// What:
///     The game draws,
///     so the start is over.
///     Without trouble the file goes.
///     `over` is a Bevy system that counts the frames it was run in `frames`,
///     writes the graphics card's name and driver once when the first frame is done,
///     and once 120 frames and more than 3 seconds of real time have passed
///     deletes the trouble file if no line was kept in this start.
///     `chip` is the chosen graphics card's record and `done` remembers that the check already happened.
/// Why:
///     A clean start leaves no file to show on the next start,
///     while a failure keeps what was written before the game stopped drawing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function over(time: Time<Real>, chip: RenderAdapterInfo | undefined, local: Local): void {
///   frames++;
///   if (frames === 1) appendGraphicsLine(chip);
///   if (!done && frames >= 120 && time.elapsedSecs() > 3) { done = true; if (LINES === 0) removeFile(file()); }
/// }
/// ```
pub fn over(time: Res<Time<Real>>, chip: Option<Res<RenderAdapterInfo>>, (mut frames, mut done): (Local<u32>, Local<bool>)) {
    *frames += 1;
    if *frames == 1
        && let (Some(c), Some(f)) = (&chip, file())
        && let Ok(mut out) = std::fs::OpenOptions::new().append(true).open(f)
    {
        let _ = writeln!(out, "Graphics: {} {}", c.name, c.driver_info);
    }
    if !*done && *frames >= 120 && time.elapsed_secs() > 3.0 {
        *done = true;
        if LINES.load(Relaxed) == 0 {
            file().map(std::fs::remove_file);
        }
    }
}
