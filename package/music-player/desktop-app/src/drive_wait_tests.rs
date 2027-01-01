//! Tests of `drive_wait.rs`.

use super::*;
use crate::command::{
    Command,
    Update,
};
use monochromatic_waiting_in_tests::A_HANG;
use std::io::{
    ErrorKind,
    Read,
};
use std::sync::mpsc;
use std::sync::{
    Arc,
    Condvar,
    Mutex,
};
use std::time::Duration;

/// A drive whose first stamp answers at once and whose read waits until released.
struct BlockingDrive {
    /// Shared with the test.
    state: Arc<BlockingState>,
}

/// How the test lets a read go.
#[derive(Default)]
struct BlockingState {
    /// Whether reads may answer.
    released: Mutex<bool>,
    /// Rung on release.
    bell: Condvar,
    /// Told when a read began.
    entered: Mutex<Option<mpsc::Sender<()>>>,
}

impl BlockingState {
    /// Let waiting reads answer.
    fn release(&self) {
        *self.released.lock().unwrap_or_else(PoisonError::into_inner) = true;
        self.bell.notify_all();
    }

    /// Whether the drive still holds its reads closed.
    fn is_closed(&self) -> bool {
        return !*self.released.lock().unwrap_or_else(PoisonError::into_inner);
    }
}

impl monochromatic_file_read_ahead::Drive for BlockingDrive {
    fn stamp(&mut self) -> std::io::Result<monochromatic_file_read_ahead::Stamp> {
        return Ok(monochromatic_file_read_ahead::Stamp {
            size: 10,
            modified_nanos: 0,
        });
    }

    fn read_at(
        &mut self,
        _offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        if let Some(told) = self
            .state
            .entered
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            let _ = told.send(());
        }
        let released = self
            .state
            .released
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        // The drive lets go at half the hang limit, before a test's wait on it gives up,
        // so a read that nobody woke answers and the test reports the answer it got.
        let _waited = self
            .state
            .bell
            .wait_timeout_while(released, A_HANG / 2, |done| return !*done);
        into.fill(1);
        return Ok(into.len());
    }
}

/// A held file over a blocking drive,
/// with the signal a read began.
fn blocking_held() -> (
    monochromatic_file_read_ahead::HeldFile,
    mpsc::Receiver<()>,
    Arc<BlockingState>,
) {
    let state = Arc::new(BlockingState::default());
    let (entered_out, entered) = mpsc::channel();
    *state.entered.lock().unwrap_or_else(PoisonError::into_inner) = Some(entered_out);
    let drive_state = Arc::clone(&state);
    let held = monochromatic_file_read_ahead::HeldFile::start(
        Box::new(move || {
            return Ok(Box::new(BlockingDrive {
                state: drive_state,
            })
                as Box<dyn monochromatic_file_read_ahead::Drive>);
        }),
        0,
        Box::new(|| return Box::new(())),
    );
    return (held, entered, state);
}

/// A folder finder that gives nothing.
fn no_folder() -> Option<std::path::PathBuf> {
    return None;
}

#[test]
fn the_command_table_says_which_wait_each_command_ends() {
    let root = std::path::PathBuf::from("/m");
    let opening = [
        Command::OpenRoot {
            root: root.clone(),
            select: None,
            play: false,
        },
        Command::OpenNamed {
            paths: vec![root.clone()],
            start_playing: false,
            auto_play: false,
            playback_mode: crate::command::PlaybackMode::InOrder,
        },
        Command::OpenNamedWithSavedSettings {
            paths: vec![root.clone()],
            start_playing: false,
        },
        Command::Restore {
            root: root.clone(),
            selected: None,
            position: 0.0,
            playback_mode: crate::command::PlaybackMode::InOrder,
        },
        Command::RestoreWhenThere {
            root: root.clone(),
            position: 0.0,
            playback_mode: crate::command::PlaybackMode::InOrder,
        },
        Command::RestoreDefault {
            find: no_folder,
            playback_mode: crate::command::PlaybackMode::InOrder,
        },
        Command::Next,
        Command::Prev,
        Command::SelectIndex(0),
        Command::PressRow {
            row: 0,
            path: root.clone(),
            activation: crate::row_activation::RowActivation::SelectOnly,
        },
        Command::TogglePlay,
        Command::Pause,
        Command::Quit,
    ];
    for command in &opening {
        assert_eq!(what_a_command_ends(command), CommandEnds::Opening);
    }
    assert_eq!(what_a_command_ends(&Command::Seek(1.0)), CommandEnds::Seek);
    for command in [
        Command::Play,
        Command::SetPlaybackMode(crate::command::PlaybackMode::Repeat),
        Command::SelectPage("page".to_owned()),
        Command::SetPageScope(vec![0]),
        Command::SetVisibleTracks(vec![0]),
        Command::Rescan,
        Command::SourceChanged(monochromatic_debounced_folder_watch::Change::Everything),
        Command::WindowLostFront,
        Command::WindowCameFront,
        Command::RetryKeystoreUnlock,
    ] {
        assert_eq!(what_a_command_ends(&command), CommandEnds::Nothing);
    }
}

#[test]
fn cancelling_an_opening_lets_go_of_the_held_file_and_wakes_its_reader() {
    let (held, entered, state) = blocking_held();
    let wait = DriveWait::new(None);
    let ticket = wait.begin_opening(std::path::Path::new("/m/a.flac"));
    assert!(wait.attach_opening(ticket, &held));
    let reader_held = held.clone();
    let (answer_out, answer) = mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = reader_held.reader();
        let mut into = [0_u8; 1];
        let _ = answer_out.send(reader.read(&mut into));
    });
    entered.recv_timeout(A_HANG).expect("the read began");
    assert!(wait.cancel());
    let outcome = answer.recv_timeout(A_HANG).expect("the reader woke");
    assert!(outcome.is_err(), "the given-up read answers an error");
    assert!(
        state.is_closed(),
        "the read answered because the drive let it go"
    );
    assert!(wait.finish(ticket));
    state.release();
}

#[test]
fn cancelling_a_seek_interrupts_the_reader_and_finish_lets_it_wait_again() {
    let (held, entered, state) = blocking_held();
    let wait = DriveWait::new(None);
    let ticket = wait.begin_seeking(std::path::Path::new("/m/a.flac"));
    assert!(wait.attach_seeking(ticket, &held));
    let reader_held = held.clone();
    let (answer_out, answer) = mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = reader_held.leading_reader_that_can_be_interrupted();
        let mut into = [0_u8; 1];
        let _ = answer_out.send(reader.read(&mut into));
    });
    entered.recv_timeout(A_HANG).expect("the read began");
    assert!(wait.cancel());
    let failure = answer
        .recv_timeout(A_HANG)
        .expect("the reader woke")
        .expect_err("the seek wait ended");
    assert_eq!(failure.kind(), ErrorKind::WouldBlock);
    assert!(
        state.is_closed(),
        "the read answered because the drive let it go"
    );
    assert!(wait.finish(ticket));
    state.release();
    assert_eq!(
        held.reader()
            .read(&mut [0_u8; 1])
            .expect("read after release"),
        1
    );
}

#[test]
fn a_wait_that_lasts_is_told_once_and_a_finished_one_is_not_told() {
    let (told_out, told) = mpsc::channel();
    let (delivery, callback) = callback_and_delivery(Box::new(move |update| {
        let _ = told_out.send(update);
    }));
    callback(Update::Playing(true));
    assert!(matches!(
        told.recv_timeout(A_HANG),
        Ok(Update::Playing(true))
    ));
    let wait = DriveWait::new(Some(delivery));
    let ticket = wait.begin_opening(std::path::Path::new("/m/SlowFolder/Slow Song.flac"));
    let update = told.recv_timeout(A_HANG).expect("the silence is told");
    assert!(matches!(update, Update::DriveNotAnswering { ref name } if name == "SlowFolder"));
    assert!(!wait.finish(ticket));
    let second = wait.begin_opening(std::path::Path::new("/m/Quick.flac"));
    assert!(wait.cancel());
    assert!(wait.finish(second));
    // A short check that nothing comes: a cancelled wait is not told.
    assert!(
        told.recv_timeout(Duration::from_millis(100)).is_err(),
        "a cancelled wait is not told"
    );
}
