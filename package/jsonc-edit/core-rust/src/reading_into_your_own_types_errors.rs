//! What:
//! Says why a JSONC text could not be read into a type,
//! and where the reason is.
//! Why:
//! A person who wrote a wrong value finds it by the names of the keys around it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class JsoncShapeError extends Error { path: JsoncPathSegment[] }
//! type JsoncReadError = { kind: 'syntax'; position: JsoncPosition; message: string } | { kind: 'shape'; error: JsoncShapeError };
//! ```

/// What:
/// One step of a way into a document:
/// a key or a position in a list.
/// Why:
/// The way to a wrong value is a list of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { JsoncPathSegment } from './path';
/// ```
use crate::path::JsoncPathSegment;

/// What:
/// A line and a column in a text.
/// Why:
/// Broken syntax has no keys to name,
/// so its place is given this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { JsoncPosition } from './span';
/// ```
use crate::span::JsoncPosition;

/// What:
/// A value that does not fit the type it is read into,
/// and the way to that value from where reading began.
/// Why:
/// `hold` and `rewrite.with` can be searched for,
/// and they stay right when lines are added in front of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class JsoncShapeError extends Error { path: JsoncPathSegment[]; message: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JsoncShapeError {
    /// The keys and positions that lead to the value,
    /// from the outside in.
    /// Empty when the outermost value itself is wrong.
    pub path: Vec<JsoncPathSegment>,
    /// What is wrong with the value.
    pub message: String,
}

/// What the readers do with an error on its way out.
impl JsoncShapeError {
    /// What:
    /// Adds the step that leads to the value in which the error happened.
    /// `mut self` takes the error over and may change it.
    /// Why:
    /// The innermost reader only knows what is wrong,
    /// and every reader around it knows one more key.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// inside(segment: JsoncPathSegment): JsoncShapeError
    /// ```
    pub(crate) fn inside(
        mut self,
        segment: JsoncPathSegment,
    ) -> JsoncShapeError {
        // Outer steps come later and belong in front.
        // The parser allows 512 steps at most,
        // so moving the others up costs nothing that matters.
        self.path.insert(0, segment);
        return self;
    }
}

/// What:
/// Writes the way to the value and what is wrong with it,
/// such as `rules[2].hold: ...`.
/// Why:
/// Most callers print an error without looking into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString(): string
/// ```
impl std::fmt::Display for JsoncShapeError {
    /// Writes the place and then the message.
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        let mut way = String::new();
        for segment in &self.path {
            match segment {
                JsoncPathSegment::Key {
                    key,
                } => {
                    if !way.is_empty() {
                        way.push('.');
                    }
                    way.push_str(key);
                }
                JsoncPathSegment::Index {
                    index,
                } => way.push_str(&format!("[{index}]")),
            }
        }
        if way.is_empty() {
            return formatter.write_str(&self.message);
        }
        return write!(formatter, "{way}: {}", self.message);
    }
}

/// Lets callers hand the error on like any other.
impl std::error::Error for JsoncShapeError {}

/// What:
/// Lets `serde` make this error out of its own words.
/// `serde` is the usual library for turning data into types in Rust:
/// a type says what it consists of,
/// and any format can fill it in.
/// Why:
/// The types being read report a missing key or a wrong value themselves,
/// and they do it through this one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// static custom(message: string): JsoncShapeError
/// ```
impl serde::de::Error for JsoncShapeError {
    /// The way is still empty;
    /// the readers around the value add to it.
    fn custom<T: std::fmt::Display>(message: T) -> JsoncShapeError {
        return JsoncShapeError {
            path: Vec::new(),
            message: message.to_string(),
        };
    }
}

/// What:
/// Why a text could not be read into a type.
/// Why:
/// A text with broken syntax has no keys yet,
/// so that kind says a line and the other kind says a way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsoncReadError =
///   | { kind: 'syntax'; position: JsoncPosition; message: string }
///   | { kind: 'shape'; error: JsoncShapeError };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum JsoncReadError {
    /// The text is not valid JSONC.
    Syntax {
        /// Where the parser stopped.
        position: JsoncPosition,
        /// What it met there.
        message: String,
    },
    /// The text is valid and holds something else than the type expects.
    Shape {
        /// Which value does not fit and why.
        error: JsoncShapeError,
    },
}

/// Writes the line or the way first,
/// and then what is wrong.
impl std::fmt::Display for JsoncReadError {
    /// Writes the place and then the message.
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return match self {
            JsoncReadError::Syntax {
                position,
                message,
            } => write!(
                formatter,
                "line {}, column {}: {message}",
                position.line, position.column
            ),
            JsoncReadError::Shape {
                error,
            } => write!(formatter, "{error}"),
        };
    }
}

/// Gives the inner error to callers that follow such chains.
impl std::error::Error for JsoncReadError {
    /// Broken syntax has nothing further behind it.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        return match self {
            JsoncReadError::Syntax {
                ..
            } => None,
            JsoncReadError::Shape {
                error,
            } => Some(error),
        };
    }
}
