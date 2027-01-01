//! Errors at the Android audio boundary.
//! Decoders return ordinary I/O errors,
//! preserving the original cause when a file disappears or a read is cancelled.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type PlayerError =
//!   | { kind: "io"; cause: Error }
//!   | { kind: "unsupported"; message: string }
//!   | { kind: "audio"; message: string };
//! ```

/// What:
///     `std` is Rust's standard library,
///     the collection of modules every Rust program has without adding a dependency.
///     `fmt` is its text-formatting module,
///     which defines the `Display` trait that turns a value into text for people,
///     and the `Formatter` that supplies padding and alignment while that text is written.
///     Its siblings for a person-readable error are wrapping the error in a type that already prints itself,
///     or formatting a string eagerly when the error is created instead of when it is shown.
/// Why:
///     `PlayerError` implements `Display` so callers and logs can print the error with its cause,
///     and `source` returns the wrapped `io::Error` so `std::error::Error` chains still work.
///     Formatting lazily keeps the original cause intact instead of flattening it into one string.
///
/// What:
///     `io` is the standard input/output module.
///     `io::Error` is the one error type Rust's file,
///     pipe and stream operations return.
///     Its sibling `io::ErrorKind` names only broad categories such as `UnexpectedEof`,
///     while the wrapped `io::Error` also keeps the operating system's own message.
/// Why:
///     A decoder reports a damaged file and a missing drive through the same `io::Error` type,
///     and the player keeps that whole value in `PlayerError::Io` so it can later ask which category it is.
///     A `String` would lose the category that `is_failed_read` inspects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Error` is the built-in error class,
/// // and its `message`/`cause` fields stand in for `fmt` and `io::Error`.
/// ```
use std::{
    fmt,
    io,
};

/// What:
///     `PlayerError` is the single error type the Android player returns across its audio boundary.
///     Its three variants are `Io`,
///     which wraps an `io::Error` from a file or decoder,
///     `Unsupported`,
///     which carries text for a playable-shaped input or operation this build does not handle,
///     and `Audio`,
///     which carries text for an output or worker failure.
///     It derives `Debug`,
///     the standard way to print a value for developers and tests.
///     Its sibling `anyhow::Error` would erase the category and make `is_failed_read` impossible,
///     and a plain `String` would lose the original `io::Error` cause.
/// Why:
///     The engine decides whether a read failure means a lost file rather than a damaged packet,
///     and that decision needs one typed error that keeps the `io::Error` category beside the other failures.
///     `Debug` is needed because `Result` and test assertions print their error values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlayerError =
///   | { kind: "Io"; cause: Error }
///   | { kind: "Unsupported"; message: string }
///   | { kind: "Audio"; message: string };
/// ```
#[derive(Debug)]
pub enum PlayerError {
    /// What:
    ///     `Io` is the variant that carries one `io::Error` from a file,
    ///     pipe or decoder.
    ///     The wrapped error is the same value the lower layer produced,
    ///     so its kind and operating-system message both survive.
    /// Why:
    ///     The engine asks `is_failed_read` whether the file itself disappeared,
    ///     and it can answer only if the original `io::Error` reaches it unchanged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Io"; cause: Error }
    /// ```
    Io(
        /// What:
        ///     `io::Error` is the standard error value that holds a category and a cause.
        ///     Its siblings `String` and `io::ErrorKind` would each keep only half of that information.
        /// Why:
        ///     Keeping the whole error lets `is_failed_read` inspect its kind while `source` and `Display`
        ///     still show the operating system's own message.
        io::Error,
    ),
    /// What:
    ///     `Unsupported` is the variant that carries a message for an input or operation that is not handled.
    ///     It is used for a file with no audio track,
    ///     a seek a pipe cannot do,
    ///     and a channel that can no longer reach the engine worker.
    ///     The message is an owned `String` because it may be built at run time;
    ///     its sibling `&str` would need a borrowed lifetime the error cannot keep.
    /// Why:
    ///     The UI shows this text and the engine does not treat it as a lost drive,
    ///     so these refusals must stay distinct from `Io`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Unsupported"; message: string }
    /// ```
    Unsupported(
        /// What:
        ///     `String` is Rust's owned growable UTF-8 text buffer.
        ///     Its sibling `&str` borrows text that must outlive the error.
        /// Why:
        ///     Some messages are fixed literals and some are built at run time,
        ///     and an owned string can hold both after the error leaves the function that created it.
        String,
    ),
    /// What:
    ///     `Audio` is the variant that carries a message for a failure of the audio output or its worker,
    ///     such as a missing sample ring or an output stream that is gone.
    ///     Its sibling `Io` is for file and decoder reads,
    ///     not for the device side of playback.
    /// Why:
    ///     Output failures are reported to the UI as audio errors,
    ///     while the engine treats a lost drive as an `Io` failure that pauses rather than ends the track.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Audio"; message: string }
    /// ```
    Audio(
        /// What:
        ///     `String` is the same owned text buffer explained on `Unsupported`.
        /// Why:
        ///     Output errors can include formatted platform text such as a debug representation,
        ///     so the message must be built at run time and owned by the error.
        String,
    ),
}

/// What:
///     The `impl fmt::Display for PlayerError` block gives the error its user-visible prefix.
///     It writes `i/o error: ...` for `Io`,
///     `unsupported: ...` for `Unsupported`,
///     and `audio output error: ...` for `Audio`.
/// Why:
///     Logs and the Kotlin side receive the error as text,
///     and the prefix tells a reader which side of playback failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function format(error: PlayerError): string {
///   return `...`;
/// }
/// ```
impl fmt::Display for PlayerError {
    /// What:
    ///     `fmt` writes this error's text into the formatter the caller supplies.
    ///     `formatter: &mut fmt::Formatter<'_>` borrows the formatter for this call;
    ///     the `'_` lifetime says the borrow lasts only while `fmt` runs.
    ///     The `match self` chooses the prefix by variant,
    ///     and `write!` returns the formatter's result.
    /// Why:
    ///     Implementing `Display` lets the error be printed with `{}` in logs and converted by `to_string()`,
    ///     and the three prefixes keep file,
    ///     unsupported and audio failures distinguishable in those lines.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function format(error: PlayerError): string {
    ///   switch (error.kind) {
    ///     case "Io": return `i/o error: ${error.cause.message}`;
    ///     case "Unsupported": return `unsupported: ${error.message}`;
    ///     case "Audio": return `audio output error: ${error.message}`;
    ///   }
    /// }
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What:
        //     `match self` takes the error apart by its variant.
        //     `Self::Io(cause)` binds the wrapped error by shared reference,
        //     `Self::Unsupported(message)` and `Self::Audio(message)` bind their text,
        //     and `write!` writes the formatted prefix and payload into the formatter.
        // Why:
        //     Each variant needs a different human-readable prefix,
        //     and the bound values are the exact fields the caller supplied.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (error.kind) { ... }
        // ```
        return match self {
            Self::Io(cause) => write!(formatter, "i/o error: {cause}"),
            Self::Unsupported(message) => write!(formatter, "unsupported: {message}"),
            Self::Audio(message) => write!(formatter, "audio output error: {message}"),
        };
    }
}

/// What:
///     The `impl std::error::Error for PlayerError` block makes `PlayerError` usable as a standard error.
///     It overrides `source` to hand back the wrapped `io::Error` for the `Io` variant.
/// Why:
///     Standard error tooling walks an error's `source` chain,
///     so keeping the wrapped I/O error visible preserves the cause when a higher layer logs or displays it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A class extending Error, with `cause` set for the Io case.
/// ```
impl std::error::Error for PlayerError {
    /// What:
    ///     `source` returns the underlying error when this one wraps another,
    ///     and `None` when it carries only a message.
    ///     `Option<&(dyn std::error::Error + 'static)>` is an optional shared reference to any standard error;
    ///     `dyn` erases the concrete type and `'static` says the borrowed error lives for the program's static data
    ///     or is owned by `self`.
    /// Why:
    ///     Error chains and logs can show that an `Io` failure came from a specific `io::Error`,
    ///     while `Unsupported` and `Audio` have no cause to hand back.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// source(): Error | undefined {
    ///   return this.kind === "Io" ? this.cause : undefined;
    /// }
    /// ```
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        // What:
        //     `match self` yields `Some(cause)` for an `Io` error and `None` for the other variants.
        //     `Some` and `None` are the present and absent cases of `Option`.
        // Why:
        //     Only the `Io` variant has another error inside it to expose as the cause.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return error.kind === "Io" ? error.cause : undefined;
        // ```
        return match self {
            Self::Io(cause) => Some(cause),
            _ => None,
        };
    }
}

/// What:
///     The `impl From<io::Error> for PlayerError` block lets the `?` operator turn an `io::Error` into a `PlayerError`.
///     The conversion wraps the error in `PlayerError::Io` without changing it.
/// Why:
///     File and decoder calls return `io::Result`,
///     and every function here returns `Result<_, PlayerError>`,
///     so `?` needs this conversion to propagate an I/O failure unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fromIo(error: Error): PlayerError { return { kind: "Io", cause: error }; }
/// ```
impl From<io::Error> for PlayerError {
    /// What:
    ///     `from` converts one `io::Error` into `PlayerError::Io(error)`.
    ///     The parameter is owned because the error becomes the payload of the new value.
    /// Why:
    ///     This is the conversion the `?` operator calls automatically on an `io::Error`,
    ///     so callers do not have to wrap every failing file operation by hand.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// from(error: Error): PlayerError { return { kind: "Io", cause: error }; }
    /// ```
    fn from(error: io::Error) -> PlayerError {
        // What:
        //     `Self::Io(error)` constructs the `Io` variant around the converted error.
        //     No trailing semicolon after the return expression means this is the function's value.
        // Why:
        //     The original `io::Error` becomes the visible cause of the player error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: "Io", cause: error };
        // ```
        return Self::Io(error);
    }
}

/// What:
///     The `impl PlayerError` block holds the helper constructors and the one question the engine asks an error.
/// Why:
///     These methods keep error classification and fixed messages beside the error type they build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Static helpers and `isFailedRead` on PlayerError.
/// ```
impl PlayerError {
    /// What:
    ///     `is_failed_read` answers whether an `Io` error means the drive or file stopped being readable,
    ///     as opposed to a damaged or unsupported input,
    ///     cancellation,
    ///     or a retryable interruption.
    ///     `UnexpectedEof`,
    ///     `InvalidData`,
    ///     `InvalidInput`,
    ///     `Unsupported`,
    ///     `Interrupted`,
    ///     and `WouldBlock` answer false;
    ///     every other `io::ErrorKind` answers true.
    ///     The `Self::Io(error) = self` pattern extracts the wrapped error and returns false for other variants.
    /// Why:
    ///     The worker must not treat an unsupported seek or a cancellation as media removal,
    ///     because a failed read pauses the track waiting for the card while an ordinary playback error ends it.
    ///     The excluded categories are the ones a decoder,
    ///     a pipe or a wrapped held file can report
    ///     while the file itself is still present.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isFailedRead(): boolean {
    ///   if (this.kind !== "Io") return false;
    ///   return !["UnexpectedEof", "InvalidData", "InvalidInput", "Unsupported", "Interrupted", "WouldBlock"]
    ///     .includes(this.cause.kind);
    /// }
    /// ```
    pub(crate) fn is_failed_read(&self) -> bool {
        // What:
        //     `let Self::Io(error) = self else { return false; }` matches only the `Io` variant.
        //     When the value is another variant, the `else` block returns false immediately.
        // Why:
        //     Only an I/O error can describe a drive that stopped being readable;
        //     an unsupported seek or an audio-output error must not pause playback as a lost file does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.kind !== "Io") return false;
        // ```
        let Self::Io(error) = self else {
            return false;
        };
        // What:
        //     `error.kind()` returns the broad `io::ErrorKind` category.
        //     `matches!` checks whether that category is in the listed exclusions.
        //     `!` negates the answer, so every category not listed counts as a failed read.
        // Why:
        //     A truncated or malformed file, a refused operation, a retryable interruption,
        //     and the cancellation `WouldBlock` all leave the file itself present;
        //     any other category, such as a device I/O error, is treated as the drive failing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return !EXCLUDED_KINDS.has(error.kind);
        // ```
        return !matches!(
            error.kind(),
            io::ErrorKind::UnexpectedEof
                | io::ErrorKind::InvalidData
                | io::ErrorKind::InvalidInput
                | io::ErrorKind::Unsupported
                | io::ErrorKind::Interrupted
                | io::ErrorKind::WouldBlock
        );
    }

    /// What:
    ///     `no_audio_track` builds the fixed `Unsupported` error used when a file opens
    ///     but has no playable audio stream this reader can select.
    /// Why:
    ///     Opening a picture-only or unrecognised recording is not a broken file,
    ///     and the UI needs the same "no audio track" text from every opening path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const noAudioTrack = () => ({ kind: "Unsupported", message: "no audio track" });
    /// ```
    pub(crate) fn no_audio_track() -> PlayerError {
        // What:
        //     `"no audio track".to_string()` copies the static text into an owned `String` for the variant.
        // Why:
        //     `Unsupported` holds an owned message that can outlive this call,
        //     so the literal must be converted into that owned buffer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: "Unsupported", message: "no audio track".slice() };
        // ```
        return Self::Unsupported("no audio track".to_string());
    }

    /// What:
    ///     `engine_worker_gone` converts a failed channel send into the fixed `Unsupported` error
    ///     saying the engine worker has stopped.
    ///     Its generic parameter `SendFailure` accepts any channel send-error type,
    ///     and the leading underscore on `_failure` marks the value as intentionally unused.
    /// Why:
    ///     The engine sends commands over a channel whose send error carries the unsent message.
    ///     That message is not useful to the UI,
    ///     and only the fact that the worker is gone matters.
    ///     Being generic lets every command channel call this same conversion through `map_err`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const engineWorkerGone = (_failure: unknown) => ({
    ///   kind: "Unsupported",
    ///   message: "engine worker gone",
    /// });
    /// ```
    pub(crate) fn engine_worker_gone<SendFailure>(_failure: SendFailure) -> PlayerError {
        // What:
        //     `Self::Unsupported("engine worker gone".to_string())` wraps a newly allocated
        //     owned message in the unsupported-error variant.
        // Why:
        //     The channel's send error is only the trigger; the UI needs the stable text
        //     describing that the worker is no longer there to receive commands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: "Unsupported", message: "engine worker gone" };
        // ```
        return Self::Unsupported("engine worker gone".to_string());
    }
}
