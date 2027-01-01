//! What:
//! Goes through the fields of a JSON text or a form.
//! Why:
//! Some sites take a key in the text of a request,
//! mostly when a program signs in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function replaceInText(text: Uint8Array, kind: TextKind, swap: Swap): Uint8Array | undefined
//! ```

/// What:
/// Import JSON.
/// `serde_json` is by far the most used library for it in Rust,
/// and `Value` is any piece of JSON.
/// Why:
/// It is set up in `Cargo.toml` to keep the order of fields and the spelling of numbers,
/// so only the replaced fields change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse, which would round long numbers.
/// ```
use serde_json::Value;

/// What:
/// A wrapper that overwrites its contents when they are no longer needed.
/// Why:
/// A replaced text has a real secret in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: call `buffer.fill(0)` by hand on a Uint8Array.
/// ```
use zeroize::Zeroizing;

/// What:
/// Replacing in text of the form `a=1&b=2`.
/// Why:
/// A form is written like the end of an address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Fields, replaceInFields } from './in_addresses.ts';
/// ```
use crate::putting_secrets_into_requests::in_addresses::{
    Fields,
    replace_in_fields,
};

/// What:
/// Replacing in one text.
/// Why:
/// Every text in a JSON field is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Place, Swap, SwapProblem, Written } from './replacing_stand_ins.ts';
/// ```
use crate::putting_secrets_into_requests::replacing_stand_ins::{
    Place,
    Swap,
    SwapProblem,
    Written,
};

/// What:
/// The kinds of text whose fields can be read.
/// Why:
/// Everything else,
/// such as a picture,
/// is passed on without being read as a whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TextKind = 'json' | 'form';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextKind {
    /// JSON.
    Json,
    /// What a form on a page sends.
    Form,
}

/// What:
/// Finds out the kind from the header `content-type`.
/// Why:
/// Many sites have a name of their own that ends with `+json`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kindOf(contentType: string): TextKind | undefined
/// ```
pub fn kind_of(content_type: &str) -> Option<TextKind> {
    let before_the_settings: &str = match content_type.split_once(';') {
        Some((name, _)) => name,
        None => content_type,
    };
    let name: String = before_the_settings.trim().to_ascii_lowercase();
    if name.ends_with("/json") || name.ends_with("+json") {
        return Some(TextKind::Json);
    }
    if name == "application/x-www-form-urlencoded" {
        return Some(TextKind::Form);
    }
    return None;
}

/// What:
/// Replaces the stand-ins in a text where the rules expect them.
/// `None` means that nothing had to change.
/// Why:
/// A text that cannot be read as its kind is passed on as it came,
/// and the site says what is wrong with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceInText(text: Uint8Array, kind: TextKind, swap: Swap): Uint8Array | undefined
/// ```
pub fn replace_in_text(
    text: &[u8],
    kind: TextKind,
    swap: &mut Swap<'_>,
) -> Result<Option<Zeroizing<Vec<u8>>>, SwapProblem> {
    match kind {
        TextKind::Form => {
            let Ok(form) = std::str::from_utf8(text) else {
                return Ok(None);
            };
            return match replace_in_fields(form, Fields::OfAForm, swap)? {
                Some(replaced) => Ok(Some(Zeroizing::new(replaced.as_bytes().to_vec()))),
                None => Ok(None),
            };
        }
        TextKind::Json => {
            let Ok(mut whole) = serde_json::from_slice::<Value>(text) else {
                return Ok(None);
            };
            if !replace_in_json(&mut whole, swap)? {
                return Ok(None);
            }
            return Ok(Some(Zeroizing::new(whole.to_string().into_bytes())));
        }
    }
}

/// What:
/// Replaces in every text of a JSON value,
/// however deep it is,
/// and says whether anything changed.
/// Why:
/// The name that counts is the one of the nearest field around a text.
/// Texts in a list belong to the field that holds the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceInJson(whole: Json, swap: Swap): boolean
/// ```
fn replace_in_json(
    whole: &mut Value,
    swap: &mut Swap<'_>,
) -> Result<bool, SwapProblem> {
    let mut something_changed: bool = false;
    // What:
    // A list of the parts that still have to be looked at,
    // each with the name of its field.
    // Why:
    // A function that calls itself for each level could run out of room.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waiting: { part: Json; name: string | undefined }[] = [{ part: whole, name: undefined }];
    // ```
    let mut waiting: Vec<(&mut Value, Option<String>)> = vec![(whole, None)];
    while let Some((part, name)) = waiting.pop() {
        match part {
            Value::Object(fields) => {
                for (field_name, value) in fields.iter_mut() {
                    waiting.push((value, Some(field_name.clone())));
                }
            }
            Value::Array(entries) => {
                for entry in entries.iter_mut() {
                    waiting.push((entry, name.clone()));
                }
            }
            Value::String(text) => {
                // A text that is in no field has no name that a rule could mean.
                let Some(field_name) = name else {
                    continue;
                };
                let place: Place<'_> = Place::TextField(&field_name);
                if let Some(replaced) = swap.replace(text, place, Written::AsItIs)? {
                    *text = replaced.as_str().to_owned();
                    something_changed = true;
                }
            }
            Value::Null | Value::Bool(_) | Value::Number(_) => {}
        }
    }
    return Ok(something_changed);
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // in_texts.unit.test.ts
/// ```
#[cfg(test)]
#[path = "in_texts_tests.rs"]
mod tests;
