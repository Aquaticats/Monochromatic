//! Tests for the D-Bus call and action listener of `folder_write_notification_wire`.
//! They run against a private bus with a recording notification service;
//! the user's session bus is never used.

use std::sync::{
    Arc,
    Mutex,
};
use std::time::{
    Duration,
    Instant,
};

use super::*;
use crate::folder_write_failure::{
    FolderWriteFailureNotice,
    FolderWriteFailureSituation,
};
use crate::unplayable_notification_bus_support::{
    Behavior,
    Call,
    PrivateBus,
};
use crate::folder_write_notification_logic::notification_content;

fn identity() -> Identity {
    return Identity {
        desktop_entry: "monochromatic.music-player".to_string(),
        app_name: "Music Player".to_string(),
        app_icon: "multimedia-player".to_string(),
    };
}

fn content_for_situation(situation: FolderWriteFailureSituation) -> FolderWriteNotificationContent {
    let notice = FolderWriteFailureNotice {
        text: situation.text("Permission denied"),
        situation,
    };
    return notification_content(&notice);
}

fn full_drive_content() -> FolderWriteNotificationContent {
    return content_for_situation(FolderWriteFailureSituation::FullDrive);
}

fn shared_folder_content() -> FolderWriteNotificationContent {
    return content_for_situation(FolderWriteFailureSituation::SharedFolder);
}

#[test]
fn capabilities_are_the_servers_own_list() {
    let bus = PrivateBus::start("folder_wire_caps");
    let (_service, _calls) = bus.serve_notifications_with_capabilities(
        Behavior::default(),
        &["actions", "body"],
    );
    let client = bus
        .connect(Duration::from_secs(3))
        .expect("the client connects");
    let listed = capabilities(&client).expect("the recording service answers");
    assert_eq!(listed, vec!["actions".to_string(), "body".to_string()]);
}

#[test]
fn post_offers_learn_more_when_actions_are_supported() {
    let bus = PrivateBus::start("folder_wire_actions");
    let (service, calls) = bus.serve_notifications_with_capabilities(
        Behavior::default(),
        &["actions"],
    );
    let client = bus
        .connect(Duration::from_secs(3))
        .expect("the client connects");
    let owner = owner_of_notification_service(&client).expect("the owner is known");
    assert_eq!(
        owner,
        service
            .unique_name()
            .expect("the service has a unique name")
            .to_string()
    );
    let content = full_drive_content();
    let id = post(&client, &identity(), &content, true).expect("the service answers");
    assert_eq!(id, 1);
    let seen = calls.lock().expect("the calls lock is not poisoned").clone();
    assert_eq!(
        seen,
        vec![Call {
            app_name: "Music Player".to_string(),
            replaces_id: 0,
            app_icon: "multimedia-player".to_string(),
            summary: "This drive is full.".to_string(),
            body: "New track levels and your place stay in this app until there is room.".to_string(),
            actions: vec!["learn-more".to_string(), "Learn more".to_string()],
            hint_names: vec!["desktop-entry".to_string(), "urgency".to_string()],
            urgency: Some(1),
            desktop_entry: Some("monochromatic.music-player".to_string()),
            expire_timeout: -1,
        }]
    );
}

#[test]
fn post_sends_the_text_alone_without_the_actions_capability() {
    let bus = PrivateBus::start("folder_wire_no_actions");
    let (_service, calls) = bus.serve_notifications_with_capabilities(
        Behavior::default(),
        &["body"],
    );
    let client = bus
        .connect(Duration::from_secs(3))
        .expect("the client connects");
    let listed = capabilities(&client).expect("the recording service answers");
    assert!(!crate::folder_write_notification_logic::supports_actions(&listed));
    post(&client, &identity(), &shared_folder_content(), false).expect("the service answers");
    let seen = calls.lock().expect("the calls lock is not poisoned").clone();
    assert!(seen[0].actions.is_empty(), "no action is offered: {seen:?}");
    assert_eq!(
        seen[0].summary,
        "This shared folder is read-only for you."
    );
    assert_eq!(seen[0].urgency, Some(0));
    assert!(
        seen[0]
            .hint_names
            .iter()
            .any(|name| return name == "suppress-sound")
    );
}

#[test]
fn the_learn_more_action_opens_the_help_page_only_for_our_notification() {
    let bus = PrivateBus::start("folder_wire_action");
    let (service, _calls) = bus.serve_notifications_with_capabilities(
        Behavior::default(),
        &["actions"],
    );
    let client = bus
        .connect(Duration::from_secs(3))
        .expect("the client connects");
    let stream = subscribe_signals(&client).expect("the subscription is made before the post");
    let owner = owner_of_notification_service(&client).expect("the owner is known");
    let id = post(&client, &identity(), &shared_folder_content(), true).expect("the service answers");
    let opened: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&opened);
    let handle = spawn_action_listener(
        stream,
        owner,
        id,
        "https://example.invalid/help".to_string(),
        Arc::new(move |url: &str| {
            recorded
                .lock()
                .expect("the recorded urls lock is not poisoned")
                .push(url.to_string());
        }),
    )
    .expect("the listener starts");
    crate::dbus_step_bound::step(service.emit_signal(
        None::<&str>,
        NOTIFICATIONS_PATH,
        NOTIFICATIONS_INTERFACE,
        "ActionInvoked",
        &(id + 1, ACTION_LEARN_MORE),
    ))
    .expect("a control action for another id is sent");
    crate::dbus_step_bound::step(service.emit_signal(
        None::<&str>,
        NOTIFICATIONS_PATH,
        NOTIFICATIONS_INTERFACE,
        "ActionInvoked",
        &(id, "something-else"),
    ))
    .expect("a control action with another key is sent");
    std::thread::sleep(Duration::from_millis(150));
    assert!(
        !handle.is_finished(),
        "control signals leave the listener running for our notification"
    );
    assert!(
        opened.lock().expect("the recorded urls lock is not poisoned").is_empty(),
        "signals for another notification or action open nothing"
    );
    crate::dbus_step_bound::step(service.emit_signal(
        None::<&str>,
        NOTIFICATIONS_PATH,
        NOTIFICATIONS_INTERFACE,
        "ActionInvoked",
        &(id, ACTION_LEARN_MORE),
    ))
    .expect("the action is sent");
    handle.join().expect("the listener ends after the action");
    assert_eq!(
        opened.lock().expect("the recorded urls lock is not poisoned").clone(),
        vec!["https://example.invalid/help".to_string()]
    );
}

#[test]
fn the_action_listener_ends_when_the_notification_closes() {
    let bus = PrivateBus::start("folder_wire_close");
    let (service, _calls) = bus.serve_notifications_with_capabilities(
        Behavior::default(),
        &["actions"],
    );
    let client = bus
        .connect(Duration::from_secs(3))
        .expect("the client connects");
    let stream = subscribe_signals(&client).expect("the subscription is made");
    let owner = owner_of_notification_service(&client).expect("the owner is known");
    let id = post(&client, &identity(), &shared_folder_content(), true).expect("the service answers");
    let handle = spawn_action_listener(
        stream,
        owner,
        id,
        "https://example.invalid/help".to_string(),
        Arc::new(|_url: &str| {}),
    )
    .expect("the listener starts");
    crate::dbus_step_bound::step(service.emit_signal(
        None::<&str>,
        NOTIFICATIONS_PATH,
        NOTIFICATIONS_INTERFACE,
        "NotificationClosed",
        &(id, 2_u32),
    ))
    .expect("the close signal is sent");
    let deadline = Instant::now() + Duration::from_secs(3);
    while !handle.is_finished() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        handle.is_finished(),
        "the listener thread must not wait forever after the notification closed"
    );
    handle.join().expect("the listener ends cleanly");
}
