//! What:
//! Takes what a project appended back out of a value.
//! Why:
//! A person may have changed the value meanwhile,
//! so only text that stands as its own item is taken out.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function removeAppendedText(current: string, text: string, separator: string): string | undefined
//! ```

/// What:
/// Removes one appended text from a value and answers the rest.
/// Why:
/// The caller restores or unsets the variable when nothing is left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeAppendedText(current: string, text: string, separator: string): string | undefined {
///   if (text.length === 0) return undefined;
///   const left = current.includes(':' + text) ? ... : ...;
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
    let chunk: String = if current.starts_with(text) {
        text.to_owned()
    } else {
        format!("{separator}{text}")
    };
    let position = current.find(&chunk)?;
    let mut rest: String = String::new();
    rest.push_str(&current[..position]);
    rest.push_str(&current[position + chunk.len()..]);
    return Some(rest);
}
