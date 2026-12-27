//! A pressed track is heard as soon as its own file answers,
//! while the walk of its folder waits for the private cache or the keyring.

use super::*;
use crate::command::Command;
use crate::peakcache::CacheHandle;
use crate::refresh_test_support::TempTree;
use crate::time_limits_for_tests::A_HANG;
use std::sync::Mutex;
use std::sync::mpsc::Sender;
use std::time::{
    Duration,
    Instant,
};
use truepeak_core::KeystoreAnswer;

const NAMES: [&str; 3] = ["a1.flac", "a2.flac", "a3.flac"];

/// What holds the walk back.
#[derive(Clone, Copy)]
enum Keyring {
    Silent,
    Locked,
    Missing,
}

/// Lets the private cache answer when dropped.
enum Held {
    Keyring(#[expect(dead_code, reason = "dropping it answers")] Sender<()>),
    Actor(#[expect(dead_code, reason = "dropping it frees the actor")] Sender<()>),
}

struct Rig {
    tree: TempTree,
    controller: Controller,
    updates: Arc<Mutex<Vec<Update>>>,
    held: Option<Held>,
}

impl Rig {
    fn new(
        tag: &str,
        keyring: Keyring,
    ) -> Rig {
        let tree = TempTree::new(tag);
        std::fs::create_dir_all(tree.path("music")).expect("the folder is made");
        for name in NAMES {
            std::fs::copy("fixture/tone.flac", tree.path("music").join(name)).expect("copied");
        }
        let store = tree.path("cache");
        // A silent keyring holds the listing by itself; a locked or missing one answers at once,
        // so the private cache's thread is held instead, as a slow unlock holds it.
        let (cache, held) = match keyring {
            Keyring::Silent => {
                let (cache, answer) = CacheHandle::open_at_with_silent_keyring(store);
                (cache, Held::Keyring(answer))
            }
            Keyring::Locked | Keyring::Missing => {
                let answer = match keyring {
                    Keyring::Locked => KeystoreAnswer::NeedsYou,
                    _ => KeystoreAnswer::Unreachable,
                };
                let cache = CacheHandle::open_at_with_answer(
                    store,
                    answer,
                    crate::peakcache_events::noop_keystore_notice_sink(),
                );
                let release = cache.hold_actor_for_test();
                (cache, Held::Actor(release))
            }
        };
        let updates: Arc<Mutex<Vec<Update>>> = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&updates);
        let mut controller = Controller::new(
            Box::new(move |update| sink.lock().expect("the sink is not poisoned").push(update)),
            None,
            cache,
        );
        controller.folder_questions.answers_are_polled_in_a_test = true;
        return Rig {
            tree,
            controller,
            updates,
            held: Some(held),
        };
    }

    fn track(
        &self,
        name: &str,
    ) -> PathBuf {
        return self.tree.path("music").join(name);
    }

    fn poll(&mut self) {
        self.controller.poll_restore_events();
        self.controller.poll_folder_answers();
        self.controller.poll_private_listing();
    }

    fn poll_until(
        &mut self,
        what: &str,
        done: impl Fn(&Rig) -> bool,
    ) {
        let deadline = Instant::now() + A_HANG;
        while !done(self) {
            assert!(Instant::now() < deadline, "{what}");
            self.poll();
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn rows_shown(&self) -> usize {
        let updates = self.updates.lock().expect("the sink is not poisoned");
        return updates
            .iter()
            .map(|update| {
                return match update {
                    Update::ScanBatch {
                        names,
                        ..
                    } => names.len(),
                    _ => 0,
                };
            })
            .sum();
    }

    fn heard(
        &self,
        name: &str,
    ) -> bool {
        return self.controller.audio.is_playing()
            && self.controller.source.is_some()
            && self.controller.queue.current_path() == Some(&self.track(name));
    }

    /// The person presses the second row,
    /// which the window sends as a selection and then Play.
    /// The press is done while the walk's hold is still closed:
    /// the pressed track is loaded in a list that stands in for the walk's one.
    fn press_second_row(&mut self) {
        self.controller.handle_command(Command::SelectIndex(1));
        self.controller.handle_command(Command::Play);
        assert!(self.held.is_some(), "the press let the walk's hold go");
        assert_eq!(
            self.controller.queue.len(),
            1,
            "the press did not load the row in a one-file stand-in list"
        );
    }

    fn open(&mut self) {
        let root = self.tree.path("music");
        self.controller.handle_command(Command::OpenRoot {
            root,
            select: None,
            play: false,
        });
        self.poll_until("no rows came", |seen| {
            return seen.rows_shown() == NAMES.len();
        });
    }

    fn restart(
        &mut self,
        saved: Option<&str>,
    ) {
        let root = self.tree.path("music");
        let selected = saved.map(|name| return self.track(name));
        self.controller.begin_restore_now(
            root,
            selected,
            0.0,
            crate::command::PlaybackMode::InOrder,
        );
    }

    /// The private cache answers;
    /// the rows and what follows the walk arrive.
    fn let_the_cache_answer(&mut self) {
        self.held = None;
        self.poll_until("the walk did not end", |seen| {
            return seen.controller.folder_questions.is_idle()
                && seen.controller.restore_run.is_none()
                && seen.controller.queue.len() == NAMES.len();
        });
    }
}

fn a_press_while_an_opening_folder_waits(
    tag: &str,
    keyring: Keyring,
) {
    let mut rig = Rig::new(tag, keyring);
    rig.open();
    rig.press_second_row();
    assert!(
        rig.heard("a2.flac"),
        "the pressed track is heard before the cache has answered"
    );
    rig.let_the_cache_answer();
    assert!(
        rig.heard("a2.flac"),
        "the list that arrives leaves it playing"
    );
}

fn a_press_after_a_restart(
    tag: &str,
    keyring: Keyring,
) {
    let mut rig = Rig::new(tag, keyring);
    rig.restart(None);
    rig.poll_until("no rows came", |seen| {
        return seen.rows_shown() == NAMES.len();
    });
    rig.press_second_row();
    assert!(
        rig.heard("a2.flac"),
        "the pressed track is heard before the cache has answered"
    );
    rig.let_the_cache_answer();
    assert!(
        rig.heard("a2.flac"),
        "the list that arrives leaves it playing"
    );
}

fn a_saved_track_after_a_restart(
    tag: &str,
    keyring: Keyring,
) {
    let mut rig = Rig::new(tag, keyring);
    rig.restart(Some("a2.flac"));
    let loaded = |seen: &Rig| {
        return seen.controller.source.is_some()
            && seen.controller.queue.current_path() == Some(&seen.track("a2.flac"));
    };
    rig.poll_until("the saved track was not loaded", loaded);
    rig.poll_until("the list was not shown", |seen| {
        return seen.controller.queue.len() == NAMES.len();
    });
    rig.controller.handle_command(Command::Play);
    assert!(rig.heard("a2.flac"));
}

#[test]
fn a_press_while_an_opening_folder_waits_for_a_silent_keyring() {
    a_press_while_an_opening_folder_waits("press-open-silent", Keyring::Silent);
}

#[test]
fn a_press_while_an_opening_folder_waits_with_a_locked_keyring() {
    a_press_while_an_opening_folder_waits("press-open-locked", Keyring::Locked);
}

#[test]
fn a_press_while_an_opening_folder_waits_with_no_keyring() {
    a_press_while_an_opening_folder_waits("press-open-missing", Keyring::Missing);
}

#[test]
fn a_press_after_a_restart_waits_for_no_silent_keyring() {
    a_press_after_a_restart("press-restart-silent", Keyring::Silent);
}

#[test]
fn a_press_after_a_restart_waits_for_no_locked_keyring() {
    a_press_after_a_restart("press-restart-locked", Keyring::Locked);
}

#[test]
fn a_press_after_a_restart_waits_for_no_missing_keyring() {
    a_press_after_a_restart("press-restart-missing", Keyring::Missing);
}

#[test]
fn a_saved_track_is_ready_before_a_silent_keyring_answers() {
    a_saved_track_after_a_restart("saved-silent", Keyring::Silent);
}

#[test]
fn a_saved_track_is_ready_before_a_locked_keyring_answers() {
    a_saved_track_after_a_restart("saved-locked", Keyring::Locked);
}

#[test]
fn a_saved_track_is_ready_before_a_missing_keyring_answers() {
    a_saved_track_after_a_restart("saved-missing", Keyring::Missing);
}

/// The turn of a press on the second row while the walk has shown `rows` rows:
/// the files the turn walked.
/// Only the rows the press loads exist on the drive;
/// the others are paths.
fn the_turn_of_a_press(
    tag: &str,
    rows: usize,
) -> u64 {
    let mut rig = Rig::new(tag, Keyring::Missing);
    let root = rig.tree.path("music");
    rig.controller.source_root = Some(root.clone());
    let mut paths: Vec<PathBuf> = NAMES.iter().map(|name| return rig.track(name)).collect();
    for row in paths.len()..rows {
        paths.push(root.join(format!("b{row:07}.flac")));
    }
    for (batch, chunk) in paths.chunks(crate::scan_stream::STREAM_BATCH).enumerate() {
        rig.controller
            .note_walked_rows(batch * crate::scan_stream::STREAM_BATCH, chunk.to_vec());
    }
    let _ = crate::walked::taken();
    rig.controller.handle_command(Command::SelectIndex(1));
    let walked = crate::walked::taken();
    assert_eq!(
        rig.controller.queue.current_path(),
        Some(&rig.track("a2.flac")),
        "the pressed row is chosen"
    );
    assert!(
        rig.controller.source.is_some(),
        "the pressed row is loaded at once"
    );
    return walked;
}

/// The controller's thread also feeds the sound,
/// so a press must not go through the rows walked so far.
/// The rows gone through on that thread are counted,
/// so a busy computer cannot fail the test.
#[test]
fn a_press_costs_the_same_however_many_rows_the_walk_has_shown() {
    let walked_few = the_turn_of_a_press("press-turn-few", 1_000);
    let walked_many = the_turn_of_a_press("press-turn-many", 1_000_000);
    assert_eq!(
        walked_many, walked_few,
        "the press walked more rows in a larger library"
    );
}

/// The figures behind the test of a press's turn,
/// printed.
#[test]
#[ignore = "prints the turn of a press at two sizes"]
fn measure_the_turn_of_a_press() {
    for rows in [100_000, 1_000_000] {
        let started = Instant::now();
        let walked = the_turn_of_a_press("press-turn-measure", rows);
        println!(
            "PRESS rows {rows}: turn {} us, walked {walked}",
            started.elapsed().as_micros()
        );
    }
}

/// A controller whose walk has shown the three rows,
/// with the walk itself left out,
/// so that only the press's own list can arrive.
fn three_walked_rows(tag: &str) -> Rig {
    let mut rig = Rig::new(tag, Keyring::Missing);
    rig.controller.source_root = Some(rig.tree.path("music"));
    let paths: Vec<PathBuf> = NAMES.iter().map(|name| return rig.track(name)).collect();
    rig.controller.note_walked_rows(0, paths);
    return rig;
}

impl Rig {
    fn wait_for_the_list_of_the_press(&mut self) {
        self.poll_until("the list of the press did not come", |seen| {
            return seen.controller.queue.len() == NAMES.len();
        });
    }

    /// The row the window was last told is playing.
    fn row_told(&self) -> Option<usize> {
        let updates = self.updates.lock().expect("the sink is not poisoned");
        return updates
            .iter()
            .rev()
            .find_map(|update| {
                return match update {
                    Update::NowPlaying {
                        index,
                        ..
                    } => Some(*index),
                    _ => None,
                };
            })
            .flatten();
    }
}

#[test]
fn a_pressed_walked_row_is_the_row_the_window_is_told_and_stays_it_in_the_list() {
    let mut rig = three_walked_rows("press-row-told");
    rig.press_second_row();
    assert_eq!(
        rig.row_told(),
        Some(1),
        "the window marks the pressed row, not the first"
    );
    assert!(rig.heard("a2.flac"), "heard before the list is made");
    rig.wait_for_the_list_of_the_press();
    assert_eq!(rig.controller.queue.current_index(), Some(1));
    assert!(rig.heard("a2.flac"), "the list leaves it playing");
}

#[test]
fn next_pressed_before_the_list_of_a_press_is_made_goes_to_the_next_row_shown() {
    let mut rig = three_walked_rows("press-next-early");
    rig.press_second_row();
    rig.controller.handle_command(Command::Next);
    rig.wait_for_the_list_of_the_press();
    assert!(
        rig.heard("a3.flac"),
        "Next is answered once there is a list"
    );
    assert_eq!(rig.row_told(), Some(2));
}

#[test]
fn a_track_that_ends_before_the_list_of_a_press_is_made_is_followed_by_the_next_row() {
    let mut rig = three_walked_rows("press-ended-early");
    rig.press_second_row();
    rig.controller.on_track_end();
    assert!(rig.heard("a2.flac"), "nothing is known to follow yet");
    rig.wait_for_the_list_of_the_press();
    assert!(
        rig.heard("a3.flac"),
        "the end of the track is answered once there is a list"
    );
}

#[test]
fn a_second_press_takes_the_place_of_the_first_before_its_list_is_made() {
    let mut rig = three_walked_rows("press-twice");
    rig.press_second_row();
    rig.controller.handle_command(Command::Next);
    rig.controller.handle_command(Command::SelectIndex(0));
    rig.controller.handle_command(Command::Play);
    rig.wait_for_the_list_of_the_press();
    assert!(
        rig.heard("a1.flac"),
        "the Next pressed before the second press is passed by"
    );
}

/// D128:
/// a row the person pressed stays chosen when its file cannot be opened,
/// also when the restart's walk ends behind the press.
#[test]
fn an_unopenable_row_pressed_during_the_walk_of_a_restart_stays_chosen() {
    let mut rig = Rig::new("press-restart-unopenable", Keyring::Missing);
    std::fs::write(rig.track("a2.flac"), b"no sound in here").expect("the file is spoilt");
    rig.restart(None);
    // The walk's end is held back, so that the press surely comes before it.
    let run = rig
        .controller
        .restore_run
        .as_mut()
        .expect("the restore started a run");
    let (events_tx, events_rx) = std::sync::mpsc::channel();
    let walk_events = std::mem::replace(&mut run.events, events_rx);
    let walk_end = loop {
        let event = walk_events
            .recv_timeout(A_HANG)
            .expect("the walk sends its end");
        if matches!(
            event,
            crate::controller::controller_restore::RestoreEvent::WalkDone { .. }
        ) {
            break event;
        }
        events_tx.send(event).expect("the controller's end is open");
    };
    rig.poll_until("no rows came", |seen| {
        return seen.rows_shown() == NAMES.len();
    });
    rig.press_second_row();
    assert_eq!(
        rig.controller.queue.current_path(),
        Some(&rig.track("a2.flac"))
    );
    events_tx
        .send(walk_end)
        .expect("the controller's end is open");
    rig.let_the_cache_answer();
    assert_eq!(
        rig.controller.queue.current_path(),
        Some(&rig.track("a2.flac")),
        "the pressed row stays chosen"
    );
    assert!(
        rig.controller.source.is_none(),
        "no other track is loaded in its place"
    );
    assert!(!rig.controller.audio.is_playing());
}

#[test]
fn a_change_reported_before_the_list_of_a_press_is_made_waits_for_it() {
    let mut rig = three_walked_rows("press-change-early");
    rig.press_second_row();
    rig.controller.handle_command(Command::Rescan);
    assert!(
        rig.controller.folder_questions.is_idle(),
        "nothing is planned against the one file standing in"
    );
    rig.wait_for_the_list_of_the_press();
    assert!(
        !rig.controller.folder_questions.is_idle(),
        "the change is asked once the list is there"
    );
}
