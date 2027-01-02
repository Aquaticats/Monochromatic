//! What:
//!     A refusal sentence naming the file and what is wrong with it.
//! Why:
//!     Every check answers this one error,
//!     so a caller prints its sentence unchanged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // refusal.ts
//! export class RecipeRefusal extends Error {}
//! ```

/// What:
///     `fmt` and its `Display` and `Formatter` names write one value as text.
///     The sibling of the `std::io::Error` of a file failure:
///     that one carries a kind and this one carries a sentence.
/// Why:
///     A refusal is printed by `Display` and needs no other data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: String(error.message).
/// ```
use std::fmt::{
    self,
    Display,
    Formatter,
};

/// What:
///     `struct RecipeRefusal` holds one sentence naming the file and what is wrong.
///     Its sibling is `String`,
///     which would put no shared type on the error edge.
/// Why:
///     Every reader failure crosses one type and `Display` prints it as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecipeRefusal = { readonly message: string };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub struct RecipeRefusal {
    /// The sentence naming the file and what is wrong.
    message: String,
}

/// What:
///     The constructor of `RecipeRefusal`.
/// Why:
///     Code in this crate builds a sentence and hands it over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RecipeRefusal { constructor(message: string) { ... } }
/// ```
impl RecipeRefusal {
    /// What:
    ///     `fn new(message: String) -> RecipeRefusal` wraps one sentence.
    /// Why:
    ///     A check writes `format!` text and returns it as a refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RecipeRefusal(message);
    /// ```
    pub(crate) fn new(message: String) -> RecipeRefusal {
        return RecipeRefusal {
            message,
        };
    }
}

/// What:
///     The `Display` implementation of `RecipeRefusal`.
/// Why:
///     A caller formats the refusal with `to_string` or `{}` and sees its sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // RecipeRefusal.prototype.toString() returns this.message.
/// ```
impl Display for RecipeRefusal {
    /// What:
    ///     `fn fmt` writes the refusal's sentence into the formatter.
    /// Why:
    ///     `to_string` and `{}` both take this path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toString() { return this.message; }
    /// ```
    fn fmt(
        &self,
        formatter: &mut Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "{}", self.message);
    }
}

/// What:
///     The `Error` implementation of `RecipeRefusal`.
/// Why:
///     Callers may use `?` on a reader and keep one error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // RecipeRefusal extends Error.
/// ```
impl std::error::Error for RecipeRefusal {}
