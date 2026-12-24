//! What:
//!  A small JSON tree whose object members keep the order the document wrote them in.
//! Why:
//!  The TypeScript readers walk object members with `Object.entries` in document order,
//!  and the crate's locked `serde_json` map sorts keys instead.
//!  The tree is read through serde's own deserializer so no parser is duplicated.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // JSON.parse(text) keeps object member insertion order.
//! ```

/// Import serde's deserializer traits to keep JSON member order.
use serde::de::{
    Deserialize,
    Deserializer,
    MapAccess,
    SeqAccess,
    Visitor,
};
/// Import formatting for the visitor's error type.
use std::fmt;

/// One JSON value with object members in document order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OrderedJson = null | boolean | number | string | OrderedJson[] | { [key: string]: OrderedJson };
/// ```
#[derive(Debug, Clone, PartialEq)]
pub enum OrderedJson {
    /// The JSON `null` value.
    Null,
    /// A JSON boolean,
    /// true or false.
    Bool(
        /// The true or false value as read.
        bool,
    ),
    /// A JSON number,
    /// kept as the double JavaScript reads.
    Number(
        /// The number as a double;
        /// an integer larger than 2^53 loses its low digits.
        f64,
    ),
    /// A JSON string.
    String(
        /// The text as an owned string,
        /// because the tree outlives the line it was read from.
        String,
    ),
    /// A JSON array in document order.
    Array(
        /// The items in the order the document wrote them.
        Vec<OrderedJson>,
    ),
    /// A JSON object with its members in document order,
    /// which `serde_json`'s own map would sort.
    Object(
        /// The name and value pairs in the order the document wrote them.
        Vec<(String, OrderedJson)>,
    ),
}

/// What:
///  `impl OrderedJson` reads the tree without losing member order:
///  object members,
///  `Object.entries`-style entries,
///  one member by name,
///  a string's text and array items.
/// Why:
///  the group-data and placement readers walk members in document order,
///  and every lookup answers nothing for the value kinds it does not apply to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.entries(value); value[name]; typeof value === 'string' ? value : undefined;
/// ```
impl OrderedJson {
    /// The members of one object,
    /// and an empty list for a non-object.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Object.entries(value);
    /// ```
    pub fn members(&self) -> &[(String, OrderedJson)] {
        return match self {
            OrderedJson::Object(entries) => entries,
            _ => &[],
        };
    }

    /// The entries `Object.entries` yields,
    /// including array indices as text keys.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// typeof value === 'object' && value !== null ? Object.entries(value) : [];
    /// ```
    pub fn entries_of(value: &OrderedJson) -> Vec<(String, OrderedJson)> {
        return match value {
            OrderedJson::Object(entries) => entries.clone(),
            OrderedJson::Array(items) => items
                .iter()
                .enumerate()
                .map(|(at, item)| return (at.to_string(), item.clone()))
                .collect(),
            _ => Vec::new(),
        };
    }

    /// One member's value,
    /// when this is an object holding that name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// value[name];
    /// ```
    pub fn member(
        &self,
        name: &str,
    ) -> Option<&OrderedJson> {
        for (key, value) in self.members() {
            if key == name {
                return Some(value);
            }
        }
        return None;
    }

    /// This value as text,
    /// when it is a JSON string.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// typeof value === 'string' ? value : undefined;
    /// ```
    pub fn as_str(&self) -> Option<&str> {
        return match self {
            OrderedJson::String(text) => Some(text.as_str()),
            _ => None,
        };
    }

    /// This value's array items,
    /// and an empty slice for a non-array.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Array.isArray(value) ? value : [];
    /// ```
    pub fn items(&self) -> &[OrderedJson] {
        return match self {
            OrderedJson::Array(items) => items,
            _ => &[],
        };
    }
}

/// What:
///  `OrderedVisitor` is the serde visitor that builds an `OrderedJson` from any JSON value.
/// Why:
///  serde's deserializer calls its `visit_*` methods by value kind,
///  and the visitor is the one place that keeps an object's members in the order read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reviver = (key, value) => value;
/// ```
struct OrderedVisitor;

/// What:
///  `impl Visitor for OrderedVisitor` turns each JSON kind into its `OrderedJson` variant,
///  collecting arrays in order and objects in document order.
/// Why:
///  `OrderedJson::deserialize` hands off to this visitor,
///  so the default key-sorting map is never built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text);
/// ```
impl<'de> Visitor<'de> for OrderedVisitor {
    /// What:
    ///  `Value` is the type this visitor builds:
    ///  one `OrderedJson`.
    /// Why:
    ///  serde's `Visitor` trait requires the associated type to name what `visit_*` answers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type Value = OrderedJson;
    /// ```
    type Value = OrderedJson;

    /// What:
    ///  write the sentence serde prints when a value cannot be read as any JSON.
    /// Why:
    ///  every JSON value is accepted here,
    ///  so this text is the whole expectation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'any JSON value';
    /// ```
    fn expecting(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str("any JSON value");
    }

    /// What:
    ///  turn the JSON `null` of a unit value (`null`) into `OrderedJson::Null`.
    /// Why:
    ///  serde routes a bare `null` through `visit_unit`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// null;
    /// ```
    fn visit_unit<E>(self) -> Result<OrderedJson, E> {
        return Ok(OrderedJson::Null);
    }

    /// What:
    ///  turn the optional-none form (`null` in `Option`) into `OrderedJson::Null`.
    /// Why:
    ///  serde routes an optional `none` through `visit_none`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// undefined ?? null;
    /// ```
    fn visit_none<E>(self) -> Result<OrderedJson, E> {
        return Ok(OrderedJson::Null);
    }

    /// What:
    ///  wrap one boolean into `OrderedJson::Bool`.
    /// Why:
    ///  booleans keep their own variant so a lookup never mistakes them for numbers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// true;
    /// ```
    fn visit_bool<E>(
        self,
        value: bool,
    ) -> Result<OrderedJson, E> {
        return Ok(OrderedJson::Bool(value));
    }

    /// What:
    ///  widen one signed 64-bit integer into `OrderedJson::Number`'s double.
    /// Why:
    ///  JavaScript reads every JSON number as a double,
    ///  so the tree keeps only that precision.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// JSON.parse('-51');
    /// ```
    fn visit_i64<E>(
        self,
        value: i64,
    ) -> Result<OrderedJson, E> {
        return Ok(OrderedJson::Number(value as f64));
    }

    /// What:
    ///  widen one unsigned 64-bit integer into `OrderedJson::Number`'s double.
    /// Why:
    ///  serde routes a non-negative integer through `visit_u64`,
    ///  and a value above 2^53 rounds to the nearest double as JavaScript's `JSON.parse` does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// JSON.parse('51');
    /// ```
    fn visit_u64<E>(
        self,
        value: u64,
    ) -> Result<OrderedJson, E> {
        return Ok(OrderedJson::Number(value as f64));
    }

    /// What:
    ///  keep one fractional number as `OrderedJson::Number` unchanged.
    /// Why:
    ///  a JSON number that writes a fraction reaches the visitor already as a double.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 1.5;
    /// ```
    fn visit_f64<E>(
        self,
        value: f64,
    ) -> Result<OrderedJson, E> {
        return Ok(OrderedJson::Number(value));
    }

    /// What:
    ///  copy one borrowed text into an owned `OrderedJson::String`.
    /// Why:
    ///  the tree outlives the line text serde borrowed from;
    ///  `visit_string` avoids the copy when serde already owns it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// String(value);
    /// ```
    fn visit_str<E>(
        self,
        value: &str,
    ) -> Result<OrderedJson, E> {
        return Ok(OrderedJson::String(value.to_string()));
    }

    /// What:
    ///  keep one owned text as `OrderedJson::String` without copying.
    /// Why:
    ///  serde routes escaped or owned strings here,
    ///  where the text is already a `String`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// value;
    /// ```
    fn visit_string<E>(
        self,
        value: String,
    ) -> Result<OrderedJson, E> {
        return Ok(OrderedJson::String(value));
    }

    /// What:
    ///  read each item of a JSON array in order and answer `OrderedJson::Array`.
    /// Why:
    ///  array order is document order,
    ///  which the reading relies on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const items = []; while (seq.hasNext()) items.push(seq.next()); return items;
    /// ```
    fn visit_seq<A>(
        self,
        mut sequence: A,
    ) -> Result<OrderedJson, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut items: Vec<OrderedJson> = Vec::new();
        while let Some(item) = sequence.next_element()? {
            items.push(item);
        }
        return Ok(OrderedJson::Array(items));
    }

    /// What:
    ///  read each member of a JSON object in document order and answer `OrderedJson::Object`.
    /// Why:
    ///  keeping the pairs in a `Vec` is what stops serde's default map from sorting the keys.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const members = []; while (map.hasNext()) { const [k, v] = map.next(); members.push([k, v]); } return Object.fromEntries(members);
    /// ```
    fn visit_map<A>(
        self,
        mut map_access: A,
    ) -> Result<OrderedJson, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut members: Vec<(String, OrderedJson)> = Vec::new();
        while let Some((name, value)) = map_access.next_entry::<String, OrderedJson>()? {
            members.push((name, value));
        }
        return Ok(OrderedJson::Object(members));
    }
}

/// What:
///  `impl Deserialize for OrderedJson` reads one JSON value through `OrderedVisitor`.
/// Why:
///  `ordered_json_from_str` parses through serde's own deserializer,
///  so no JSON parser is duplicated while member order is preserved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text);
/// ```
impl<'de> Deserialize<'de> for OrderedJson {
    /// What:
    ///  ask the deserializer for any JSON value and hand it to `OrderedVisitor`.
    /// Why:
    ///  the default key-sorting map is never built when the visitor collects the members itself.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// JSON.parse(text);
    /// ```
    fn deserialize<D>(deserializer: D) -> Result<OrderedJson, D::Error>
    where
        D: Deserializer<'de>,
    {
        return deserializer.deserialize_any(OrderedVisitor);
    }
}

/// Read one document into the order-preserving JSON tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text);
/// ```
pub fn ordered_json_from_str(text: &str) -> Result<OrderedJson, serde_json::Error> {
    return serde_json::from_str::<OrderedJson>(text);
}
