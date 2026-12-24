//! Requests that send watcher changes,
//! measured batches,
//! carry-over asks and questions to the worker.

/// Import the request shapes and service names.
use super::*;

/// Methods of the desktop library handle for change and measurement batches.
impl MusicFolderLibrary {
    /// Apply watcher-reported files added,
    /// changed and removed to the facts.
    pub fn apply_changes(
        &self,
        changed: Vec<ObservedFile>,
        removed: Vec<Vec<u8>>,
        day: u32,
    ) -> io::Result<()> {
        return self.send(Request::Changes {
            changed,
            removed,
            day,
        });
    }

    /// Record many measured levels on the worker without a write.
    pub fn record_measurements(
        &self,
        files: Vec<(ObservedFile, Decision)>,
    ) -> io::Result<()> {
        return self.send(Request::RecordMeasurements {
            files,
        });
    }

    /// Ask the worker for the current launch list;
    /// the answer arrives as an event.
    pub fn launch_list(&self) -> io::Result<()> {
        return self.send(Request::LaunchList);
    }

    /// Ask the worker for the current levels;
    /// the answer arrives as an event.
    pub fn levels(&self) -> io::Result<()> {
        return self.send(Request::Levels);
    }

    /// Ask the worker for this device's last listening state;
    /// the answer arrives as an event.
    pub fn last_listening_state(&self) -> io::Result<()> {
        return self.send(Request::LastListening);
    }

    /// Ask the worker for the writer number;
    /// the answer arrives as an event.
    pub fn writer_number(&self) -> io::Result<()> {
        return self.send(Request::WriterNumber);
    }
}
