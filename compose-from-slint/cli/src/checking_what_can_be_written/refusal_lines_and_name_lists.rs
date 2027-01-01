//! The shared refusal list and the whitespace-separated name check.
//!
//! What:
//! `Refusals` is the list of refusal lines one walk collects,
//! and `has_name` says whether a compact string list holds one written name.
//! Why:
//! one list type and one lookup keep checker modules from drifting apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Refusals = string[];
//! function hasName(list: string, name: string): boolean
//! ```

/// What:
/// `Refusals` is the list of refusal lines collected for one document.
/// Why:
/// one run reports every gap,
/// not only the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Refusals = string[];
/// ```
pub(crate) type Refusals = Vec<String>;

/// What:
/// `has_name(list, name)` says whether a whitespace-separated list contains a name.
/// Why:
/// compact string lists replace long arrays of property names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasName(list: string, name: string): boolean { return list.split(' ').includes(name); }
/// ```
pub(crate) fn has_name(
    list: &str,
    name: &str,
) -> bool {
    // Walk the words of the list until one equals the name.
    for word in list.split_whitespace() {
        // A matching word means the name is allowed.
        if word == name {
            return true;
        }
    }
    // No word matched.
    return false;
}
