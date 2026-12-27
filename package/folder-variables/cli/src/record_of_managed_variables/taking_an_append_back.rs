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
/// Takes the text a project appended out of a value and answers the rest,
/// or nothing when it does not stand there any more.
/// The text may hold several items,
/// and then they have to follow each other as they were appended.
/// Why:
/// A value the person edited is left untouched.
/// The last place counts,
/// because the project appended at the end
/// and the person may have had the same item before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeAppendedText(current: string, text: string, separator: string): string | undefined {
///   if (text.length === 0) return undefined;
///   const wanted = text.split(separator);
///   const items = current.split(separator);
///   const place = items.findLastIndex((_, start) => wanted.every((item, offset) => items[start + offset] === item));
///   if (place < 0) return undefined;
///   items.splice(place, wanted.length);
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
    let wanted: Vec<&str> = text.split(separator).collect();
    let mut items: Vec<&str> = current.split(separator).collect();
    // What: `windows(n)` shows every run of `n` items that follow each other,
    //  `rposition` answers where the last fitting run starts,
    //  and `?` leaves the function with `None` when there is none.
    // Why: several options appended at once are several items here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const place = items.findLastIndex((_, start) => wanted.every((item, offset) => items[start + offset] === item));
    // if (place < 0) return undefined;
    // ```
    let place: usize = items
        .windows(wanted.len())
        .rposition(|run| return run == wanted.as_slice())?;
    // What: `drain(a..b)` takes the items from `a` up to, not including, `b` out of the list.
    //  It answers them, and dropping that answer is what removes them.
    // Why: what the person has in front and behind stays in its order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // items.splice(place, wanted.length);
    // ```
    drop(items.drain(place..place + wanted.len()));
    return Some(items.join(separator));
}
