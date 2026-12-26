//! Sending one request from the desktop library handle to its worker thread.

/// Import the parent module's request types,
/// handle and re-exported value types.
use super::*;

/// Sending requests to the worker.
impl MusicFolderLibrary {
    /// Apply one folder look on the worker without takeover or flush.
    pub fn apply_look(
        &self,
        look: FolderLook,
        day: u32,
    ) -> io::Result<()> {
        return self.send(Request::ApplyLook {
            look,
            day,
        });
    }

    /// Apply the look after a start,
    /// take over changed other files and flush once.
    pub fn look(
        &self,
        look: FolderLook,
        day: u32,
    ) -> io::Result<()> {
        return self.look_leaving(look, Vec::new(), day);
    }

    /// As `look`,
    /// where the files at or below `unread` (relative to the opened folder) could not be read,
    /// so none of them counts as gone.
    pub fn look_leaving(
        &self,
        look: FolderLook,
        unread: Vec<Vec<u8>>,
        day: u32,
    ) -> io::Result<()> {
        return self.send(Request::Look {
            look,
            unread,
            day,
        });
    }

    /// Record one measured level on the worker.
    pub fn record_measurement(
        &self,
        file: ObservedFile,
        decision: Decision,
        content_id: Option<u128>,
    ) -> io::Result<()> {
        return self.send(Request::RecordMeasurement {
            file,
            decision,
            content_id,
        });
    }

    /// Read other devices' changed facts files on the worker.
    pub fn take_over(
        &self,
        present: Vec<ObservedFile>,
    ) -> io::Result<()> {
        return self.send(Request::TakeOver {
            present,
        });
    }

    /// Write every held fact change on the worker.
    pub fn flush_facts(&self) -> io::Result<()> {
        return self.send(Request::FlushFacts);
    }

    /// Write one last track and position on the worker.
    pub fn write_listening_state(
        &self,
        state: ListeningState,
    ) -> io::Result<()> {
        return self.send(Request::WriteListening {
            state,
        });
    }
}
