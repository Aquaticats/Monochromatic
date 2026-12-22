//! Unit tests for listing registered accessibility applications.

/// Imports the result channel.
use anyhow::Result;

/// Imports the private bus and the service under test.
use crate::{
    a11y_applications::registered_application_bus_names,
    a11y_service::A11yService,
    private_bus::PrivateBus,
};

/// A freshly started accessibility service has no registered application yet.
#[test]
fn an_empty_registry_lists_no_applications() -> Result<()> {
    let bus = std::sync::Arc::new(PrivateBus::start()?);
    let mut service = A11yService::start(bus)?;
    let names = registered_application_bus_names(&mut service)?;
    assert!(names.is_empty(), "unexpected applications: {names:?}");
    return Ok(());
}
