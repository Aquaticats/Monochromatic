//! What:
//!     The refusal type of this crate:
//!     every way a caller can hand the collection something it cannot hold or search.
//! Why:
//!     A width of zero,
//!     a vector of another width,
//!     a number that is not finite,
//!     an all-zero vector,
//!     an unknown query index and too few threads each have one answer the caller can match on,
//!     and printing it says what was wrong in plain words.

/// What:
///     `std::fmt` is the standard library's text-formatting module;
///     `fmt::Display` is the trait a type implements to say how it prints,
///     and `fmt::Formatter` is the writer `fmt` hands to that implementation.
///     Its siblings are `fmt::Debug` (the programmer-facing form) and `fmt::Write` (writing into a buffer).
/// Why:
///     An error that a caller prints or puts under another error needs `Display`,
///     and the standard error trait requires it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import needed: every Error has a `message` string and `toString()`.
/// ```
use std::fmt;

/// What:
///     `Error` is the closed list of refusals this crate returns.
///     It has owned numbers only,
///     so cloning one copies its numbers and calls nothing.
/// Why:
///     Every refusal is a named case with the numbers that explain it,
///     so a caller can match the case without reading the printed sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Error =
///   | { kind: 'zero-width' }
///   | { kind: 'wrong-width'; expected: number; got: number }
///   | { kind: 'not-finite'; position: number }
///   | { kind: 'all-zero' }
///   | { kind: 'unknown-query'; index: number }
///   | { kind: 'zero-threads' }
///   | { kind: 'too-large' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
    /// What:
    ///     A collection was asked to hold vectors of width zero.
    /// Why:
    ///     A vector with no numbers has no direction and no cosine similarity.
    ZeroWidth,
    /// What:
    ///     One added vector held `got` numbers where this collection needs `expected`.
    ///     The siblings a reader might expect are a bare number and no fields;
    ///     the two numbers are named so the message can state both widths.
    /// Why:
    ///     Every row of the one block uses the collection's width,
    ///     so the caller learns which width was expected and which it passed.
    WrongWidth {
        /// The width every vector of this collection has.
        expected: usize,
        /// The width of the refused vector.
        got: usize,
    },
    /// What:
    ///     The number at `position` was NaN or infinite.
    /// Why:
    ///     Dividing by the largest absolute number cannot give a signed byte for it,
    ///     and the position lets the caller find the bad input.
    NotFinite {
        /// The zero-based place of the refused number in the vector.
        position: usize,
    },
    /// What:
    ///     Every number of the refused vector was zero.
    /// Why:
    ///     Scaling by its largest absolute number would divide by zero,
    ///     and a zero vector has no direction to compare.
    AllZero,
    /// What:
    ///     A query asked for vector `index`,
    ///     which the collection does not hold.
    /// Why:
    ///     Search answers name stored vectors,
    ///     and an index outside the collection could never name one.
    UnknownQuery {
        /// The refused query index.
        index: usize,
    },
    /// What:
    ///     The caller asked for zero threads.
    /// Why:
    ///     A search needs at least one thread to run,
    ///     and treating zero as one would quietly ignore the caller's choice.
    ZeroThreads,
    /// What:
    ///     The requested width times the requested vector count does not fit in one address space.
    /// Why:
    ///     The collection refuses the allocation before asking the allocator for a size it cannot represent.
    TooLarge,
}

/// What:
///     `impl fmt::Display for Error` teaches `{}` and `.to_string()` how to print each refusal.
///     `match self` picks the variant and the arm's `write!` fills the formatter.
/// Why:
///     The text names the affected width,
///     position or index in plain words,
///     so a person sees what to change without decoding an error code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toString(this: Error): string {
///   switch (this.kind) { /* one sentence per kind */ }
/// }
/// ```
impl fmt::Display for Error {
    /// What:
    ///     `fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result`
    ///     writes the sentence of one refusal into `formatter`.
    ///     `&self` borrows the error and `&mut` lends the formatter for writing.
    /// Why:
    ///     The `Display` trait requires exactly this method.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function toString(error: Error): string { /* switch on error.kind */ }
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What:     `match self` reads which named case this error is; the arm patterns borrow its fields.
        // Why:      Each case needs its own sentence and its own numbers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (error.kind) { case 'wrong-width': return `...${error.expected}...`; }
        // ```
        return match self {
            // What:     `Error::ZeroWidth =>` prints the width-zero sentence.
            // Why:      The caller learns the one thing to change.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'a vector collection needs a width of at least one number';
            // ```
            Error::ZeroWidth => {
                formatter.write_str("a vector collection needs a width of at least one number")
            }
            // What:     The arm binds both width numbers from the variant and prints them.
            // Why:      Showing both widths tells the caller which collection and which vector disagree.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return `vector has ${error.got} numbers, but this collection holds vectors of ${error.expected} numbers`;
            // ```
            Error::WrongWidth {
                expected,
                got,
            } => write!(
                formatter,
                "vector has {got} numbers, but this collection holds vectors of {expected} numbers"
            ),
            // What:     The arm binds the position and says the number there is not finite.
            // Why:      The position is the only place the caller can look to fix the input.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return `number at position ${error.position} is not finite (NaN or infinite)`;
            // ```
            Error::NotFinite {
                position,
            } => write!(
                formatter,
                "number at position {position} is not finite (NaN or infinite)"
            ),
            // What:     Prints the sentence for a vector whose numbers are all zero.
            // Why:      The direction and its scale both need a nonzero number.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'vector is all zero, so it has no direction to compare';
            // ```
            Error::AllZero => {
                formatter.write_str("vector is all zero, so it has no direction to compare")
            }
            // What:     The arm binds the refused index and names it.
            // Why:      The caller can see which query was outside the collection.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return `query index ${error.index} is outside this collection`;
            // ```
            Error::UnknownQuery {
                index,
            } => write!(formatter, "query index {index} is outside this collection"),
            // What:     Prints the sentence for a thread count of zero.
            // Why:      The caller learns to pass at least one thread.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'a search needs at least one thread';
            // ```
            Error::ZeroThreads => formatter.write_str("a search needs at least one thread"),
            // What:     Prints the sentence for an allocation size that does not fit.
            // Why:      The caller learns to ask for a smaller width or count.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'the requested width and vector count do not fit in memory';
            // ```
            Error::TooLarge => {
                formatter.write_str("the requested width and vector count do not fit in memory")
            }
        };
    }
}

/// What:
///     `impl std::error::Error for Error {}` marks `Error` as a standard error value.
/// Why:
///     A caller can then return it from a function with `?` beside other boxed errors,
///     because the standard trait is what the `?` conversion asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every thrown Error is an instance of Error.
/// ```
impl std::error::Error for Error {}
