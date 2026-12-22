//! What:
//!  A small JSON tree whose object members keep the order the document wrote
//!  them in.
//! Why:
//!  The TypeScript readers walk object members with `Object.entries` in document
//!  order,
//!  and the crate's locked `serde_json` map sorts keys instead.
//!  The tree is read through serde's own deserializer so no parser is duplicated.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // JSON.parse(text) keeps object member insertion order.
//! ```

/// Import serde's deserializer traits to keep JSON member order.
use serde::de::{Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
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
    // The JSON null value.
    Null,
    // A JSON boolean.
    Bool(bool),
    // A JSON number.
    Number(f64),
    // A JSON string.
    String(String),
    // A JSON array in document order.
    Array(Vec<OrderedJson>),
    // A JSON object with its members in document order.
    Object(Vec<(String, OrderedJson)>),
}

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
    pub fn member(&self, name: &str) -> Option<&OrderedJson> {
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

// The visitor that collects members in document order.
struct OrderedVisitor;

impl<'de> Visitor<'de> for OrderedVisitor {
    type Value = OrderedJson;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        return formatter.write_str("any JSON value");
    }

    fn visit_unit<E>(self) -> Result<OrderedJson, E> {
        return Ok(OrderedJson::Null);
    }

    fn visit_none<E>(self) -> Result<OrderedJson, E> {
        return Ok(OrderedJson::Null);
    }

    fn visit_bool<E>(self, value: bool) -> Result<OrderedJson, E> {
        return Ok(OrderedJson::Bool(value));
    }

    fn visit_i64<E>(self, value: i64) -> Result<OrderedJson, E> {
        return Ok(OrderedJson::Number(value as f64));
    }

    fn visit_u64<E>(self, value: u64) -> Result<OrderedJson, E> {
        return Ok(OrderedJson::Number(value as f64));
    }

    fn visit_f64<E>(self, value: f64) -> Result<OrderedJson, E> {
        return Ok(OrderedJson::Number(value));
    }

    fn visit_str<E>(self, value: &str) -> Result<OrderedJson, E> {
        return Ok(OrderedJson::String(value.to_string()));
    }

    fn visit_string<E>(self, value: String) -> Result<OrderedJson, E> {
        return Ok(OrderedJson::String(value));
    }

    fn visit_seq<A>(self, mut sequence: A) -> Result<OrderedJson, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut items: Vec<OrderedJson> = Vec::new();
        while let Some(item) = sequence.next_element()? {
            items.push(item);
        }
        return Ok(OrderedJson::Array(items));
    }

    fn visit_map<A>(self, mut map_access: A) -> Result<OrderedJson, A::Error>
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

impl<'de> Deserialize<'de> for OrderedJson {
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
