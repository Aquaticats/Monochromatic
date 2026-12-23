//! What:
//!  Ordered JSON values and JavaScript-style number writing for the evidence and report documents.
//! Why:
//!  the reference `JSON.parse` and `JSON.stringify` keep object key insertion order
//!  and print whole numbers without a trailing `.0`,
//!  while the default JSON map sorts keys and Rust's float writer adds `.0`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.parse(line); JSON.stringify(document, undefined, 2);
//! ```

/// What:
///  `Serialize`,
///  `Serializer`,
///  `SerializeMap`,
///  `SerializeSeq` and `Deserialize` build the ordered value.
///  Their sibling `serde_json::Value` sorts object keys and is therefore not used here.
/// Why:
///  evidence records and report numbers must keep the reference order and spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Serialize, Deserialize } from 'serde';
/// ```
use serde::de::{
    MapAccess,
    SeqAccess,
    Visitor,
};
/// What:
///  `SerializeMap`,
///  `SerializeSeq` and `Serializer` are serde's writing side:
///  a serializer is told the kind of value and hands back a writer for a JSON object,
///  a JSON array or a single value.
///  Their sibling `SerializeStruct` writes a fixed record and is kept for the report wrappers.
/// Why:
///  `JsonValue` writes objects and arrays in their stored order through these trait objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Serializer { serializeMap(): SerializeMap; serializeSeq(): SerializeSeq }
/// ```
use serde::ser::{
    SerializeMap,
    SerializeSeq,
    Serializer,
};
/// What:
///  `Deserialize` and `Serialize` are serde's two traits for a value's JSON text:
///  `Deserialize` rebuilds a value from JSON,
///  `Serialize` writes it back out.
/// Why:
///  `JsonValue` implements both so a captured line parses and re-serializes to the same bytes.
///  A derive macro would not do here because the enum's variant names are not JSON's value kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(line); JSON.stringify(value)
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// What:
///  `fmt` lets a number visitor describe its expected types.
/// Why:
///  deserialization errors mention the accepted JSON kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse error
/// ```
use std::fmt;

/// What:
///  `MAX_SAFE_INTEGER` is the largest integer a JavaScript number represents exactly.
/// Why:
///  an integral float within this range prints as an integer in `JSON.stringify`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_SAFE_INTEGER = 9_007_199_254_740_992;
/// ```
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_992.0;

/// What:
///  `JsFloat` writes one floating-point number the way `JSON.stringify` writes a JavaScript number.
/// Why:
///  integral measurements print as `51` rather than `51.0`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(51.0) // "51"
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JsFloat(
    /// The double whose whole-valued spelling drops the trailing `.0`.
    pub f64,
);

/// What:
///  `impl Serialize for JsFloat` writes an integer when the value is exact and integral,
///  otherwise a decimal float.
/// Why:
///  the recorded report document has no trailing zero fractions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value)
/// ```
impl Serialize for JsFloat {
    /// What:
    ///  Serialize the number in the JavaScript spelling.
    /// Why:
    ///  the report document's bytes depend on this choice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return JSON.stringify(this.value);
    /// ```
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        // What: Test whether the value is finite, whole and inside the exact integer range.
        // Why:  only those values print as integers without changing their value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (Number.isInteger(value) && Math.abs(value) <= Number.MAX_SAFE_INTEGER) return JSON.stringify(value);
        // ```
        if self.0.is_finite()
            && self.0.fract() == 0.0
            && self.0.abs() <= MAX_SAFE_INTEGER
        {
            // What: Cast the whole value to a 64-bit signed integer.
            // Why:  serde writes integers without a decimal point.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return String(Math.trunc(value));
            // ```
            let whole: i64 = self.0 as i64;
            return serializer.serialize_i64(whole);
        }
        // What: Write a fractional or non-finite number through the float serializer.
        // Why:  the value keeps its fractional digits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return JSON.stringify(value);
        // ```
        return serializer.serialize_f64(self.0);
    }
}

/// What:
///  `JsonValue` is a JSON value whose object members stay in input order.
///       It owns its strings and lists (siblings `&str`,
///  `&[JsonValue]`) because parsed records outlive the line text.
/// Why:
///  `JSON.stringify(JSON.parse(line))` keeps member insertion order and JS number spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsonValue = null | boolean | number | string | JsonValue[] | { [key: string]: JsonValue };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum JsonValue {
    /// JSON null.
    Null,
    /// JSON boolean.
    Bool(
        /// The true or false value as read.
        bool,
    ),
    /// JSON number as a JavaScript double.
    Number(
        /// The number as the double JavaScript keeps,
        /// so a whole value still prints without a fraction.
        f64,
    ),
    /// JSON string.
    String(
        /// The text as an owned string,
        /// because a parsed value outlives the line it was read from.
        String,
    ),
    /// JSON array in order.
    Array(
        /// The items in the order they appeared,
        /// since a reordered array would change the document's bytes.
        Vec<JsonValue>,
    ),
    /// JSON object with members in insertion order.
    Object(
        /// The name and value pairs in the order they appeared,
        /// so serializing keeps the member insertion order.
        Vec<(String, JsonValue)>,
    ),
}

/// What:
///  `impl Serialize for JsonValue` writes members and arrays in their stored order and numbers as `JsFloat`.
/// Why:
///  evidence replay and serialization keep the reference bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value)
/// ```
impl Serialize for JsonValue {
    /// What:
    ///  Serialize one ordered JSON value.
    /// Why:
    ///  the document embeds parsed record values without reordering them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return JSON.stringify(this);
    /// ```
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        // What: Match every JSON value kind to its serializer call.
        // Why:  each kind has its own JSON production.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (value === null) return 'null';
        // ```
        return match self {
            JsonValue::Null => serializer.serialize_unit(),
            JsonValue::Bool(value) => serializer.serialize_bool(*value),
            JsonValue::Number(value) => JsFloat(*value).serialize(serializer),
            JsonValue::String(value) => serializer.serialize_str(value.as_str()),
            JsonValue::Array(values) => {
                // What: Open a JSON array with its known length.
                // Why:  every nested value is written in order.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const seq = []; seq.serialize_element(value);
                // ```
                let mut sequence = serializer.serialize_seq(Some(values.len()))?;
                for value in values {
                    // What: Append one element to the JSON array.
                    // Why:  the array order is part of the evidence.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // seq.push(value);
                    // ```
                    sequence.serialize_element(value)?;
                }
                // What: Close the JSON array.
                // Why:  serde requires the closing end call.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return seq;
                // ```
                sequence.end()
            }
            JsonValue::Object(entries) => {
                // What: Open a JSON object with its known member count.
                // Why:  every key and value is written in insertion order.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const map = {}; map[key] = value;
                // ```
                let mut map = serializer.serialize_map(Some(entries.len()))?;
                for (key, value) in entries {
                    // `key` and `value` borrow one member; the map writes both.
                    map.serialize_entry(key, value)?;
                }
                // What: Close the JSON object.
                // Why:  serde requires the closing end call.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return map;
                // ```
                map.end()
            }
        };
    }
}

/// What:
///  `JsonValueVisitor` builds ordered `JsonValue` values while serde parses JSON text.
/// Why:
///  a map visitor receives members in the input order and stores them in a list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse keeps string member order.
/// ```
struct JsonValueVisitor;

/// What:
///  `impl Visitor for JsonValueVisitor` handles every JSON value kind.
/// Why:
///  serde_json calls these methods with parsed scalars,
///  arrays and maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(line)
/// ```
impl<'de> Visitor<'de> for JsonValueVisitor {
    /// What:
    ///  The built value type.
    /// Why:
    ///  every deserializer method returns one ordered JSON value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type Value = JsonValue;
    /// ```
    type Value = JsonValue;

    /// What:
    ///  Describe the expected JSON value in an error sentence.
    /// Why:
    ///  a malformed line reports what kind was expected.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return 'a JSON value';
    /// ```
    fn expecting(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str("a JSON value");
    }

    /// What:
    ///  Build a JSON null.
    /// Why:
    ///  `JSON.parse('null')` returns null.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return null;
    /// ```
    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        return Ok(JsonValue::Null);
    }

    /// What:
    ///  Build a JSON boolean.
    /// Why:
    ///  booleans stay exact values in a timing record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return value;
    /// ```
    fn visit_bool<E>(
        self,
        value: bool,
    ) -> Result<Self::Value, E> {
        return Ok(JsonValue::Bool(value));
    }

    /// What:
    ///  Convert a signed integer into a JavaScript double.
    /// Why:
    ///  JSON numbers are double precision in the reference.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return Number(value);
    /// ```
    fn visit_i64<E>(
        self,
        value: i64,
    ) -> Result<Self::Value, E> {
        return Ok(JsonValue::Number(value as f64));
    }

    /// What:
    ///  Convert an unsigned integer into a JavaScript double.
    /// Why:
    ///  JSON numbers are double precision in the reference.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return Number(value);
    /// ```
    fn visit_u64<E>(
        self,
        value: u64,
    ) -> Result<Self::Value, E> {
        return Ok(JsonValue::Number(value as f64));
    }

    /// What:
    ///  Keep a floating-point number.
    /// Why:
    ///  fractional timing values keep their double value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return value;
    /// ```
    fn visit_f64<E>(
        self,
        value: f64,
    ) -> Result<Self::Value, E> {
        return Ok(JsonValue::Number(value));
    }

    /// What:
    ///  Build a JSON string.
    /// Why:
    ///  scenario names and timing phases are strings.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return String(value);
    /// ```
    fn visit_str<E>(
        self,
        value: &str,
    ) -> Result<Self::Value, E> {
        return Ok(JsonValue::String(String::from(value)));
    }

    /// What:
    ///  Build an owned JSON string.
    /// Why:
    ///  serde may hand an already owned string from the parser.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return value;
    /// ```
    fn visit_string<E>(
        self,
        value: String,
    ) -> Result<Self::Value, E> {
        return Ok(JsonValue::String(value));
    }

    /// What:
    ///  Build a JSON array from parsed elements.
    /// Why:
    ///  array order stays as parsed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return [next_element()];
    /// ```
    fn visit_seq<A: SeqAccess<'de>>(
        self,
        mut sequence: A,
    ) -> Result<Self::Value, A::Error> {
        // What: `values` collects each parsed element in order.
        // Why:  the JSON array keeps its sequence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const values = [];
        // ```
        let mut values: Vec<JsonValue> = Vec::new();
        while let Some(element) = sequence.next_element()? {
            // `element` is the next parsed value; push keeps its order.
            values.push(element);
        }
        return Ok(JsonValue::Array(values));
    }

    /// What:
    ///  Build a JSON object from parsed members in input order.
    /// Why:
    ///  `JSON.parse` keeps member insertion order and a later duplicate replaces the earlier value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const object = {}; while (key = next_key()) object[key] = next_value();
    /// ```
    fn visit_map<A: MapAccess<'de>>(
        self,
        mut map: A,
    ) -> Result<Self::Value, A::Error> {
        // What: `entries` stores each key and value in arrival order.
        // Why:  serialization must reproduce the reference property order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entries: [string, JsonValue][] = [];
        // ```
        let mut entries: Vec<(String, JsonValue)> = Vec::new();
        while let Some(key) = map.next_key::<String>()? {
            // `key` owns the member name; the value follows in the input.
            let value: JsonValue = map.next_value()?;
            // What: Replace an existing member's value or append a new member.
            // Why:  JavaScript assignment keeps the first insertion position for a duplicate key.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // object[key] = value;
            // ```
            let mut replaced: bool = false;
            for (existing_key, existing_value) in entries.iter_mut() {
                if existing_key.as_str() == key.as_str() {
                    *existing_value = value.clone();
                    replaced = true;
                    break;
                }
            }
            if !replaced {
                entries.push((key, value));
            }
        }
        return Ok(JsonValue::Object(entries));
    }
}

/// What:
///  `impl<'de> Deserialize<'de> for JsonValue` parses one JSON value through the ordered visitor.
/// Why:
///  evidence lines and fixture expected values keep their original member order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
impl<'de> Deserialize<'de> for JsonValue {
    /// What:
    ///  Ask the deserializer for one value through the ordered visitor.
    /// Why:
    ///  serde_json drives the visitor with the parsed JSON kinds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return JSON.parse(text);
    /// ```
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<JsonValue, D::Error> {
        return deserializer.deserialize_any(JsonValueVisitor);
    }
}
