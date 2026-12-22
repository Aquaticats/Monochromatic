//! What:
//!     Turning numbers,
//!     times and names from other people's files into words a person reads safely.
//! Why:
//!     Counts and durations must sound like speech,
//!     columns must line up with non-ASCII letters,
//!     and a control character in a file name must never change the screen or fake a line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function sanitizeExternal(text: string): string
//! export function displayWidth(text: string): number
//! export function formatCount(count: number): string
//! export function formatAgo(secondsAgo: number): string
//! export function formatRemaining(secondsRemaining: number): string
//! ```

/// What:
///     `SECONDS_PER_MINUTE` is the number of seconds in one minute;
///     its siblings below hold one hour and one day.
/// Why:
///     Duration speech chooses whole minutes and hours through named constants,
///     so no bare multiplier hides the unit change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECONDS_PER_MINUTE = 60;
/// ```
const SECONDS_PER_MINUTE: i64 = 60;
/// What:
///     `SECONDS_PER_HOUR` is the number of seconds in one hour.
/// Why:
///     Durations of an hour or more read as hours instead of large minute counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECONDS_PER_HOUR = SECONDS_PER_MINUTE * 60;
/// ```
const SECONDS_PER_HOUR: i64 = SECONDS_PER_MINUTE * 60;
/// What:
///     `SECONDS_PER_DAY` is the number of seconds in one day.
/// Why:
///     Old refusals read as days instead of hundreds of hours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECONDS_PER_DAY = SECONDS_PER_HOUR * 24;
/// ```
const SECONDS_PER_DAY: i64 = SECONDS_PER_HOUR * 24;

/// What:
///     `LOWEST_PORT` and `HIGHEST_PORT` are the ends of the port range Windows Firewall accepts.
/// Why:
///     Typed ports and the not-a-port screen share one named range instead of bare numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOWEST_PORT = 1;
/// const HIGHEST_PORT = 65535;
/// ```
pub(crate) const LOWEST_PORT: u16 = 1;
/// The highest port number Windows Firewall accepts.
pub(crate) const HIGHEST_PORT: u16 = 65535;

/// What:
///     `sanitize_external` turns any control character in text from another program into visible escapes,
///     so one name stays on one line.
/// Why:
///     File and product names come from other people's files,
///     and a newline or terminal escape in one must not fake a screen line or change its styling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sanitizeExternal(text: string): string {
///   return [...text].map((c) => {
///     if (c === '\n') return '\\n';
///     if (c === '\r') return '\\r';
///     if (c === '\t') return '\\t';
///     if (isControl(c) || c === '\u2028' || c === '\u2029') return `\\u{${codePoint.toString(16)}}`;
///     return c;
///   }).join('');
/// }
/// ```
pub fn sanitize_external(text: &str) -> String {
    // An owned `String` starts empty; `String` allocates growable text,
    // where `&str` would borrow and could not collect replacements.
    let mut cleaned: String = String::new();
    // `chars()` walks whole Unicode characters, so no byte of a multi-byte letter is cut.
    for character in text.chars() {
        // Newlines and tabs become ordinary backslash escapes, which keep them visible.
        if character == '\n' {
            cleaned.push_str("\\n");
            continue;
        }
        if character == '\r' {
            cleaned.push_str("\\r");
            continue;
        }
        if character == '\t' {
            cleaned.push_str("\\t");
            continue;
        }
        // Unicode line separators are not `is_control`, but they still split a line.
        let is_line_separator: bool = character == '\u{2028}' || character == '\u{2029}';
        if character.is_control() || is_line_separator {
            // `format!` builds the visible escape text for any other control character.
            let escaped: String = format!("\\u{{{:04X}}}", character as u32);
            cleaned.push_str(&escaped);
            continue;
        }
        cleaned.push(character);
    }
    return cleaned;
}

/// What:
///     `char_width` gives how many terminal columns one character takes:
///     zero for combining marks,
///     two for East Asian wide characters,
///     and one otherwise.
/// Why:
///     Padding by character count would misalign a name containing `e` and a combining accent or a wide letter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function charWidth(c: string): 0 | 1 | 2
/// ```
fn char_width(character: char) -> usize {
    // Combining marks sit on the previous character and take no column of their own.
    let code: u32 = character as u32;
    let combining: bool = (0x0300..=0x036F).contains(&code)
        || (0x1AB0..=0x1AFF).contains(&code)
        || (0x1DC0..=0x1DFF).contains(&code)
        || (0x20D0..=0x20FF).contains(&code)
        || (0xFE20..=0xFE2F).contains(&code);
    if combining {
        return 0;
    }
    // Common wide and fullwidth ranges take two columns.
    let wide: bool = (0x1100..=0x115F).contains(&code)
        || (0x2E80..=0xA4CF).contains(&code)
        || (0xAC00..=0xD7A3).contains(&code)
        || (0xF900..=0xFAFF).contains(&code)
        || (0xFE30..=0xFE4F).contains(&code)
        || (0xFF00..=0xFF60).contains(&code)
        || (0xFFE0..=0xFFE6).contains(&code)
        || (0x1F300..=0x1FAFF).contains(&code);
    if wide {
        return 2;
    }
    return 1;
}

/// What:
///     `display_width` counts the terminal columns a whole sanitized text fills.
/// Why:
///     Every padded column and wrapped line measures columns,
///     not bytes and not Unicode characters,
///     so names with non-ASCII letters stay lined up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function displayWidth(text: string): number {
///   return [...text].reduce((sum, c) => sum + charWidth(c), 0);
/// }
/// ```
pub fn display_width(text: &str) -> usize {
    // `usize` is the count type `str::len` and padding use,
    // where `u32` would need casting at every width comparison.
    let mut width: usize = 0;
    for character in text.chars() {
        width += char_width(character);
    }
    return width;
}

/// What:
///     `format_count` writes a number of times as speech:
///     `once` for one and `N times` otherwise.
/// Why:
///     Screens say `once` and `655 times` instead of a bare number beside a noun that does not fit `once`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatCount(count: number): string {
///   return count === 1 ? 'once' : `${count} times`;
/// }
/// ```
pub fn format_count(count: u32) -> String {
    if count == 1 {
        return "once".to_string();
    }
    // `format!` puts the number and word into one owned string.
    // `u32` holds refusal counts without a sign, where `usize` would vary by platform.
    return format!("{count} times");
}

/// What:
///     `format_plural` picks a singular or plural noun for a count,
///     including the number in front.
/// Why:
///     Labels such as `1 program` and `266 programs` stay grammatically right in every sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatPlural(count: number, singular: string, plural: string): string {
///   return `${count} ${count === 1 ? singular : plural}`;
/// }
/// ```
pub fn format_plural(
    count: usize,
    singular: &str,
    plural: &str,
) -> String {
    if count == 1 {
        // `format!` joins the count with the singular noun.
        return format!("{count} {singular}");
    }
    return format!("{count} {plural}");
}

/// What:
///     `duration_amount` breaks a non-negative second count into one whole unit and its name.
/// Why:
///     Spoken durations choose one unit for both `ago` and `more` phrases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function durationAmount(seconds: number): [number, string] {
///   if (seconds < SECONDS_PER_MINUTE) return [seconds, 'second'];
///   if (seconds < SECONDS_PER_HOUR) return [Math.floor(seconds / SECONDS_PER_MINUTE), 'minute'];
///   if (seconds < SECONDS_PER_DAY) return [Math.floor(seconds / SECONDS_PER_HOUR), 'hour'];
///   return [Math.floor(seconds / SECONDS_PER_DAY), 'day'];
/// }
/// ```
fn duration_amount(seconds: i64) -> (i64, &'static str) {
    if seconds < SECONDS_PER_MINUTE {
        // `(seconds, "second")` is a pair returned as the whole unit and its name.
        return (seconds, "second");
    }
    if seconds < SECONDS_PER_HOUR {
        return (seconds / SECONDS_PER_MINUTE, "minute");
    }
    if seconds < SECONDS_PER_DAY {
        return (seconds / SECONDS_PER_HOUR, "hour");
    }
    return (seconds / SECONDS_PER_DAY, "day");
}

/// What:
///     `unit_with_count` writes one unit count with `1` singular and any other count plural.
/// Why:
///     `1 minute` and `2 minutes` both appear in elapsed and remaining times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unitWithCount(amount: number, unit: string): string {
///   return `${amount} ${unit}${amount === 1 ? '' : 's'}`;
/// }
/// ```
fn unit_with_count(
    amount: i64,
    unit: &str,
) -> String {
    if amount == 1 {
        // `format!` keeps the single unit without an `s`.
        return format!("{amount} {unit}");
    }
    return format!("{amount} {unit}s");
}

/// What:
///     `format_ago` writes how long ago something happened,
///     such as `20 seconds ago` or `2 minutes ago`.
/// Why:
///     Refusal lists and undo confirmation say when something happened instead of showing a timestamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatAgo(secondsAgo: number): string {
///   if (secondsAgo <= 0) return 'just now';
///   const [amount, unit] = durationAmount(secondsAgo);
///   return `${unitWithCount(amount, unit)} ago`;
/// }
/// ```
pub fn format_ago(seconds_ago: i64) -> String {
    if seconds_ago <= 0 {
        return "just now".to_string();
    }
    // The pair holds the whole unit count and its name.
    let (amount, unit): (i64, &'static str) = duration_amount(seconds_ago);
    let counted: String = unit_with_count(amount, unit);
    // `format!` adds the spoken `ago` suffix.
    return format!("{counted} ago");
}

/// What:
///     `format_remaining` writes how long an answer still lasts,
///     such as `for 12 more minutes`.
/// Why:
///     `wfwc rules` shows remaining time for answers that end by a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatRemaining(secondsRemaining: number): string {
///   if (secondsRemaining <= 0) return 'ending now';
///   const [amount, unit] = durationAmount(secondsRemaining);
///   const plural = amount === 1 ? '' : 's';
///   return `for ${amount} more ${unit}${plural}`;
/// }
/// ```
pub fn format_remaining(seconds_remaining: i64) -> String {
    if seconds_remaining <= 0 {
        return "ending now".to_string();
    }
    let (amount, unit): (i64, &'static str) = duration_amount(seconds_remaining);
    if amount == 1 {
        // `format!` puts `more` between the number and its singular unit.
        return format!("for {amount} more {unit}");
    }
    return format!("for {amount} more {unit}s");
}

/// What:
///     `count_word` writes small counts as an English word with its first letter capital,
///     such as `Two rules`.
/// Why:
///     A heading that starts with a number reads as speech in the accepted screens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countWord(count: number): string {
///   const words = ['Zero', 'One', 'Two', ...];
///   return words[count] ?? String(count);
/// }
/// ```
pub fn count_word(count: usize) -> String {
    // `match` picks the word for each small count without an array lookup that could miss.
    match count {
        0 => return "Zero".to_string(),
        1 => return "One".to_string(),
        2 => return "Two".to_string(),
        3 => return "Three".to_string(),
        4 => return "Four".to_string(),
        5 => return "Five".to_string(),
        6 => return "Six".to_string(),
        7 => return "Seven".to_string(),
        8 => return "Eight".to_string(),
        9 => return "Nine".to_string(),
        10 => return "Ten".to_string(),
        11 => return "Eleven".to_string(),
        12 => return "Twelve".to_string(),
        _ => {
            // Larger counts stay numerals so the word list cannot run out.
            return count.to_string();
        }
    }
}

/// What:
///     `parent_text` drops the last path part and keeps the folder text as it was spelled.
/// Why:
///     The stopped list shows the folder a normal refused program sits in,
///     while a path that is moved onto its own line stays whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parentText(path: string): string {
///   const trimmed = path.replace(/[\\/]+$/, '');
///   const at = Math.max(trimmed.lastIndexOf('\\'), trimmed.lastIndexOf('/'));
///   return at <= 0 ? trimmed : trimmed.slice(0, at);
/// }
/// ```
pub fn parent_text(path: &str) -> String {
    // `trim_end_matches` removes trailing separators without allocating when there are none.
    let trimmed: &str = path.trim_end_matches(['\\', '/']);
    // `rfind` finds the last separator before the file name.
    let separator: Option<usize> = trimmed.rfind(['\\', '/']);
    let Some(position) = separator else {
        return trimmed.to_string();
    };
    if position == 0 {
        return trimmed.to_string();
    }
    // `[..position]` borrows the text before that separator, then `.to_string()` owns the folder text.
    return trimmed[..position].to_string();
}

/// What:
///     `strip_exe_extension` removes a trailing `.exe` from a file name without regard to case.
/// Why:
///     `Done. Try again in cargo.` names the program the way the person knows it,
///     without the extension.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stripExeExtension(fileName: string): string {
///   return fileName.toLowerCase().endsWith('.exe') ? fileName.slice(0, -4) : fileName;
/// }
/// ```
pub(crate) fn strip_exe_extension(file_name: &str) -> String {
    let lowered: String = file_name.to_lowercase();
    if !lowered.ends_with(".exe") {
        return file_name.to_string();
    }
    // The last four bytes are ASCII `.exe`, so slicing before them never cuts a UTF-8 character.
    let cut: usize = file_name.len() - ".exe".len();
    let stem: Option<&str> = file_name.get(..cut);
    match stem {
        Some(text) => return text.to_string(),
        None => return file_name.to_string(),
    }
}
