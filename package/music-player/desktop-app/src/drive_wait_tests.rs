//! Tests of `drive_wait.rs`.

use super::*;
use crate::command::{
    Command,
    Update,
};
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
use std::time::{
    Duration,
    Instant,
};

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
        let _waited =
            self.state
                .bell
                .wait_timeout_while(released, Duration::from_secs(10), |done| return !*done);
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

#[test]
fn only_commands_that_change_what_is_heard_or_quit_end_a_wait() {
    for command in [
        Command::Pause,
        Command::Play,
        Command::TogglePlay,
        Command::Next,
        Command::Prev,
        Command::Quit,
        Command::Seek(1.0),
        Command::OpenRoot {
            root: std::path::PathBuf::from("/m"),
            select: None,
            play: false,
        },
    ] {
        assert!(
            command.ends_a_waiting_open(),
            "a command that changes what is heard ends a wait"
        );
    }
    for command in [
        Command::SetPlaybackMode(crate::command::PlaybackMode::Repeat),
        Command::Rescan,
        Command::WindowLostFront,
        Command::RetryKeystoreUnlock,
    ] {
        assert!(
            !command.ends_a_waiting_open(),
            "a command that waits its turn does not end one"
        );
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
    entered
        .recv_timeout(Duration::from_secs(5))
        .expect("the read began");
    let began = Instant::now();
    assert!(wait.cancel());
    let outcome = answer
        .recv_timeout(Duration::from_secs(2))
        .expect("the reader woke");
    assert!(outcome.is_err(), "the given-up read answers an error");
    assert!(began.elapsed() < Duration::from_secs(1));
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
    entered
        .recv_timeout(Duration::from_secs(5))
        .expect("the read began");
    assert!(wait.cancel());
    let failure = answer
        .recv_timeout(Duration::from_secs(2))
        .expect("the reader woke")
        .expect_err("the seek wait ended");
    assert_eq!(failure.kind(), ErrorKind::Interrupted);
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
        told.recv_timeout(Duration::from_secs(2)),
        Ok(Update::Playing(true))
    ));
    let wait = DriveWait::new(Some(delivery));
    let ticket = wait.begin_opening(std::path::Path::new("/m/SlowFolder/Slow Song.flac"));
    let update = told
        .recv_timeout(crate::waiting_for_a_folder::SILENCE_WORTH_TELLING + Duration::from_secs(2))
        .expect("the silence is told");
    assert!(matches!(update, Update::DriveNotAnswering { ref name } if name == "SlowFolder"));
    assert!(!wait.finish(ticket));
    let second = wait.begin_opening(std::path::Path::new("/m/Quick.flac"));
    assert!(wait.cancel());
    assert!(!wait.finish(second));
    assert!(
        told.recv_timeout(Duration::from_millis(100)).is_err(),
        "a cancelled wait is not told"
    );
}
