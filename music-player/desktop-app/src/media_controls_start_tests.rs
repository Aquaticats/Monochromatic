//! Tests of the controls that wait for the window's handle:
//! a list stands in for the controls,
//! and the test says when there is a handle.
//! Declared from `src/media_controls_start.rs`.

use std::cell::{
    Cell,
    RefCell,
};
use std::rc::Rc;
use std::time::Duration;

use monochromatic_media_controls::NowPlaying;

use super::ControlsFromTheFirstWindowHandle;
use crate::media_controls_feed::Publisher;

/// What happened to the stand-in,
/// oldest first.
#[derive(Clone, Debug, PartialEq)]
enum Happened {
    /// Controls were made for this handle.
    Made(u64),
    /// This was published to them.
    Published(Option<NowPlaying>),
}

type Log = Rc<RefCell<Vec<Happened>>>;

struct StandIn(Log);

impl Publisher for StandIn {
    fn publish(
        &self,
        now_playing: Option<NowPlaying>,
    ) -> bool {
        self.0.borrow_mut().push(Happened::Published(now_playing));
        return true;
    }
}

/// A handle that is not there yet,
/// shared with the test.
type Handle = Rc<Cell<Option<u64>>>;

const HANDLE: u64 = 7;

fn waiting() -> (ControlsFromTheFirstWindowHandle, Handle, Log) {
    let handle: Handle = Rc::default();
    let log: Log = Rc::default();
    let asked = Rc::clone(&handle);
    let told = Rc::clone(&log);
    let controls = ControlsFromTheFirstWindowHandle::new(
        Box::new(move || return asked.get()),
        Box::new(move |made_for| {
            told.borrow_mut().push(Happened::Made(made_for));
            return Box::new(StandIn(Rc::clone(&told)));
        }),
    );
    return (controls, handle, log);
}

fn a_paused_track() -> NowPlaying {
    return NowPlaying {
        track_number: 1,
        title: "Song".to_owned(),
        artist_line: "Album".to_owned(),
        duration: Some(Duration::from_secs(200)),
        position: Duration::ZERO,
        playing: false,
    };
}

#[test]
fn a_publication_without_a_handle_is_not_taken_and_makes_nothing() {
    let (controls, _handle, log) = waiting();
    assert!(!controls.publish(Some(a_paused_track())));
    assert_eq!(*log.borrow(), Vec::new());
}

#[test]
fn the_first_publication_with_a_handle_makes_the_controls_once() {
    let (controls, handle, log) = waiting();
    handle.set(Some(HANDLE));
    assert!(controls.publish(Some(a_paused_track())));
    assert!(controls.publish(None));
    assert!(controls.publish(Some(a_paused_track())));
    assert_eq!(
        *log.borrow(),
        vec![
            Happened::Made(HANDLE),
            Happened::Published(Some(a_paused_track())),
            Happened::Published(None),
            Happened::Published(Some(a_paused_track())),
        ]
    );
}

#[test]
fn nothing_to_show_makes_no_controls() {
    let (controls, handle, log) = waiting();
    handle.set(Some(HANDLE));
    assert!(controls.publish(None));
    assert_eq!(*log.borrow(), Vec::new());
}
