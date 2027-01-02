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
        let mut reader = match shared.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let mut bytes: Vec<u8> = Vec::new();
        reader.read_to_end(&mut bytes)?;
        return Ok(bytes);
    }
}
