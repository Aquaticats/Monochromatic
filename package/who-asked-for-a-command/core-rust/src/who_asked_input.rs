//! What:
//!     Attaches a caller's open standard input to who asked,
//!     and reads its bytes.
//! Why:
//!     A command that forwards input reads only its own caller's bytes,
//!     never the server process's input.

/// Import who asked for a command.
/// What:
///     `WhoAsked` owns the caller's fields behind shared references.
///     Its sibling is the library's process-wide builder.
/// Why:
///     This file adds the caller's input to the same value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use super::WhoAsked;

/// Import the reader trait for a caller's open standard input.
/// What:
///     `Read` is the standard library's trait for reading bytes,
///     and `Read + Send` lets such a reader cross into a command's thread.
///     Its sibling `Write` sends bytes instead of reading them.
/// Why:
///     A command that forwards standard input reads it from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Node's Readable stream.
/// ```
use std::io::Read;

/// Import the mutex that guards one input destination read from several threads.
use std::sync::{
    Arc,
    Mutex,
};

/// Import the result type of one input read.
use std::io;

/// Import the open file type a caller's standard input may be.
/// What:
///     `File` owns one open file and duplicates its descriptor without reading it.
///     Its sibling `OwnedFd` is the bare descriptor a file is built from.
/// Why:
///     A server keeps the received input file so a child program can read it directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileHandle } from 'node:fs/promises';
/// ```
use std::fs::File;

/// What one caller's standard input is.
/// What:
///     `Reader` holds any reader the caller gave,
///     and `File` holds an open input file a child program may read itself.
///     Its sibling `Box<dyn Read + Send>` holds only a reader.
/// Why:
///     A server receives the caller's input as an open file,
///     and a command that forwards input gives that file straight to its child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StandardInput = { kind: 'reader'; stream: Readable } | { kind: 'file'; handle: FileHandle };
/// ```
pub(crate) enum StandardInput {
    /// Any reader the caller gave.
    Reader(
        /// The boxed reader bytes come from.
        Box<dyn Read + Send>,
    ),
    /// One open input file a child program may read itself.
    File(
        /// The open input file.
        File,
    ),
}

/// Reading and attaching one command's standard input.
/// What:
///     `WhoAsked` reads its own input and attaches another reader or file.
///     Its sibling is the library's value built from this process.
/// Why:
///     A server gives each command its own input,
/// while a command made from parts starts with none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WhoAsked { ... }
/// ```
impl WhoAsked {
    /// Attach one caller's open standard input reader.
    /// What:
    ///     `with_standard_input` replaces the input this caller reads with the given reader.
    ///     Its sibling `with_standard_input_file` keeps an open file for a child program.
    /// Why:
    ///     A test or a command line gives input that is not an open file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// who.input = input; return who;
    /// ```
    pub fn with_standard_input(
        mut self,
        input: Box<dyn Read + Send>,
    ) -> Self {
        self.input = Some(Arc::new(Mutex::new(StandardInput::Reader(input))));
        return self;
    }

    /// Attach one caller's open standard input file.
    /// What:
    ///     `with_standard_input_file` keeps the file as the caller's input,
    ///     so a child program can read it directly.
    ///     Its sibling `with_standard_input` takes any reader and keeps no file.
    /// Why:
    ///     A server receives the caller's input as an open file,
    ///     and a command that forwards input gives that file straight to its child.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// who.input = { kind: 'file', handle: file }; return who;
    /// ```
    pub fn with_standard_input_file(
        mut self,
        file: File,
    ) -> Self {
        self.input = Some(Arc::new(Mutex::new(StandardInput::File(file))));
        return self;
    }

    /// Read the whole standard input of this command.
    /// What:
    ///     `read_standard_input` reads every byte from this caller's input,
    ///     or answers no bytes when this caller has no input attached.
    ///     Its sibling `with_standard_input` attaches one.
    /// Why:
    ///     A command that forwards input reads only its own caller's bytes,
    /// not the server process's input.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return who.input === undefined ? Buffer.alloc(0) : readAll(who.input);
    /// ```
    pub fn read_standard_input(&self) -> io::Result<Vec<u8>> {
        let Some(shared) = self.input.as_ref() else {
            return Ok(Vec::new());
        };
        let mut input = match shared.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let mut bytes: Vec<u8> = Vec::new();
        match &mut *input {
            // A reader the caller gave reads its bytes directly.
            StandardInput::Reader(reader) => {
                reader.read_to_end(&mut bytes)?;
            }
            // An open input file reads its bytes directly.
            StandardInput::File(file) => {
                file.read_to_end(&mut bytes)?;
            }
        }
        return Ok(bytes);
    }

    /// Answer the open file of the caller's standard input,
    /// when it came as one.
    /// What:
    ///     `standard_input_file` duplicates the kept input file and answers the duplicate.
    ///     Its sibling `read_standard_input` reads bytes through the input instead.
    /// Why:
    ///     A child program given the file reads the caller's input as it comes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return who.input?.kind === 'file' ? who.input.handle.dup() : undefined;
    /// ```
    pub fn standard_input_file(&self) -> Option<File> {
        let Some(shared) = self.input.as_ref() else {
            return None;
        };
        let input = match shared.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let StandardInput::File(file) = &*input else {
            return None;
        };
        return file.try_clone().ok();
    }
}
