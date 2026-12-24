//! A pressed track is heard as soon as its own file answers,
//! while the walk of its folder waits for the private cache or the keyring.

use super::*;
use crate::command::Command;
use crate::peakcache::CacheHandle;
use crate::refresh_test_support::TempTree;
use std::sync::Mutex;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};
use truepeak_core::KeystoreAnswer;

const PROMPT: Duration = Duration::from_secs(5);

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
    fn new(tag: &str, keyring: Keyring) -> Rig {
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
        return Rig { tree, controller, updates, held: Some(held) };
    }

    fn track(&self, name: &str) -> PathBuf {
        return self.tree.path("music").join(name);
    }

    fn poll(&mut self) {
        self.controller.poll_restore_events();
        self.controller.poll_folder_answers();
        self.controller.poll_private_listing();
    }

    fn poll_until(&mut self, what: &str, done: impl Fn(&Rig) -> bool) {
        let deadline = Instant::now() + PROMPT;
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
                    Update::ScanBatch { names, .. } => names.len(),
                    _ => 0,
                };
            })
            .sum();
    }

    fn heard(&self, name: &str) -> bool {
        return self.controller.playing
            && self.controller.source.is_some()
            && self.controller.queue.current_path() == Some(&self.track(name));
    }

    /// The person presses the second row,
    /// which the window sends as a selection and then Play.
    fn press_second_row(&mut self) {
        let started = Instant::now();
        self.controller.handle_command(Command::SelectIndex(1));
        self.controller.handle_command(Command::Play);
        assert!(started.elapsed() < PROMPT, "the press waited");
    }

    fn open(&mut self) {
        let root = self.tree.path("music");
        self.controller.handle_command(Command::OpenRoot { root, select: None, play: false });
        self.poll_until("no rows came", |seen| return seen.rows_shown() == NAMES.len());
    }

    fn restart(&mut self, saved: Option<&str>) {
        let root = self.tree.path("music");
        let selected = saved.map(|name| return self.track(name));
        self.controller.begin_restore_now(root, selected, 0.0, 1.0, crate::command::PlaybackMode::InOrder);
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

fn a_press_while_an_opening_folder_waits(tag: &str, keyring: Keyring) {
    let mut rig = Rig::new(tag, keyring);
    rig.open();
    rig.press_second_row();
    assert!(rig.heard("a2.flac"), "the pressed track is heard before the cache has answered");
    rig.let_the_cache_answer();
    assert!(rig.heard("a2.flac"), "the list that arrives leaves it playing");
}

fn a_press_after_a_restart(tag: &str, keyring: Keyring) {
    let mut rig = Rig::new(tag, keyring);
    rig.restart(None);
    rig.poll_until("no rows came", |seen| return seen.rows_shown() == NAMES.len());
    rig.press_second_row();
    assert!(rig.heard("a2.flac"), "the pressed track is heard before the cache has answered");
    rig.let_the_cache_answer();
    assert!(rig.heard("a2.flac"), "the list that arrives leaves it playing");
}

fn a_saved_track_after_a_restart(tag: &str, keyring: Keyring) {
    let mut rig = Rig::new(tag, keyring);
    rig.restart(Some("a2.flac"));
    let loaded = |seen: &Rig| {
        return seen.controller.source.is_some()
            && seen.controller.queue.current_path() == Some(&seen.track("a2.flac"));
    };
    rig.poll_until("the saved track was not loaded", loaded);
    rig.poll_until("the list was not shown", |seen| return seen.controller.queue.len() == NAMES.len());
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
