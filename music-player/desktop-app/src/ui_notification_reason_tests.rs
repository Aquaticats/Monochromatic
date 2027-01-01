//! The message while the system's question waits,
//! and when the question is put,
//! with a played system.

/// Imports the queue the played system reports into.
use std::sync::mpsc::{
    self,
    Receiver,
};
/// Imports lengths of time and moments.
use std::time::{
    Duration,
    Instant,
};

/// Imports the winit events a press is told apart from.
use i_slint_backend_winit::winit::{
    self,
    dpi::PhysicalPosition,
    event::{
        ButtonSource,
        DeviceId,
        ElementState,
        MouseButton,
        WindowEvent,
    },
};
/// Imports the permission answers.
use monochromatic_desktop_notification::notice::Permission;
/// Imports what the watch needs of a system and the watch.
use music_player::notification_permission::{
    Listener,
    NOTIFICATION_REASON,
    PermissionSystem,
    PermissionWatch,
    SystemSettings,
};
/// Imports the model trait that lists the window's rows.
use slint::{
    ComponentHandle,
    Model,
};

/// Imports the module under test.
use super::*;
/// Imports a window with a library on it.
use crate::ui_test_support::{
    fresh_window_at,
    load_library,
    settle,
};

/// How long a thing done by the watch's thread may take to arrive.
const WAIT: Duration = monochromatic_waiting_in_tests::A_HANG;

/// A system never asked,
/// which reports each question put to it.
struct NeverAsked {
    asked: mpsc::Sender<()>,
}

impl SystemSettings for NeverAsked {
    fn permission(&mut self) -> Permission {
        return Permission::NotAsked;
    }

    fn asked_before(&mut self) -> bool {
        return false;
    }

    fn remember_asked(&mut self) {}

    fn ask_permission(&mut self) -> Permission {
        let _ = self.asked.send(());
        return Permission::Allowed;
    }

    fn open_settings(&mut self) {}
}

fn window() -> AppWindow {
    let (app, _host) = fresh_window_at(900.0, 640.0);
    load_library(&app);
    crate::ui_overlays::wire_messages(&app);
    settle();
    return app;
}

fn watched() -> (PermissionWatch, Receiver<()>) {
    let (sender, asked) = mpsc::channel();
    let watch = PermissionWatch::spawn(
        PermissionSystem::MacOs,
        move || {
            return NeverAsked {
                asked: sender,
            };
        },
        Listener::new(|_| {}, || {}),
    );
    wire(watch.clone());
    return (watch, asked);
}

/// The texts of the rows with the reason's id.
fn shown(app: &AppWindow) -> Vec<String> {
    return app
        .get_feedback_items()
        .iter()
        .filter(|item| return item.id.as_str() == REASON_ID)
        .map(|item| return item.text.to_string())
        .collect();
}

#[test]
fn the_sentence_stands_while_the_question_waits_and_goes_with_the_answer() {
    let app = window();
    assert!(shown(&app).is_empty());
    asking(&app, true);
    assert_eq!(shown(&app), [NOTIFICATION_REASON]);
    asking(&app, false);
    assert!(shown(&app).is_empty());
}

#[test]
fn it_goes_after_a_time_when_nothing_answers() {
    let app = window();
    asking(&app, true);
    expire(&app, Instant::now());
    assert_eq!(shown(&app).len(), 1);
    expire(&app, Instant::now() + SHOWN_AT_MOST);
    assert!(shown(&app).is_empty());
}

#[test]
fn it_goes_with_a_press_and_with_its_close_control() {
    let app = window();
    asking(&app, true);
    take_away(&app);
    assert!(shown(&app).is_empty());
    asking(&app, true);
    app.invoke_feedback_dismiss(REASON_ID.into());
    assert!(shown(&app).is_empty());
}

#[test]
fn a_button_going_down_is_a_press_and_a_release_or_a_redraw_is_none() {
    // The id is only compared, never handed to winit or the system.
    const STAND_IN_DEVICE_ID: i64 = 0;
    let device = DeviceId::from_raw(STAND_IN_DEVICE_ID);
    let button = |state| {
        return WindowEvent::PointerButton {
            device_id: Some(device),
            state,
            position: PhysicalPosition::new(0.0, 0.0),
            primary: true,
            button: ButtonSource::Mouse(MouseButton::Left),
            is_macos_activation_click: false,
        };
    };
    assert!(is_press(&button(ElementState::Pressed)));
    assert!(!is_press(&button(ElementState::Released)));
    assert!(!is_press(&winit::event::WindowEvent::RedrawRequested));
}

#[test]
fn the_first_report_with_work_left_puts_the_question_once() {
    let app = window();
    let (watch, asked) = watched();
    measuring(&app, 0, 0);
    measuring(&app, 5, 5);
    assert!(
        asked.recv_timeout(Duration::from_millis(300)).is_err(),
        "nothing is being measured"
    );
    measuring(&app, 0, 5);
    measuring(&app, 1, 5);
    asked.recv_timeout(WAIT).expect("the question is put");
    watch.shutdown();
    assert!(asked.try_recv().is_err(), "once");
}

#[test]
fn a_question_that_finds_the_window_minimized_waits_for_it() {
    let app = window();
    let (watch, asked) = watched();
    app.window().set_minimized(true);
    measuring(&app, 0, 5);
    window_came(&app);
    assert!(
        asked.recv_timeout(Duration::from_millis(300)).is_err(),
        "no window to say it in"
    );
    app.window().set_minimized(false);
    window_came(&app);
    asked.recv_timeout(WAIT).expect("the question is put");
    watch.shutdown();
}
