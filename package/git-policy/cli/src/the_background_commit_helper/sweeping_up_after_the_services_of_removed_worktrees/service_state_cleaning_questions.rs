//! Stub.
use std::path::Path;

pub(crate) enum Expected<'a> {
    Missing(&'a Path),
}

pub(crate) struct Owner<'a> {
    pub(crate) runtime_dir: &'a Path,
    pub(crate) instance: &'a str,
    pub(crate) expected: Expected<'a>,
}

pub(crate) fn is_still_unused(_owner: &Owner<'_>) -> bool {
    return true;
}
