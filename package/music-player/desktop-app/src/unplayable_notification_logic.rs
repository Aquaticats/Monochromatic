//! The wording and version history of the desktop's "Cannot play a file" notification.
//! The worker does the file and bus I/O.
//! The window keeps showing every failed row.

/// Map types holding attempted and delivered notice fingerprints.
use std::collections::{
    BTreeMap,
    HashMap,
};
/// Persisted version history of announced failures on Linux.
#[path = "unplayable_notification_history.rs"]
mod history;

/// Imports the path types of the files in a report.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `SUMMARY` is the title of every "cannot be played" notification.
/// Why:
/// a fixed,
/// plain title carries no file name or folder,
/// so nothing private sits in the part that a desktop may show on a lock screen or keep in its history;
/// the body names the file.
pub const SUMMARY: &str = "Cannot play a file";

/// What:
/// `Notice` is what one report becomes:
/// a title and a body.
/// Why:
/// the bus layer sends exactly these two texts and holds no wording of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    /// The fixed title,
    /// `SUMMARY`.
    pub summary: &'static str,
    /// The message:
    /// one file named,
    /// or a count with the first file named.
    pub body: String,
}

/// What:
/// `file_name_text` is the last component of a path as text,
/// or the whole path when it has none.
/// Why:
/// a message names the file,
/// not its long folder path.
pub fn file_name_text(path: &Path) -> String {
    return match path.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => path.display().to_string(),
    };
}

/// What:
/// `unplayable_message` words the report of files that could not be opened for playback.
/// Why:
/// one file is named;
/// several collapse to a count with the first named (D9:
/// a count,
/// not one message per file).
/// An empty report gives an empty message,
/// which the caller does not show.
pub fn unplayable_message(paths: &[PathBuf]) -> String {
    return match paths {
        [] => String::new(),
        [only] => format!("{} can't be played.", file_name_text(only)),
        [first, rest @ ..] => format!(
            "{} files can't be played, including {}.",
            rest.len() + 1,
            file_name_text(first)
        ),
    };
}

/// What:
/// `no_sound_message` words the report of files that opened and have no sound.
/// Why:
/// their second sentence says they have no sound,
/// not that their file is broken.
pub fn no_sound_message(paths: &[PathBuf]) -> String {
    return match paths {
        [] => String::new(),
        [only] => format!(
            "{} can't be played. It has no sound.",
            file_name_text(only)
        ),
        [first, rest @ ..] => format!(
            "{} files can't be played, including {}. They have no sound.",
            rest.len() + 1,
            file_name_text(first)
        ),
    };
}

/// Identify a library entry independently of changes to its contents.
/// Keyed by the OS-keystore peak-cache secret whenever available so offline readers
/// cannot test guessed paths against persisted notice hashes.
fn entry_id(
    path: &Path,
    entry_key: Option<[u8; 32]>,
) -> u64 {
    let path_text = path.to_string_lossy();
    return match entry_key {
        Some(secret) => {
            let material = format!("{}:{path_text}", crate::peakcache::encode_hex(&secret));
            truepeak_core::track_fingerprint(&material, 0, 0)
        }
        None => truepeak_core::track_fingerprint(&path_text, 0, 0),
    };
}

/// The controller owns row marks.
/// This ledger decides only whether a desktop notice is new.
/// A bus error suppresses a retry in this process,
/// but cannot silence the file on a later launch.
#[derive(Debug, Default)]
pub struct Ledger {
    /// Keystore-backed secret used to domain-separate persisted entry IDs (`None` = in-memory only).
    entry_key: Option<[u8; 32]>,
    /// Entries without usable metadata can be deduplicated only inside this process.
    attempted: HashMap<u64, Option<u64>>,
    /// A delivered fingerprint is invalid after a different version or a successful measurement.
    delivered: BTreeMap<u64, u64>,
}

/// A batch is committed only after the notification service has accepted it.
pub(crate) struct Batch {
    /// The notification to deliver to the desktop service.
    pub(crate) notice: Notice,
    /// Opaque file identifiers with the versions this batch announces.
    versions: Vec<(u64, u64)>,
}

/// Methods of the in-memory notification ledger.
impl Ledger {
    /// A fresh in-memory ledger,
    /// also used when no system notification service is available.
    pub fn new() -> Self {
        return Self::default();
    }

    /// Read the previous deliveries on the worker thread,
    /// away from startup and playback.
    pub(crate) fn restore() -> Self {
        let entry_key = history::entry_key();
        let delivered = history::load(entry_key);
        return Self {
            entry_key,
            delivered,
            ..Self::default()
        };
    }

    /// Read the previous deliveries only when a history file exists,
    /// so a recovery before any report can remove its entry without asking the keystore when no list lies there.
    pub(crate) fn restore_if_present() -> Option<Self> {
        if !history::exists() {
            return None;
        }
        return Some(Self::restore());
    }

    /// In-memory notification formatting for callers without a delivery service.
    pub fn admit(
        &mut self,
        paths: &[PathBuf],
    ) -> Option<Notice> {
        let batch = self.prepare(paths)?;
        self.delivered.extend(batch.versions);
        return Some(batch.notice);
    }

    /// In-memory notification formatting for files that have no sound.
    pub fn admit_no_sound(
        &mut self,
        paths: &[PathBuf],
    ) -> Option<Notice> {
        let batch = self.prepare_no_sound(paths)?;
        self.delivered.extend(batch.versions);
        return Some(batch.notice);
    }

    /// A repeated entry in a batch,
    /// a reopened folder or a restarted app must not repeat a warning.
    pub(crate) fn prepare(
        &mut self,
        paths: &[PathBuf],
    ) -> Option<Batch> {
        return self.prepare_with(paths, false);
    }

    /// Prepares the notice of files that have no sound,
    /// with the same once-per-file rule.
    pub(crate) fn prepare_no_sound(
        &mut self,
        paths: &[PathBuf],
    ) -> Option<Batch> {
        return self.prepare_with(paths, true);
    }

    /// Prepares the notice of paths with the chosen wording.
    fn prepare_with(
        &mut self,
        paths: &[PathBuf],
        no_sound: bool,
    ) -> Option<Batch> {
        let mut fresh = Vec::new();
        let mut versions = Vec::new();
        for path in paths {
            let key = entry_id(path, self.entry_key);
            let version = crate::peakcache::fingerprint(path);
            // What: do not remember or announce a file whose look was refused by a leaving drive.
            // Why: that refusal is not a vanished or broken file; a later report asks again.
            if version.is_none() && crate::sweep_gate::SweepGate::shared().is_drive_leaving() {
                continue;
            }
            if self.attempted.insert(key, version) == Some(version) {
                continue;
            }
            if let Some(fingerprint) = version {
                if self.delivered.get(&key) == Some(&fingerprint) {
                    continue;
                }
                versions.push((key, fingerprint));
            }
            fresh.push(path.clone());
        }
        if fresh.is_empty() {
            tracing::debug!(files = paths.len(), "no new unplayable files");
            return None;
        }
        tracing::info!(
            files = fresh.len(),
            "unplayable files are announced as one notification"
        );
        let notice = Notice {
            summary: SUMMARY,
            body: if no_sound {
                no_sound_message(&fresh)
            } else {
                unplayable_message(&fresh)
            },
        };
        return Some(Batch {
            notice,
            versions,
        });
    }

    /// Persist only successfully sent warnings that have a stable file fingerprint.
    pub(crate) fn delivered(
        &mut self,
        batch: Batch,
    ) {
        if batch.versions.is_empty() {
            return;
        }
        self.delivered.extend(batch.versions);
        history::save(&self.delivered, self.entry_key);
    }

    /// A known good measurement allows a subsequent failure to surface even with identical metadata.
    pub(crate) fn recovered(
        &mut self,
        paths: &[PathBuf],
    ) {
        if self.attempted.is_empty() && self.delivered.is_empty() {
            return;
        }
        let before = self.delivered.len();
        for path in paths {
            let key = entry_id(path, self.entry_key);
            self.attempted.remove(&key);
            self.delivered.remove(&key);
        }
        if self.delivered.len() != before {
            history::save(&self.delivered, self.entry_key);
        }
    }
}

/// Unit tests of `unplayable_notification_logic`,
/// in the sidecar file `unplayable_notification_logic_tests.rs`.
/// Role of the module:
/// the pure rules of the "cannot be played" report (D122):
/// what a report of undecodable files becomes,
/// and which files have already been told.
#[cfg(test)]
#[path = "unplayable_notification_logic_tests.rs"]
mod tests;
