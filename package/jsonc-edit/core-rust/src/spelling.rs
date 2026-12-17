//! What:
//! A text and a number as they stand in a document.
//! Why:
//! Both are kept in their spelling alone.
//! What the spelling means is worked out when somebody asks,
//! so parsing a document costs nothing for the parts nobody looks at,
//! and the spelling and its meaning can never disagree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class JsoncText { readonly spelling: string; decoded(): string; units(): number[] }
//! class JsoncNumber { readonly spelling: string; identity(): JsoncNumberIdentity }
//! ```

/// What:
/// A text that is lent when it can be and owned when it must be.
/// `Cow::Borrowed` points into something that is there already,
/// and `Cow::Owned` holds a text of its own.
/// Why:
/// A text without escapes stands in its spelling as it is,
/// so nothing has to be copied to read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: a TS engine shares strings by itself.
/// ```
use std::borrow::Cow;
/// What:
/// The error of a text that Rust cannot hold.
/// Why:
/// JSON allows half of a surrogate pair,
/// and `String` does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FromUtf16Error extends Error {}
/// ```
use std::string::FromUtf16Error;

/// What:
/// The failures of a spelling that is no JSON.
/// Why:
/// A spelling from a caller is checked once,
/// when it becomes a text or a number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { JsoncNumberError, JsoncParseError } from './error';
/// ```
use crate::error::{
    JsoncNumberError,
    JsoncParseError,
};
/// What:
/// The exact value of a number.
/// Why:
/// It is worked out from the spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JsoncNumberIdentity } from './number';
/// ```
use crate::number::JsoncNumberIdentity;
/// What:
/// Functions between the spelling of a text and its code units.
/// Why:
/// They are the only place that knows the escapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decodeQuoted, encodeQuoted } from './textUnits';
/// ```
use crate::text_units::{
    decode_quoted,
    encode_quoted,
};

/// What:
/// A JSON text in its spelling,
/// with both quote characters.
/// `Box<str>` is a text that never grows;
/// its sibling `String` can,
/// and takes up more room for that.
/// Why:
/// A document holds thousands of these,
/// so their size decides how fast it is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class JsoncText { private constructor(readonly spelling: string) {} }
/// ```
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct JsoncText {
    /// The spelling,
    /// which is known to be one whole JSON text.
    spelling: Box<str>,
}

/// Making a text and asking what it says.
impl JsoncText {
    /// What:
    /// Takes over a spelling that the scanner has checked.
    /// Why:
    /// Checking it a second time would double the work.
    pub(crate) fn from_checked(spelling: &str) -> JsoncText {
        return JsoncText {
            spelling: Box::from(spelling),
        };
    }

    /// What:
    /// Makes a text from its spelling,
    /// with the quote characters.
    /// Why:
    /// The escapes in it stay as they were written.
    ///
    /// # Errors
    /// Returns the scanner's failure when the token is not one complete quoted JSON text.
    pub fn from_token(spelling: &str) -> Result<JsoncText, JsoncParseError> {
        decode_quoted(spelling)?;
        return Ok(JsoncText::from_checked(spelling));
    }

    /// What:
    /// Makes a text from its code units.
    /// Why:
    /// This is the only way to make one with half of a surrogate pair without writing escapes.
    pub fn from_units(units: &[u16]) -> JsoncText {
        return JsoncText {
            spelling: encode_quoted(units).into_boxed_str(),
        };
    }

    /// What:
    /// Makes a text from a Rust text.
    /// Why:
    /// Nobody should have to write escapes by hand.
    pub fn from_decoded(text: &str) -> JsoncText {
        let units: Vec<u16> = text.encode_utf16().collect();
        return JsoncText::from_units(&units);
    }

    /// What:
    /// Gives the spelling with both quote characters.
    /// Why:
    /// A text that nobody changed is written back the way it was.
    pub fn spelling(&self) -> &str {
        return &self.spelling;
    }

    /// What:
    /// Gives the text between the quote characters when it stands for itself.
    /// Why:
    /// Every escape starts with a backslash,
    /// so a text without one needs no decoding.
    fn plain(&self) -> Option<&str> {
        if self.spelling.contains('\\') {
            return None;
        }
        return self.spelling.get(1..self.spelling.len() - 1);
    }

    /// What:
    /// Gives the code units that the text consists of.
    /// Why:
    /// They can hold half of a surrogate pair.
    pub fn units(&self) -> Vec<u16> {
        if let Some(plain) = self.plain() {
            return plain.encode_utf16().collect();
        }
        let Ok(units) = decode_quoted(&self.spelling) else {
            unreachable!("a JsoncText holds a spelling that was checked");
        };
        return units;
    }

    /// What:
    /// Gives the text as Rust text.
    /// Why:
    /// This is what nearly every reader wants.
    ///
    /// # Errors
    /// Returns an error when the text holds half of a surrogate pair.
    pub fn decoded(&self) -> Result<Cow<'_, str>, FromUtf16Error> {
        if let Some(plain) = self.plain() {
            return Ok(Cow::Borrowed(plain));
        }
        return String::from_utf16(&self.units()).map(Cow::Owned);
    }

    /// What:
    /// Whether the text says exactly this.
    /// Why:
    /// Looking up a key compares many texts and needs none of them decoded.
    pub fn is(
        &self,
        text: &str,
    ) -> bool {
        // The quotes around a spelling are one byte each.
        let inner: &str = &self.spelling[1..self.spelling.len() - 1];
        // An escape takes more bytes than the character it stands for.
        // So a spelling that is no longer than the text can only be equal without any escape,
        // and a longer one only with at least one.
        if inner.len() <= text.len() {
            return inner == text && !inner.contains('\\');
        }
        return inner.contains('\\') && self.units().into_iter().eq(text.encode_utf16());
    }
}

/// What:
/// A JSON number in its spelling.
/// Why:
/// `1.50` is written back as `1.50`,
/// and nothing is rounded on the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class JsoncNumber { private constructor(readonly spelling: string) {} }
/// ```
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct JsoncNumber {
    /// The spelling,
    /// which is known to be one whole JSON number.
    spelling: Box<str>,
}

/// Making a number and asking for its value.
impl JsoncNumber {
    /// What:
    /// Makes a number from its spelling.
    /// Why:
    /// A document can then never hold a number that is no JSON.
    ///
    /// # Errors
    /// Returns which part of the grammar the token breaks.
    pub fn from_token(spelling: &str) -> Result<JsoncNumber, JsoncNumberError> {
        JsoncNumberIdentity::check_token(spelling)?;
        return Ok(JsoncNumber {
            spelling: Box::from(spelling),
        });
    }

    /// What:
    /// Gives the spelling.
    /// Why:
    /// A number that nobody changed is written back the way it was.
    pub fn spelling(&self) -> &str {
        return &self.spelling;
    }

    /// What:
    /// Gives the exact value.
    /// Why:
    /// `1`,
    /// `1.0` and `1e0` have the same one.
    pub fn identity(&self) -> JsoncNumberIdentity {
        let Ok(identity) = JsoncNumberIdentity::from_token(&self.spelling) else {
            unreachable!("a JsoncNumber holds a spelling that was checked");
        };
        return identity;
    }
}
