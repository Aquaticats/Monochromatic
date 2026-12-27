//! Tests of `notification_permission.rs` with a played system,
//! so no system is asked anything.

use std::sync::mpsc::{
    self,
    Receiver,
    Sender,
};
use std::sync::{
    Arc,
    Mutex,
};
use std::time::Duration;

use super::*;

/// How long a test waits for the watch's thread.
const WAIT: Duration = monochromatic_waiting_in_tests::A_HANG;

/// A system whose answer the test sets,
/// and which records what was called.
struct Played {
    answer: Arc<Mutex<Permission>>,
    called: Sender<&'static str>,
    /// Whether the person was asked before,
    /// as the player remembers it.
    asked_before: Arc<Mutex<bool>>,
    /// Whether the question stays unanswered within the call,
    /// as a banner left alone does.
    ignored: bool,
}

impl SystemSettings for Played {
    fn permission(&mut self) -> Permission {
        return *self.answer.lock().expect("not poisoned");
    }

    fn asked_before(&mut self) -> bool {
        return *self.asked_before.lock().expect("not poisoned");
    }

    fn remember_asked(&mut self) {
        *self.asked_before.lock().expect("not poisoned") = true;
    }

    fn ask_permission(&mut self) -> Permission {
        let _ = self.called.send("ask");
        if self.ignored {
            return Permission::NotAsked;
        }
        *self.answer.lock().expect("not poisoned") = Permission::Allowed;
        return Permission::Allowed;
    }

    fn open_settings(&mut self) {
        let _ = self.called.send("open");
    }
}

/// A watch on a played system,
/// with what it reports.
struct Stage {
    watch: PermissionWatch,
    answer: Arc<Mutex<Permission>>,
    called: Receiver<&'static str>,
    reads: Receiver<Permission>,
    changes: Receiver<()>,
    asked_before: Arc<Mutex<bool>>,
    questions: Receiver<bool>,
}

fn stage(
    system: PermissionSystem,
    first: Permission,
) -> Stage {
    return stage_of(system, first, false, false);
}

/// `stage` with what the player remembers and how the person answers.
fn stage_of(
    system: PermissionSystem,
    first: Permission,
    asked_already: bool,
    ignored: bool,
) -> Stage {
    let asked_before = Arc::new(Mutex::new(asked_already));
    let (question_sender, questions) = mpsc::channel();
    let answer = Arc::new(Mutex::new(first));
    let (called_sender, called) = mpsc::channel();
    let (read_sender, reads) = mpsc::channel();
    let (change_sender, changes) = mpsc::channel();
    let played = Played {
        answer: Arc::clone(&answer),
        called: called_sender,
        asked_before: Arc::clone(&asked_before),
        ignored,
    };
    let watch = PermissionWatch::spawn(
        system,
        move || return played,
        Listener::new(
            move |now| {
                let _ = read_sender.send(now);
            },
            move || {
                let _ = change_sender.send(());
            },
        )
        .with_question(move |waiting| {
            let _ = question_sender.send(waiting);
        }),
    );
    return Stage {
        watch,
        answer,
        called,
        reads,
        changes,
        asked_before,
        questions,
    };
}

impl Stage {
    /// Waits for the next read.
    fn next(&self) -> Permission {
        return self.reads.recv_timeout(WAIT).expect("a read is reported");
    }

    /// Ends the thread,
    /// so that everything it did is in the channels.
    fn finish(&self) {
        self.watch.shutdown();
    }
}

#[test]
fn a_press_on_macos_asks_a_person_who_was_not_asked_and_opens_nothing() {
    let stage = stage(PermissionSystem::MacOs, Permission::NotAsked);
    assert_eq!(stage.next(), Permission::NotAsked);
    stage.watch.press();
    assert_eq!(stage.next(), Permission::Allowed);
    stage.finish();
    assert_eq!(stage.called.try_iter().collect::<Vec<_>>(), vec!["ask"]);
    assert_eq!(stage.changes.try_iter().count(), 1);
}

#[test]
fn every_other_press_opens_the_settings_and_asks_nothing() {
    for (system, state) in [
        (PermissionSystem::MacOs, Permission::Allowed),
        (PermissionSystem::MacOs, Permission::Refused),
        (PermissionSystem::MacOs, Permission::NothingToAsk),
        (PermissionSystem::Windows, Permission::Allowed),
        (PermissionSystem::Windows, Permission::Refused),
        (PermissionSystem::Windows, Permission::NothingToAsk),
        (PermissionSystem::Windows, Permission::NotAsked),
    ] {
        let stage = stage(system, state);
        stage.watch.press();
        stage.finish();
        assert_eq!(
            stage.called.try_iter().collect::<Vec<_>>(),
            vec!["open"],
            "{system:?} {state:?}"
        );
    }
}

/// What a press starts on Windows,
/// looked at without starting it.
#[test]
fn windows_settings_are_opened_by_explorer_at_the_notifications_page() {
    let mut started: Vec<(String, Vec<String>)> = Vec::new();
    open_settings_with(PermissionSystem::Windows, |command| {
        let program = command.get_program().to_string_lossy().into_owned();
        let arguments = command
            .get_args()
            .map(|argument| return argument.to_string_lossy().into_owned())
            .collect();
        started.push((program, arguments));
        return Ok(());
    });
    assert_eq!(
        started,
        [(
            "explorer.exe".to_owned(),
            vec!["ms-settings:notifications".to_owned()]
        )]
    );
}

#[test]
fn a_read_reports_a_change_only_when_the_answer_differs() {
    let stage = stage(PermissionSystem::Windows, Permission::Refused);
    assert_eq!(stage.next(), Permission::Refused);
    stage.watch.read_again();
    assert_eq!(stage.next(), Permission::Refused);
    assert!(stage.changes.try_recv().is_err(), "nothing changed yet");
    *stage.answer.lock().expect("not poisoned") = Permission::Allowed;
    stage.watch.read_again();
    assert_eq!(stage.next(), Permission::Allowed);
    stage.finish();
    assert_eq!(stage.changes.try_iter().count(), 1);
    assert_eq!(
        stage.called.try_iter().count(),
        0,
        "a read asks and opens nothing"
    );
}

#[test]
fn the_first_measuring_on_macos_asks_once_and_says_so_until_the_answer() {
    let stage = stage(PermissionSystem::MacOs, Permission::NotAsked);
    assert_eq!(stage.next(), Permission::NotAsked);
    stage.watch.measuring();
    assert_eq!(stage.next(), Permission::Allowed);
    // A second measuring, also one that started at once, asks nothing more.
    stage.watch.measuring();
    stage.watch.measuring();
    stage.finish();
    assert_eq!(stage.called.try_iter().collect::<Vec<_>>(), vec!["ask"]);
    assert_eq!(
        stage.questions.try_iter().collect::<Vec<_>>(),
        vec![true, false]
    );
    assert!(*stage.asked_before.lock().expect("not poisoned"));
}

#[test]
fn measuring_asks_nobody_who_answered_or_was_asked_or_has_no_such_question() {
    for (system, state, asked_already) in [
        (PermissionSystem::MacOs, Permission::Allowed, false),
        (PermissionSystem::MacOs, Permission::Refused, false),
        (PermissionSystem::MacOs, Permission::NothingToAsk, false),
        // The question was put on an earlier run and slid away unanswered.
        (PermissionSystem::MacOs, Permission::NotAsked, true),
        (PermissionSystem::Windows, Permission::NotAsked, false),
    ] {
        let stage = stage_of(system, state, asked_already, false);
        assert_eq!(stage.next(), state);
        stage.watch.measuring();
        stage.finish();
        assert_eq!(
            stage.called.try_iter().count(),
            0,
            "{system:?} {state:?} {asked_already}"
        );
        assert_eq!(
            stage.questions.try_iter().count(),
            0,
            "{system:?} {state:?} {asked_already}"
        );
    }
}

#[test]
fn a_press_asks_again_while_unanswered_and_says_what_for() {
    let stage = stage_of(PermissionSystem::MacOs, Permission::NotAsked, true, false);
    assert_eq!(stage.next(), Permission::NotAsked);
    stage.watch.press();
    assert_eq!(stage.next(), Permission::Allowed);
    stage.finish();
    assert_eq!(stage.called.try_iter().collect::<Vec<_>>(), vec!["ask"]);
    assert_eq!(
        stage.questions.try_iter().collect::<Vec<_>>(),
        vec![true, false]
    );
}

#[test]
fn an_answer_given_later_ends_the_message_without_anything_else_happening() {
    let stage = stage_of(PermissionSystem::MacOs, Permission::NotAsked, false, true);
    assert_eq!(stage.next(), Permission::NotAsked);
    stage.watch.measuring();
    assert_eq!(stage.next(), Permission::NotAsked);
    assert_eq!(stage.questions.recv_timeout(WAIT), Ok(true));
    assert!(stage.questions.try_recv().is_err(), "nobody answered yet");
    // The person answers in the notification center; nothing is pressed and no window event comes.
    *stage.answer.lock().expect("not poisoned") = Permission::Refused;
    assert_eq!(stage.questions.recv_timeout(WAIT), Ok(false));
    stage.finish();
    assert_eq!(stage.changes.try_iter().count(), 1);
}
