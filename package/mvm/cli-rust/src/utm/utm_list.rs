//! What:
//!     Asks UTM for its machine list on one Mac and parses its printed rows.
//! Why:
//!     A listing matches each note to UTM's rows only by the identifier the note carries,
//!     never by a machine name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/utm/utm-list.ts
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's parser trims every printed line the way JavaScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trimmed = line.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the host caller.
use crate::starting_programs_and_ssh::ssh_to_a_host::HostSsh;

/// Import the UTM settings that bound the call.
use crate::utm::utm_on_a_mac::UtmSettings;
/// Import the one `utmctl` call that refuses a failed answer.
use crate::utm::utm_on_a_mac::utmctl_or_throw;

/// One row of `utmctl list`.
/// What:
///     `UtmListRow` holds the machine identifier,
/// UTM's status word and the display name.
///     Its sibling is today's `UtmListRow`.
/// Why:
///     A note is matched to a row by its identifier and its state read from the status word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UtmListRow = { readonly uuid: string; readonly status: string; readonly name: string };
/// ```
pub(crate) struct UtmListRow {
    /// Machine identifier UTM knows.
    pub(crate) uuid: String,
    /// Status word UTM printed.
    pub(crate) status: String,
}

/// Split text on spaces,
/// tabs and line breaks,
/// dropping empty pieces.
/// What:
///     `fn split_whitespace(text: &str) -> Vec<&str>` answers the non-empty pieces in order.
///     Its sibling is today's `splitWhitespace` in `host-memory.ts`.
/// Why:
///     `utmctl list` separates the identifier and status by spacing a person sees as columns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitWhitespace(text) { return text.split(/[ \t\r\n]+/).filter(Boolean); }
/// ```
fn split_whitespace(text: &str) -> Vec<&str> {
    let mut pieces: Vec<&str> = Vec::new();
    let mut start: Option<usize> = Option::None;
    for (index, character) in text.char_indices() {
        let separator: bool = matches!(character, ' ' | '\t' | '\n' | '\r');
        if separator {
            if let Some(begin) = start {
                pieces.push(&text[begin..index]);
                start = Option::None;
            }
            continue;
        }
        if start.is_none() {
            start = Some(index);
        }
    }
    if let Some(begin) = start {
        pieces.push(&text[begin..]);
    }
    return pieces;
}

/// Parse `utmctl list`'s printed rows.
/// What:
///     `pub(crate) fn parse_utm_list` reads a header line then `UUID Status Name` rows,
///     with the name being everything after the status.
///     Its sibling is today's `parseUtmList`.
/// Why:
///     A row that is not an identifier,
///     a status and a name is refused in today's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseUtmList(text) { ... }
/// ```
pub(crate) fn parse_utm_list(text: &str) -> Result<Vec<UtmListRow>, String> {
    let mut rows: Vec<UtmListRow> = Vec::new();
    for line in text.split('\n') {
        let trimmed: String = trim_javascript(line).to_owned();
        if trimmed.is_empty() || trimmed.starts_with("UUID ") {
            continue;
        }
        let pieces: Vec<&str> = split_whitespace(trimmed.as_str());
        if pieces.len() < 3 {
            return Err(format!(
                "utmctl list printed a row that is not UUID, status and name: \"{trimmed}\""
            ));
        }
        rows.push(UtmListRow {
            uuid: pieces[0].to_owned(),
            status: pieces[1].to_owned(),
        });
    }
    return Ok(rows);
}

/// Ask UTM for its list on one Mac.
/// What:
///     `pub(crate) fn utm_list` runs `utmctl list` and parses what it printed.
///     Its sibling is today's `utmList`.
/// Why:
///     The listing matches notes to these rows by identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function utmList({ alias }) { return parseUtmList(await utmctlOrThrow({ alias, args: ['list'] })); }
/// ```
pub(crate) fn utm_list(
    host: &mut HostSsh,
    alias: &str,
    settings: &UtmSettings,
) -> Result<Vec<UtmListRow>, String> {
    let text: String = utmctl_or_throw(host, alias, settings, &["list"])?;
    return parse_utm_list(text.as_str());
}
