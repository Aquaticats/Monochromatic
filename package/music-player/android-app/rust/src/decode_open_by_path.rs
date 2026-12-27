//! Opens a track by path or media source.

/// Import the decode helpers and types.
use super::*;

/// Opens a file by path,
/// builds a hint from its extension,
/// and hands it to the shared probe.
pub fn open(path: &Path) -> Result<Box<dyn Source>, PlayerError> {
    let file = File::open(path)?;
    let held = crate::read_ahead_held_file::joined_for_file(&file);
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(std::ffi::OsStr::to_str) {
        hint.with_extension(ext);
    }
    return open_media_source_with_held(Box::new(file), hint, held);
}

/// Opens a media source with a hint and no held file.
pub fn open_media_source(
    source: Box<dyn MediaSource>,
    hint: Hint,
) -> Result<Box<dyn Source>, PlayerError> {
    return open_media_source_with_held(source, hint, None);
}
