//! What:
//!  Reading JSON text into the ordered value with serde's streaming deserializer.
//! Why:
//!  `serde_json::Deserializer` yields map entries in the order the text spells them,
//!  and the ordered value keeps that order without a second parser.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // JSON.parse(text)
//! ```

/// Import the ordered JSON value this reader builds.
///
/// What:
///     `GateProfileJson` is the value the visitor constructs.
///     Its sibling `serde_json::Value` would discard object key order.
/// Why:
///     The visitor stores every parsed member in a vector in source order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { GateProfileJson } from './gate-profile-ordered-json.ts';
/// ```
use crate::gate_profile_ordered_json::GateProfileJson;
/// Import the serde deserialization traits and visitor types.
///
/// What:
///     `Deserialize` lets `serde_json::from_str` build our type,
///     `Deserializer` drives one parse,
///     `Visitor` answers each JSON kind,
///     and `MapAccess`/`SeqAccess` walk entries in source order.
///     Its sibling deriving `Deserialize` on an enum would not keep object order.
/// Why:
///     One streaming visitor preserves key order and raises serde's own parse errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse supplies the value and throws SyntaxError on invalid text.
/// ```
use serde::de::{
    Deserialize,
    Deserializer,
    MapAccess,
    SeqAccess,
    Visitor,
};
/// Import formatting for the visitor's expected-value message.
///
/// What:
///     `std::fmt` is Rust's formatting module;
///     `Formatter` receives the human description of what the visitor accepts.
/// Why:
///     `deserialize_any` needs an expecting message for type errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // "Unexpected token" errors are produced by JSON.parse.
/// ```
use std::fmt;

/// Put one parsed member into an object's ordered entry list.
///
/// What:
///     replaces the value of an existing key in place,
///     or appends the new pair;
///     its sibling a plain push would leave a duplicate JSON key twice.
/// Why:
///     `JSON.parse` keeps the last duplicate value at the key's first position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// object[key] = value;
/// ```
fn insert_member(
    entries: &mut Vec<(String, GateProfileJson)>,
    key: String,
    value: GateProfileJson,
) {
    for entry in entries.iter_mut() {
        if entry.0 == key {
            // What: assigning replaces the earlier value at the first key position.
            // Why:  JSON.parse resolves duplicates the same way.
            entry.1 = value;
            return;
        }
    }
    // What: the owned key and value form one new member pair.
    // Why:  a first occurrence appends to the object's insertion order.
    entries.push((key, value));
}

/// What the visitor says it accepts when a type error is reported.
///
/// What:
///     `GateProfileJsonVisitor` constructs every JSON value kind in order.
///     Its sibling a per-type visitor would need separate parse entry points.
/// Why:
///     `serde_json`'s `deserialize_any` lets one visitor read any JSON document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse accepts any JSON value.
/// ```
struct GateProfileJsonVisitor;

/// Visit each JSON kind into one ordered value.
impl<'de> Visitor<'de> for GateProfileJsonVisitor {
    /// The ordered value the visitor constructs.
    type Value = GateProfileJson;

    /// Describe what this visitor accepts in a type error.
    fn expecting(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str("any JSON value");
    }

    /// Build the boolean variant.
    fn visit_bool<E>(
        self,
        value: bool,
    ) -> Result<Self::Value, E> {
        // What: `Ok` wraps the constructed JSON value as a successful parse.
        // Why:  serde's visitor returns a `Result` for every kind.
        return Ok(GateProfileJson::Bool(value));
    }

    /// Build the null variant for JSON's `null`.
    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        // What: `Ok` wraps the null value in the success variant.
        // Why:  JSON `null` is parsed as the unit visit.
        return Ok(GateProfileJson::Null);
    }

    /// Build the null variant when an option-style visitor asks for none.
    fn visit_none<E>(self) -> Result<Self::Value, E> {
        // What: `Ok` wraps the null value in the success variant.
        // Why:  JSON has no other absent kind.
        return Ok(GateProfileJson::Null);
    }

    /// Build a number variant from a signed integer.
    fn visit_i64<E>(
        self,
        value: i64,
    ) -> Result<Self::Value, E> {
        // What: `as f64` converts the integer to JavaScript's double-precision number.
        // Why:  JSON.parse stores every number as a double.
        return Ok(GateProfileJson::Number(value as f64));
    }

    /// Build a number variant from an unsigned integer.
    fn visit_u64<E>(
        self,
        value: u64,
    ) -> Result<Self::Value, E> {
        // What: `as f64` converts the unsigned integer to a double-precision number.
        // Why:  JSON.parse stores every number as a double.
        return Ok(GateProfileJson::Number(value as f64));
    }

    /// Build a number variant from a floating-point number.
    fn visit_f64<E>(
        self,
        value: f64,
    ) -> Result<Self::Value, E> {
        // What: `Ok` wraps the parsed double in the success variant.
        // Why:  JSON numbers with a fraction or exponent arrive here.
        return Ok(GateProfileJson::Number(value));
    }

    /// Build a string variant from borrowed text.
    fn visit_str<E>(
        self,
        value: &str,
    ) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        // What: `to_owned` allocates an owned `String` from the borrowed slice.
        // Why:  the parsed value outlives the parser's borrow.
        return Ok(GateProfileJson::String(value.to_owned()));
    }

    /// Build a string variant from owned text.
    fn visit_string<E>(
        self,
        value: String,
    ) -> Result<Self::Value, E> {
        // What: `Ok` wraps the already owned string in the success variant.
        // Why:  no further copy is needed.
        return Ok(GateProfileJson::String(value));
    }

    /// Build an array variant in source order.
    fn visit_seq<A>(
        self,
        mut sequence: A,
    ) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        // What: `Vec::new` starts an empty owned array of JSON values.
        // Why:  each parsed element pushes in source order.
        let mut items: Vec<GateProfileJson> = Vec::new();
        while let Some(item) = sequence.next_element::<GateProfileJson>()? {
            // What: `push` appends the owned element at the end.
            // Why:  arrays keep source order.
            items.push(item);
        }
        // What: `Ok` wraps the complete array as a parsed value.
        // Why:  serde returns the visitor's value to the caller.
        return Ok(GateProfileJson::Array(items));
    }

    /// Build an object variant with its keys in first-insertion order.
    fn visit_map<A>(
        self,
        mut map: A,
    ) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        // What: `Vec::new` starts an empty owned list of key-value entries.
        // Why:  an ordered list keeps the object's key insertion order.
        let mut entries: Vec<(String, GateProfileJson)> = Vec::new();
        while let Some(key) = map.next_key::<String>()? {
            let value: GateProfileJson = map.next_value::<GateProfileJson>()?;
            // What: `insert_member` replaces a duplicate key in place or appends a new one.
            // Why:  JSON.parse keeps the last duplicate value at the first key position.
            insert_member(&mut entries, key, value);
        }
        // What: `Ok` wraps the complete object as a parsed value.
        // Why:  serde returns the visitor's value to the caller.
        return Ok(GateProfileJson::Object(entries));
    }
}

/// Deserialize any JSON document into the ordered value.
impl<'de> Deserialize<'de> for GateProfileJson {
    /// Drive the visitor through the deserializer's any-value path.
    ///
    /// What:
    ///     calls `deserialize_any` with `GateProfileJsonVisitor`.
    /// Why:
    ///     the JSON kind is only known from the next token,
    ///     so any-value dispatch is used.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// JSON.parse(text)
    /// ```
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        return deserializer.deserialize_any(GateProfileJsonVisitor);
    }
}
