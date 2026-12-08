//! What:
//! What the check of a chosen program answers when it hands back no program:
//! the system would not open the file,
//! the file names this program itself,
//! or the file is,
//! or leads to,
//! a shadow,
//! and the one line each of those answers is printed as.
//! Why:
//! Three states are repaired by three different sentences,
//! and a bare sentence cannot tell them apart.
//! Kept as a value rather than a text,
//! the answer is what chooses the repair,
//! so no caller reads words back to guess where they came from.
//! Split out of `real_binary.rs`,
//! which still makes these answers and re-exports the type,
//! so the path a caller names is the one it named before.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // real_binary/check_refusal.ts
//! export type CheckRefusal = { kind: 'not-opened'; error: Error } | { kind: 'this-program-itself'; sentence: string } | { kind: 'leads-to-shadow'; sentence: string };
//! ```

/// Imports the error type the refusal about an unopened file carries,
/// with its family of failure kept whole.
/// Why:
/// The sentence about what to do is chosen by that family:
/// a file that is not there,
/// a mode that denies it,
/// and a descriptor shortage are three different states.
/// The siblings a reader might expect are `String`,
/// which the check answered before and keeps no family,
/// and `std::io::ErrorKind`,
/// which keeps the family and no words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import: `Error` is the standard error type.
/// ```
use std::io::Error;

/// What:
/// `pub enum CheckRefusal` says why the check of a chosen program handed back no program:
/// the system would not open the file,
/// the file names this program itself,
/// or the file is,
/// or leads to,
/// a shadow.
/// Why:
/// The three states are repaired by three different sentences,
/// and a bare sentence cannot tell them apart:
/// a caller that read the text back to guess would hold a second rule that can disagree with this one.
/// The open's own error keeps its family,
/// so a file that is no longer there reaches the sentence about a program that is gone,
/// which a sentence with no family cannot do
/// (`package/cargo-shadow/cli/src/refused_start.rs`,
/// `the_what_to_do_after_the_check_refused`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckRefusal =
///   | { kind: 'not-opened'; error: Error }
///   | { kind: 'this-program-itself'; sentence: string }
///   | { kind: 'leads-to-shadow'; sentence: string };
/// ```
#[derive(Debug)]
pub enum CheckRefusal {
    /// What:
    /// `NotOpened { error }` is the file the system would not open,
    /// with the error's own family kept in it.
    /// Why:
    /// The family chooses the repair,
    /// and the error's text is the whole first line a person reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'not-opened'; error: Error }
    /// ```
    NotOpened {
        /// What the open answered,
        /// whose message names the path and what the system found there.
        error: Error,
    },
    /// What:
    /// `ThisProgramItself { sentence }` is a path that named this very program at the moment of the start.
    /// Why:
    /// That is the window a swap opens,
    /// and the way out of it is the way out of any shadow on PATH,
    /// so the sentence is kept for the first line and the repair is chosen by the shape.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'this-program-itself'; sentence: string }
    /// ```
    ThisProgramItself {
        /// The sentence naming the path and what was found,
        /// owned because the check has nothing left to lend it from.
        sentence: String,
    },
    /// What:
    /// `LeadsToShadow { sentence }` is a file that is another shadow,
    /// or a launcher whose record leads to one.
    /// Why:
    /// It is the state a person repairs on `PATH`,
    /// and the sentence names which shadow was found.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'leads-to-shadow'; sentence: string }
    /// ```
    LeadsToShadow {
        /// The sentence naming the path and the shadow behind it,
        /// owned because the check has nothing left to lend it from.
        sentence: String,
    },
}

/// What:
/// `impl Display for CheckRefusal` prints the refusal as the one line a person reads,
/// in the words this check answered before the shape became a value.
/// Why:
/// The first line of a refusal is this sentence,
/// and three callers that only want the words (the install step's runner among them) print it as they did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describe(refusal: CheckRefusal): string {
///   return refusal.kind === 'not-opened' ? String(refusal.error) : refusal.sentence;
/// }
/// ```
impl std::fmt::Display for CheckRefusal {
    /// What:
    /// `fn fmt(&self, formatter)` writes the system's own text for an unopened file,
    /// or the sentence about this program or about a shadow.
    /// Why:
    /// Every caller's first line is this text,
    /// and it names the path once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(`{refusal.error}`) or write(refusal.sentence)
    /// ```
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        // What:     `match self` picks the text this shape owns; `write!` hands it to the formatter.
        // Why:      The open's error carries its own words, and the other two shapes carry a sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (refusal.kind) { case 'not-opened': return write(refusal.error); default: return write(refusal.sentence); }
        // ```
        return match self {
            CheckRefusal::NotOpened {
                error,
            } => write!(formatter, "{error}"),
            CheckRefusal::ThisProgramItself {
                sentence,
            } => write!(formatter, "{sentence}"),
            CheckRefusal::LeadsToShadow {
                sentence,
            } => write!(formatter, "{sentence}"),
        };
    }
}

/// What:
/// `impl std::error::Error for CheckRefusal` makes the refusal an error type of its own.
/// Why:
/// A start hands its failure back as `std::io::Error`,
/// and the refusal rides inside it as this value so the caller prints it as the check's own state
/// (`package/cargo-shadow/cli/src/shim.rs`,
/// `run_program`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CheckRefusal extends Error {}
/// ```
impl std::error::Error for CheckRefusal {}

/// What:
/// `impl From<CheckRefusal> for String` turns a refusal into the sentence a caller that reports text prints.
/// Why:
/// The install step's runner answers `Err(String)` and reaches the check through `?`,
/// so this conversion keeps its signature while the check answers a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `String(refusal)`.
/// ```
impl From<CheckRefusal> for String {
    /// What:
    /// `fn from(refusal: CheckRefusal) -> String` reads the refusal's one line.
    /// Why:
    /// A caller that keeps only text keeps exactly the words the shape printed before.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return String(refusal);
    /// ```
    fn from(refusal: CheckRefusal) -> String {
        // What:     `.to_string()` formats the refusal through its `Display`, which is the line a person read before.
        // Why:      One spelling of the words, in `fmt` above.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return String(refusal);
        // ```
        return refusal.to_string();
    }
}
