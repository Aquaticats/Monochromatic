//! Live lines read from the log files a running recipe step writes.
//!
//! What:
//!  A small tailer over every `.log` file in one `--log-dir`.
//! Why:
//!  a long mvm create prints its wait and refusal lines into `mvm-create.log`,
//!  so the task must pass those lines on while it waits.

/// Import the filesystem reader and file handle for logs a running step writes.
///
/// What:
///     `File` is an open file handle and `read_dir` lists one folder's entries;
///     their sibling `read_to_string` reads one whole file and cannot resume an offset.
/// Why:
///     the tailer reads each log from the byte it last reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open, readdir } from 'node:fs/promises';
/// ```
use std::fs::{
    File,
    read_dir,
};
/// Import the file reading trait and seek types for resuming a log read.
///
/// What:
///     `Read` gives `read_to_end`,
///     `Seek` lets a file continue from an offset,
///     and `SeekFrom` is that offset's origin;
///     their sibling `BufReader` would buffer past lines the tailer reports.
/// Why:
///     every poll reads only bytes written since the previous poll.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open } from 'node:fs/promises';
/// ```
use std::io::{
    Read,
    Seek,
    SeekFrom,
};
/// Import the standard map for per-log byte offsets and partial-line buffers.
///
/// What:
///     `HashMap` looks up one log's state by its path;
///     its sibling `BTreeMap` would sort paths the tailer does not order across files.
/// Why:
///     each log file keeps its own offset and incomplete line between polls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = new Map<string, { offset: number; pending: string }>();
/// ```
use std::collections::HashMap;
/// Import the borrowed and owned path types for log paths.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` owns one;
///     their sibling `String` cannot join or inspect file extensions.
/// Why:
///     each log file is keyed by its owned path and opened by its borrowed path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = join(directory, name);
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The log directory a recipe argument array names after `--log-dir`.
///
/// What:
///     `fn log_directory_of` finds the word `--log-dir` and returns the next word as a path.
/// Why:
///     the recipe writes its mvm logs there while the command runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function logDirectoryOf(args: readonly string[]): string | undefined {
///   const at = args.indexOf('--log-dir');
///   return at === -1 ? undefined : args[at + 1];
/// }
/// ```
pub(crate) fn log_directory_of(args: &[String]) -> Option<PathBuf> {
    let at: usize = args
        .iter()
        .position(|word| return word == "--log-dir")?;
    let value: &str = args.get(at.saturating_add(1))?;
    return Some(PathBuf::from(value));
}

/// The bytes read so far of one log file,
/// and any partial final line still waiting for its newline.
///
/// What:
///     `LogTail` holds the watched folder,
///     each file's byte offset and each partial line buffer.
/// Why:
///     a poll can then report only lines completed since the last poll.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LogTail = { directory?: string; offsets: Map<string, number>; pending: Map<string, Uint8Array> };
/// ```
pub(crate) struct LogTail {
    /// The folder holding this step's log files,
    /// or absent when the command named none.
    directory: Option<PathBuf>,
    /// The number of bytes read so far for each log file.
    offsets: HashMap<PathBuf, u64>,
    /// The bytes of each log file's unfinished last line.
    pending: HashMap<PathBuf, Vec<u8>>,
}

/// Builds and advances one tailer over a step's log folder.
impl LogTail {
    /// Start at the current end of every `.log` file in one directory.
    ///
    /// What:
    ///     `fn new` records each existing log's length as its starting offset.
    /// Why:
    ///     lines written before this step started must not be reported again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const tail = new LogTail(directory);
    /// ```
    pub(crate) fn new(directory: Option<PathBuf>) -> Self {
        let mut offsets: HashMap<PathBuf, u64> = HashMap::new();
        if let Some(folder) = directory.as_deref()
            && let Ok(entries) = read_dir(folder)
        {
            for entry in entries.flatten() {
                let path: PathBuf = entry.path();
                if !is_log_file(path.as_path()) {
                    continue;
                }
                let length: u64 = entry
                    .metadata()
                    .map(|metadata| return metadata.len())
                    .unwrap_or(0);
                offsets.insert(path, length);
            }
        }
        return Self {
            directory,
            offsets,
            pending: HashMap::new(),
        };
    }

    /// Read every new complete line of every `.log` file.
    ///
    /// What:
    ///     `fn read_new_lines` polls the watched folder and reports each newly completed line.
    /// Why:
    ///     each poll makes a running step's mvm lines visible before it ends.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tail.readNewLines((line) => report(line));
    /// ```
    pub(crate) fn read_new_lines(
        &mut self,
        on_line: &mut dyn FnMut(&str),
    ) {
        let Some(folder) = self.directory.as_deref() else {
            return;
        };
        let Ok(entries) = read_dir(folder) else {
            return;
        };
        for entry in entries.flatten() {
            let path: PathBuf = entry.path();
            if !is_log_file(path.as_path()) {
                continue;
            }
            self.read_file_lines(path.as_path(), on_line);
        }
    }

    /// Read one file from its previous offset and emit each completed line.
    ///
    /// What:
    ///     `fn read_file_lines` seeks to the saved offset,
    ///     reads new bytes,
    ///     splits completed lines and keeps the unfinished tail.
    /// Why:
    ///     mvm appends to its log while the recipe is still running.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const bytes = await readFrom(path, offset);
    /// emitLines(path, bytes);
    /// ```
    fn read_file_lines(
        &mut self,
        path: &Path,
        on_line: &mut dyn FnMut(&str),
    ) {
        let Ok(metadata) = std::fs::metadata(path) else {
            return;
        };
        let length: u64 = metadata.len();
        let mut offset: u64 = self.offsets.get(path).copied().unwrap_or(0);
        if length < offset {
            offset = 0;
            self.pending.remove(path);
        }
        if length == offset {
            return;
        }
        let Ok(mut file) = File::open(path) else {
            return;
        };
        if file.seek(SeekFrom::Start(offset)).is_err() {
            return;
        }
        let mut bytes: Vec<u8> = Vec::new();
        if file.read_to_end(&mut bytes).is_err() {
            return;
        }
        self.offsets
            .insert(path.to_path_buf(), offset + bytes.len() as u64);
        let mut buffer: Vec<u8> = self.pending.remove(path).unwrap_or_default();
        buffer.extend_from_slice(bytes.as_slice());
        self.emit_complete_lines(buffer, path, on_line);
    }

    /// Split buffered bytes on newlines,
    /// emit each complete line and keep the trailing partial line.
    ///
    /// What:
    ///     `fn emit_complete_lines` drains complete newline-terminated lines from one buffer.
    /// Why:
    ///     a line split across two file reads is reported whole once its newline arrives.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// while (buffer.includes('\n')) report(buffer.slice(0, buffer.indexOf('\n')));
    /// ```
    fn emit_complete_lines(
        &mut self,
        mut buffer: Vec<u8>,
        path: &Path,
        on_line: &mut dyn FnMut(&str),
    ) {
        while let Some(at) = buffer
            .iter()
            .position(|byte| return *byte == b'\n')
        {
            let mut line: Vec<u8> = buffer.drain(..=at).collect();
            line.pop();
            emit_line(line.as_slice(), on_line);
        }
        if !buffer.is_empty() {
            self.pending.insert(path.to_path_buf(), buffer);
        }
    }

    /// Emit whatever partial lines remain when the command has ended.
    ///
    /// What:
    ///     `fn flush_partial_lines` reports each unfinished line left in the buffers.
    /// Why:
    ///     a refusal's final line may lack a trailing newline.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (const bytes of pending.values()) report(decode(bytes));
    /// ```
    pub(crate) fn flush_partial_lines(&mut self, on_line: &mut dyn FnMut(&str)) {
        let mut leftovers: Vec<(PathBuf, Vec<u8>)> = self.pending.drain().collect();
        leftovers.sort_by(|left, right| return left.0.cmp(&right.0));
        for (_, bytes) in leftovers {
            emit_line(bytes.as_slice(), on_line);
        }
    }
}

/// Whether one path names a log file whose lines this tailer reports.
///
/// What:
///     `fn is_log_file` checks the path's extension against `log`.
/// Why:
///     the log folder also holds archives and snapshot folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isLogFile = (path: string): boolean => path.endsWith('.log');
/// ```
fn is_log_file(path: &Path) -> bool {
    return path
        .extension()
        .and_then(|extension| return extension.to_str())
        == Some("log");
}

/// Emit one decoded log line unless it is blank.
///
/// What:
///     `fn emit_line` decodes bytes lossily,
///     drops a carriage return and skips blank lines.
/// Why:
///     a terminal report needs readable lines without empty filler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = new TextDecoder().decode(bytes).replace(/\r$/, '');
/// if (text.trim() !== '') onLine(text);
/// ```
fn emit_line(
    bytes: &[u8],
    on_line: &mut dyn FnMut(&str),
) {
    let text: String = String::from_utf8_lossy(bytes)
        .trim_end_matches('\r')
        .to_owned();
    if text.trim().is_empty() {
        return;
    }
    on_line(text.as_str());
}
