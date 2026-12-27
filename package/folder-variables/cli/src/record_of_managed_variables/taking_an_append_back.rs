//! What:
//! Takes what a project appended back out of a value.
//! Why:
//! A person may have changed the value meanwhile,
//! so only a whole item between the separators is taken out.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function removeAppendedText(current: string, text: string, separator: string): string | undefined
//! ```

/// What:
/// Removes one whole appended item from a value and answers the rest.
/// Why:
/// The caller restores or unsets the variable when nothing is left,
/// and a value the person edited is left untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeAppendedText(current: string, text: string, separator: string): string | undefined {
///   if (text.length === 0) return undefined;
///   const items = current.split(separator);
///   const place = items.indexOf(text);
///   if (place < 0) return undefined;
///   items.splice(place, 1);
///   return items.join(separator);
/// }
/// ```
pub fn remove_appended_text(
    current: &str,
    text: &str,
    separator: &str,
) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    let mut items: Vec<&str> = current.split(separator).collect();
    let place: usize = items.iter().position(|item| return *item == text)?;
    items.remove(place);
    return Some(items.join(separator));
}
