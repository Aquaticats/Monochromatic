//! What:
//!     Reading stored JSON numbers and texts leniently.
//! Why:
//!     A stored record with a missing or mistyped field reads as zero or empty text,
//!     as today's reader answers it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! typeof value === 'number' ? value : 0;
//! ```

/// Import the deserializer traits the lenient readers pull a JSON value through.
/// What:
///     `Deserialize` reads a value through a format,
///     and `Deserializer` is that format's side of the trait.
///     Their sibling is the serializer pair,
/// which only writes.
/// Why:
///     The lenient field readers below take the JSON value first,
///     then answer zero or empty text for a field of the wrong kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a field reader over an unknown JSON value
/// ```
use serde::{
    Deserialize as _,
    Deserializer,
};

/// What:
///     Read one stored number field,
///     answering zero for a missing or non-numeric one.
/// Why:
///     A stored record written by this program always carries its numbers,
///     and a foreign field reads as zero as today's reader answers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value === 'number' ? value : 0;
/// ```
pub(crate) fn as_number_or_zero<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    return match value.as_f64() {
        Some(number) => Ok(number),
        None => Ok(0.0),
    };
}

/// What:
///     Read one stored optional number field,
///     absent for a missing or non-numeric one.
/// Why:
///     Optional spans stay absent when the stored record did not carry a number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value === 'number' ? value : undefined;
/// ```
pub(crate) fn as_optional_number<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    return Ok(value.as_f64());
}

/// What:
///     Read one stored text field,
///     answering empty text for a missing or non-text one.
/// Why:
///     A stored record's date,
///     kind and provider read as empty words
///     rather than failing the whole list,
///     as today's reader answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value === 'string' ? value : '';
/// ```
pub(crate) fn as_text_or_empty<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    return match value.as_str() {
        Some(text) => Ok(String::from(text)),
        None => Ok(String::new()),
    };
}

/// What:
///     Read one stored optional text field,
///     absent for a missing or non-text one.
/// Why:
///     An optional rental or size name stays absent when the stored record carried no text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value === 'string' ? value : undefined;
/// ```
pub(crate) fn as_optional_text<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    return Ok(value.as_str().map(String::from));
}

/// What:
///     Read one stored whole-number field,
///     answering zero for a missing or non-numeric one.
/// Why:
///     The record version reads as zero when the stored record carried no number for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value === 'number' ? value : 0;
/// ```
pub(crate) fn as_whole_or_zero<'de, D>(deserializer: D) -> Result<u64, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    return match value.as_f64() {
        Some(number) => Ok(number as u64),
        None => Ok(0),
    };
}

/// What:
///     Read one stored optional object,
///     absent when it is missing,
///     not an object,
///     or does not read as its type.
/// Why:
///     A stored cost or size of the wrong kind stays absent
///     rather than failing the whole record,
///     as today's reader answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the object when present and readable, else undefined
/// ```
pub(crate) fn as_optional_value<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: serde::de::DeserializeOwned,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    return Ok(serde_json::from_value(value).unwrap_or_default());
}
