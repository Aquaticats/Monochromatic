//! What:
//!     Checks one machine name against the shared name rule and words its refusal.
//! Why:
//!     Amazon and libvirt destroy calls refuse an invalid name with the same sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function invalidNameMessage(name: string): string | undefined { ... }
//! ```

/// Whether one character may start an mvm guest name.
/// What:
///     `fn is_name_start` answers true for an ASCII letter or digit.
///     Its sibling `is_name_tail` also allows underscore and hyphen.
/// Why:
///     `validateName` requires the first character to be alphanumeric so a name cannot begin with an option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAlphaNum = (c) => /[A-Za-z0-9]/.test(c);
/// ```
fn is_name_start(character: char) -> bool {
    return character.is_ascii_alphanumeric();
}

/// Whether one character may follow the first character of an mvm guest name.
/// What:
///     `fn is_name_tail` answers true for an ASCII letter,
///     digit,
///     underscore or hyphen.
///     Its sibling `is_name_start` excludes underscore and hyphen.
/// Why:
///     Today's `validateName` accepts only those tail characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isVmNameChar = (c) => /[A-Za-z0-9_-]/.test(c);
/// ```
fn is_name_tail(character: char) -> bool {
    return character.is_ascii_alphanumeric() || character == '_' || character == '-';
}

/// Today's `validateName` refusal sentence for one invalid name,
/// or nothing when the name is valid.
/// What:
///     `pub(crate) fn invalid_name_message` checks a nonempty ASCII-alphanumeric first character
///     and only ASCII letters,
/// digits,
/// underscores and hyphens after it.
///     Its sibling is today's `validateName` throw in `package/mvm/guest-name/src/index.ts:81`.
/// Why:
///     An invalid name changes nothing,
///     and today's program refuses it before any template read or libvirt call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function invalidNameMessage(name: string): string | undefined { return isValidVmName(name) ? undefined : `invalid VM name: ${name} (must start with alphanumeric, contain only alphanumerics, hyphens, underscores)`; }
/// ```
pub(crate) fn invalid_name_message(name: &str) -> Option<String> {
    // What: the first character of the name, or nothing for an empty name.
    // Why:  an empty name is refused without reading a character.
    let Some(first) = name.chars().next() else {
        return Some(format!(
            "invalid VM name: {name} (must start with alphanumeric, contain only alphanumerics, hyphens, underscores)"
        ));
    };
    if !is_name_start(first) {
        return Some(format!(
            "invalid VM name: {name} (must start with alphanumeric, contain only alphanumerics, hyphens, underscores)"
        ));
    }
    for character in name.chars().skip(1) {
        if !is_name_tail(character) {
            return Some(format!(
                "invalid VM name: {name} (must start with alphanumeric, contain only alphanumerics, hyphens, underscores)"
            ));
        }
    }
    return None;
}
