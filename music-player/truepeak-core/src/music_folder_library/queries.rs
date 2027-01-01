//! Read-only queries over the open library.

/// What:
/// imports `super::*` so queries can reach the shared types and helpers it names.
use super::*;
/// What:
/// imports `crate::appended_records::ListeningState` so queries can reach the shared types and helpers it names.
use crate::appended_records::ListeningState;
/// What:
/// imports `` so queries can reach the shared types and helpers it names.
use crate::facts_of_a_library::{
    LaunchEntry,
    Level,
};

/// What:
/// the methods of `impl MusicFolderLibrary` used while queries runs.
impl MusicFolderLibrary {
    /// What:
    /// `pub fn writer_number(&self) -> u64` returns the number this running copy writes with.
    /// Why:
    /// a second running copy holds a different number and the caller may show or log it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// writerNumber(): bigint { return this.app.writerNumber(); }
    /// ```
    pub fn writer_number(&self) -> u64 {
        return self.app.writer_number();
    }

    /// What:
    /// `pub fn launch_list(&self) -> Vec<LaunchEntry>` gives the list a launch shows from memory.
    /// Why:
    /// the controller reads rows and levels after looks and measurements without a file read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// launchList(): LaunchEntry[] { return this.facts.launchList(); }
    /// ```
    pub fn launch_list(&self) -> Vec<LaunchEntry> {
        return self.facts.launch_list();
    }

    /// What:
    /// `pub fn launch_entry(&self, path: &[u8]) -> Option<LaunchEntry>` gives the row of one track.
    /// `&[u8]` borrows the path bytes and `Option` is nothing for a track that is gone.
    /// Why:
    /// an answer about a few changed tracks reads their rows and not the whole list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// launchEntry(path: Uint8Array): LaunchEntry | undefined { return this.facts.launchEntry(path); }
    /// ```
    pub fn launch_entry(
        &self,
        path: &[u8],
    ) -> Option<LaunchEntry> {
        return self.facts.launch_entry(path);
    }

    /// What:
    /// `pub fn levels(&self) -> Vec<(Vec<u8>, Level)>` gives each live path that carries a usable level.
    /// Why:
    /// playback looks up saved gains without decoding and without touching the folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// levels(): [Uint8Array, Level][] { ... }
    /// ```
    pub fn levels(&self) -> Vec<(Vec<u8>, Level)> {
        return self
            .facts
            .launch_list()
            .iter()
            .filter_map(|entry| {
                let level = entry.level?;
                return Some((entry.path.clone(), level));
            })
            .collect();
    }

    /// What:
    /// `pub fn last_listening_state(&self) -> Option<&ListeningState>` lends the last own place.
    /// Why:
    /// a launch restores only this device's last track and position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lastListeningState(): ListeningState | undefined { return this.lastState; }
    /// ```
    pub fn last_listening_state(&self) -> Option<&ListeningState> {
        return self.last_state.as_ref();
    }

    /// What:
    /// `pub fn damaged_start(&self) -> bool` says whether the own facts file's start was damaged.
    /// Why:
    /// the app then takes back other devices' files and the private cache as the design says.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// damagedStart(): boolean { return this.damagedStart; }
    /// ```
    pub fn damaged_start(&self) -> bool {
        return self.damaged_start;
    }

    /// What:
    /// `pub fn newer_format(&self) -> bool` says whether an own facts file had a newer format version.
    /// Why:
    /// the app reports that it left a newer file alone and wrote its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// newerFormat(): boolean { return this.newerFormat; }
    /// ```
    pub fn newer_format(&self) -> bool {
        return self.newer_format;
    }

    /// What:
    /// `pub fn recorded_file(&self, path: &[u8]) -> Option<ObservedFile>` gives the size and time held for one path.
    /// Why:
    /// Android's measurer may know a time only to the second,
    /// while the last look saw it in milliseconds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordedFile(path) { return this.facts.recordedFile(path); }
    /// ```
    pub fn recorded_file(
        &self,
        path: &[u8],
    ) -> Option<crate::facts_of_a_library::ObservedFile> {
        return self.facts.recorded_file(path);
    }

    /// What:
    /// `pub fn pending_fact_count(&self) -> usize` counts held facts not yet written.
    /// Why:
    /// the app can tell whether a flush will do anything and test asserts what is kept.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pendingFactCount(): number { return this.pendingFacts.length; }
    /// ```
    pub fn pending_fact_count(&self) -> usize {
        return self.pending_facts.len();
    }
}
