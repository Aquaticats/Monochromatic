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
const WAIT: Duration = Duration::from_secs(5);

/// A system whose answer the test sets,
/// and which records what was called.
struct Played {
    answer: Arc<Mutex<Permission>>,
    called: Sender<&'static str>,
}

impl SystemSettings for Played {
    fn permission(&mut self) -> Permission {
        return *self.answer.lock().expect("not poisoned");
    }

    fn ask_permission(&mut self) -> Permission {
        let _ = self.called.send("ask");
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
}

fn stage(
    system: PermissionSystem,
    first: Permission,
) -> Stage {
    let answer = Arc::new(Mutex::new(first));
    let (called_sender, called) = mpsc::channel();
    let (read_sender, reads) = mpsc::channel();
    let (change_sender, changes) = mpsc::channel();
    let played = Played {
        answer: Arc::clone(&answer),
        called: called_sender,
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
        ),
    );
    return Stage {
        watch,
        answer,
        called,
        reads,
        changes,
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
