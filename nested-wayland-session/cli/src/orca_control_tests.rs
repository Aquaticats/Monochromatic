//! Unit tests for the Orca D-Bus command client's failure reporting.

/// Imports the result channel.
use anyhow::Result;

/// Imports the private bus and client under test.
use crate::{
    orca_control::OrcaControl,
    private_bus::PrivateBus,
    protocol::OrcaCommand,
};

/// A command with no Orca service on the private bus is an error naming the call.
#[test]
fn a_missing_orca_service_is_an_error_naming_the_call() -> Result<()> {
    let bus = PrivateBus::start()?;
    let control = OrcaControl::connect(bus.address())?;
    let error = control
        .call(&OrcaCommand::Speak {
            message: "hello".to_string(),
        })
        .expect_err("a missing Orca service must fail");
    let message = format!("{error:#}");
    assert!(message.contains("SpeakMessage"), "{message}");
    return Ok(());
}
