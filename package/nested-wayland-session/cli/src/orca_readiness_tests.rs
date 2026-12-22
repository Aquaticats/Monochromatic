//! Unit tests for the Orca readiness monitor.

/// Imports the duration and service owner types the tests need.
use std::{
    sync::Arc,
    time::Duration,
};

/// Imports the result channel.
use anyhow::Result;

/// Imports the monitor under test and the private accessibility service.
use crate::{
    a11y_service::A11yService,
    bus_test_client,
    orca_readiness::OrcaReadinessMonitor,
    private_bus::PrivateBus,
};

/// The registry interface the monitor watches.
const REGISTRY_INTERFACE: &str = "org.a11y.atspi.Registry";

/// The registry path the listener methods live on.
const REGISTRY_PATH: &str = "/org/a11y/atspi/registry";

/// Starts a private accessibility service for one test.
fn start_accessibility() -> Result<(Arc<PrivateBus>, A11yService)> {
    let bus = Arc::new(PrivateBus::start()?);
    let service = A11yService::start(Arc::clone(&bus))?;
    return Ok((bus, service));
}

/// RegisterEvent followed by GetRegisteredEvents from one connection marks it ready.
#[test]
fn register_event_then_get_registered_events_reports_the_sender() -> Result<()> {
    let (_bus, service) = start_accessibility()?;
    let monitor = OrcaReadinessMonitor::start(service.accessibility_address())?;
    let client = bus_test_client::connect(service.accessibility_address())?;
    let registry = bus_test_client::Proxy::new(
        &client,
        "org.a11y.atspi.Registry",
        REGISTRY_PATH,
        REGISTRY_INTERFACE,
    )?;
    registry.call_noreply(
        "RegisterEvent",
        &("object:state-changed:focused", Vec::<String>::new(), ""),
    )?;
    registry.call_noreply("GetRegisteredEvents", &())?;
    let sender = monitor.wait_ready(Duration::from_secs(5))?;
    assert!(sender.starts_with(':'), "unexpected sender name: {sender}");
    assert!(monitor.ready_sender().is_some());
    assert!(monitor.error().is_none());
    return Ok(());
}

/// A monitor with no registration call fails at its bound with a message naming Orca.
#[test]
fn waiting_for_registration_times_out_with_orca_named() -> Result<()> {
    let (_bus, service) = start_accessibility()?;
    let monitor = OrcaReadinessMonitor::start(service.accessibility_address())?;
    let error = monitor
        .wait_ready(Duration::from_millis(150))
        .expect_err("registration must time out");
    let message = format!("{error:#}");
    assert!(message.contains("Orca"), "{message}");
    assert!(message.contains("event listeners"), "{message}");
    return Ok(());
}
