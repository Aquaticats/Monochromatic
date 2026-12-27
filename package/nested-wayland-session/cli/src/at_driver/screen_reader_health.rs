//! Checking every helper behind the AT Driver endpoint before answering.
//!
//! A command must fail naming a broken Orca,
//! registry,
//! or accessibility helper rather
//! than report success or silence.

/// The compositor state holding the accessibility service and screen reader.
use crate::state::Compositor;
/// Error context and early failure.
use anyhow::{
    Context,
    Result,
    bail,
};

/// Checks the screen reader,
/// its helpers,
/// and the accessibility service helpers.
///
/// What:
///      `pub(super) fn check_driver_helpers(state) -> Result<()>`.
/// Why:
///      Every command that touches Orca must fail when a part behind it exited,
///  instead of answering success or silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkDriverHelpers(state): void {
///   state.a11y.checkHelpers();
///   const reader = state.screenReader; if (!reader) throw new Error("no screen reader");
///   if (!reader.pollReady()) throw new Error("Orca is not ready");
///   reader.checkHelpers(); if (reader.monitorError()) throw new Error(reader.monitorError());
/// }
/// ```
pub(super) fn check_driver_helpers(state: &mut Compositor) -> Result<()> {
    let Some(accessibility) = state.a11y.as_ref() else {
        bail!("no accessibility service (start with --accessibility or --screen-reader orca)");
    };
    let mut guard = accessibility
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    guard
        .check_helpers()
        .context("checking the accessibility service helpers for the AT Driver")?;
    drop(guard);
    let Some(reader) = state.screen_reader.as_mut() else {
        bail!("no screen reader (start with --screen-reader orca)");
    };
    if !reader.poll_ready()? {
        bail!(
            "Orca screen reader is not ready yet; its accessibility event listeners are not registered"
        );
    }
    reader
        .check_helpers()
        .context("checking Orca and its helpers for the AT Driver")?;
    if let Some(message) = reader.monitor_error() {
        bail!("{message}");
    }
    return Ok(());
}
