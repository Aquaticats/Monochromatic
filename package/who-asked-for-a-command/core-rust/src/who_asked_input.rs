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

/// Reading and attaching one command's standard input.
/// What:
///     `WhoAsked` reads its own input and attaches another reader.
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
    /// Attach one caller's open standard input.
    /// What:
    ///     `with_standard_input` replaces the input this caller reads with the given reader.
    ///     Its sibling `read_standard_input` reads the bytes from it.
    /// Why:
    ///     A server or test gives each command its own input,
    /// while a command made from parts starts with none.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// who.input = input; return who;
    /// ```
    pub fn with_standard_input(
        mut self,
        input: Box<dyn Read + Send>,
    ) -> Self {
        self.input = Some(Arc::new(Mutex::new(input)));
        self.input_file = None;
        return self;
    }

    /// Attach one caller's open standard input file and keep it for a child program.
    /// What:
    ///     `with_standard_input_file` keeps the file as the caller's input reader
    ///     and as the one open file a child program can read its input from.
    ///     Its sibling `with_standard_input` takes any reader and keeps no file.
    /// Why:
    ///     A server receives the caller's input as an open file,
    ///     and a command that forwards input gives that file straight to its child.
    ///     A file that cannot be duplicated leaves the command with no input file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// who.inputFile = file; who.input = file.createReadStream(); return who;
    /// ```
    pub fn with_standard_input_file(
        mut self,
        file: File,
    ) -> Self {
        // What: the duplicate reader that reads the same open file as the kept file.
        // Why:  the command reads bytes through the reader and its child receives the kept file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reader = file.dup();
        // ```
        match file.try_clone() {
            // The duplicate opened, so the reader and the file both describe this input.
            Ok(reader) => {
                self.input = Some(Arc::new(Mutex::new(Box::new(reader))));
                self.input_file = Some(Arc::new(file));
            }
            // The duplicate failed, so the command has no input file to hand its child.
            Err(_) => {
                self.input = None;
                self.input_file = None;
            }
        }
        return self;
    }

    /// Answer the open file of the caller's standard input,
    /// when it came as one.
    /// What:
    ///     `standard_input_file` duplicates the kept input file and answers the duplicate.
    ///     Its sibling `read_standard_input` reads bytes through the reader instead.
    /// Why:
    ///     A child program given the file reads the caller's input as it comes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return who.inputFile?.dup();
    /// ```
    pub fn standard_input_file(&self) -> Option<File> {
        // What: the kept input file, when the caller passed one.
        // Why:  a caller that passed no file has nothing to duplicate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kept = who.inputFile;
        // ```
        let kept = self.input_file.as_ref()?;
        // What: the duplicate of the kept file, or nothing when it could not be made.
        // Why:  the child owns its own handle so closing it never closes the caller's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return kept.dup();
        // ```
        return kept.try_clone().ok();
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
        let mut reader = match shared.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let mut bytes: Vec<u8> = Vec::new();
        reader.read_to_end(&mut bytes)?;
        return Ok(bytes);
    }
}
