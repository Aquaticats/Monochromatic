//! What:
//!     The single error type of the AAC decoder package,
//!     with no dependency beyond Rust's standard library.
//!     Its variants split failures from normal stream flow:
//!     `Again` means the caller should feed more input before pulling again,
//!     `Eof` means the stream is finished and drained,
//!     and the other variants mean a malformed input or a capability this decoder does not implement.
//! Why:
//!     The decoder is driven one packet at a time by the player,
//!     and an empty packet or a packet still waiting for its header is not a corrupt song.
//!     Keeping flow control in the same type as real errors lets one `?`
//!     carry either result while the caller decides whether to stop playback;
//!     the sibling design with separate error and status types would need two checks at every call.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Result<T> = T | Error;
//! export type Error =
//!   | { kind: 'unimplemented'; what: string }
//!   | { kind: 'eof' }
//!   | { kind: 'again' }
//!   | { kind: 'invalidData'; message: string }
//!   | { kind: 'unsupported'; message: string };
//! ```

/// What:
///     `Result<T>` fixes [`Error`] as the failure type of every fallible function in this package.
///     Its sibling is the full `std::result::Result<T, E>`,
///     which is written out where a function must carry a different error;
///     the short alias saves repeating `Error` everywhere.
/// Why:
///     Every decoder step reports one crate-owned error,
///     so `?` propagates without conversions and callers match one type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: TypeScript throws, so the return type is only `T`.
/// function decodePacket(packet: Uint8Array): Audio
/// ```
pub type Result<T> = std::result::Result<T, Error>;

/// What:
///     `Error` lists every way AAC decoding can stop,
///     including the two normal flow signals `Again` and `Eof`.
///     `#[non_exhaustive]` lets a later version add a variant without breaking code outside this crate;
///     `#[derive(Debug)]` generates the debug print used by `?` and tests.
/// Why:
///     One enum lets every decoder function return the same short `Result`,
///     and a caller can tell a corrupt bitstream from an unsupported feature
///     and from "not enough input yet".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Error =
///   | { kind: 'Unimplemented'; what: string }
///   | { kind: 'Eof' }
///   | { kind: 'Again' }
///   | { kind: 'InvalidData'; message: string }
///   | { kind: 'Unsupported'; message: string };
/// ```
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// What:
    ///     `Unimplemented(&'static str)` marks a listed code path that is scaffolded but not written yet,
    ///     carrying a short fixed label.
    ///     `&'static str` borrows a string literal baked into the binary;
    ///     its sibling `String` would allocate a copy that these fixed labels never need.
    /// Why:
    ///     A log line naming the label points straight at the missing piece without formatting an owned message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Unimplemented', what: 'spectral-resilience' }
    /// ```
    Unimplemented(
        /// What:
        ///     the short fixed label naming the missing piece;
        ///     `&'static str` borrows a literal rather than owning text.
        /// Why:
        ///     a log line can print it without formatting an owned message.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// what: string
        /// ```
        &'static str,
    ),

    /// What:
    ///     `Eof` says the stream has no more input and the decoder is drained.
    /// Why:
    ///     The caller can stop pulling on `Eof` without treating a finished song as an error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Eof' }
    /// ```
    Eof,

    /// What:
    ///     `Again` says more input is required before output can be produced.
    /// Why:
    ///     An empty packet is normal while the caller buffers data,
    ///     and this variant tells it to feed the next packet rather than stop.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Again' }
    /// ```
    Again,

    /// What:
    ///     `InvalidData(String)` reports bytes that are malformed for AAC,
    ///     with an owned `String` explaining what failed to parse.
    ///     `String` owns heap text because the message is built at run time;
    ///     its sibling `&'static str` cannot name a run-time value such as a bad object type.
    /// Why:
    ///     A malformed packet leaves the decoder usable,
    ///     and the caller can log or skip the packet with the reason kept.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'InvalidData', message: 'aac: not an ADTS frame' }
    /// ```
    InvalidData(
        /// What:
        ///     the owned explanation of what failed to parse;
        ///     `String` owns heap text because the message is built at run time.
        /// Why:
        ///     the caller keeps the reason after this call returns.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// message: string
        /// ```
        String,
    ),

    /// What:
    ///     `Unsupported(String)` reports input that is well formed for AAC
    ///     but uses a feature this decoder does not implement,
    ///     with an owned `String` naming the feature.
    ///     `String` owns the formatted description;
    ///     `&'static str` would not fit a message that formats an unexpected object type number.
    /// Why:
    ///     Playback can tell "this file is broken" from "skip or transcode this valid file",
    ///     so the player does not call a supported AAC feature a corrupt file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Unsupported', message: 'aac config: USAC (xHE-AAC) ...' }
    /// ```
    Unsupported(
        /// What:
        ///     the owned name of the AAC feature this decoder does not implement;
        ///     `String` owns the formatted text.
        /// Why:
        ///     the message may include a run-time object type number.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// message: string
        /// ```
        String,
    ),
}

/// What:
///     The inherent methods that build the two message-carrying variants.
/// Why:
///     `?` and explicit checks return the same kinds from many modules,
///     and a constructor keeps the variant name and ownership conversion in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Error {
///   export function invalid(message: string): Error;
///   export function unsupported(message: string): Error;
/// }
/// ```
impl Error {
    /// What:
    ///     `invalid(msg)` builds `Error::InvalidData` from any value that can become a `String`,
    ///     such as a literal or an owned string.
    ///     `impl Into<String>` accepts either without the caller calling `.to_string()` first;
    ///     the sibling `&'static str` parameter would reject a formatted
    ///     message and force an extra allocation at the call site.
    /// Why:
    ///     Most malformed-input checks have one fixed message,
    ///     and this constructor keeps them one short call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function invalid(msg: string): Error {
    ///   return { kind: 'InvalidData', message: msg };
    /// }
    /// ```
    pub fn invalid(msg: impl Into<String>) -> Self {
        // What:     `msg.into()` converts the accepted literal or owned string into the one `String` the variant stores.
        // Why:      The enum owns its message, so the caller's temporary text must move into it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'InvalidData', message: msg };
        // ```
        return Self::InvalidData(msg.into());
    }

    /// What:
    ///     `unsupported(msg)` builds `Error::Unsupported` from a literal or an
    ///     owned string through the same `Into<String>` conversion.
    /// Why:
    ///     An unimplemented AAC tool should point at the tool that was absent,
    ///     and this keeps that error construction as short as a malformed one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function unsupported(msg: string): Error {
    ///   return { kind: 'Unsupported', message: msg };
    /// }
    /// ```
    pub fn unsupported(msg: impl Into<String>) -> Self {
        // What:     `msg.into()` moves the caller's text into an owned `String` inside the variant.
        // Why:      The error may outlive the call that built the message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'Unsupported', message: msg };
        // ```
        return Self::Unsupported(msg.into());
    }
}

/// What:
///     `Display` is Rust's text-formatting trait,
///     the equivalent of `toString()`;
///     this implementation gives each variant the short phrase a log line shows,
///     and `f` is the formatter the caller's `format!` or `{}` passes.
/// Why:
///     Errors are printed by the player's log and by `std::error::Error`,
///     so each state needs one stable,
///     readable sentence instead of the debug representation with variant braces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function display(error: Error): string {
///   switch (error.kind) { /* ... */ }
/// }
/// ```
impl std::fmt::Display for Error {
    /// What:
    ///     `fmt` writes this error's phrase into `f`,
    ///     matching each variant to its words and forwarding the stored message
    ///     for the two message-carrying variants.
    /// Why:
    ///     `{}` on an `Error` and `std::error::Error::to_string` both call this method,
    ///     so one match keeps every printed error consistent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function toString(): string { /* switch on kind */ }
    /// ```
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        // What:     A `match` inspects which variant `self` is and binds its payload; the sibling `if let` checks one variant only, while `match` must cover all five.
        // Why:      Every variant needs its own printed text, and the exhaustive match makes a new variant fail to compile until its message is written.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (self.kind) { /* one arm per variant */ }
        // ```
        match self {
            // What:     `write!(f, ...)` is the formatting macro that writes into `f`; its sibling `writeln!` adds a newline, which a Display phrase must not carry.
            // Why:      The caller decides where the phrase is embedded, so no newline belongs inside it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return format('not yet implemented: ${what}');
            // ```
            Self::Unimplemented(what) => return write!(f, "not yet implemented: {what}"),
            // `Eof` prints the fixed phrase for a drained stream.
            Self::Eof => return write!(f, "end of stream"),
            // `Again` prints the fixed phrase telling the caller more input is needed.
            Self::Again => return write!(f, "more input required"),
            // `InvalidData` prefixes its stored reason with the failure class.
            Self::InvalidData(msg) => return write!(f, "invalid data: {msg}"),
            // `Unsupported` prefixes its stored feature name with the capability class.
            Self::Unsupported(msg) => return write!(f, "unsupported: {msg}"),
        }
    }
}

/// What:
///     Makes `Error` usable as a standard error,
///     so callers can box it,
///     compare its source in a chain,
///     and print it through `std::error::Error`;
///     the sibling `std::error::Error::source` default says there is no inner error,
///     which is true here.
/// Why:
///     The player interfaces with other readers through standard error values,
///     and this empty impl is what lets an `Error` cross that boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every thrown object is an Error; no separate declaration is needed.
/// ```
impl std::error::Error for Error {}
