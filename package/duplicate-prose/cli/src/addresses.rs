//! What:
//!     Takes mail addresses out of a passage's text and leaves a stand-in where each stood.
//! Why:
//!     Every passage is sent to Voyage,
//!     and no comparison needs to know whose address a sentence names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // withoutAddresses(text: string): string
//! ```

/// What:
///     The word that stands where an address was.
/// Why:
///     The sentence keeps its shape and its word count,
///     and a reader of the report sees that something was left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ADDRESS_STAND_IN = '<address>';
/// ```
pub(crate) const ADDRESS_STAND_IN: &str = "<address>";

/// What:
///     Endings of systemd unit names.
/// Why:
///     The unit `user@1000.service` is written like an address and is none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNIT_ENDINGS = ['mount', 'path', 'scope', 'service', 'slice', 'socket', 'target', 'timer'];
/// ```
const UNIT_ENDINGS: [&str; 8] = [
    "mount", "path", "scope", "service", "slice", "socket", "target", "timer",
];

/// What:
///     Says whether a byte can stand in the part of an address before the `@`.
///     `u8` is one byte,
///     where its sibling `char` is one whole character.
/// Why:
///     All these signs are one byte long in UTF-8,
///     so cutting the text beside one never cuts a character in two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNameSign = (sign: string): boolean => /[A-Za-z0-9._%+-]/.test(sign);
/// ```
fn is_name_byte(byte: u8) -> bool {
    return byte.is_ascii_alphanumeric() || b"._%+-".contains(&byte);
}

/// What:
///     Says whether a byte can stand in the host name after the `@`.
/// Why:
///     The first other sign ends the address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isHostSign = (sign: string): boolean => /[A-Za-z0-9.-]/.test(sign);
/// ```
fn is_host_byte(byte: u8) -> bool {
    return byte.is_ascii_alphanumeric() || b".-".contains(&byte);
}

/// What:
///     Says whether the text after an `@` is the host name of a mail address.
/// Why:
///     Package versions such as `typescript@7.0.2` end in a number and unit names in a known word;
///     both stay as they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isMailHost(host: string): boolean {
///   const dot = host.lastIndexOf('.');
///   if (dot < 1) return false;
///   const ending = host.slice(dot + 1);
///   return /^[A-Za-z]{2,}$/.test(ending) && !UNIT_ENDINGS.includes(ending);
/// }
/// ```
fn is_mail_host(host: &str) -> bool {
    // `rsplit_once` cuts at the last dot;
    // `let ... else` leaves the function when there is none.
    let Some((name, ending)) = host.rsplit_once('.') else {
        return false;
    };
    return !name.is_empty()
        && ending.len() > 1
        && ending.bytes().all(|byte| return byte.is_ascii_alphabetic())
        && !UNIT_ENDINGS.contains(&ending);
}

/// What:
///     Returns the text with `ADDRESS_STAND_IN` in place of every mail address.
///     `&str` lends the text for reading,
///     and `String` is a new text the caller owns.
/// Why:
///     Both sides of each `@` are read only up to the neighbouring one,
///     so the time grows with the length of the text and no more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutAddresses(text: string): string {
///   return text.replace(/[A-Za-z0-9._%+-]+@([A-Za-z0-9.-]+)/g, (all, host) => (isMailHost(host) ? '<address>' : all));
/// }
/// ```
pub(crate) fn without_addresses(text: &str) -> String {
    let mut kept: String = String::with_capacity(text.len());
    let mut rest: &str = text;
    // `split_once` gives the text before and after the next `@`,
    // and the loop ends when no `@` is left.
    while let Some((before, after)) = rest.split_once('@') {
        let name_length: usize = before
            .bytes()
            .rev()
            .take_while(|byte| return is_name_byte(*byte))
            .count();
        let host_length: usize = after
            .bytes()
            .take_while(|byte| return is_host_byte(*byte))
            .count();
        // A full stop after the address belongs to the sentence.
        let host: &str = after[..host_length].trim_end_matches(['.', '-']);
        if name_length > 0 && is_mail_host(host) {
            kept.push_str(&before[..before.len() - name_length]);
            kept.push_str(ADDRESS_STAND_IN);
            rest = &after[host.len()..];
        } else {
            kept.push_str(before);
            kept.push('@');
            rest = after;
        }
    }
    kept.push_str(rest);
    return kept;
}

/// Unit controls for the addresses taken out and for the look-alikes left in.
#[cfg(test)]
#[path = "addresses_tests.rs"]
mod tests;
