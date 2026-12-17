//! What:
//! Reads JSONC into types of your own.
//! Why:
//! A program with a configuration file wants its own types filled in,
//! and an error that names the key for whoever wrote the file,
//! without walking through a document by itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function parseJsoncAs<T>(source: string): T;
//! function jsoncValueAs<T>(value: JsoncValue): T;
//! ```

/// What:
/// The promise of a type that it can be read and keeps nothing of what it was read from.
/// Types get it from `#[derive(serde::Deserialize)]`.
/// Why:
/// The document is gone when these functions return,
/// so the type must not point into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: every TS value owns what it holds.
/// ```
use serde::de::DeserializeOwned;

/// What:
/// The parser.
/// Why:
/// Every text is parsed by the one parser of this crate,
/// so the same files are valid everywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseJsonc } from './parse';
/// ```
use crate::parse::parse_jsonc;

/// What:
/// The reader that hands a value to `serde`.
/// Why:
/// Both functions here only differ in where the value comes from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JsoncReader } from './reading_into_your_own_types_deserializer';
/// ```
use crate::reading_into_your_own_types_deserializer::JsoncReader;

/// What:
/// The errors of reading.
/// Why:
/// One of them has a way to the wrong value and the other a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JsoncReadError, JsoncShapeError } from './reading_into_your_own_types_errors';
/// ```
use crate::reading_into_your_own_types_errors::{
    JsoncReadError,
    JsoncShapeError,
};

/// What:
/// A function that turns a distance from the start of a text into a line and a column.
/// Why:
/// The parser counts bytes and a person counts lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { jsoncPositionAt } from './span';
/// ```
use crate::span::jsonc_position_at;

/// What:
/// A parsed value.
/// Why:
/// It can be read into a type long after it was parsed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { JsoncValue } from './value';
/// ```
use crate::value::JsoncValue;

/// What:
/// Parses a JSONC text and reads it into a type.
/// Why:
/// This is all that a program with a configuration file needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseJsoncAs<T>(source: string): T
/// ```
///
/// # Errors
/// [`JsoncReadError::Syntax`] when the text is not valid JSONC,
/// and [`JsoncReadError::Shape`] when it holds something else than the type expects.
pub fn parse_jsonc_as<T: DeserializeOwned>(source: &str) -> Result<T, JsoncReadError> {
    let value = match parse_jsonc(source) {
        Ok(parsed) => parsed,
        Err(error) => {
            return Err(JsoncReadError::Syntax {
                position: jsonc_position_at(source, error.offset),
                message: error.message,
            });
        }
    };
    return jsonc_value_as(&value).map_err(|error| {
        return JsoncReadError::Shape {
            error,
        };
    });
}

/// What:
/// Reads a value that was parsed already into a type.
/// Why:
/// A part that was kept as a [`JsoncValue`] can be read on its own,
/// so a mistake in it says nothing about the other parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function jsoncValueAs<T>(value: JsoncValue): T
/// ```
///
/// # Errors
/// [`JsoncShapeError`] with the way to the value that does not fit the type.
pub fn jsonc_value_as<T: DeserializeOwned>(value: &JsoncValue) -> Result<T, JsoncShapeError> {
    return T::deserialize(JsoncReader {
        value,
    });
}
