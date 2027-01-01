//! A power loss at any moment of writing the music folder's two files.
//!
//! The in-memory folder notes every write,
//! force and name change.
//! A test stops after each of those steps and rebuilds every folder the disk could hold then:
//! each name change since the folder was last forced arrives or not,
//! each on its own,
//! and each file written since it was last forced keeps its forced content,
//! half of what was added,
//! zeros in place of it,
//! or all of it.
//! The app's own notes,
//! which nothing forces either,
//! are lost or from another moment.

/// Import the in-memory folders and the steps they note.
use super::test_folder::{
    InMemoryApp,
    InMemoryCache,
    Step,
};
/// Import the library under test.
use super::{
    MusicFolderLibrary,
    OpenAnswer,
};
/// Import the listening state the session writes.
use crate::appended_records::ListeningState;
/// Import the measurement the session records.
use crate::decision::{
    Decision,
    DecisionKind,
};
/// Import the look that tells the library its files.
use crate::facts_of_a_library::{
    FolderLook,
    ObservedFile,
};

/// Import the sorted maps a rebuilt folder is made from.
use std::collections::BTreeMap;
/// Import the borrowed-to-owned name type.
use std::ffi::OsString;

/// A time in nanoseconds.
const TIME: i128 = 1_700_000_000_000_000_000;
/// The writer number of the session.
const WRITER: u64 = 7;
/// The ways a file that was not forced can be left.
const CONTENT_WAYS: usize = 4;

/// The levels that had been reported written after a number of steps.
struct Written {
    /// Steps noted when the flush returned.
    steps: usize,
    /// Gain by path.
    gains: BTreeMap<Vec<u8>, f32>,
}

/// One session's steps and what it had reported.
struct Session {
    /// Every write,
    /// force and name change.
    steps: Vec<Step>,
    /// One entry for each finished facts write.
    written: Vec<Written>,
    /// Every gain ever recorded,
    /// by path.
    recorded: BTreeMap<Vec<u8>, Vec<f32>>,
    /// Positions of every listening state written.
    positions: Vec<f64>,
    /// The app's notes as the session left them.
    app: InMemoryApp,
}

/// One of the session's files.
fn file(number: u64) -> ObservedFile {
    return ObservedFile {
        path: format!("A/{number}.flac").into_bytes(),
        size: 10 + number,
        time_nanos: TIME,
    };
}

/// A whole measurement with this gain.
fn decision(gain: f32) -> Decision {
    return Decision {
        gain,
        kind: DecisionKind::FullScanExact,
        measured_peak: 0.8,
        duration_secs: 120.0,
    };
}

/// Open the library over the two folders.
fn open(
    cache: &InMemoryCache,
    app: &InMemoryApp,
) -> (MusicFolderLibrary, OpenAnswer) {
    return MusicFolderLibrary::open(
        Box::new(cache.clone()),
        Box::new(app.clone()),
        crate::policy::default_policy().cache_identity(101),
    )
    .expect("the library opens");
}

/// Tell the library the three files.
fn look(library: &mut MusicFolderLibrary) {
    library.apply_look(
        &FolderLook {
            opened_folder: Vec::new(),
            files: vec![file(1), file(2), file(3)],
            ended_without_error: true,
        },
        10,
    );
}

/// Measure,
/// rewrite and listen:
/// added batches,
/// files written anew and the deletion of older ones.
fn session() -> Session {
    let cache = InMemoryCache::new();
    let app = InMemoryApp::new(WRITER);
    let (mut library, _) = open(&cache, &app);
    let mut out = Session {
        steps: Vec::new(),
        written: Vec::new(),
        recorded: BTreeMap::new(),
        positions: Vec::new(),
        app: app.clone(),
    };
    look(&mut library);
    assert!(library.flush_facts().failure.is_none());
    let mut gains: BTreeMap<Vec<u8>, f32> = BTreeMap::new();
    let measured: [(u64, f32); 7] = [
        (1, 0.1),
        (2, 0.2),
        (1, 0.3),
        (1, 0.4),
        (1, 0.5),
        (1, 0.6),
        (1, 0.7),
    ];
    for (step, (number, gain)) in measured.iter().enumerate() {
        library.record_measurement(&file(*number), decision(*gain), None);
        out.recorded
            .entry(file(*number).path)
            .or_default()
            .push(*gain);
        assert!(library.flush_facts().failure.is_none());
        gains.insert(file(*number).path, *gain);
        out.written.push(Written {
            steps: cache.journal().len(),
            gains: gains.clone(),
        });
        if step % 2 == 0 {
            let position: f64 = step as f64 + 1.0;
            let state = ListeningState {
                path: file(1).path,
                position_secs: position,
                written_at_nanos: TIME + step as i128,
            };
            assert!(library.write_listening_state(state).failure.is_none());
            out.positions.push(position);
        }
    }
    out.steps = cache.journal();
    assert!(
        out.steps.iter().any(|step| return matches!(step, Step::Deleted { name } if name.to_string_lossy().starts_with("facts-"))),
        "the session writes its facts file anew and deletes the older one"
    );
    return out;
}

/// A name change not yet forced,
/// with the file it is about.
enum NameChange {
    /// A name appears.
    Added(OsString, u64),
    /// A file moves to another name.
    Moved(OsString, OsString, u64),
    /// A name goes.
    Removed(OsString, u64),
}

/// Call `check` with every folder the disk could hold after the first `cut` steps.
fn every_folder(
    steps: &[Step],
    cut: usize,
    folder_forces_count: bool,
    check: &mut dyn FnMut(InMemoryCache),
) {
    let mut kept: BTreeMap<OsString, u64> = BTreeMap::new();
    let mut live: BTreeMap<OsString, u64> = BTreeMap::new();
    let mut open_changes: Vec<NameChange> = Vec::new();
    let mut latest: BTreeMap<u64, Vec<u8>> = BTreeMap::new();
    let mut forced: BTreeMap<u64, Vec<u8>> = BTreeMap::new();
    for step in &steps[..cut] {
        match step {
            Step::Created {
                name,
                file,
            } => {
                live.insert(name.clone(), *file);
                open_changes.push(NameChange::Added(name.clone(), *file));
            }
            Step::Renamed {
                from,
                to,
            } => {
                let id = live.remove(from).expect("renamed file");
                live.insert(to.clone(), id);
                open_changes.push(NameChange::Moved(from.clone(), to.clone(), id));
            }
            Step::Deleted {
                name,
            } => {
                let id = live.remove(name).expect("deleted file");
                open_changes.push(NameChange::Removed(name.clone(), id));
            }
            Step::FolderForced => {
                if folder_forces_count {
                    kept = live.clone();
                    open_changes.clear();
                }
            }
            Step::Wrote {
                file,
                bytes,
            } => {
                latest.insert(*file, bytes.clone());
            }
            Step::Forced {
                file,
            } => {
                if let Some(bytes) = latest.get(file) {
                    forced.insert(*file, bytes.clone());
                }
            }
        }
    }
    let unforced: Vec<u64> = latest
        .iter()
        .filter(|(id, bytes)| return forced.get(*id) != Some(*bytes))
        .map(|(id, _)| return *id)
        .collect();
    for names_that_arrive in 0..(1_u64 << open_changes.len()) {
        let mut names = kept.clone();
        for (index, change) in open_changes.iter().enumerate() {
            if names_that_arrive & (1 << index) == 0 {
                continue;
            }
            match change {
                NameChange::Added(name, id) => {
                    names.insert(name.clone(), *id);
                }
                NameChange::Moved(from, to, id) => {
                    if names.get(from) == Some(id) {
                        names.remove(from);
                    }
                    names.insert(to.clone(), *id);
                }
                NameChange::Removed(name, id) => {
                    if names.get(name) == Some(id) {
                        names.remove(name);
                    }
                }
            }
        }
        for ways in 0..CONTENT_WAYS.pow(unforced.len() as u32) {
            let cache = InMemoryCache::new();
            // A later run draws other temporary names, as the desktop does with its process number.
            cache.state.lock().expect("cache state").next_temp = 1_000;
            for (name, id) in &names {
                let whole: Vec<u8> = latest.get(id).cloned().unwrap_or_default();
                let bytes: Vec<u8> = match unforced.iter().position(|other| return other == id) {
                    None => whole,
                    Some(place) => {
                        let done: Vec<u8> = forced.get(id).cloned().unwrap_or_default();
                        match ways / CONTENT_WAYS.pow(place as u32) % CONTENT_WAYS {
                            0 => done,
                            1 => whole[..(done.len() + whole.len()) / 2].to_vec(),
                            2 => {
                                let mut zeros = done.clone();
                                zeros.resize(whole.len(), 0);
                                zeros
                            }
                            _ => whole,
                        }
                    }
                };
                cache.put_raw(&name.to_string_lossy(), bytes);
            }
            check(cache);
        }
    }
}

/// The gain of a path the library answers at its opening.
fn gain_of(
    answer: &OpenAnswer,
    path: &[u8],
) -> Option<f32> {
    return answer
        .levels
        .iter()
        .find(|(held, _)| return held.as_slice() == path)
        .map(|(_, level)| return level.gain);
}

/// Whether the finished writes before `cut` are all still answered.
fn kept_what_was_written(
    session: &Session,
    cut: usize,
    answer: &OpenAnswer,
) -> bool {
    let Some(last) = session
        .written
        .iter()
        .rev()
        .find(|written| return written.steps <= cut)
    else {
        return true;
    };
    return last
        .gains
        .iter()
        .all(|(path, gain)| return gain_of(answer, path).is_some_and(|held| return held >= *gain));
}

#[test]
fn a_power_loss_at_any_step_opens_says_nothing_false_and_keeps_every_finished_batch() {
    let session = session();
    // The app's notes are lost, or are those of another moment.
    for notes_lost in [true, false] {
        for cut in 0..=session.steps.len() {
            every_folder(&session.steps, cut, true, &mut |cache| {
                let app = if notes_lost {
                    InMemoryApp::new(WRITER)
                } else {
                    session.app.clone()
                };
                // The number goes back to the session's, as the app folder held it then.
                app.state.lock().expect("app state").writer_number = WRITER;
                let (mut library, answer) = open(&cache, &app);
                assert!(
                    kept_what_was_written(&session, cut, &answer),
                    "a finished batch is gone at step {cut}"
                );
                for (path, level) in &answer.levels {
                    assert!(
                        session
                            .recorded
                            .get(path)
                            .is_some_and(|gains| return gains.contains(&level.gain)),
                        "a level that was never measured at step {cut}"
                    );
                }
                if let Some(state) = &answer.last_listening_state {
                    assert!(
                        session.positions.contains(&state.position_secs),
                        "a place never written at step {cut}"
                    );
                }
                look(&mut library);
                library.record_measurement(&file(3), decision(0.9), None);
                assert!(
                    library.flush_facts().failure.is_none(),
                    "no write after the loss at step {cut}"
                );
                let (_again, next) = open(&cache, &app);
                assert_eq!(
                    gain_of(&next, &file(3).path),
                    Some(0.9),
                    "the next batch is lost at step {cut}"
                );
            });
        }
    }
}

#[test]
fn without_the_forced_folder_a_power_loss_takes_levels_of_finished_batches() {
    let session = session();
    let mut losses: usize = 0;
    for cut in 0..=session.steps.len() {
        every_folder(&session.steps, cut, false, &mut |cache| {
            let (_library, answer) = open(&cache, &InMemoryApp::new(WRITER));
            losses += usize::from(!kept_what_was_written(&session, cut, &answer));
        });
    }
    assert!(
        losses > 0,
        "the forced folder has no reason if nothing is lost without it"
    );
}

#[test]
fn only_facts_are_forced_to_the_disk() {
    let session = session();
    let facts: std::collections::BTreeSet<u64> = session
        .steps
        .iter()
        .filter_map(|step| match step {
            Step::Created {
                name,
                file,
            } => {
                return name
                    .to_string_lossy()
                    .starts_with(".facts-")
                    .then_some(*file);
            }
            _ => return None,
        })
        .collect();
    let forced: Vec<u64> = session
        .steps
        .iter()
        .filter_map(|step| match step {
            Step::Forced {
                file,
            } => return Some(*file),
            _ => return None,
        })
        .collect();
    assert!(
        forced.iter().all(|file| return facts.contains(file)),
        "a listening file was forced"
    );
    // Seven measured batches, each added or written anew, after the first file with the three tracks.
    assert_eq!(forced.len(), session.written.len() + 1);
}
