//! What:
//!  A JSON parser that fills the insertion-ordered value tree from raw record text.
//! Why:
//!  `serde_json::Value` sorts object keys,
//!  while the campaign identity and outcomes files need JavaScript insertion order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // JSON.parse(text)
//! ```

/// What:
///  `CampaignRecordError` is the shared failure type this parser returns for torn JSON.
/// Why:
///  A torn identity file must fail as a JavaScript `SyntaxError` and keep that name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new SyntaxError(...)
/// ```
use crate::campaign_record_error::CampaignRecordError;
/// What:
///  `JsNumber`,
///  `JsObject` and `JsValue` are the ordered JSON value tree this parser fills.
/// Why:
///  The parser preserves object member order and kind of every JSON value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse returns plain JS values.
/// ```
use crate::campaign_record_json::{
    JsObject,
    JsValue,
};
/// What:
///  `MapAccess` and `SeqAccess` let a visitor pull object members and array items one at a time.
///  Siblings are `Deserialize` (whole values) and `Deserializer` (the document driver).
/// Why:
///  Reading one member at a time preserves the key order the document had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // for (const [key, value] of Object.entries(parsed)) { ... }
/// ```
use serde::de::{
    MapAccess,
    SeqAccess,
    Visitor,
};
/// What:
///  `Deserialize` lets `serde_json` build our value from a JSON document.
///  Its sibling `Serialize` writes a value out.
/// Why:
///  The parser plugs into the existing `serde_json` document reader without another JSON crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse is the built-in reader.
/// ```
use serde::{
    Deserialize,
    Deserializer,
};
/// What:
///  `std::fmt` supplies `Formatter` for the visitor's expected-text message.
/// Why:
///  Serde requires the visitor to describe what input it accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Error message from JSON.parse.
/// ```
use std::fmt;

/// What:
///  `JsValueVisitor` walks a JSON document and builds ordered `JsValue` nodes.
/// Why:
///  The visitor sees object keys in document order and keeps that order in `JsObject`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A custom JSON.parse reviver without reordering keys.
/// ```
struct JsValueVisitor;

/// What:
///  `impl<'de> Visitor<'de> for JsValueVisitor` supplies one callback per JSON value kind.
/// Why:
///  The callback receives each parsed primitive,
///  sequence or map in the order the document spells it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Parse primitive and container values by typeof and Array.isArray.
/// ```
impl<'de> Visitor<'de> for JsValueVisitor {
    /// What:
    ///  `type Value = JsValue` names what the visitor produces.
    /// Why:
    ///  Every callback returns one ordered JSON value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type Value = JsValue;
    /// ```
    type Value = JsValue;

    /// What:
    ///  `expecting` writes what kind of input the visitor accepts.
    /// Why:
    ///  Serde includes this sentence when a value cannot be deserialized.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return 'a JSON value';
    /// ```
    fn expecting(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: `write_str` writes the expected description into the formatter.
        // Why:  The parser needs a description for its error text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'a JSON value';
        // ```
        return formatter.write_str("a JSON value");
    }

    /// What:
    ///  `visit_bool` builds a JSON boolean value.
    /// Why:
    ///  Records may carry boolean fields through a spread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return value;
    /// ```
    fn visit_bool<E>(
        self,
        value: bool,
    ) -> Result<JsValue, E> {
        // What: `Ok(JsValue::Bool(value))` wraps the parsed boolean in the success variant.
        // Why:  The parser callback reports the value to serde_json.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value;
        // ```
        return Ok(JsValue::Bool(value));
    }

    /// What:
    ///  `visit_i64` builds a JSON number from a signed integer.
    /// Why:
    ///  Whole counts stay exact in their integer form.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return value;
    /// ```
    fn visit_i64<E>(
        self,
        value: i64,
    ) -> Result<JsValue, E> {
        // What: `Ok(JsValue::number_from_integer(value))` wraps the whole number as a JSON number.
        // Why:  Counts must print without a decimal point.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value;
        // ```
        return Ok(JsValue::number_from_integer(value));
    }

    /// What:
    ///  `visit_u64` builds a JSON number from an unsigned integer.
    /// Why:
    ///  Positive JSON integers arrive as unsigned values from serde_json.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return value;
    /// ```
    fn visit_u64<E>(
        self,
        value: u64,
    ) -> Result<JsValue, E> {
        // What: Check whether the unsigned value fits a signed 64-bit integer.
        // Why:  The integer variant stores only signed values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (value <= 2n ** 63n - 1n) return Number(value);
        // ```
        if value <= i64::MAX as u64 {
            // What: `value as i64` converts the unsigned integer into the signed variant's range.
            // Why:  The value is already known to fit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return value;
            // ```
            return Ok(JsValue::number_from_integer(value as i64));
        }
        // What: `value as f64` converts an oversized integer into a double.
        // Why:  JavaScript numbers are doubles,
        //  so large JSON integers lose the same precision in both languages.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Number(value);
        // ```
        return Ok(JsValue::number_from_f64(value as f64));
    }

    /// What:
    ///  `visit_f64` builds a JSON number from a double.
    /// Why:
    ///  Fractional records such as `success` must keep their fraction.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return value;
    /// ```
    fn visit_f64<E>(
        self,
        value: f64,
    ) -> Result<JsValue, E> {
        // What: `Ok(JsValue::number_from_f64(value))` wraps the double as a JSON number.
        // Why:  The formatter prints it in JavaScript's whole-or-fractional style.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value;
        // ```
        return Ok(JsValue::number_from_f64(value));
    }

    /// What:
    ///  `visit_str` builds a JSON string from borrowed input text.
    /// Why:
    ///  Short strings such as object keys arrive borrowed from serde_json.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return value;
    /// ```
    fn visit_str<E>(
        self,
        value: &str,
    ) -> Result<JsValue, E> {
        // What: `JsValue::string(value)` clones the borrowed str into an owned JSON string.
        // Why:  The parsed record outlives the parser's input buffer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return String(value);
        // ```
        return Ok(JsValue::string(value));
    }

    /// What:
    ///  `visit_string` builds a JSON string from owned input text.
    /// Why:
    ///  Escaped strings arrive already allocated and can move without copying.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return value;
    /// ```
    fn visit_string<E>(
        self,
        value: String,
    ) -> Result<JsValue, E> {
        // What: `Ok(JsValue::String(value))` moves the owned string into the success value.
        // Why:  No second allocation is needed for an already owned key or string.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value;
        // ```
        return Ok(JsValue::String(value));
    }

    /// What:
    ///  `visit_unit` builds the JSON null value.
    /// Why:
    ///  A stored null field must stay distinct from an absent field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return null;
    /// ```
    fn visit_unit<E>(self) -> Result<JsValue, E> {
        // What: `Ok(JsValue::Null)` wraps the null literal in the success variant.
        // Why:  Serde reports the JSON null token through this callback.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return null;
        // ```
        return Ok(JsValue::Null);
    }

    /// What:
    ///  `visit_seq` builds a JSON array by pulling each element in order.
    /// Why:
    ///  List order matters in mutant names and outcome entries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const items = []; while (iterator.hasNext()) items.push(parse(iterator.next()));
    /// ```
    fn visit_seq<Access>(
        self,
        mut sequence: Access,
    ) -> Result<JsValue, Access::Error>
    where
        Access: SeqAccess<'de>,
    {
        // What: `Vec::new()` creates an empty output list before elements arrive.
        // Why:  The array length is unknown until the parser walks every item.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const items = [];
        // ```
        let mut items: Vec<JsValue> = Vec::new();
        // What: Ask the sequence accessor for the next element until it reports the end.
        // Why:  Every item must be parsed in document order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) { const next = iterator.next(); if (next.done) break; items.push(next.value); }
        // ```
        while let Some(item) = sequence.next_element::<JsValue>()? {
            items.push(item);
        }
        // What: `Ok(JsValue::array(items))` wraps the completed list as a JSON array.
        // Why:  The parser reports the finished array to its parent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return items;
        // ```
        return Ok(JsValue::array(items));
    }

    /// What:
    ///  `visit_map` builds an insertion-ordered JSON object by pulling key-value pairs in order.
    /// Why:
    ///  JavaScript keeps the first position of a key when a later duplicate overwrites its value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const record = {}; while (map.hasNext()) { const key = map.nextKey(); record[key] = parse(map.nextValue()); }
    /// ```
    fn visit_map<Access>(
        self,
        mut object_access: Access,
    ) -> Result<JsValue, Access::Error>
    where
        Access: MapAccess<'de>,
    {
        // What: `JsObject::new()` creates an empty insertion-ordered record.
        // Why:  Members are appended or updated in document order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const record = {};
        // ```
        let mut object = JsObject::new();
        // What: Ask the map accessor for the next member key until it reports the end.
        // Why:  Reading both key and value per iteration preserves key order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) { const key = map.nextKey(); if (key.done) break; record[key.value] = parse(map.nextValue()); }
        // ```
        while let Some(key) = object_access.next_key::<String>()? {
            let value = object_access.next_value::<JsValue>()?;
            object.set(key, value);
        }
        // What: `Ok(JsValue::object(object))` wraps the completed record as a JSON object.
        // Why:  The parser reports the finished object to its parent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return record;
        // ```
        return Ok(JsValue::object(object));
    }
}

/// What:
///  `impl<'de> Deserialize<'de> for JsValue` lets serde_json parse a document into our ordered tree.
/// Why:
///  The parser shares serde_json's strict JSON grammar without writing a second lexer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(text)
/// ```
impl<'de> Deserialize<'de> for JsValue {
    /// What:
    ///  `deserialize` delegates to the ordered value visitor.
    ///       `deserializer` owns the document driver for this parse.
    /// Why:
    ///  The visitor receives every primitive and container in document order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return JSON.parse(text);
    /// ```
    fn deserialize<Driver>(
        deserializer: Driver,
    ) -> Result<JsValue, Driver::Error>
    where
        Driver: Deserializer<'de>,
    {
        // What: `deserialize_any` lets the document shape choose the visitor callback.
        // Why:
        //  The value kind is only known after serde_json reads the next token.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return JSON.parse(text);
        // ```
        return deserializer.deserialize_any(JsValueVisitor);
    }
}

/// What:
///  `parse_json(text: &str) -> Result<JsValue, CampaignRecordError>` parses one complete JSON document.
///       `&str` borrows the input text (sibling `String` would take ownership),
///  and `Result` carries either the ordered value or a syntax failure.
/// Why:
///  Every record reader needs JavaScript `JSON.parse` behavior and class name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseJson(text: string): JsValue { return JSON.parse(text); }
/// ```
pub fn parse_json(text: &str) -> Result<JsValue, CampaignRecordError> {
    // What: Ask serde_json to parse the whole text into our ordered value tree.
    // Why:
    //  This enforces complete JSON and reports torn text as an error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(text);
    // ```
    match serde_json::from_str::<JsValue>(text) {
        Ok(value) => {
            // What: `Ok(value)` passes the parsed document to the caller.
            // Why:  Successful reads return the value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return value;
            // ```
            return Ok(value);
        }
        Err(error) => {
            // What: `error.to_string()` allocates the parser diagnostic text.
            // Why:  The shared error keeps the message text while fixtures normalize it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new SyntaxError(error.message);
            // ```
            let message = error.to_string();
            // What: `Err(CampaignRecordError::JsonSyntax(message))` wraps the syntax failure.
            // Why:  Callers report JavaScript class name `SyntaxError`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new SyntaxError(error.message);
            // ```
            return Err(CampaignRecordError::JsonSyntax(message));
        }
    }
}
