//! What:
//!  The typed failures of the btrfs host command wrapper.
//! Why:
//!  The TypeScript throws an `Error` with one sentence and catches it at main,
//!  so the Rust boundary keeps the same three message channels:
//!  the usage refusal,
//!  a child start that Node reports as `spawn <program> <code>`,
//!  and any other I/O or wait sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! throw new Error('usage: native-test-host-btrfs.ts <program> [words...]');
//! throw caughtSpawnError; // message: `spawn ${program} ENOENT`
//! ```

/// Import `std::fmt` for the error sentence formatting trait.
///
/// What:
///  `fmt` holds `Display` and `Formatter`;
///  its sibling `String` cannot implement the standard error surface.
/// Why:
///  the command prints the stored sentence and tests compare it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Error { message: string }
/// ```
use std::fmt;
/// Import `std::io` for the operating system error kind and code.
///
/// What:
///  `io::Error` carries the raw errno a failed `spawn` leaves;
///  its sibling `ExitStatus` describes an already started child.
/// Why:
///  Node names a failed start by its errno word such as `ENOENT`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.code === 'ENOENT'
/// ```
use std::io;

/// The exact usage sentence the TypeScript throws when no program word is given.
///
/// What:
///  `USAGE_MESSAGE` is a static string because every usage refusal prints it unchanged;
///  its sibling built by `format!` would repeat the literal in two places.
/// Why:
///  the recorded rejection cases compare this exact line,
///  with the program's name put where the TypeScript printed its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const usage = 'usage: native-test-host-btrfs.ts <program> [words...]';
/// ```
pub const USAGE_MESSAGE: &str = "usage: run_btrfs_host_tests <program> [words...]";

/// One refusal the wrapper reports on standard error with status one.
///
/// What:
///  `BtrfsHostCommandError` separates the usage refusal,
///  a failed child start with its program and Node errno code,
///  and any other I/O sentence;
///  the sibling `String` would lose which channel a message came from.
/// Why:
///  callers can branch on a failed start while `message` still prints the exact sentence the TypeScript catch prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrapperError =
///   | { kind: 'usage'; message: string }
///   | { kind: 'start'; program: string; code: string }
///   | { kind: 'io'; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BtrfsHostCommandError {
    /// No program word or an empty program word was given.
    Usage,
    /// The child program could not be started.
    StartFailed {
        /// The program word that was handed to the operating system.
        program: String,
        /// The Node errno word such as `ENOENT` or `EACCES`.
        code: String,
    },
    /// A pipe,
    /// stream write,
    /// wait or runtime call failed.
    Io {
        /// The sentence reported to the caller.
        message: String,
    },
}

/// Methods that build and print one wrapper refusal.
///
/// What:
///  `message` returns the sentence the TypeScript catch prints,
///  `name` returns the JavaScript error class name `Error`,
///  and `from_io` converts a standard I/O failure;
///  the sibling `Display` impl writes the same sentence for any formatter.
/// Why:
///  the binary and the captured fixtures read one message method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// error.name; // 'Error'
/// ```
impl BtrfsHostCommandError {
    /// Answer the sentence printed on standard error.
    ///
    /// What:
    ///  a `String` is owned because a failed start formats its program and code;
    ///  the sibling `&str` cannot return the usage constant and a formatted line through one type.
    /// Why:
    ///  the binary prints this exact message and appends one newline.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// caughtValueText(caught)
    /// ```
    pub fn message(&self) -> String {
        // What: format the message of each refusal variant.
        // Why:  the usage and start sentences come from one place for every caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (this.kind) { case 'usage': return usage; case 'start': return `spawn ${program} ${code}`; case 'io': return message; }
        // ```
        match self {
            BtrfsHostCommandError::Usage => return String::from(USAGE_MESSAGE),
            BtrfsHostCommandError::StartFailed {
                program,
                code,
            } => {
                return format!("spawn {program} {code}");
            }
            BtrfsHostCommandError::Io {
                message,
            } => return message.clone(),
        }
    }

    /// Answer the JavaScript error class name.
    ///
    /// What:
    ///  returns `"Error"` because the TypeScript throws plain `Error` values;
    ///  the sibling `"BtrfsHostCommandError"` would not match captured output.
    /// Why:
    ///  a caller comparing error records reads this name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name // 'Error'
    /// ```
    pub fn name(&self) -> &'static str {
        // What: every wrapper refusal is a plain Error in the TypeScript.
        // Why:  the captured errors never carry a custom class name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'Error';
        // ```
        return "Error";
    }

    /// Convert one standard I/O failure into the wrapper refusal.
    ///
    /// What:
    ///  `error` is taken by value so the standard error message is read once;
    ///  the sibling borrowing it would need a clone anyway.
    /// Why:
    ///  pipe setup,
    ///  reads,
    ///  writes and waits all report through one sentence channel.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Error(String(error.message))
    /// ```
    pub fn from_io(error: io::Error) -> Self {
        // What: keep the operating system sentence in the I/O variant.
        // Why:  the main catch prints this text unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'io', message: error.message };
        // ```
        return BtrfsHostCommandError::Io {
            message: error.to_string(),
        };
    }
}

/// Build the failed-start refusal with Node's errno word.
///
/// What:
///  `program` and `error` are borrowed because the caller only builds a sentence;
///  the sibling owning them would copy values that are still needed for reporting.
/// Why:
///  the captured rejection cases expect `spawn <program> ENOENT` and `spawn <program> EACCES`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startFailure(program: string, error: Error): WrapperError {
///   return { kind: 'start', program, code: error.code ?? error.message };
/// }
/// ```
pub fn start_failure(
    program: &str,
    error: &io::Error,
) -> BtrfsHostCommandError {
    // What: read the operating system code Node prints as an uppercase word.
    // Why:  the code word is what the captured error sentence carries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const code = error.code;
    // ```
    let code: String = node_spawn_code(error);
    // What: keep the program word with the code in the start refusal.
    // Why:  its message method formats the exact `spawn` sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'start', program: program.slice(), code };
    // ```
    return BtrfsHostCommandError::StartFailed {
        program: program.to_owned(),
        code,
    };
}

/// Map one operating system start failure to Node's errno word.
///
/// What:
///  `error` is borrowed to read its raw errno and message;
///  the sibling returning `&'static str` cannot carry an unknown message.
/// Why:
///  Node's spawn error sentence uses words such as `ENOENT`,
///  `ENOEXEC`,
///  `EACCES`,
///  `ENOTDIR` and `ELOOP`,
///  and falls back to the error sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (error.rawOsError) { case 2: return 'ENOENT'; case 13: return 'EACCES'; default: return String(error.message); }
/// ```
fn node_spawn_code(error: &io::Error) -> String {
    // What: map the Linux errno numbers Node names for a failed spawn.
    // Why:  the fixtures compare ENOENT and EACCES, and the other common
    //       start refusals keep the same shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = { 2: 'ENOENT', 8: 'ENOEXEC', 11: 'EAGAIN', 13: 'EACCES', 20: 'ENOTDIR', 40: 'ELOOP' };
    // ```
    let word: Option<&'static str> = match error.raw_os_error() {
        Some(2) => Some("ENOENT"),
        Some(8) => Some("ENOEXEC"),
        Some(11) => Some("EAGAIN"),
        Some(13) => Some("EACCES"),
        Some(20) => Some("ENOTDIR"),
        Some(40) => Some("ELOOP"),
        _ => None,
    };
    // What: return the matched errno word or the operating system sentence.
    // Why:  a refusal outside the known list still carries its own reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return word ?? error.message;
    // ```
    return match word {
        Some(code) => String::from(code),
        None => error.to_string(),
    };
}

/// Print a refusal as its sentence alone.
///
/// What:
///  implements `Display` by writing the message;
///  the sibling debug form would add the enum variant name.
/// Why:
///  standard error printing and test formatting use the sentence alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error)
/// ```
impl fmt::Display for BtrfsHostCommandError {
    /// Write the refusal sentence into the formatter.
    ///
    /// What:
    ///  `formatter` is the borrowed destination;
    ///  the sibling returning a `String` would allocate for every print.
    /// Why:
    ///  the message method already owns the one sentence formatting rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.writeStr(this.message());
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: write the same message string callers print for the error.
        // Why:  Display and explicit printing must not disagree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // formatter.writeStr(this.message());
        // ```
        return formatter.write_str(self.message().as_str());
    }
}

/// Mark the refusal as a standard error value.
///
/// What:
///  implements `std::error::Error` so `Result` combinators accept it;
///  the sibling bare enum lacks the standard error trait.
/// Why:
///  runner functions return this type through `Result`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Error {}
/// ```
impl std::error::Error for BtrfsHostCommandError {}
