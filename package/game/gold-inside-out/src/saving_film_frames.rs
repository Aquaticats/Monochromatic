//! Saving the frames of a film.
//!
//! What:
//!     `saving_film_frames.rs` holds `Film`,
//!     the frames the `--film` option keeps,
//!     and `shoot_film`,
//!     the system that saves one picture at a time and closes the program after the last.
//! Why:
//!     Pictures of the game are made without a hand on the keyboard:
//!     `--film` names a folder and a range of frames,
//!     and every frame is drawn for a set length of time so the film is the same on every computer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // savingFilmFrames.ts: the Film resource and the system that writes the frames to disk.
//! ```

/// What:
///     `use bevy::prelude::*;` brings Bevy's most used names into this file:
///     the `Resource` derive,
///     the parameters `Commands`,
///     `ResMut` and `Query` that the system takes,
///     and `AppExit`,
///     which asks the application to end.
/// Why:
///     `Film` is a Bevy resource,
///     `shoot_film` reads and counts the frames of it,
///     spawns the screenshot of the window and ends the program after the last frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AppExit, Commands, Query, ResMut, Resource } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `use bevy::render::view::screenshot::{Screenshot, save_to_disk};` brings two names from Bevy's screenshot module:
///     `Screenshot::primary_window()` is a request to take a picture of the main window once it is drawn,
///     and `save_to_disk(path)` is the observer that writes that picture to a file as PNG.
/// Why:
///     `shoot_film` spawns a `Screenshot` request with `save_to_disk` for each frame it keeps,
///     so the finished frames are on disk without any other window or tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screenshot, saveToDisk } from '@bevy/render/view/screenshot';
/// ```
use bevy::render::view::screenshot::{Screenshot, save_to_disk};

/// What:
///     `Film` is the Bevy resource that holds what `--film` asked for:
///     the folder the frames go into,
///     the first and last frame to keep,
///     which frames to keep among them and the frame reached so far.
/// Why:
///     `shoot_film` runs once per frame and needs to know which frames to save and when the film is done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Film = { dir: string; from: number; to: number; every: number; at: number };
/// ```
#[derive(Resource, Clone)]
pub(super) struct Film {
    /// Folder the frames are written into,
    /// from `--film`.
    pub(super) dir: String,
    /// First and last frame to keep.
    pub(super) from: u32,
    /// Last frame to keep.
    pub(super) to: u32,
    /// Keep one frame out of this many.
    pub(super) every: u32,
    /// Frame reached so far,
    /// counted from 1 on the first frame after the app starts.
    pub(super) at: u32,
}

/// What:
///     `shoot_film` counts the frames and,
///     between `Film.from` and `Film.to` on every `Film.every`-th frame,
///     asks for a screenshot of the main window to be written as `{dir}/{frame}.png`
///     and writes the enemy shots of that frame,
///     their sort,
///     screen place and depth,
///     to `{dir}/{frame}.txt`.
///     Three frames after the last one,
///     once no screenshot is still waiting,
///     it ends the program.
/// Why:
///     `--film` makes a film and a measurement of how well the enemy's shots show in it,
///     and the program must end by itself so a script can draw the next film.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shootFilm(commands: Commands, f: Film, exit: MessageWriter<AppExit>,
///   waiting: Query<[], With<Screenshot>>, view: View, shots: Query<[Shot, Body]>): void {
///   f.at += 1;
///   if (f.at >= f.from && f.at <= f.to && (f.at - f.from) % f.every === 0) {
///     commands.spawn(Screenshot.primaryWindow()).observe(saveToDisk(`${f.dir}/${pad(f.at)}.png`));
///     const list = shots.filter(([s]) => s.foe).map(([s, b]) => formatShot(s, view.project(b.pos)));
///     writeFile(`${f.dir}/${pad(f.at)}.txt`, list.join('\n'));
///   }
///   if (f.at > f.to + 3 && waiting.isEmpty()) exit.write(AppExit.Success);
/// }
/// ```
pub(super) fn shoot_film(mut commands: Commands, mut f: ResMut<Film>, mut exit: MessageWriter<AppExit>, waiting: Query<(), With<Screenshot>>, view: Res<gold_inside_out::render::View>, shots: Query<(&gold_inside_out::game::weapons::Shot, &gold_inside_out::game::Body)>) {
    f.at += 1;
    if f.at >= f.from && f.at <= f.to && (f.at - f.from) % f.every == 0 {
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{}/{:05}.png", f.dir, f.at)));
        // Where the enemy's shots are in that picture, to measure how well they show.
        let list: Vec<String> = shots.iter().filter(|(s, _)| return s.foe).map(|(s, b)| return (s, view.project(b.pos))).map(|(s, (p, z))| return format!("{:?} {:.4} {:.4} {z:.1}", s.sort, p.x, p.y).replace(", ", ",").replace(" {", "{").replace("{ ", "{").replace(" }", "}").replace(": ", ":")).collect();
        let _ = std::fs::write(format!("{}/{:05}.txt", f.dir, f.at), list.join("\n"));
    }
    if f.at > f.to + 3 && waiting.is_empty() {
        exit.write(AppExit::Success);
    }
}
