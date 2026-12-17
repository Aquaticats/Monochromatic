//! What:
//! Hands a parsed JSONC value to `serde`,
//! piece by piece.
//! Why:
//! `serde` fills in any type that says what it consists of,
//! and it only asks a format for texts,
//! numbers,
//! lists and objects.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class JsoncReader { constructor(private value: JsoncValue) {} }
//! ```

/// What:
/// The parts of `serde` for reading.
/// `Deserializer` is what a format offers,
/// `Visitor` is what a type offers,
/// and the two `Access` traits hand over lists and objects one entry at a time.
/// A trait is close to a TS interface.
/// Why:
/// This file is the format's side of that agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Deserializer, MapAccess, SeqAccess, Visitor } from 'serde';
/// ```
use serde::de::{
    DeserializeSeed,
    Deserializer,
    EnumAccess,
    Error,
    IntoDeserializer,
    MapAccess,
    SeqAccess,
    Unexpected,
    VariantAccess,
    Visitor,
};

/// What:
/// The error that names the way to a wrong value.
/// Why:
/// Each reader here adds the key or position it stands at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JsoncShapeError } from './reading_into_your_own_types_errors';
/// ```
use crate::reading_into_your_own_types_errors::JsoncShapeError;

/// What:
/// Functions that turn the texts and numbers of a document into those of Rust.
/// Why:
/// A text stands in keys,
/// values and the names of choices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { textOf, visitNumber } from './reading_into_your_own_types_texts_and_numbers';
/// ```
use crate::reading_into_your_own_types_texts_and_numbers::{
    text_of,
    visit_number,
};

/// What:
/// The name by which a `JsoncValue` asks for itself,
/// and the function that hands one over.
/// Why:
/// A value that is read into a `JsoncValue` keeps its comments and the spelling of its numbers,
/// which `serde` itself has no words for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KEPT_AS_WRITTEN, handOver } from './reading_into_your_own_types_kept_parts';
/// ```
use crate::reading_into_your_own_types_kept_parts::{
    KEPT_AS_WRITTEN,
    hand_over,
};

/// What:
/// One step of a way into a document.
/// Why:
/// Errors are given the key or position at which they happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { JsoncPathSegment } from './path';
/// ```
use crate::path::JsoncPathSegment;

/// What:
/// The parsed document:
/// values,
/// and the keys in front of them.
/// Why:
/// These are read here and never changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { JsoncEntry, JsoncKind, JsoncValue } from './value';
/// ```
use crate::value::{
    JsoncEntry,
    JsoncKind,
    JsoncValue,
};

/// What:
/// Reads one value.
/// `&'a JsoncValue` lends the value,
/// and `'a` says that the reader must not outlive it.
/// Why:
/// Reading never changes the document,
/// so one value can be read into several types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class JsoncReader { constructor(readonly value: JsoncValue) {} }
/// ```
#[derive(Clone, Copy)]
pub(crate) struct JsoncReader<'a> {
    /// The value to hand over.
    pub(crate) value: &'a JsoncValue,
}

/// What:
/// Answers the questions of `serde` about one value.
/// `'de` is how long texts could be lent out;
/// nothing is lent here,
/// so it can be anything.
/// Why:
/// JSON says by itself what a value is,
/// so nearly every question has the same answer:
/// hand over what is there,
/// and let the type refuse what it cannot use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Deserializer { deserializeAny(visitor: Visitor): unknown /* and so on */ }
/// ```
impl<'de> Deserializer<'de> for JsoncReader<'_> {
    /// Every failure names the way to the wrong value.
    type Error = JsoncShapeError;

    /// Hands over the value as what it is.
    fn deserialize_any<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, JsoncShapeError> {
        match &self.value.kind {
            JsoncKind::Text {
                units,
                ..
            } => return visitor.visit_string(text_of(units)?),
            JsoncKind::Number {
                raw,
                identity,
            } => return visit_number(raw, identity, visitor),
            JsoncKind::Boolean {
                value,
            } => return visitor.visit_bool(*value),
            JsoncKind::Null => return visitor.visit_unit(),
            JsoncKind::Array {
                elements,
            } => {
                let mut left = ElementsLeft {
                    elements,
                    index: 0,
                };
                let read = visitor.visit_seq(&mut left)?;
                // A pair that is read from three entries would lose one without a word.
                if left.index < elements.len() {
                    return Err(JsoncShapeError::invalid_length(
                        elements.len(),
                        &"a shorter list",
                    ));
                }
                return Ok(read);
            }
            JsoncKind::Record {
                entries,
            } => {
                return visitor.visit_map(EntriesLeft {
                    entries: entries.iter(),
                    current: None,
                });
            }
        }
    }

    /// `null` stands for a value that is not there,
    /// and everything else is the value.
    fn deserialize_option<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, JsoncShapeError> {
        if matches!(self.value.kind, JsoncKind::Null) {
            return visitor.visit_none();
        }
        return visitor.visit_some(self);
    }

    /// A type that only wraps another one is written like the inner one.
    /// A `JsoncValue` uses this question to ask for itself,
    /// and gets itself with all comments.
    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, JsoncShapeError> {
        if name == KEPT_AS_WRITTEN {
            hand_over(self.value);
            return visitor.visit_unit();
        }
        return visitor.visit_newtype_struct(self);
    }

    /// A choice is written as its name,
    /// or as an object whose one key is the name when the choice holds something.
    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, JsoncShapeError> {
        if let JsoncKind::Text {
            units,
            ..
        } = &self.value.kind
        {
            return visitor.visit_enum(text_of(units)?.into_deserializer());
        }
        if let JsoncKind::Record {
            entries,
        } = &self.value.kind
            && let [entry] = entries.as_slice()
        {
            return visitor.visit_enum(ChoiceWithContent {
                entry,
            });
        }
        return Err(JsoncShapeError::custom(
            "expected a name, or an object with exactly one key",
        ));
    }

    /// A type with named fields is written as an object.
    /// `serde` would also fill in the fields from a list by their order,
    /// and then a list in the wrong place would be no mistake.
    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, JsoncShapeError> {
        if matches!(self.value.kind, JsoncKind::Array { .. }) {
            return Err(JsoncShapeError::invalid_type(Unexpected::Seq, &visitor));
        }
        return self.deserialize_any(visitor);
    }

    /// Nobody will look at the value,
    /// so it is not even read.
    fn deserialize_ignored_any<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, JsoncShapeError> {
        return visitor.visit_unit();
    }

    // All other questions are answered with whatever is there.
    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf unit unit_struct seq tuple tuple_struct map identifier
    }
}

/// What:
/// Hands over a list entry by entry and counts along.
/// Why:
/// The count becomes the position in the way to a wrong entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ElementsLeft { constructor(private elements: JsoncValue[], private index = 0) {} }
/// ```
struct ElementsLeft<'a> {
    /// The whole list.
    elements: &'a [JsoncValue],
    /// The position of the next entry.
    index: usize,
}

/// `seed` is the part of the type that reads the next entry.
impl<'de> SeqAccess<'de> for ElementsLeft<'_> {
    /// Every failure names the way to the wrong value.
    type Error = JsoncShapeError;

    /// Reads the next entry,
    /// or says that there is none.
    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, JsoncShapeError> {
        let index = self.index;
        let Some(value) = self.elements.get(index) else {
            return Ok(None);
        };
        self.index += 1;
        return match seed.deserialize(JsoncReader {
            value,
        }) {
            Ok(read) => Ok(Some(read)),
            Err(error) => Err(error.inside(JsoncPathSegment::Index {
                index,
            })),
        };
    }

    /// How many entries are left,
    /// so a list can be made long enough at once.
    fn size_hint(&self) -> Option<usize> {
        return Some(self.elements.len() - self.index);
    }
}

/// What:
/// Hands over an object key by key,
/// each followed by its value.
/// Why:
/// `serde` asks for the key first and for its value afterwards,
/// so the entry in between has to be remembered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class EntriesLeft { constructor(private entries: Iterator<JsoncEntry>, private current?: JsoncEntry) {} }
/// ```
struct EntriesLeft<'a> {
    /// The entries whose key was not asked for yet.
    entries: std::slice::Iter<'a, JsoncEntry>,
    /// The entry whose value comes next.
    current: Option<&'a JsoncEntry>,
}

/// A key that stands twice is handed over twice:
/// a type with fixed keys refuses the second one,
/// and [`crate::JsoncPairs`] keeps both.
impl<'de> MapAccess<'de> for EntriesLeft<'_> {
    /// Every failure names the way to the wrong value.
    type Error = JsoncShapeError;

    /// Reads the next key and remembers where its value is.
    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, JsoncShapeError> {
        let Some(entry) = self.entries.next() else {
            return Ok(None);
        };
        self.current = Some(entry);
        // An unknown key is refused here,
        // and the message of `serde` names it already.
        let key = text_of(&entry.key.units)?;
        return seed.deserialize(key.into_deserializer()).map(Some);
    }

    /// Reads the value of the key that was read last.
    fn next_value_seed<V: DeserializeSeed<'de>>(
        &mut self,
        seed: V,
    ) -> Result<V::Value, JsoncShapeError> {
        let Some(entry) = self.current.take() else {
            return Err(JsoncShapeError::custom(
                "a value was asked for before its key",
            ));
        };
        return read_entry(entry, seed);
    }

    /// How many entries are left,
    /// so a list can be made long enough at once.
    fn size_hint(&self) -> Option<usize> {
        return Some(self.entries.len());
    }
}

/// What:
/// Reads the value of one entry and puts its key into an error.
/// Why:
/// Objects and choices both lead through a key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readEntry(entry: JsoncEntry, seed: DeserializeSeed): unknown
/// ```
fn read_entry<'de, S: DeserializeSeed<'de>>(
    entry: &JsoncEntry,
    seed: S,
) -> Result<S::Value, JsoncShapeError> {
    let key = text_of(&entry.key.units)?;
    return seed
        .deserialize(JsoncReader {
            value: &entry.value,
        })
        .map_err(|error| {
            return error.inside(JsoncPathSegment::Key {
                key,
            });
        });
}

/// What:
/// An object with one key,
/// read as a choice:
/// the key says which one,
/// and the value is what it holds.
/// Why:
/// This is how `serde` writes such choices in JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChoiceWithContent = { entry: JsoncEntry };
/// ```
struct ChoiceWithContent<'a> {
    /// The only entry of the object.
    entry: &'a JsoncEntry,
}

/// Hands over the name of the choice.
impl<'de> EnumAccess<'de> for ChoiceWithContent<'_> {
    /// Every failure names the way to the wrong value.
    type Error = JsoncShapeError;

    /// The same object hands over the name first and the content afterwards.
    type Variant = Self;

    /// Reads the key as the name of the choice.
    fn variant_seed<V: DeserializeSeed<'de>>(
        self,
        seed: V,
    ) -> Result<(V::Value, Self), JsoncShapeError> {
        let key = text_of(&self.entry.key.units)?;
        let choice =
            seed.deserialize(IntoDeserializer::<JsoncShapeError>::into_deserializer(key))?;
        return Ok((choice, self));
    }
}

/// Hands over what the choice holds.
impl<'de> VariantAccess<'de> for ChoiceWithContent<'_> {
    /// Every failure names the way to the wrong value.
    type Error = JsoncShapeError;

    /// The choice holds nothing,
    /// so only `null` fits.
    fn unit_variant(self) -> Result<(), JsoncShapeError> {
        return read_entry(self.entry, std::marker::PhantomData::<()>);
    }

    /// The choice holds one thing.
    fn newtype_variant_seed<T: DeserializeSeed<'de>>(
        self,
        seed: T,
    ) -> Result<T::Value, JsoncShapeError> {
        return read_entry(self.entry, seed);
    }

    /// The choice holds a list.
    fn tuple_variant<V: Visitor<'de>>(
        self,
        _length: usize,
        visitor: V,
    ) -> Result<V::Value, JsoncShapeError> {
        return read_entry(self.entry, AnyFor(visitor));
    }

    /// The choice holds named fields.
    fn struct_variant<V: Visitor<'de>>(
        self,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, JsoncShapeError> {
        return read_entry(self.entry, AnyFor(visitor));
    }
}

/// What:
/// Lets a `Visitor` be used where a `DeserializeSeed` is needed.
/// Why:
/// `read_entry` then puts the key into the errors of every kind of choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anyFor = (visitor: Visitor) => (reader: JsoncReader) => reader.deserializeAny(visitor);
/// ```
struct AnyFor<V>(
    /// What takes the value.
    V,
);

/// Asks for whatever is there.
impl<'de, V: Visitor<'de>> DeserializeSeed<'de> for AnyFor<V> {
    /// Whatever the visitor makes of the value.
    type Value = V::Value;

    /// Gives the visitor to the value.
    fn deserialize<D: Deserializer<'de>>(
        self,
        deserializer: D,
    ) -> Result<V::Value, D::Error> {
        return deserializer.deserialize_any(self.0);
    }
}
