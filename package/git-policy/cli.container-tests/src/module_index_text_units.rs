//! What:
//!  String position helpers that count JavaScript UTF-16 code units,
//!  matching the captured TypeScript source.
//! Why:
//!  The captured functions expose character positions and slice by them;
//!  Rust strings count bytes while JavaScript counts UTF-16 units,
//!  so one shared helper keeps unicode text at the same positions and slices.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Built in, so there is nothing to import here.
//! // text.charAt(index), text.slice(start, end), text.indexOf(needle, from)
//! ```

/// Number of UTF-16 code units in one text.
pub(crate) fn utf16_len(text: &str) -> usize {
    return text.encode_utf16().count();
}

/// Compare two texts by UTF-16 code units,
/// the order JavaScript's default sort uses.
pub(crate) fn compare_utf16(
    left: &str,
    right: &str,
) -> std::cmp::Ordering {
    return left.encode_utf16().cmp(right.encode_utf16());
}

/// The character at one UTF-16 unit position,
/// or nothing when the position is past the end or inside a surrogate pair.
pub(crate) fn char_at(
    text: &str,
    unit: usize,
) -> Option<char> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let value: u16 = *units.get(unit)?;
    if value < 128 {
        return char::from_u32(u32::from(value));
    }
    return char::from_u32(u32::from(value));
}

/// Slice one text the way JavaScript's `String.prototype.slice`
/// counts positions in UTF-16 code units and clamps both ends.
pub(crate) fn js_slice(
    text: &str,
    start: isize,
    end: isize,
) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    let length: isize = isize::try_from(units.len()).expect("text length fits in isize");
    let from: isize = if start < 0 {
        std::cmp::max(length + start, 0)
    } else {
        std::cmp::min(start, length)
    };
    let to: isize = if end < 0 {
        std::cmp::max(length + end, 0)
    } else {
        std::cmp::min(end, length)
    };
    if to <= from {
        return String::new();
    }
    let start_index: usize = usize::try_from(from).expect("clamped slice start is non-negative");
    let end_index: usize = usize::try_from(to).expect("clamped slice end is non-negative");
    return String::from_utf16_lossy(&units[start_index..end_index]);
}

/// Slice one text from a UTF-16 unit position to the end.
pub(crate) fn slice_from_unit(
    text: &str,
    start: usize,
) -> String {
    let end: usize = utf16_len(text);
    return js_slice(
        text,
        isize::try_from(start).expect("unit position fits in isize"),
        isize::try_from(end).expect("unit length fits in isize"),
    );
}

/// Slice one text between two UTF-16 unit positions.
pub(crate) fn slice_units(
    text: &str,
    start: usize,
    end: usize,
) -> String {
    return js_slice(
        text,
        isize::try_from(start).expect("unit position fits in isize"),
        isize::try_from(end).expect("unit length fits in isize"),
    );
}

/// Whether one text holds a prefix starting at one UTF-16 unit position.
pub(crate) fn starts_with_at(
    text: &str,
    prefix: &str,
    unit: usize,
) -> bool {
    let end: usize = unit + utf16_len(prefix);
    return slice_units(text, unit, end) == prefix;
}

/// Position of a literal needle from one UTF-16 unit position,
/// or -1 when the needle is absent there.
pub(crate) fn index_of_units(
    text: &str,
    needle: &str,
    from_unit: usize,
) -> isize {
    let units: Vec<u16> = text.encode_utf16().collect();
    let needle_units: Vec<u16> = needle.encode_utf16().collect();
    if needle_units.is_empty() {
        return isize::try_from(from_unit).expect("unit position fits in isize");
    }
    if from_unit > units.len() || needle_units.len() > units.len() {
        return -1;
    }
    let last_start: usize = units.len() - needle_units.len();
    if from_unit > last_start {
        return -1;
    }
    for start in from_unit..=last_start {
        if units[start..start + needle_units.len()] == needle_units[..] {
            return isize::try_from(start).expect("unit position fits in isize");
        }
    }
    return -1;
}

/// Last position of a literal needle in one text,
/// or -1 when the needle is absent.
pub(crate) fn last_index_of_units(
    text: &str,
    needle: &str,
) -> isize {
    let units: Vec<u16> = text.encode_utf16().collect();
    let needle_units: Vec<u16> = needle.encode_utf16().collect();
    if needle_units.is_empty() {
        return isize::try_from(units.len()).expect("unit length fits in isize");
    }
    if needle_units.len() > units.len() {
        return -1;
    }
    let last_start: usize = units.len() - needle_units.len();
    for start in (0..=last_start).rev() {
        if units[start..start + needle_units.len()] == needle_units[..] {
            return isize::try_from(start).expect("unit position fits in isize");
        }
    }
    return -1;
}
