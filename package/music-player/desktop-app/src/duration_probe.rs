//! Determine the playback length from the shared header reader.
//! The same paced handle policy applies to duration and peak scans.

use std::{
    fs::File,
    path::Path,
};

#[cfg(test)]
static DURATION_PROBES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Reset the test counter of duration header probes.
#[cfg(test)]
pub(crate) fn reset_duration_probes() {
    DURATION_PROBES.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// Count duration header probes since the last reset.
#[cfg(test)]
pub(crate) fn duration_probes() -> usize {
    return DURATION_PROBES.load(std::sync::atomic::Ordering::Relaxed);
}

/// Read just the container header for the length in seconds;
/// tests count each probe.
pub fn probe_duration_secs(path: &Path) -> Option<f64> {
    #[cfg(test)]
    DURATION_PROBES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    // Counted while open, and not opened from a drive that is being ejected.
    let file = match crate::files_on_the_drive::Counted::<File>::open(path) {
        Ok(file) => file,
        Err(error) => {
            tracing::debug!(path = %path.display(), error = %error, "duration probe could not open the file");
            return None;
        }
    };
    let media = crate::measure::paced_reads::source(file);
    let extension = path.extension().and_then(std::ffi::OsStr::to_str);
    return monochromatic_audio_file_facts::read_facts(media, extension)?.audio_duration_secs();
}

#[cfg(test)]
#[path = "duration_probe_tests.rs"]
mod tests;
