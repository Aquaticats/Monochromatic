//! What:
//! Types for parts of a document that say themselves how they are read:
//! a value kept as it was written,
//! an object kept as a list of its entries,
//! and a value that is a text or an object.
//! Why:
//! A program that reads a list of rules wants to go on with the others when one of them is wrong,
//! so it first keeps each of them and then reads one after the other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type JsoncPairs<T> = [key: string, value: T][];
//! type JsoncTextOr<T> = string | T;
//! ```

/// What:
/// A place that holds one value and can be emptied without being borrowed first.
/// Why:
/// The value that is handed over in between is put in once and taken out once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let handedOver: JsoncValue | undefined;
/// ```
use std::cell::Cell;

/// What:
/// The parts of `serde` that a type needs to be read:
/// `Deserialize` is the promise that it can be,
/// `Visitor` takes what the format hands over,
/// and `MapAccessDeserializer` lets a type be read from an object of which somebody else has the entries.
/// A trait is close to a TS interface.
/// Why:
/// The types here say by hand how they are read,
/// because none is a plain list of fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Deserialize, Deserializer, Error, IgnoredAny, MapAccess, Visitor } from 'serde';
/// ```
use serde::de::{
    Deserialize,
    Deserializer,
    Error,
    IgnoredAny,
    MapAccess,
    Visitor,
    value::MapAccessDeserializer,
};

/// What:
/// A parsed value.
/// Why:
/// It is what a kept part is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { JsoncValue } from './value';
/// ```
use crate::value::JsoncValue;

/// What:
/// The name under which a `JsoncValue` asks for itself.
/// Why:
/// `serde` passes such names on to the format and has no meaning for them,
/// so the reader of this crate can recognize its own type.
/// The crate name in it keeps it apart from the types of others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_AS_WRITTEN = '$monochromatic_jsonc_edit::JsoncValue';
/// ```
pub(crate) const KEPT_AS_WRITTEN: &str = "$monochromatic_jsonc_edit::JsoncValue";

thread_local! {
    /// What:
    /// The value on its way from the reader to the field that keeps it.
    /// `thread_local!` gives every thread a place of its own.
    /// Why:
    /// `serde` can hand over texts,
    /// numbers,
    /// lists and objects,
    /// and has no word for a value with comments.
    /// The reader puts the value here and the very next call takes it out again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let handedOver: JsoncValue | undefined;
    /// ```
    static HANDED_OVER: Cell<Option<JsoncValue>> = const { Cell::new(None) };
}

/// What:
/// Puts a copy of the value where [`KeptValueVisitor`] takes it.
/// Why:
/// The document stays whole,
/// so it can be read a second time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handOver = (value: JsoncValue) => { handedOver = structuredClone(value); };
/// ```
pub(crate) fn hand_over(value: &JsoncValue) {
    HANDED_OVER.set(Some(value.clone()));
}

/// What:
/// Takes the value that the reader has handed over.
/// Why:
/// `serde` wants a type of its own for this job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keptValueVisitor = { visitUnit: () => { const value = handedOver; handedOver = undefined; return value; } };
/// ```
struct KeptValueVisitor;

/// Waits for the one call that this crate makes.
impl Visitor<'_> for KeptValueVisitor {
    /// A kept value.
    type Value = JsoncValue;

    /// Says what would have fitted.
    fn expecting(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter.write_str("a value that monochromatic-jsonc-edit reads by itself");
    }

    /// Comes right after the reader has put the value in its place.
    fn visit_unit<E: Error>(self) -> Result<JsoncValue, E> {
        return HANDED_OVER.take().ok_or_else(|| {
            return E::custom("only monochromatic-jsonc-edit can hand over a value");
        });
    }
}

/// What:
/// Keeps a value as it was written,
/// with its comments and the spelling of its numbers.
/// Why:
/// It can be read into another type later with [`crate::jsonc_value_as`].
/// Only the readers of this crate can hand over a whole value,
/// so reading one out of another format,
/// or inside an `untagged` or `flatten` type of `serde`,
/// is an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class JsoncValue { static deserialize(reader: JsoncReader): JsoncValue }
/// ```
impl<'de> Deserialize<'de> for JsoncValue {
    /// Asks for the value by the name that only this crate knows.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<JsoncValue, D::Error> {
        return deserializer.deserialize_newtype_struct(KEPT_AS_WRITTEN, KeptValueVisitor);
    }
}

/// What:
/// An object as a list of its keys and values,
/// in the order they were written,
/// with a key that stands there twice listed twice.
/// `Vec` is a list that can grow.
/// Why:
/// A map has no order and drops the first of two equal keys without a word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsoncPairs<T> = [key: string, value: T][];
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JsoncPairs<T> {
    /// The keys and their values.
    pub pairs: Vec<(String, T)>,
}

/// An object that was left out has no entries.
/// With this,
/// `#[serde(default)]` works for such a field.
impl<T> Default for JsoncPairs<T> {
    /// Makes an empty list.
    fn default() -> JsoncPairs<T> {
        return JsoncPairs {
            pairs: Vec::new(),
        };
    }
}

/// What:
/// Collects the entries of an object.
/// `PhantomData` takes up no room and only says which type the values have.
/// Why:
/// Rust wants every type parameter to be used in the fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pairsVisitor = { visitMap: (entries: Iterable<[string, unknown]>) => [...entries] };
/// ```
struct PairsVisitor<T>(
    /// The type of the values.
    std::marker::PhantomData<T>,
);

/// Takes an object and nothing else.
impl<'de, T: Deserialize<'de>> Visitor<'de> for PairsVisitor<T> {
    /// The list of entries.
    type Value = JsoncPairs<T>;

    /// Says what would have fitted.
    fn expecting(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter.write_str("an object");
    }

    /// Collects one entry after the other.
    fn visit_map<A: MapAccess<'de>>(
        self,
        mut entries: A,
    ) -> Result<JsoncPairs<T>, A::Error> {
        let mut pairs: Vec<(String, T)> = Vec::new();
        while let Some(pair) = entries.next_entry()? {
            pairs.push(pair);
        }
        return Ok(JsoncPairs {
            pairs,
        });
    }
}

/// Reads the keys and values of an object one after the other.
impl<'de, T: Deserialize<'de>> Deserialize<'de> for JsoncPairs<T> {
    /// Asks for an object.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<JsoncPairs<T>, D::Error> {
        return deserializer.deserialize_map(PairsVisitor(std::marker::PhantomData));
    }
}

/// What:
/// A value that is written as a text in the simple case and as an object otherwise.
/// Why:
/// `#[serde(untagged)]` would do the same and forget which key was wrong.
/// Here the error of the object is kept,
/// with the way to the value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsoncTextOr<T> = string | T;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum JsoncTextOr<T> {
    /// It was a text.
    Text(
        /// The text.
        String,
    ),
    /// It was an object.
    Object(
        /// What was read from the object.
        T,
    ),
}

/// What:
/// Tells a text from an object.
/// Why:
/// `PhantomData` takes up no room and only says which type the object has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const textOrVisitor = { visitString: (text: string) => text, visitMap: (entries: Entries) => readObject(entries) };
/// ```
struct TextOrVisitor<T>(
    /// The type of the object.
    std::marker::PhantomData<T>,
);

/// Takes a text or an object and nothing else.
impl<'de, T: Deserialize<'de>> Visitor<'de> for TextOrVisitor<T> {
    /// The text or the object.
    type Value = JsoncTextOr<T>;

    /// Says what would have fitted.
    fn expecting(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter.write_str("a text or an object");
    }

    /// Copies a text that was only lent.
    fn visit_str<E: Error>(
        self,
        text: &str,
    ) -> Result<JsoncTextOr<T>, E> {
        return Ok(JsoncTextOr::Text(String::from(text)));
    }

    /// Takes over a text.
    fn visit_string<E: Error>(
        self,
        text: String,
    ) -> Result<JsoncTextOr<T>, E> {
        return Ok(JsoncTextOr::Text(text));
    }

    /// Reads the object and checks that nothing of it is left over.
    fn visit_map<A: MapAccess<'de>>(
        self,
        mut entries: A,
    ) -> Result<JsoncTextOr<T>, A::Error> {
        let object = T::deserialize(MapAccessDeserializer::new(&mut entries))?;
        // A choice takes one key and does not look whether there are more.
        if entries.next_key::<IgnoredAny>()?.is_some() {
            return Err(A::Error::custom("expected an object with exactly one key"));
        }
        return Ok(JsoncTextOr::Object(object));
    }
}

/// Looks at the value first and then reads it as what it is.
impl<'de, T: Deserialize<'de>> Deserialize<'de> for JsoncTextOr<T> {
    /// Asks for whatever is there.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<JsoncTextOr<T>, D::Error> {
        return deserializer.deserialize_any(TextOrVisitor(std::marker::PhantomData));
    }
}
