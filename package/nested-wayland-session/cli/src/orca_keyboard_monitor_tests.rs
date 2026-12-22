//! Unit tests for the keyboard monitor grab rules and caller authorization.

/// Imports the shared lock owner for the allowed roots.
use std::sync::{
    Arc,
    Mutex,
};

/// Imports the result channel.
use anyhow::Result;

/// Imports the test client helpers and private bus.
use crate::{
    bus_test_client,
    private_bus::PrivateBus,
};

/// Imports the private client state under test.
use super::state::MonitorClient;
/// Imports the public service and protocol items under test.
use super::{
    AllowedOrcaRoots,
    INTERFACE,
    KeyEventData,
    MANAGER_NAME,
    MANAGER_PATH,
    ORCA_NAME,
    OrcaKeyboardMonitor,
};

/// Builds one key event with no unicode character and a keycode that differs per keysym.
fn event(
    released: bool,
    keysym: u32,
    state: u32,
) -> KeyEventData {
    return KeyEventData {
        released,
        state,
        keysym,
        unichar: 0,
        keycode: keysym as u16,
    };
}

/// Watching reports every key without consuming it.
#[test]
fn watching_reports_without_grabbing() {
    let mut client = MonitorClient::default();
    client.watched = true;
    assert_eq!(client.note_key(event(false, 0x61, 0)), (true, false));
    assert_eq!(client.note_key(event(true, 0x61, 0)), (true, false));
}

/// A grabbed modifier consumes itself and every key pressed while it is held.
#[test]
fn a_grabbed_modifier_grabs_itself_and_keys_while_held() {
    let mut client = MonitorClient::default();
    client.set_key_grabs(vec![0xff63], Vec::new());
    assert_eq!(client.note_key(event(false, 0xff63, 0)), (true, true));
    assert_eq!(client.note_key(event(false, 0x66, 0)), (true, true));
    assert_eq!(client.note_key(event(true, 0x66, 0)), (true, true));
    assert_eq!(client.note_key(event(true, 0xff63, 0)), (true, true));
    assert_eq!(client.note_key(event(false, 0x66, 0)), (false, false));
}

/// An exact keystroke pair is grabbed and a different modifier mask is not.
#[test]
fn keystroke_grabs_match_keysym_and_modifiers_exactly() {
    let mut client = MonitorClient::default();
    client.set_key_grabs(Vec::new(), vec![(0x66, 0x0100)]);
    assert_eq!(client.note_key(event(false, 0x66, 0x0100)), (true, true));
    assert_eq!(client.note_key(event(false, 0x66, 0)), (false, false));
    assert_eq!(client.note_key(event(false, 0x67, 0x0100)), (false, false));
}

/// A full keyboard grab consumes every key until `UngrabKeyboard`.
#[test]
fn a_full_keyboard_grab_consumes_every_key_until_released() {
    let mut client = MonitorClient::default();
    client.grabbed = true;
    assert_eq!(client.note_key(event(false, 0x61, 0)), (true, true));
    client.grabbed = false;
    assert_eq!(client.note_key(event(false, 0x61, 0)), (false, false));
}

/// `SetKeyGrabs` replaces the previous modifiers and clears held ones.
#[test]
fn set_key_grabs_replaces_previous_grabs() {
    let mut client = MonitorClient::default();
    client.set_key_grabs(vec![0xff63], Vec::new());
    assert_eq!(client.note_key(event(false, 0xff63, 0)), (true, true));
    client.set_key_grabs(Vec::new(), vec![(0x66, 0)]);
    assert_eq!(client.note_key(event(false, 0x61, 0)), (false, false));
    assert_eq!(client.note_key(event(false, 0x66, 0)), (true, true));
}

/// A release goes where its press went,
///  even when the held modifiers changed in between,
///  so the hosted app never keeps a key stuck down.
#[test]
fn a_release_follows_its_press() {
    let mut client = MonitorClient::default();
    client.set_key_grabs(vec![0xff63], Vec::new());
    assert_eq!(client.note_key(event(false, 0x61, 0)), (false, false));
    assert_eq!(client.note_key(event(false, 0xff63, 0)), (true, true));
    assert_eq!(client.note_key(event(true, 0x61, 0)), (false, false));
    assert_eq!(client.note_key(event(false, 0x66, 0)), (true, true));
    assert_eq!(client.note_key(event(true, 0xff63, 0)), (true, true));
    assert_eq!(client.note_key(event(true, 0x66, 0)), (true, true));
}

/// Connects a client that owns Orca's keyboard monitor name.
fn connect_owning_orca_name(address: &str) -> Result<zbus::Connection> {
    let connection = bus_test_client::connect(address)?;
    let driver = bus_test_client::Proxy::new(
        &connection,
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
    )?;
    let _reply: u32 = driver.call("RequestName", &(ORCA_NAME, 0u32))?;
    return Ok(connection);
}

/// Calls `WatchKeyboard` on the monitor service from `connection`.
fn watch_keyboard(connection: &zbus::Connection) -> zbus::Result<()> {
    let monitor = bus_test_client::Proxy::new(connection, MANAGER_NAME, MANAGER_PATH, INTERFACE)?;
    return monitor.call::<_, _, ()>("WatchKeyboard", &());
}

/// The owner of Orca's name inside the allowed process tree is accepted.
#[test]
fn the_sessions_orca_may_call_the_keyboard_monitor() -> Result<()> {
    let bus = Arc::new(PrivateBus::start()?);
    let roots = Arc::new(Mutex::new(AllowedOrcaRoots::new(std::process::id())));
    roots
        .lock()
        .expect("lock roots")
        .set_roots(vec![std::process::id()]);
    let _monitor = OrcaKeyboardMonitor::start(bus.address(), Arc::clone(&roots))?;
    let client = connect_owning_orca_name(bus.address())?;
    watch_keyboard(&client).expect("the session's Orca must be allowed");
    let set = bus_test_client::Proxy::new(&client, MANAGER_NAME, MANAGER_PATH, INTERFACE)?;
    set.call::<_, _, ()>(
        "SetKeyGrabs",
        &(vec![0xff63_u32], vec![(0x66_u32, 0x0100_u32)]),
    )?;
    return Ok(());
}

/// A caller that does not own Orca's name is denied.
#[test]
fn a_caller_without_orcas_name_is_denied() -> Result<()> {
    let bus = Arc::new(PrivateBus::start()?);
    let roots = Arc::new(Mutex::new(AllowedOrcaRoots::new(std::process::id())));
    roots
        .lock()
        .expect("lock roots")
        .set_roots(vec![std::process::id()]);
    let _monitor = OrcaKeyboardMonitor::start(bus.address(), Arc::clone(&roots))?;
    let outsider = bus_test_client::connect(bus.address())?;
    let error = watch_keyboard(&outsider).expect_err("an outsider must be denied");
    let message = format!("{error}");
    assert!(message.contains("AccessDenied"), "{message}");
    return Ok(());
}

/// A caller owning Orca's name outside the allowed process tree is denied.
#[test]
fn an_orca_name_owner_outside_the_sandbox_is_denied() -> Result<()> {
    let bus = Arc::new(PrivateBus::start()?);
    let roots = Arc::new(Mutex::new(AllowedOrcaRoots::new(std::process::id())));
    roots.lock().expect("lock roots").set_roots(vec![u32::MAX]);
    let _monitor = OrcaKeyboardMonitor::start(bus.address(), Arc::clone(&roots))?;
    let client = connect_owning_orca_name(bus.address())?;
    let error = watch_keyboard(&client).expect_err("another process must be denied");
    let message = format!("{error}");
    assert!(message.contains("AccessDenied"), "{message}");
    return Ok(());
}
