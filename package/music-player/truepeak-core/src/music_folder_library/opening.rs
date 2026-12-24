//! Opening one library reads only this installation's two own files.

/// Import the record types read from the two files.
use crate::appended_records::{
    FileKind,
    ListeningState,
    ReadOutcome,
    Record,
    file_name,
    parse_file_name,
    read_records,
};
/// Import the file name checks of the record reader.
use std::ffi::{
    OsStr,
    OsString,
};
/// Import the I/O result type.
use std::io;
/// Import the threads that may borrow this function's values.
/// What:
///     `std::thread` is the standard library's module for running code beside other code.
/// Why:
///     Opening reads its two own files at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Promise.all` needs no import.
/// ```
use std::thread;
/// Import the cache identity and the in-memory facts holder.
use crate::policy::CacheIdentity;
/// What:
/// imports `crate::facts_of_a_library::LibraryFacts` so opening can reach the shared types and helpers it names.
use crate::facts_of_a_library::LibraryFacts;
/// Import the cache-folder trait and the entry shape it lists.
use super::traits::CacheFolder;
/// Import the app-folder trait the open method takes.
use super::traits::AppFolder;
/// Import the library type,
/// its open answer and its facts shapes.
use super::{MusicFolderLibrary, OpenAnswer};
/// Import the launch entry and level shapes returned by opening.
use crate::facts_of_a_library::{
    LaunchEntry,
    Level,
};
/// What:
/// imports `super::types::CacheFileEntry` so opening can reach the shared types and helpers it names.
use super::types::CacheFileEntry;
/// Import the last-record reader and note helpers.
use super::state::read_last_record;

/// What:
/// `OwnFileSlot` is one of this installation's numbered files as opening found it.
/// Why:
/// later writes compare against its length and last record and choose its next number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnFileSlot = { kind: FileKind; fileNumber: bigint; nextFileNumber: bigint; length: bigint; lastRecord: Uint8Array; exists: boolean; forceRewrite: boolean; recordCount: bigint; protectedFiles: string[] };
/// ```
pub(crate) struct OwnFileSlot {
    /// Which kind of file this slot tracks.
    pub(crate) kind: FileKind,
    /// Number of the chosen current file,
    /// or zero when none exists.
    pub(crate) file_number: u64,
    /// Number the next new file of this kind will use.
    pub(crate) next_file_number: u64,
    /// Byte length of the current file.
    pub(crate) length: u64,
    /// Raw bytes of the current file's last record.
    pub(crate) last_record: Vec<u8>,
    /// Whether a readable current file exists.
    pub(crate) exists: bool,
    /// Whether the next write must create a new file instead of appending.
    pub(crate) force_rewrite: bool,
    /// Count of valid records in the current file.
    pub(crate) record_count: u64,
    /// Unreadable or newer own files that must be left in place.
    pub(crate) protected_files: Vec<OsString>,
    /// Name of the current file,
    /// when one exists.
    pub(crate) current_name: Option<OsString>,
}

/// What:
/// `OpenedFacts` is the facts holder and slot opening built from the own facts file.
/// Why:
/// the library needs both the in-memory map and the file's position together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenedFacts = { facts: LibraryFacts; slot: OwnFileSlot; damagedStart: boolean; newerFormat: boolean };
/// ```
pub(crate) struct OpenedFacts {
    /// In-memory facts loaded from the chosen own file.
    pub(crate) facts: LibraryFacts,
    /// Position of the chosen own file.
    pub(crate) slot: OwnFileSlot,
    /// Whether the highest own facts file had a damaged start.
    pub(crate) damaged_start: bool,
    /// Whether the highest own facts file had a newer format version.
    pub(crate) newer_format: bool,
}

/// What:
/// `OpenedListening` is the own listening state and slot opening built from its file.
/// Why:
/// the library answers the last track and place and writes later states to this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenedListening = { lastState?: ListeningState; slot: OwnFileSlot; totalRecords: bigint; obsoleteRecords: bigint };
/// ```
pub(crate) struct OpenedListening {
    /// Last listening state found in the chosen own file.
    pub(crate) last_state: Option<ListeningState>,
    /// Position of the chosen own file.
    pub(crate) slot: OwnFileSlot,
    /// Count of valid listening records in the chosen file.
    pub(crate) total_records: u64,
}

/// What:
/// `fn empty_slot(kind: FileKind, next_file_number: u64) -> OwnFileSlot` builds a slot for no file.
/// Why:
/// a library without a cache starts with an absent slot and creates nothing by opening.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const emptySlot = (kind, next) => ({ kind, fileNumber: 0n, nextFileNumber: next, length: 0n, lastRecord: new Uint8Array(), exists: false, forceRewrite: false, recordCount: 0n, protectedFiles: [], currentName: undefined });
/// ```
pub(crate) fn empty_slot(
    kind: FileKind,
    next_file_number: u64,
) -> OwnFileSlot {
    return OwnFileSlot {
        kind,
        file_number: 0,
        next_file_number,
        length: 0,
        last_record: Vec::new(),
        exists: false,
        force_rewrite: false,
        record_count: 0,
        protected_files: Vec::new(),
        current_name: None,
    };
}

/// What:
/// `fn own_names(entries: &[CacheFileEntry], installation: u64, kind: FileKind) -> Vec<(u64, OsString)>`
/// collects this installation's exact-form file names of one kind,
/// highest number first.
/// Why:
/// opening reads only these names and never opens another device's file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownNames(entries, installation, kind) {
///   return entries.flatMap(e => { const p = parseFileName(e.name); return p && p.kind === kind && p.installationNumber === installation ? [[p.fileNumber, e.name]] : []; }).sort((a,b) => b[0] - a[0]);
/// }
/// ```
pub(crate) fn own_names(
    entries: &[CacheFileEntry],
    installation: u64,
    kind: FileKind,
) -> Vec<(u64, OsString)> {
    let mut names: Vec<(u64, OsString)> = Vec::new();
    for entry in entries {
        let Some(parsed) = parse_file_name(entry.name.as_os_str()) else {
            continue;
        };
        if parsed.kind == kind && parsed.installation_number == installation {
            names.push((parsed.file_number, entry.name.clone()));
        }
    }
    names.sort_by(|left, right| return right.0.cmp(&left.0));
    return names;
}

/// What:
/// `fn open_facts(folder: &dyn CacheFolder, entries: &[CacheFileEntry], installation: u64, identity: CacheIdentity) -> io::Result<OpenedFacts>`
/// reads this installation's facts file,
/// choosing the highest current-version readable number.
/// Why:
/// a launch shows the library from this one file before any other file is opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openFacts(folder, entries, installation, identity): OpenedFacts { ... }
/// ```
pub(crate) fn open_facts(
    folder: &dyn CacheFolder,
    entries: &[CacheFileEntry],
    installation: u64,
    identity: CacheIdentity,
) -> io::Result<OpenedFacts> {
    // What:     List this installation's facts file names from highest number down.
    // Why:      the highest readable current-version file is the one a launch uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = ownNames(entries, installation, "facts");
    // ```
    let names: Vec<(u64, OsString)> = own_names(entries, installation, FileKind::Facts);
    // What:     Remember the highest own number so a new file never reuses a protected name.
    // Why:      damaged or newer files are left where they are and the new file goes above them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const maxSeen = names[0]?.[0] ?? 0n;
    // ```
    let max_seen: u64 = match names.first() {
        Some((number, _)) => *number,
        None => 0,
    };
    let mut damaged_start: bool = false;
    let mut newer_format: bool = false;
    let mut protected: Vec<OsString> = Vec::new();
    for (index, (number, name)) in names.iter().enumerate() {
        // What:     Open this own candidate read-only and classify its start.
        // Why:      only a current-version start is read; newer and damaged files are left alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let file; try { file = folder.openForRead(name); } catch { continue; }
        // ```
        let file = match folder.open_for_read(name.as_os_str()) {
            Ok(file) => file,
            Err(_) => {
                if index == 0 {
                    protected.push(name.clone());
                }
                continue;
            }
        };
        // What:     Each record goes into the facts as the reader hands it over.
        //           `&mut` inside the closure changes the holder and the count declared here.
        // Why:      A list of all records beside the facts would double the memory of a launch.
        //           A file that turns out unreadable drops the holder with the loop's turn.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const holder = newLibraryFacts(identity); let recordCount = 0n;
        // readRecords(file, (r) => { if (r.kind === "fact") { holder.applyOwnRecord(r.fact); recordCount += 1n; } });
        // ```
        let mut holder: LibraryFacts = LibraryFacts::new(identity);
        let mut record_count: u64 = 0;
        let outcome = read_records(file.as_ref(), |record| {
            if let Record::Fact(fact) = record {
                holder.apply_own_record(fact);
                record_count += 1;
            }
        })?;
        match outcome {
            ReadOutcome::Records(_) => {
                // What:     Use the first readable current-version file.
                // Why:      it holds this device's latest complete facts.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const length = file.len(); const last = readLastRecord(file, length);
                // ```
                let length: u64 = file.len()?;
                let last_record: Vec<u8> = read_last_record(file.as_ref(), length)?;
                // What:     A chosen file below a protected higher number forces a new file on the next write.
                // Why:      appending under the old number would leave the broken newer one in the way.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const forceRewrite = protected.length > 0;
                // ```
                let force_rewrite: bool = !protected.is_empty();
                return Ok(OpenedFacts {
                    facts: holder,
                    slot: OwnFileSlot {
                        kind: FileKind::Facts,
                        file_number: *number,
                        next_file_number: max_seen + 1,
                        length,
                        last_record,
                        exists: true,
                        force_rewrite,
                        record_count,
                        protected_files: protected,
                        current_name: Some(name.clone()),
                    },
                    damaged_start,
                    newer_format,
                });
            }
            ReadOutcome::NewerVersion { .. } => {
                // What:     Record that the highest own file is newer and leave it protected.
                // Why:      a newer format is left alone and this app writes its own file above it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (index === 0) newerFormat = true;
                // protected.push(name);
                // ```
                if index == 0 {
                    newer_format = true;
                }
                protected.push(name.clone());
            }
            ReadOutcome::Unrecognized => {
                // What:     Record a damaged start at the highest own file and leave it protected.
                // Why:      the design leaves the damaged file where it is and writes a new number.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (index === 0) damagedStart = true;
                // protected.push(name);
                // ```
                if index == 0 {
                    damaged_start = true;
                }
                protected.push(name.clone());
            }
        }
    }
    // What:     No readable own file was found, so start fresh without creating anything.
    // Why:      a library without a cache answers empty and a damaged start takes over later.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let slot = emptySlot("facts", maxSeen + 1n); slot.forceRewrite = protected.length > 0; slot.protectedFiles = protected;
    // ```
    let mut slot: OwnFileSlot = empty_slot(FileKind::Facts, max_seen + 1);
    slot.force_rewrite = !protected.is_empty();
    slot.protected_files = protected;
    return Ok(OpenedFacts {
        facts: LibraryFacts::new(identity),
        slot,
        damaged_start,
        newer_format,
    });
}

/// What:
/// `fn open_listening(...) -> io::Result<OpenedListening>` reads this installation's listening-state file.
/// Why:
/// only this device's own place is restored,
/// and nothing is created by opening.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openListening(folder, entries, installation): OpenedListening { ... }
/// ```
pub(crate) fn open_listening(
    folder: &dyn CacheFolder,
    entries: &[CacheFileEntry],
    installation: u64,
) -> io::Result<OpenedListening> {
    let names: Vec<(u64, OsString)> = own_names(entries, installation, FileKind::ListeningState);
    let max_seen: u64 = match names.first() {
        Some((number, _)) => *number,
        None => 0,
    };
    let mut protected: Vec<OsString> = Vec::new();
    for (index, (number, name)) in names.iter().enumerate() {
        let file = match folder.open_for_read(name.as_os_str()) {
            Ok(file) => file,
            Err(_) => {
                if index == 0 {
                    protected.push(name.clone());
                }
                continue;
            }
        };
        let mut states: Vec<ListeningState> = Vec::new();
        let outcome = read_records(file.as_ref(), |record| {
            if let Record::ListeningState(state) = record {
                states.push(state);
            }
        })?;
        match outcome {
            ReadOutcome::Records(_) => {
                let length: u64 = file.len()?;
                let last_record: Vec<u8> = read_last_record(file.as_ref(), length)?;
                let total_records: u64 = states.len() as u64;
                let last_state: Option<ListeningState> = states.pop();
                let force_rewrite: bool = !protected.is_empty();
                return Ok(OpenedListening {
                    last_state,
                    slot: OwnFileSlot {
                        kind: FileKind::ListeningState,
                        file_number: *number,
                        next_file_number: max_seen + 1,
                        length,
                        last_record,
                        exists: true,
                        force_rewrite,
                        record_count: total_records,
                        protected_files: protected,
                        current_name: Some(name.clone()),
                    },
                    total_records,
                });
            }
            ReadOutcome::NewerVersion { .. } | ReadOutcome::Unrecognized => {
                let _ = index;
                protected.push(name.clone());
            }
        }
    }
    let mut slot: OwnFileSlot = empty_slot(FileKind::ListeningState, max_seen + 1);
    slot.force_rewrite = !protected.is_empty();
    slot.protected_files = protected;
    return Ok(OpenedListening {
        last_state: None,
        slot,
        total_records: 0,
    });
}

/// What:
/// `fn name_of(kind: FileKind, installation: u64, file_number: u64) -> OsString` builds one own file name.
/// Why:
/// every read,
/// append,
/// new file and delete uses the same exact spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nameOf = (kind, installation, fileNumber) => fileName(kind, installation, fileNumber);
/// ```
pub(crate) fn name_of(
    kind: FileKind,
    installation: u64,
    file_number: u64,
) -> OsString {
    return OsString::from(file_name(kind, installation, file_number));
}

/// What:
/// `fn is_own_name(name: &OsStr, installation: u64, kind: FileKind) -> bool` checks one exact own name.
/// Why:
/// deletion after a rewrite touches only this installation's files of the same kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isOwnName = (name, installation, kind) => { const p = parseFileName(name); return p?.kind === kind && p.installationNumber === installation; };
/// ```
pub(crate) fn is_own_name(
    name: &OsStr,
    installation: u64,
    kind: FileKind,
) -> bool {
    let Some(parsed) = parse_file_name(name) else {
        return false;
    };
    return parsed.kind == kind && parsed.installation_number == installation;
}

/// Methods of the shared library that opening provides.
impl super::MusicFolderLibrary {
    /// What:
    /// `pub fn open(folder: Box<dyn CacheFolder>, app: Box<dyn AppFolder>, identity: CacheIdentity) -> std::io::Result<(MusicFolderLibrary, OpenAnswer)>`
    /// lists the cache folder and reads only this installation's two own files.
    /// Why:
    /// a launch shows the saved list and levels before any other file is opened,
    /// and a library without a cache answers empty without creating anything.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static open(folder, app, identity): [MusicFolderLibrary, OpenAnswer] { ... }
    /// ```
    pub fn open(
        folder: Box<dyn CacheFolder>,
        app: Box<dyn AppFolder>,
        identity: CacheIdentity,
    ) -> std::io::Result<(MusicFolderLibrary, OpenAnswer)> {
        let writer_number: u64 = app.writer_number();
        let entries: Vec<CacheFileEntry> = match folder.list() {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(error),
        };
        // What:     `thread::scope` runs a closure that may start threads which borrow local values;
        //           all of them have ended when it returns.
        //           `scope.spawn(|| ...)` starts the listening read on a second thread; `|| ...` is a closure with no
        //           arguments, and `&entries` lends the list to both threads.
        // Why:      The two files do not depend on each other, and on a slow drive each is a wait of its own:
        //           asked together, the list is ready when the facts file is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [openedFacts, openedListening] = await Promise.all([openFacts(...), openListening(...)]);
        // ```
        let (facts_read, listening_read) = thread::scope(|scope| {
            let listening = scope.spawn(|| return open_listening(folder.as_ref(), &entries, writer_number));
            let facts = open_facts(folder.as_ref(), &entries, writer_number, identity);
            // What:     `join()` waits for the thread and gives `Ok` with its value, or `Err` with what a panic carried;
            //           `resume_unwind` continues that panic here.
            // Why:      A panic in the read stays a panic, as when this thread made it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const listeningRead = await listening; // a thrown error propagates
            // ```
            let listening_read = match listening.join() {
                Ok(read) => read,
                Err(panic) => std::panic::resume_unwind(panic),
            };
            return (facts, listening_read);
        });
        // `?` gives the facts error first, as when the two were read in turn.
        let opened_facts = facts_read?;
        let opened_listening = listening_read?;
        let launch_list: Vec<LaunchEntry> = opened_facts.facts.launch_list();
        let levels: Vec<(Vec<u8>, Level)> = launch_list
            .iter()
            .filter_map(|entry| {
                let level = entry.level?;
                return Some((entry.path.clone(), level));
            })
            .collect();
        let earlier_write_worked: bool =
            opened_facts.slot.exists || opened_listening.slot.exists;
        let answer: OpenAnswer = OpenAnswer {
            launch_list,
            levels,
            last_listening_state: opened_listening.last_state.clone(),
            writer_number,
            damaged_start: opened_facts.damaged_start,
            newer_format: opened_facts.newer_format,
        };
        let library: MusicFolderLibrary = MusicFolderLibrary {
            folder,
            app,
            identity,
            facts: opened_facts.facts,
            writer_number,
            facts_slot: opened_facts.slot,
            listening_slot: opened_listening.slot,
            last_state: opened_listening.last_state,
            listening_total: opened_listening.total_records,
            listening_obsolete: opened_listening.total_records.saturating_sub(1),
            pending_facts: Vec::new(),
            pending_listening: Vec::new(),
            earlier_write_worked,
            damaged_start: opened_facts.damaged_start,
            newer_format: opened_facts.newer_format,
            takeover_notes: Vec::new(),
            #[cfg(test)]
            whole_lists_built: std::cell::Cell::new(0),
        };
        return Ok((library, answer));
    }

}
