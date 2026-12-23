//! In-memory cache folder and app folder with faults at each operation.

use crate::appended_records::RecordFile;
use crate::music_folder_library::{
    AppFolder,
    CacheFileEntry,
    CacheFolder,
};
use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::io;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fault {
    List,
    OpenRead,
    OpenAppend,
    CreateTemp,
    WriteNew,
    SyncNew,
    ReadBackNew,
    RenameNew,
    AfterRename,
    Delete,
    AppendWrite,
    AppendSync,
    NoteRead,
    NoteWrite,
    PendingNoteWrite,
    CurrentNoteWrite,
    NoteDelete,
    TakeNewNumber,
}

pub(crate) struct Faults {
    list: Vec<Fault>,
    kind: io::ErrorKind,
    raw_os: Option<i32>,
}

impl Faults {
    fn new() -> Faults {
        return Faults {
            list: Vec::new(),
            kind: io::ErrorKind::Other,
            raw_os: None,
        };
    }

    fn maybe(&mut self, fault: Fault) -> io::Result<()> {
        if let Some(index) = self.list.iter().position(|item| return *item == fault) {
            self.list.remove(index);
            return match self.raw_os {
                Some(code) => Err(io::Error::from_raw_os_error(code)),
                None => Err(io::Error::new(self.kind, "injected failure")),
            };
        }
        return Ok(());
    }
}

#[derive(Clone)]
pub(crate) struct InMemoryCache {
    pub(crate) state: Arc<Mutex<CacheState>>,
}

pub(crate) struct CacheState {
    pub(crate) files: HashMap<OsString, Arc<Mutex<StoredFile>>>,
    pub(crate) clock: Arc<Mutex<i128>>,
    pub(crate) faults: Arc<Mutex<Faults>>,
    pub(crate) reads: Vec<String>,
    pub(crate) deletes: usize,
    pub(crate) next_temp: u64,
}

pub(crate) struct StoredFile {
    pub(crate) bytes: Vec<u8>,
    pub(crate) modified_nanos: i128,
}

#[derive(Clone)]
pub(crate) struct InMemoryApp {
    pub(crate) state: Arc<Mutex<AppState>>,
}

pub(crate) struct AppState {
    pub(crate) writer_number: u64,
    pub(crate) next_number: u64,
    pub(crate) notes: HashMap<String, Vec<u8>>,
    pub(crate) faults: Arc<Mutex<Faults>>,
    pub(crate) take_new_calls: usize,
    pub(crate) note_writes: usize,
}

impl InMemoryCache {
    pub(crate) fn new() -> InMemoryCache {
        return InMemoryCache {
            state: Arc::new(Mutex::new(CacheState {
                files: HashMap::new(),
                clock: Arc::new(Mutex::new(1)),
                faults: Arc::new(Mutex::new(Faults::new())),
                reads: Vec::new(),
                deletes: 0,
                next_temp: 1,
            })),
        };
    }

    pub(crate) fn fail_once(&self, fault: Fault) {
        self.state.lock().expect("cache state").faults.lock().expect("faults").list.push(fault);
    }

    pub(crate) fn fail_with_enospc(&self, fault: Fault) {
        let guard = self.state.lock().expect("cache state");
        let mut faults = guard.faults.lock().expect("faults");
        faults.list.push(fault);
        faults.kind = io::ErrorKind::StorageFull;
        faults.raw_os = Some(28);
    }

    pub(crate) fn clear_faults(&self) {
        let faults = self.state.lock().expect("cache state").faults.clone();
        let mut guard = faults.lock().expect("faults");
        guard.list.clear();
        guard.kind = io::ErrorKind::Other;
        guard.raw_os = None;
    }

    pub(crate) fn put_raw(&self, name: &str, bytes: Vec<u8>) -> Arc<Mutex<StoredFile>> {
        let mut guard = self.state.lock().expect("cache state");
        let modified = {
            let clock = guard.clock.clone();
            let mut clock_guard = clock.lock().expect("clock");
            *clock_guard += 1;
            *clock_guard
        };
        let file = Arc::new(Mutex::new(StoredFile {
            bytes,
            modified_nanos: modified,
        }));
        guard.files.insert(OsString::from(name), file.clone());
        return file;
    }

    pub(crate) fn names(&self) -> Vec<String> {
        let guard = self.state.lock().expect("cache state");
        let mut names: Vec<String> = guard
            .files
            .keys()
            .map(|name| return name.to_string_lossy().into_owned())
            .collect();
        names.sort();
        return names;
    }

    pub(crate) fn bytes(&self, name: &str) -> Option<Vec<u8>> {
        let guard = self.state.lock().expect("cache state");
        let file = guard.files.get(&OsString::from(name))?;
        return Some(file.lock().expect("file").bytes.clone());
    }

    pub(crate) fn size(&self, name: &str) -> Option<u64> {
        return self.bytes(name).map(|bytes| return bytes.len() as u64);
    }

    pub(crate) fn reads(&self) -> Vec<String> {
        return self.state.lock().expect("cache state").reads.clone();
    }

    pub(crate) fn deletes(&self) -> usize {
        return self.state.lock().expect("cache state").deletes;
    }

}

struct InMemoryRecordFile {
    file: Arc<Mutex<StoredFile>>,
    clock: Arc<Mutex<i128>>,
    faults: Arc<Mutex<Faults>>,
    is_new: bool,
}

impl RecordFile for InMemoryRecordFile {
    fn len(&self) -> io::Result<u64> {
        return Ok(self.file.lock().expect("file").bytes.len() as u64);
    }

    fn read_exact_at(&self, buffer: &mut [u8], offset: u64) -> io::Result<()> {
        if self.is_new {
            self.faults.lock().expect("faults").maybe(Fault::ReadBackNew)?;
        }
        let guard = self.file.lock().expect("file");
        let start = offset as usize;
        let Some(end) = start.checked_add(buffer.len()) else {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "offset overflow"));
        };
        if end > guard.bytes.len() {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "short in-memory read"));
        }
        buffer.copy_from_slice(&guard.bytes[start..end]);
        return Ok(());
    }

    fn write_all_at(&self, bytes: &[u8], offset: u64) -> io::Result<()> {
        if !self.is_new {
            self.faults.lock().expect("faults").maybe(Fault::AppendWrite)?;
        }
        let mut guard = self.file.lock().expect("file");
        let start = offset as usize;
        if start > guard.bytes.len() {
            guard.bytes.resize(start, 0);
        }
        let end = start + bytes.len();
        if end > guard.bytes.len() {
            guard.bytes.resize(end, 0);
        }
        guard.bytes[start..end].copy_from_slice(bytes);
        let mut clock = self.clock.lock().expect("clock");
        *clock += 1;
        guard.modified_nanos = *clock;
        return Ok(());
    }

    fn set_len(&self, length: u64) -> io::Result<()> {
        self.file.lock().expect("file").bytes.resize(length as usize, 0);
        return Ok(());
    }

    fn sync_all(&self) -> io::Result<()> {
        if self.is_new {
            return self.faults.lock().expect("faults").maybe(Fault::SyncNew);
        }
        return self.faults.lock().expect("faults").maybe(Fault::AppendSync);
    }
}

impl CacheFolder for InMemoryCache {
    fn list(&self) -> io::Result<Vec<CacheFileEntry>> {
        let guard = self.state.lock().expect("cache state");
        guard.faults.lock().expect("faults").maybe(Fault::List)?;
        let mut out: Vec<CacheFileEntry> = Vec::new();
        for (name, file) in &guard.files {
            let stored = file.lock().expect("file");
            out.push(CacheFileEntry {
                name: name.clone(),
                size: stored.bytes.len() as u64,
                modified_nanos: stored.modified_nanos,
            });
        }
        return Ok(out);
    }

    fn open_for_read(&self, name: &OsStr) -> io::Result<Box<dyn RecordFile>> {
        let mut guard = self.state.lock().expect("cache state");
        guard.faults.lock().expect("faults").maybe(Fault::OpenRead)?;
        let Some(file) = guard.files.get(name).cloned() else {
            return Err(io::Error::new(io::ErrorKind::NotFound, "no such in-memory file"));
        };
        guard.reads.push(name.to_string_lossy().into_owned());
        let handle = InMemoryRecordFile {
            file,
            clock: guard.clock.clone(),
            faults: guard.faults.clone(),
            is_new: false,
        };
        return Ok(Box::new(handle));
    }

    fn open_for_append(&self, name: &OsStr) -> io::Result<Box<dyn RecordFile>> {
        let guard = self.state.lock().expect("cache state");
        guard.faults.lock().expect("faults").maybe(Fault::OpenAppend)?;
        let Some(file) = guard.files.get(name).cloned() else {
            return Err(io::Error::new(io::ErrorKind::NotFound, "no such in-memory file"));
        };
        let handle = InMemoryRecordFile {
            file,
            clock: guard.clock.clone(),
            faults: guard.faults.clone(),
            is_new: false,
        };
        return Ok(Box::new(handle));
    }

    fn create_new_file(
        &self,
        final_name: &OsStr,
        write: &mut dyn FnMut(&mut dyn RecordFile) -> io::Result<()>,
    ) -> io::Result<()> {
        let mut guard = self.state.lock().expect("cache state");
        guard.faults.lock().expect("faults").maybe(Fault::CreateTemp)?;
        let temp_index = guard.next_temp;
        guard.next_temp += 1;
        let temp_name: OsString = OsString::from(format!(".{}.{}.tmp", final_name.to_string_lossy(), temp_index));
        if guard.files.contains_key(&temp_name) {
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, "temp exists"));
        }
        let clock = guard.clock.clone();
        let modified = {
            let mut clock_guard = clock.lock().expect("clock");
            *clock_guard += 1;
            *clock_guard
        };
        let temp_file = Arc::new(Mutex::new(StoredFile {
            bytes: Vec::new(),
            modified_nanos: modified,
        }));
        guard.files.insert(temp_name.clone(), temp_file.clone());
        guard.faults.lock().expect("faults").maybe(Fault::WriteNew)?;
        let handle = InMemoryRecordFile {
            file: temp_file,
            clock,
            faults: guard.faults.clone(),
            is_new: true,
        };
        let write_result = {
            let mut boxed: Box<dyn RecordFile> = Box::new(handle);
            write(boxed.as_mut())
        };
        write_result?;
        guard.faults.lock().expect("faults").maybe(Fault::RenameNew)?;
        if guard.files.contains_key(final_name) {
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, "final exists"));
        }
        let Some(file) = guard.files.remove(&temp_name) else {
            return Err(io::Error::new(io::ErrorKind::NotFound, "temp vanished"));
        };
        guard.files.insert(final_name.to_os_string(), file);
        guard.faults.lock().expect("faults").maybe(Fault::AfterRename)?;
        return Ok(());
    }

    fn delete(&self, name: &OsStr) -> io::Result<()> {
        let mut guard = self.state.lock().expect("cache state");
        guard.faults.lock().expect("faults").maybe(Fault::Delete)?;
        if guard.files.remove(name).is_none() {
            return Err(io::Error::new(io::ErrorKind::NotFound, "no such in-memory file"));
        }
        guard.deletes += 1;
        return Ok(());
    }
}

impl InMemoryApp {
    pub(crate) fn new(number: u64) -> InMemoryApp {
        return InMemoryApp {
            state: Arc::new(Mutex::new(AppState {
                writer_number: number,
                next_number: number + 1,
                notes: HashMap::new(),
                faults: Arc::new(Mutex::new(Faults::new())),
                take_new_calls: 0,
                note_writes: 0,
            })),
        };
    }

    pub(crate) fn fail_once(&self, fault: Fault) {
        self.state.lock().expect("app state").faults.lock().expect("faults").list.push(fault);
    }

    pub(crate) fn clear_faults(&self) {
        let faults = self.state.lock().expect("app state").faults.clone();
        let mut guard = faults.lock().expect("faults");
        guard.list.clear();
        guard.kind = io::ErrorKind::Other;
        guard.raw_os = None;
    }

    pub(crate) fn take_new_calls(&self) -> usize {
        return self.state.lock().expect("app state").take_new_calls;
    }

    pub(crate) fn note_writes(&self) -> usize {
        return self.state.lock().expect("app state").note_writes;
    }

    pub(crate) fn note(&self, key: &str) -> Option<Vec<u8>> {
        return self.state.lock().expect("app state").notes.get(key).cloned();
    }
}

impl AppFolder for InMemoryApp {
    fn read_note(&self, key: &str) -> io::Result<Option<Vec<u8>>> {
        let guard = self.state.lock().expect("app state");
        guard.faults.lock().expect("faults").maybe(Fault::NoteRead)?;
        return Ok(guard.notes.get(key).cloned());
    }

    fn write_note(&self, key: &str, bytes: &[u8]) -> io::Result<()> {
        let mut guard = self.state.lock().expect("app state");
        {
            let mut faults = guard.faults.lock().expect("faults");
            faults.maybe(Fault::NoteWrite)?;
            if key.ends_with("-pending") {
                faults.maybe(Fault::PendingNoteWrite)?;
            } else {
                faults.maybe(Fault::CurrentNoteWrite)?;
            }
        }
        guard.notes.insert(key.to_string(), bytes.to_vec());
        guard.note_writes += 1;
        return Ok(());
    }

    fn delete_note(&self, key: &str) -> io::Result<()> {
        let mut guard = self.state.lock().expect("app state");
        guard.faults.lock().expect("faults").maybe(Fault::NoteDelete)?;
        guard.notes.remove(key);
        return Ok(());
    }

    fn writer_number(&self) -> u64 {
        return self.state.lock().expect("app state").writer_number;
    }

    fn take_new_writer_number(&mut self) -> io::Result<u64> {
        let mut guard = self.state.lock().expect("app state");
        guard.faults.lock().expect("faults").maybe(Fault::TakeNewNumber)?;
        let number = guard.next_number;
        guard.next_number += 1;
        guard.writer_number = number;
        guard.take_new_calls += 1;
        return Ok(number);
    }
}
