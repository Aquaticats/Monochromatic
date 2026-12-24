//! Stub.
use std::path::Path;

pub(crate) fn listed_in(_journal: &Path) -> Result<Vec<std::path::PathBuf>, String> {
    return Ok(Vec::new());
}

pub(crate) fn remove_what_was_listed(
    _journal: &Path,
    _listed: &[std::path::PathBuf],
    _still_unused: &dyn Fn() -> bool,
) -> Result<bool, String> {
    return Ok(true);
}
