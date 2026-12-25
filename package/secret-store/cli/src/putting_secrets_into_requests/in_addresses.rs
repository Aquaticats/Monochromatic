//! What:
//! Goes through the path and the fields of an address.
//! Why:
//! Some sites take a key as `?key=...`,
//! and a few as a part of the path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function replaceInAddress(address: string, swap: Swap): string | undefined
//! ```

/// What:
/// Import the reading of encoded text.
/// Why:
/// The name of a field can be encoded as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: decodeURIComponent.
/// ```
use percent_encoding::percent_decode_str;

/// What:
/// A wrapper that overwrites its contents when they are no longer needed.
/// Why:
/// A replaced address has a real secret in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: call `buffer.fill(0)` by hand on a Uint8Array.
/// ```
use zeroize::Zeroizing;

/// What:
/// Replacing in one text.
/// Why:
/// The path is one text and so is the value of each field.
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
/// Which kind of field a list of fields holds.
/// Why:
/// A form is written like the end of an address,
/// and the rules name the two apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Fields = 'address' | 'form';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fields {
    /// Behind the `?` of an address.
    OfAnAddress,
    /// The text of a form.
    OfAForm,
}

/// What:
/// Replaces the stand-ins in an address where the rules expect them.
/// The address starts with the path,
/// without the name of the site.
/// `None` means that nothing had to change.
/// Why:
/// The path and the fields have different rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceInAddress(address: string, swap: Swap): string | undefined
/// ```
pub fn replace_in_address(
    address: &str,
    swap: &mut Swap<'_>,
) -> Result<Option<Zeroizing<String>>, SwapProblem> {
    let (path, fields): (&str, Option<&str>) = match address.split_once('?') {
        Some((path, fields)) => (path, Some(fields)),
        None => (address, None),
    };
    let new_path: Option<Zeroizing<String>> =
        swap.replace(path, Place::Path, Written::PercentEncoded)?;
    let new_fields: Option<Zeroizing<String>> = match fields {
        Some(text) => replace_in_fields(text, Fields::OfAnAddress, swap)?,
        None => None,
    };
    if new_path.is_none() && new_fields.is_none() {
        return Ok(None);
    }
    let mut whole: Zeroizing<String> = Zeroizing::new(String::new());
    whole.push_str(as_text(&new_path).unwrap_or(path));
    if let Some(text) = fields {
        whole.push('?');
        whole.push_str(as_text(&new_fields).unwrap_or(text));
    }
    return Ok(Some(whole));
}

/// What:
/// Replaces in text of the form `a=1&b=2`.
/// Why:
/// Everything that does not change keeps the way it was written,
/// also when that is unusual.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceInFields(text: string, fields: Fields, swap: Swap): string | undefined
/// ```
pub fn replace_in_fields(
    text: &str,
    fields: Fields,
    swap: &mut Swap<'_>,
) -> Result<Option<Zeroizing<String>>, SwapProblem> {
    let mut whole: Zeroizing<String> = Zeroizing::new(String::new());
    let mut something_changed: bool = false;
    for (index, field) in text.split('&').enumerate() {
        if index > 0 {
            whole.push('&');
        }
        let Some((written_name, value)) = field.split_once('=') else {
            whole.push_str(field);
            continue;
        };
        let name: String = plain_name(written_name);
        let place: Place<'_> = match fields {
            Fields::OfAnAddress => Place::AddressField(&name),
            Fields::OfAForm => Place::TextField(&name),
        };
        whole.push_str(written_name);
        whole.push('=');
        match swap.replace(value, place, Written::PercentEncoded)? {
            Some(replaced) => {
                whole.push_str(&replaced);
                something_changed = true;
            }
            None => whole.push_str(value),
        }
    }
    if !something_changed {
        return Ok(None);
    }
    return Ok(Some(whole));
}

/// What:
/// The name of a field without any encoding.
/// Why:
/// `+` stands for a space there.
/// The rules are written with plain names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plainName = (written: string) => decodeURIComponent(written.replaceAll('+', ' '));
/// ```
fn plain_name(written: &str) -> String {
    let with_spaces: String = written.replace('+', " ");
    return percent_decode_str(&with_spaces)
        .decode_utf8_lossy()
        .into_owned();
}

/// What:
/// Lends the text out of a wrapper that may be empty.
/// Why:
/// It is needed for the path and for the fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asText = (text: string | undefined) => text;
/// ```
fn as_text(text: &Option<Zeroizing<String>>) -> Option<&str> {
    return match text {
        Some(inner) => Some(inner.as_str()),
        None => None,
    };
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // in_addresses.unit.test.ts
/// ```
#[cfg(test)]
#[path = "in_addresses_tests.rs"]
mod tests;
