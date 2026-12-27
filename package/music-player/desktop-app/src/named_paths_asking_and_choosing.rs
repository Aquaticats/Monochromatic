//! Asking every drive about the named paths and choosing what they open:
//! one thread per drive so a silent drive holds back only its own paths,
//! then the folder to open and the song to select from the answers.

/// Import the borrowed path type used by the asking threads.
/// What:
///     `Path` is a borrowed file path,
///     the sibling of the owned `PathBuf`.
/// Why:
///     a drive's answer names a path the thread borrows while it asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// Import the owned path type carried between threads.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     each path and answer is moved to the thread that asks about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// Import the channel that carries answers from the asking threads.
/// What:
///     `mpsc` is the standard library's multi-sender channel.
/// Why:
///     each drive's thread sends its answers and the coordinator receives them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a Worker's postMessage.
/// ```
use std::sync::mpsc;

/// Import the shared pointer that moves the ask into each thread.
/// What:
///     `Arc` is a counted handle to one value shared between threads,
///     the sibling of the single-thread `Rc`.
/// Why:
///     every drive's thread asks through the same function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::Arc;

/// Import the time types used to stop waiting for silent drives.
/// What:
///     `Duration` is a length of time,
///     `Instant` a point on the monotone clock.
/// Why:
///     the look waits only so long once something named has answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import what one look for a folder found.
/// What:
///     `Looked` is the opened folder and selected song,
///     or a list of opened songs,
///     or why nothing opened.
/// Why:
///     the choosing returns this value to the look's caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Looked } from "./waiting_for_a_folder";
/// ```
use crate::waiting_for_a_folder::Looked;

/// Import the named-path kinds and the helpers that group and clean paths.
/// What:
///     `Kind` is what a path is;
///     `Ask` is the shared function that asks a drive;
///     `drive_groups` groups places by drive;
///     `without_climbing` resolves a parent-directory climb;
///     `place_named` reads an answer's named place;
///     `has_lent_song` recognises a document-portal song.
/// Why:
///     asking and choosing use the types and helpers defined in the parent module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Ask, type Kind, driveGroups, hasLentSong, placeNamed, withoutClimbing } from "./named_paths";
/// ```
use super::{
    Ask,
    Kind,
    drive_groups,
    has_lent_song,
    place_named,
    without_climbing,
};

/// What:
///     Asks about every path and gives back `(path, kind)` for those that answered,
///     in the order they were named.
///     One thread for each drive,
///     so a drive that does not answer holds back only its own paths.
///     `std::thread::spawn(move || …)` starts a thread that takes ownership of what it uses.
/// Why:
///     Songs on a working drive open although another drive is silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askEach(paths: string[], mountPoints: string[], ask: Ask): Promise<Array<[string, Kind]>>
/// ```
pub(super) fn ask_each(
    paths: Vec<PathBuf>,
    mount_points: &[PathBuf],
    ask: &Ask,
    wait: Duration,
) -> (Vec<(usize, PathBuf, Kind)>, Vec<(usize, PathBuf)>) {
    let count: usize = paths.len();
    // Every named path by its place, so the ones a silent drive did not answer can be told.
    let every: Vec<PathBuf> = paths.clone();
    let (send, receive) = mpsc::channel::<(usize, PathBuf, Kind)>();
    for (_drive, places) in drive_groups(&paths, mount_points) {
        let mut on_it: Vec<(usize, PathBuf)> = Vec::with_capacity(places.len());
        for place in places {
            on_it.push((place, paths[place].clone()));
        }
        let answers = send.clone();
        let asked = Arc::clone(ask);
        std::thread::spawn(move || {
            // What:     `StoredNames::new()` keeps the last parent folder's answer while the songs on this
            //           drive are asked.
            // Why:      The songs of one folder name the same parent, and on a distant share each part asked
            //           costs a round trip.
            // In TS you'd write (pseudocode):
            // ```ts
            // const names = new StoredNames();
            // ```
            let mut names: monochromatic_disk_stored_names::StoredNames =
                monochromatic_disk_stored_names::StoredNames::new();
            for (place, path) in on_it {
                let whole: PathBuf = without_climbing(path);
                // What:     `names.stored_names(&whole)` gives each path part the spelling its folder stores,
                //           once, before the drive is asked about it.
                // Why:      Finder may spell a letter in another normalization than the disk stores,
                //           and a folder listing compares the bytes it got from the disk.
                // In TS you'd write (pseudocode):
                // ```ts
                // whole = names.storedNames(whole);
                // ```
                let stored: PathBuf = names.stored_names(&whole);
                let kind: Kind = asked(&stored);
                // A receiver that stopped listening is no failure: the opening went on without this drive.
                if answers.send((place, stored, kind)).is_err() {
                    return;
                }
            }
        });
    }
    // Only the threads hold senders now, so the channel ends when the last of them is done.
    drop(send);
    let until: Instant = Instant::now() + wait;
    let mut heard: Vec<(usize, PathBuf, Kind)> = Vec::with_capacity(count);
    let mut something: bool = false;
    while heard.len() < count {
        // With nothing to open yet there is nothing to go on with, so the wait has no end of its own.
        let next = if something {
            receive
                .recv_timeout(until.saturating_duration_since(Instant::now()))
                .ok()
        } else {
            receive.recv().ok()
        };
        // `let ... else` takes the value out or leaves the loop.
        let Some(answer) = next else {
            break;
        };
        something = something || matches!(answer.2, Kind::Folder | Kind::Song);
        heard.push(answer);
    }
    heard.sort_by_key(place_named);
    // Which named places answered, so the silent ones can be named too.
    let mut answered_place: Vec<bool> = vec![false; count];
    for (place, _path, _kind) in &heard {
        if let Some(seen) = answered_place.get_mut(*place) {
            *seen = true;
        }
    }
    let mut unanswered: Vec<(usize, PathBuf)> = Vec::new();
    for (place, path) in every.into_iter().enumerate() {
        if !answered_place.get(place).copied().unwrap_or(true) {
            unanswered.push((place, path));
        }
    }
    return (heard, unanswered);
}

/// The folder to open and the song to select for what answered.
/// Only songs and folders count;
/// a file that is no song counts when nothing else was named,
/// and then opens its folder with nothing selected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chosenFrom(answers: Array<[string, Kind]>, mountPoints: string[]): Looked
/// ```
pub(super) fn chosen_from(
    answers: &[(usize, PathBuf, Kind)],
    unanswered: &[(usize, PathBuf)],
    mount_points: &[PathBuf],
    runtime_dir: Option<&Path>,
) -> Looked {
    let mut named: Vec<monochromatic_common_folder::Named> = Vec::new();
    // The songs that answered, with their named places, for a virtual folder.
    let mut songs: Vec<(usize, PathBuf)> = Vec::new();
    for (place, path, kind) in answers {
        if matches!(kind, Kind::Folder | Kind::Song) {
            named.push(monochromatic_common_folder::Named {
                path,
                is_folder: *kind == Kind::Folder,
            });
            if *kind == Kind::Song {
                // `clone()` makes the owned path the list keeps.
                songs.push((*place, path.clone()));
            }
        }
    }
    // A file that is no song is taken only when nothing else was named.
    let mut only_other_file: bool = false;
    if named.is_empty() {
        only_other_file = true;
        // The first file that is no song is taken, and `break` leaves the loop there.
        for (_place, path, kind) in answers {
            if *kind == Kind::OtherFile {
                named.push(monochromatic_common_folder::Named {
                    path,
                    is_folder: false,
                });
                break;
            }
        }
    }
    let Some(first) = named.first().copied() else {
        for (_place, _path, kind) in answers {
            if *kind == Kind::Denied {
                return Looked::Denied;
            }
        }
        return Looked::Away;
    };
    // A path a silent drive did not answer, whose file name is a song's, counts at its named place.
    let mut late_songs: Vec<(usize, PathBuf)> = Vec::new();
    for (place, path) in unanswered {
        if crate::playback::is_audio_file(path) {
            late_songs.push((*place, path.clone()));
        }
    }
    let mut counted: Vec<monochromatic_common_folder::Named> = named.clone();
    for (_place, path) in &late_songs {
        counted.push(monochromatic_common_folder::Named {
            path,
            is_folder: false,
        });
    }
    let shared_by_all: Option<PathBuf> =
        monochromatic_common_folder::common_folder(&counted, mount_points);
    let mut named_a_folder: bool = false;
    for entry in &named {
        named_a_folder = named_a_folder || entry.is_folder;
    }
    // Every path named, answered or not, so a lent song forces the list whatever else was named.
    let mut named_paths: Vec<PathBuf> = Vec::with_capacity(answers.len() + unanswered.len());
    for (_place, path, _kind) in answers {
        named_paths.push(path.clone());
    }
    for (_place, path) in unanswered {
        named_paths.push(path.clone());
    }
    let lent_song_named: bool = has_lent_song(&named_paths, runtime_dir);
    if false && (lent_song_named || (shared_by_all.is_none() && !only_other_file && !named_a_folder))
        && !songs.is_empty()
    {
        // Songs on different drives or any lent song leave no folder that means them together,
        // so the list itself is the source.
        // The first song that answered is selected; a silent drive's song keeps its named place.
        let select: PathBuf = match songs.first() {
            Some((_place, path)) => path.clone(),
            None => first.path.to_path_buf(),
        };
        songs.extend(late_songs);
        // Each song's place comes first in its pair and stands once, so this is the order they were named in.
        songs.sort();
        let mut all: Vec<PathBuf> = Vec::with_capacity(songs.len());
        for (_place, path) in songs {
            all.push(path);
        }
        return Looked::OpenedSongs {
            songs: all,
            select: Some(select),
        };
    }
    // Where a folder is named, a silent drive's song makes no list, so it does not take the folders apart either.
    let common: Option<PathBuf> = match shared_by_all {
        Some(folder) => Some(folder),
        None => monochromatic_common_folder::common_folder(&named, mount_points),
    };
    let root: PathBuf = match common {
        Some(folder) => folder,
        None if first.is_folder => first.path.to_path_buf(),
        None => first.path.parent().unwrap_or(first.path).to_path_buf(),
    };
    if monochromatic_drive_answer::system_denies_listing(&root) {
        return Looked::Denied;
    }
    // The first song named that lies in the opened folder; a file that is no song is never in its list.
    let mut select: Option<PathBuf> = None;
    for entry in &named {
        if !entry.is_folder && entry.path.starts_with(&root) {
            select = Some(entry.path.to_path_buf());
            break;
        }
    }
    return Looked::Found {
        root,
        select,
    };
}
