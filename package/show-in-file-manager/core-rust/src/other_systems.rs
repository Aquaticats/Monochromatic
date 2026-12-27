//! Every other system:
//! no file manager route is known.

/// Imports the borrowed path type.
use std::path::Path;
/// Imports the outcome and failure types.
use crate::{
    Answer,
    ShowError,
};

/// What:
///     `show` reports that no file manager is known for this system.
/// Why:
///     The crate still builds and its call answers something the caller can report.
pub(crate) fn show(
    _path: &Path,
    _activation_token: Option<&str>,
) -> Answer {
    return Err(ShowError::CouldNotStart(
        "no file manager is known for this platform".to_string(),
    ));
}
