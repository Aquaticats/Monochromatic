//! What:
//!  Controls for who asked for a command:
//!  the value made from parts,
//!  writes to both streams,
//!  the ending request,
//!  and the value made from this process.
//! Why:
//!  A server and a test rely on these parts staying separate from this process's facts.

/// Import the write trait the test writer implements.
/// What:
///     `Write` is the standard library's trait for writing bytes.
///     Its sibling `BufRead` reads bytes instead.
/// Why:
///     A test output destination is a writer that keeps its bytes in a shared buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Node's Writable stream.
/// ```
use std::io::Write;

/// Import the mutex that guards the shared byte buffer.
/// What:
///     `Mutex` lets the test read the bytes after another thread wrote them.
///     Its sibling `RwLock` allows many readers,
/// which this test does not need.
/// Why:
///     The writer is moved into the command while the test keeps the buffer to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The buffer is one JS array shared by reference.
/// ```
use std::sync::Mutex;

/// Import the reference-counted pointer shared with the test writer.
use std::sync::Arc;

/// Import the owned operating-system string type.
use std::ffi::OsString;

/// Import the map that holds the test environment.
use std::collections::HashMap;

/// Import the owned path type.
use std::path::{
    Path,
    PathBuf,
};

/// Import the result type of a write.
use std::io;

/// Import the value under test and its parts.
use super::{
    AskedToEnd,
    WhoAsked,
    WhoAskedParts,
};

/// One shared byte buffer written through a `Write` implementation.
/// What:
///     `SharedBytes` holds one reference to the bytes both the command writer and the test read.
///     Its sibling is a plain `Vec`,
/// which one side would own alone.
/// Why:
///     The test must read the bytes after the command was given its writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes: Buffer = Buffer.alloc(0);
/// ```
struct SharedBytes {
    /// The bytes written so far,
    /// guarded for the test's read after the write.
    bytes: Arc<Mutex<Vec<u8>>>,
}

impl Write for SharedBytes {
    /// Append every byte of one write to the shared buffer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bytes.push(...chunk); return chunk.length;
    /// ```
    fn write(
        &mut self,
        chunk: &[u8],
    ) -> io::Result<usize> {
        // What: the shared buffer, taking the lock if another thread holds it.
        // Why:  the test reads the bytes only after the command returned.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const buffer = self.bytes;
        // ```
        let mut buffer = match self.bytes.lock() {
            // No other thread holds the buffer.
            Ok(guard) => guard,
            // A panicking reader poisoned the lock; the bytes still append.
            Err(poisoned) => poisoned.into_inner(),
        };
        // What: append this chunk to the end of the buffer.
        // Why:  output order stays the order the command wrote it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // buffer.push(...chunk);
        // ```
        buffer.extend_from_slice(chunk);
        // What: the count of bytes accepted.
        // Why:  the writer reports a full write of every chunk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return chunk.length;
        // ```
        return Ok(chunk.len());
    }

    /// Flush nothing because every write already appended to memory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return;
    /// ```
    fn flush(&mut self) -> io::Result<()> {
        return Ok(());
    }
}

/// Make one shared byte buffer and a writer that appends to it.
/// What:
///     `shared_bytes` answers the reader handle and the boxed writer for one stream.
///     Its sibling is the test that writes through `WhoAsked`.
/// Why:
///     Both streams of one test need their own reader and writer pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes: Buffer = Buffer.alloc(0); const writer = process.stdout;
/// ```
fn shared_bytes() -> (Arc<Mutex<Vec<u8>>>, Box<dyn Write + Send>) {
    // What: the one shared buffer, starting empty.
    // Why:  the writer appends and the test reads the same bytes later.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = [];
    // ```
    let bytes: Arc<Mutex<Vec<u8>>> = Arc::new(Mutex::new(Vec::new()));
    // What: the writer holding a second reference to the same buffer.
    // Why:  the command takes the writer and the test keeps the buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writer = { write(chunk) { bytes.push(...chunk); } };
    // ```
    let writer: Box<dyn Write + Send> = Box::new(SharedBytes {
        bytes: Arc::clone(&bytes),
    });
    return (bytes, writer);
}

/// Read every byte both sides wrote into a shared buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return Buffer.from(bytes).toString();
/// ```
fn text_of(bytes: &Arc<Mutex<Vec<u8>>>) -> String {
    // What: the shared buffer's bytes while the lock is held.
    // Why:  the test compares the text a command wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bytes.toString();
    // ```
    let guard = match bytes.lock() {
        // No other thread holds the buffer.
        Ok(lock) => lock,
        // A panicking writer poisoned the lock; the bytes still read.
        Err(poisoned) => poisoned.into_inner(),
    };
    return String::from_utf8_lossy(guard.as_slice()).into_owned();
}

/// A value made from parts answers every part it was given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('fromParts keeps every part', () => { ... });
/// ```
#[test]
fn from_parts_answers_every_part() {
    // What: the output's shared bytes and writer.
    // Why:  the test reads what the command writes to standard output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [outputBytes, outputWriter] = sharedBytes();
    // ```
    let (output_bytes, output_writer): (Arc<Mutex<Vec<u8>>>, Box<dyn Write + Send>) =
        shared_bytes();
    // What: the error's shared bytes and writer.
    // Why:  the test reads what the command writes to standard error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [errorBytes, errorWriter] = sharedBytes();
    // ```
    let (error_bytes, error_writer): (Arc<Mutex<Vec<u8>>>, Box<dyn Write + Send>) = shared_bytes();
    // What: the environment the command sees.
    // Why:  one command's variables stay apart from another's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = new Map([['PATH', '/bin'], ['MVM_PODMAN_COMMAND', 'first']]);
    // ```
    let mut environment: HashMap<OsString, OsString> = HashMap::new();
    environment.insert(OsString::from("PATH"), OsString::from("/bin"));
    environment.insert(
        OsString::from("MVM_PODMAN_COMMAND"),
        OsString::from("first"),
    );
    // What: the value built from those parts.
    // Why:  every getter below must read back the same piece.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const who = WhoAsked.fromParts({ ... });
    // ```
    let who: WhoAsked = WhoAsked::from_parts(WhoAskedParts {
        words: vec![OsString::from("--backend"), OsString::from("podman")],
        environment,
        working_folder: Some(PathBuf::from("/work")),
        home: Some(PathBuf::from("/home/caller")),
        output: output_writer,
        error: error_writer,
        output_columns: Some(77),
        ending: AskedToEnd::new(),
    });
    assert_eq!(
        who.words(),
        [OsString::from("--backend"), OsString::from("podman")]
    );
    assert_eq!(who.environment_entries().len(), 2);
    assert_eq!(
        who.environment_variable("MVM_PODMAN_COMMAND"),
        Some(std::ffi::OsStr::new("first"))
    );
    assert_eq!(who.environment_text("MVM_PODMAN_COMMAND"), Some("first"));
    assert_eq!(who.environment_text("MISSING"), None);
    assert_eq!(who.working_folder(), Some(Path::new("/work")));
    assert_eq!(who.home(), Some(Path::new("/home/caller")));
    assert_eq!(who.output_terminal_columns(), Some(77));
    who.write_output(b"out").expect("output must be writable");
    who.write_error(b"err").expect("error must be writable");
    assert_eq!(text_of(&output_bytes), "out");
    assert_eq!(text_of(&error_bytes), "err");
    assert!(!who.asked_to_end());
    assert_eq!(who.ending_signal(), None);
    who.ask_to_end(2);
    assert!(who.asked_to_end());
    assert_eq!(who.ending_signal(), Some(2));
    who.ask_to_end(15);
    assert_eq!(who.ending_signal(), Some(2));
    who.watch_for_ending()
        .expect("a request from parts installs no process handler");
}

/// A command starts with no input and reads the bytes attached to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('standard input comes from the caller', () => { ... });
/// ```
#[test]
fn standard_input_comes_from_the_caller() {
    // What: the output's shared bytes and writer.
    // Why:  the value needs both destinations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [bytes, writer] = sharedBytes();
    // ```
    let (_output_bytes, output_writer): (Arc<Mutex<Vec<u8>>>, Box<dyn Write + Send>) =
        shared_bytes();
    // What: the error's shared bytes and writer.
    // Why:  the value needs both destinations.
    let (_error_bytes, error_writer): (Arc<Mutex<Vec<u8>>>, Box<dyn Write + Send>) = shared_bytes();
    // What: a caller made from parts without input.
    // Why:  reading it answers no bytes instead of this process's input.
    let empty_who: WhoAsked = WhoAsked::from_parts(WhoAskedParts {
        words: Vec::new(),
        environment: HashMap::new(),
        working_folder: Option::None,
        home: Option::None,
        output: output_writer,
        error: error_writer,
        output_columns: Option::None,
        ending: AskedToEnd::new(),
    });
    assert_eq!(
        empty_who
            .read_standard_input()
            .expect("reading no input cannot fail"),
        Vec::new()
    );
    // What: the same caller with one reader of its own.
    // Why:  reading it answers exactly that caller's bytes.
    let who: WhoAsked = empty_who.with_standard_input(Box::new(std::io::Cursor::new(b"hello")));
    assert_eq!(
        who.read_standard_input().expect("input must be readable"),
        b"hello".to_vec()
    );
}

/// A clone writes to the same destinations as the original.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a clone shares the streams', () => { ... });
/// ```
#[test]
fn a_clone_shares_the_streams() {
    // What: the output's shared bytes and writer.
    // Why:  both the original and its clone write there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [bytes, writer] = sharedBytes();
    // ```
    let (output_bytes, output_writer): (Arc<Mutex<Vec<u8>>>, Box<dyn Write + Send>) =
        shared_bytes();
    // What: the error's shared bytes and writer.
    // Why:  the value needs both destinations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [, errorWriter] = sharedBytes();
    // ```
    let (_error_bytes, error_writer): (Arc<Mutex<Vec<u8>>>, Box<dyn Write + Send>) = shared_bytes();
    // What: the value both clones share.
    // Why:  copying it must not copy its environment map.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const who = WhoAsked.fromParts({ ... });
    // ```
    let who: WhoAsked = WhoAsked::from_parts(WhoAskedParts {
        words: Vec::new(),
        environment: HashMap::new(),
        working_folder: Option::None,
        home: Option::None,
        output: output_writer,
        error: error_writer,
        output_columns: Option::None,
        ending: AskedToEnd::new(),
    });
    // What: a second holder of the same environment and streams.
    // Why:  a reader thread receives a cheap clone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clone = who;
    // ```
    let clone: WhoAsked = who.clone();
    who.write_output(b"a").expect("output must be writable");
    clone.write_output(b"b").expect("output must be writable");
    assert_eq!(text_of(&output_bytes), "ab");
}

/// The value made from this process answers this process's facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('ofThisProcess reads this process', () => { ... });
/// ```
#[test]
fn of_this_process_answers_this_process() {
    // What: the value made from this process.
    // Why:  every getter is compared with the process's own fact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const who = WhoAsked.ofThisProcess();
    // ```
    let who: WhoAsked = WhoAsked::of_this_process();
    // What: this process's arguments after the program's name.
    // Why:  the value must carry the same words main reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectedWords = process.argv.slice(2);
    // ```
    let expected_words: Vec<OsString> = std::env::args_os().skip(1).collect();
    assert_eq!(who.words(), expected_words.as_slice());
    // What: this process's PATH text, when it has one.
    // Why:  the environment copy must match the process it came from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectedPath = process.env.PATH;
    // ```
    let expected_path: Option<String> = std::env::var("PATH").ok();
    assert_eq!(who.environment_text("PATH"), expected_path.as_deref());
    // What: this process's working folder, when the system answers one.
    // Why:  relative caller paths resolve against it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectedFolder = process.cwd();
    // ```
    let expected_folder: Option<PathBuf> = std::env::current_dir().ok();
    assert_eq!(who.working_folder(), expected_folder.as_deref());
    // What: the home folder this process's environment names when non-empty.
    // Why:  a command's data folders stand under the caller's home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const homeText = process.env.HOME; const expectedHome = homeText ? homeText : undefined;
    // ```
    let expected_home: Option<PathBuf> = match std::env::var_os("HOME") {
        // A non-empty HOME is the caller's home.
        Some(value) if !value.is_empty() => Some(PathBuf::from(value)),
        // An absent or empty HOME names no home.
        _ => Option::None,
    };
    assert_eq!(who.home(), expected_home.as_deref());
    assert!(!who.asked_to_end());
    who.watch_for_ending()
        .expect("the process ending-signal handlers must install");
}

/// A copy of who asked with one changed variable leaves the original asker alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('changing one variable leaves the original asker alone', () => { ... });
/// ```
#[test]
fn a_changed_environment_leaves_the_original_asker_alone() {
    // What: one command's caller with a single variable.
    // Why:  the copy below changes that variable and the original must keep it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const original = WhoAsked.fromParts({ environment: new Map([['PATH', '/bin']]), ... });
    // ```
    let mut environment: HashMap<OsString, OsString> = HashMap::new();
    environment.insert(OsString::from("PATH"), OsString::from("/bin"));
    let original: WhoAsked = WhoAsked::from_parts(WhoAskedParts {
        words: Vec::new(),
        environment,
        working_folder: Option::None,
        home: Option::None,
        output: Box::new(io::sink()),
        error: Box::new(io::sink()),
        output_columns: Option::None,
        ending: AskedToEnd::new(),
    });
    // What: the caller's standard input attached to the original asker.
    // Why:  the copy must carry the same input as the original caller.
    let with_input: WhoAsked = original.with_standard_input(Box::new(&b"hello"[..]));
    // What: a copy whose PATH names another folder.
    // Why:  the copy carries the new value while the original stays untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const changed = original.withEnvironmentText('PATH', '/other');
    // ```
    let changed: WhoAsked = with_input.with_environment_text("PATH", "/other");
    assert_eq!(changed.environment_text("PATH"), Some("/other"));
    assert_eq!(with_input.environment_text("PATH"), Some("/bin"));
    assert_eq!(changed.environment_text("MISSING"), None);
    assert_eq!(
        changed
            .read_standard_input()
            .expect("the copied asker must read its input"),
        b"hello".as_slice()
    );
}
