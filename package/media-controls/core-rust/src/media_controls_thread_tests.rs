//! The thread against a stand-in for `playwire`:
//! it records what it is asked and does what the test says.
//! The stand-in is no capture of `playwire`;
//! the tests on a private bus say what `playwire` really does.

use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;
use std::time::Duration;
use std::time::Instant;

use playwire::Event;
use playwire::PlaybackState;
use playwire::PlayerConfig;

use super::Controls;
use super::MediaControlsThread;
use super::Presses;
use crate::what_the_app_says_and_hears::Identity;
use crate::what_the_app_says_and_hears::NowPlaying;
use crate::what_the_app_says_and_hears::Request;

/// How long a test waits for the thread before it fails.
const PATIENCE: Duration = Duration::from_secs(10);

/// What the stand-in saw.
enum Saw {
    Opened(PlayerConfig, Presses),
    Told(PlaybackState),
    Dropped,
}

/// The stand-in's controls.
struct StandIn {
    saw: Sender<Saw>,
    /// How many tellings are refused before they succeed.
    refusals: u32,
    /// Each telling waits for one message here,
    /// when the test gave a gate.
    gate: Option<Receiver<()>>,
}

impl Controls for StandIn {
    fn set_state(
        &mut self,
        state: &PlaybackState,
    ) -> playwire::Result<()> {
        if let Some(gate) = &self.gate {
            gate.recv_timeout(PATIENCE)
                .expect("the test opens the gate");
        }
        self.saw
            .send(Saw::Told(state.clone()))
            .expect("the test listens");
        if self.refusals > 0 {
            self.refusals -= 1;
            return Err(playwire::Error::Publish(
                "refused by the stand-in".to_string(),
            ));
        }
        return Ok(());
    }
}

impl Drop for StandIn {
    fn drop(&mut self) {
        // The test may be over.
        let _ = self.saw.send(Saw::Dropped);
    }
}

struct Stand {
    thread: MediaControlsThread,
    saw: Receiver<Saw>,
    requests: Receiver<Request>,
    attempts: Receiver<()>,
}

/// Starts a thread on a stand-in whose first `failed_starts` starts fail.
fn stand(
    mut failed_starts: u32,
    refusals: u32,
    mut gate: Option<Receiver<()>>,
) -> Stand {
    let (saw_sender, saw) = mpsc::channel::<Saw>();
    let (request_sender, requests) = mpsc::channel::<Request>();
    let (attempt_sender, attempts) = mpsc::channel::<()>();
    let identity = Identity {
        app_name: "Name".to_string(),
        app_id: "a.b".to_string(),
        desktop_entry: "a.b".to_string(),
        windows_app_user_model_id: "A.B".to_string(),
        windows_window_handle: None,
    };
    let thread = MediaControlsThread::spawn_with(
        identity,
        move |request| {
            return request_sender.send(request).expect("the test listens");
        },
        move |config, presses| {
            attempt_sender.send(()).expect("the test listens");
            if failed_starts > 0 {
                failed_starts -= 1;
                return Err(playwire::Error::Unavailable(
                    "none in the stand-in".to_string(),
                ));
            }
            saw_sender
                .send(Saw::Opened(config, presses))
                .expect("the test listens");
            let controls: Box<dyn Controls> = Box::new(StandIn {
                saw: saw_sender.clone(),
                refusals,
                gate: gate.take(),
            });
            return Ok(controls);
        },
        None,
    );
    return Stand {
        thread,
        saw,
        requests,
        attempts,
    };
}

fn track(title: &str) -> NowPlaying {
    return NowPlaying {
        track_number: 1,
        title: title.to_string(),
        artist_line: String::new(),
        duration: Some(Duration::from_secs(200)),
        position: Duration::from_secs(50),
        playing: false,
    };
}

impl Stand {
    fn next(&self) -> Saw {
        return self
            .saw
            .recv_timeout(PATIENCE)
            .expect("the thread does something");
    }

    fn opened(&self) -> (PlayerConfig, Presses) {
        let Saw::Opened(config, presses) = self.next() else {
            panic!("the controls were not started here");
        };
        return (config, presses);
    }

    fn told_title(&self) -> String {
        let Saw::Told(state) = self.next() else {
            panic!("nothing was told here");
        };
        return state.track.expect("a telling has a track").title;
    }

    fn dropped(&self) {
        assert!(
            matches!(self.next(), Saw::Dropped),
            "the controls were not dropped here"
        );
    }
}

#[test]
fn publishing_returns_at_once_while_the_system_blocks() {
    let (open_gate, gate) = mpsc::channel::<()>();
    let stand = stand(0, 0, Some(gate));
    let (done_sender, done) = mpsc::channel::<()>();
    let publisher = std::thread::spawn(move || {
        stand.thread.publish(Some(track("one")));
        stand.thread.publish(Some(track("two")));
        stand.thread.publish(None);
        done_sender.send(()).expect("the test listens");
        return stand;
    });
    // The gate is shut: a publish that waited for the system would not get here before the gate gives up.
    done.recv_timeout(PATIENCE / 2)
        .expect("publish returned while the system blocked");
    open_gate.send(()).expect("the stand-in waits");
    open_gate.send(()).expect("the stand-in waits");
    let held = publisher.join().expect("the publisher ended");
    let _ = held.opened();
    assert_eq!(held.told_title(), "one");
    assert_eq!(held.told_title(), "two");
}

#[test]
fn nothing_starts_before_the_first_publication_and_one_start_serves_the_rest() {
    let stand = stand(0, 0, None);
    stand.thread.publish(None);
    stand.thread.publish(Some(track("one")));
    stand.thread.publish(Some(track("one")));
    stand.thread.publish(Some(track("two")));
    let (config, _presses) = stand.opened();
    assert!(
        config
            .bus_name
            .starts_with(&format!("a.b.instance{}_", std::process::id()))
    );
    assert_eq!(stand.told_title(), "one");
    // The repeat of "one" was not told, and no second start stands in between.
    assert_eq!(stand.told_title(), "two");
}

#[test]
fn nothing_playing_takes_the_controls_down_and_the_next_track_brings_them_back() {
    let stand = stand(0, 0, None);
    stand.thread.publish(Some(track("one")));
    let _ = stand.opened();
    let _ = stand.told_title();
    stand.thread.publish(None);
    stand.dropped();
    stand.thread.publish(Some(track("one")));
    let _ = stand.opened();
    assert_eq!(stand.told_title(), "one");
}

#[test]
fn a_failed_start_is_tried_again_only_after_nothing_played() {
    let stand = stand(1, 0, None);
    stand.thread.publish(Some(track("one")));
    stand.thread.publish(Some(track("two")));
    stand.thread.publish(None);
    stand.thread.publish(Some(track("three")));
    let _ = stand.opened();
    assert_eq!(stand.told_title(), "three");
    // The failed one and the one that worked.
    assert_eq!(stand.attempts.try_iter().count(), 2);
}

#[test]
fn a_refused_publication_is_told_again() {
    let stand = stand(0, 2, None);
    stand.thread.publish(Some(track("one")));
    stand.thread.publish(Some(track("one")));
    stand.thread.publish(Some(track("one")));
    stand.thread.publish(Some(track("one")));
    stand.thread.publish(Some(track("two")));
    let _ = stand.opened();
    for _ in 0..3 {
        assert_eq!(stand.told_title(), "one");
    }
    assert_eq!(stand.told_title(), "two");
}

#[test]
fn a_press_reaches_the_app_and_none_does_after_a_take_down() {
    let stand = stand(0, 0, None);
    stand.thread.publish_at(Instant::now(), Some(track("one")));
    let (_config, presses) = stand.opened();
    let _ = stand.told_title();
    presses.press(Event::SetShuffle(true));
    presses.press(Event::SeekBy(1.0));
    assert_eq!(
        stand.requests.recv_timeout(PATIENCE),
        Ok(Request::SeekTo(
            track("one").position + Duration::from_secs(1)
        ))
    );
    stand.thread.publish(None);
    stand.dropped();
    presses.press(Event::Next);
    stand.thread.publish(Some(track("two")));
    let (_again, on_new_press) = stand.opened();
    let _ = stand.told_title();
    on_new_press.press(Event::Play);
    assert_eq!(stand.requests.recv_timeout(PATIENCE), Ok(Request::Play));
}

#[test]
fn dropping_the_handle_drops_the_controls() {
    // The other receivers stay alive, or the stand-in would have nobody to tell.
    let Stand {
        thread,
        saw,
        requests: _requests,
        attempts: _attempts,
    } = stand(0, 0, None);
    thread.publish(Some(track("one")));
    drop(thread);
    let mut dropped = false;
    while let Ok(event) = saw.recv_timeout(PATIENCE) {
        if matches!(event, Saw::Dropped) {
            dropped = true;
            break;
        }
    }
    assert!(dropped);
}
