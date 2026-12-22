//! What:
//! what the commands print,
//! including lines,
//! tables,
//! colour and JSON.
//! Why:
//! one output layer keeps every command's terminal wording and pipe behaviour consistent.
//!
//! Colour is dropped when the output is not a terminal or `NO_COLOR` is set,
//! and a closed pipe ends quietly instead of crashing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shared output helpers: paint, hint, error, json, table.
//! ```

/// What:
/// imports `AnsiColor` and `Style` from `anstyle`;
/// these wrap ANSI colour settings for terminal text.
/// Why:
/// the output helpers define the success,
/// warning,
/// error,
/// title and dim styles from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnsiColor, Style } from 'anstyle';
/// ```
use anstyle::{
    AnsiColor,
    Style,
};

/// What:
/// imports `Cell`,
/// `Color`,
/// `ContentArrangement`,
/// `Table` and the `presets` module from `comfy-table`;
/// `comfy-table` is a terminal table formatter.
/// Why:
/// commands print aligned tables and need cells,
/// colours,
/// dynamic arrangement and the borderless preset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Table, Cell, Color, ContentArrangement, presets } from 'comfy-table';
/// ```
use comfy_table::{
    Cell,
    Color,
    ContentArrangement,
    Table,
    presets,
};

/// What:
/// `macro_rules! outln` defines a printing macro like `println!` that ignores a closed pipe.
/// Why:
/// a reader who pipes output into `head` should not see a panic when the pipe closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outln(...parts: unknown[]): void { try { console.log(...parts); } catch {} }
/// ```
macro_rules! outln {
    // `() => {{ ... }}` is the zero-argument arm; the double braces form the macro expansion block.
    () => {{
        // `use std::io::Write` brings the `writeln!` trait method into scope for this expansion.
        use std::io::Write;
        // `let _ = writeln!(...)` writes and deliberately discards the error, including broken pipe.
        let _ = writeln!(anstream::stdout());
    }};
    // `($($arg:tt)*)` captures the remaining tokens as a format string and its arguments.
    ($($arg:tt)*) => {{
        use std::io::Write;
        let _ = writeln!(anstream::stdout(), $($arg)*);
    }};
}

/// What:
/// `GOOD: Style` is the green success style;
/// its siblings are `WARN`,
/// `BAD`,
/// `TITLE` and `DIM`.
/// Why:
/// every success line uses the same colour so the interface reads consistently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GOOD = green;
/// ```
pub const GOOD: Style = AnsiColor::Green.on_default();
/// What:
/// `WARN: Style` is the yellow style for something to look at.
/// Why:
/// warnings need a colour distinct from success and failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WARN = yellow;
/// ```
pub const WARN: Style = AnsiColor::Yellow.on_default();
/// What:
/// `BAD: Style` is the red style for refused or broken states.
/// Why:
/// errors and blocked states need the strongest colour signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BAD = red;
/// ```
pub const BAD: Style = AnsiColor::Red.on_default();
/// What:
/// `TITLE: Style` is the bold style for section titles.
/// Why:
/// titles should stand out without relying on colour alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TITLE = bold;
/// ```
pub const TITLE: Style = Style::new().bold();
/// What:
/// `DIM: Style` is the dimmed style for secondary detail.
/// Why:
/// hints and counts should recede behind the main line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DIM = dim;
/// ```
pub const DIM: Style = Style::new().dimmed();

/// What:
/// `fn paint` wraps `text` in `style`'s opening and closing ANSI codes.
/// Why:
/// commands can colour a word while keeping the rest of the line plain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function paint(style: Style, text: string): string { return `${style}${text}${style.reset}`; }
/// ```
pub fn paint(
    style: Style,
    text: &str,
) -> String {
    // `{style}{text}{style:#}` prints the opening code, the text and the style's reset code.
    return format!("{style}{text}{style:#}");
}

/// What:
/// `fn hint` prints a suggested next command in the dim style.
/// Why:
/// each command points the person at the useful follow-up without competing with the result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hint(text: string): void { outln(paint(DIM, text)); }
/// ```
pub fn hint(text: &str) {
    outln!("{}", paint(DIM, text));
}

/// What:
/// `fn error` prints a red `error:` prefix and message to standard error.
/// Why:
/// scripts reading standard output must not receive error text mixed into their data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function error(message: string): void { console.error(`${paint(BAD, 'error:')} ${message}`); }
/// ```
pub fn error(message: &str) {
    /// What:
    /// `use std::io::Write` brings `writeln!` into scope for `anstream::stderr()`.
    /// Why:
    /// writing to the error stream needs the `Write` trait in scope.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // no import: stderr.write is built in.
    /// ```
    use std::io::Write;
    // The leading `{}` formats the painted red prefix and the message follows it.
    let _ = writeln!(anstream::stderr(), "{} {message}", paint(BAD, "error:"));
}

/// What:
/// `fn json` prints any serializable value as indented JSON.
/// Why:
/// every `--json` command uses one indentation and one error path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function json<T>(value: T): void { outln(JSON.stringify(value, null, 2)); }
/// ```
pub fn json<T: serde::Serialize>(value: &T) -> wfwc_core::Result<()> {
    // `serde_json::to_string_pretty(value)?` serializes with the `?` converting a JSON error into the crate error.
    outln!("{}", serde_json::to_string_pretty(value)?);
    // `Ok(())` is the success result carrying no value.
    return Ok(());
}

/// What:
/// `fn table` builds a borderless table that wraps to the terminal width.
/// Why:
/// every listing shares the same compact look and bold header row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function table(header: string[]): Table;
/// ```
pub fn table(header: &[&str]) -> Table {
    // `Table::new()` creates an empty comfy-table table.
    let mut table = Table::new();
    // `.load_style(presets::NOTHING)` removes borders; `.set_content_arrangement(ContentArrangement::Dynamic)` wraps cells to width.
    table
        .load_style(presets::NOTHING)
        .set_content_arrangement(ContentArrangement::Dynamic);
    // `.iter().map(|h| ...)` borrows each header name and builds a bold cell; `.collect()` is avoided because `set_header` takes an iterator.
    table.set_header(header.iter().map(|h| {
        return Cell::new(h).add_attribute(comfy_table::Attribute::Bold);
    }));
    return table;
}

/// What:
/// `fn action_cell` builds a coloured allow-or-block table cell.
/// Why:
/// listings show the same word and colour for each action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function actionCell(action: Action): Cell;
/// ```
pub fn action_cell(action: wfwc_core::model::Action) -> Cell {
    // `match action { ... }` handles both enum variants; the arms return green `allow` or red `block` cells.
    return match action {
        wfwc_core::model::Action::Allow => Cell::new("allow").fg(Color::Green),
        wfwc_core::model::Action::Block => Cell::new("block").fg(Color::Red),
    };
}

/// What:
/// `fn direction_word` returns the short word `"in"` or `"out"` for a direction.
/// Why:
/// tables have little horizontal room and use the short direction words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function directionWord(direction: Direction): 'in' | 'out';
/// ```
pub fn direction_word(direction: wfwc_core::model::Direction) -> &'static str {
    // `match direction` returns a borrowed constant string for each variant.
    return match direction {
        wfwc_core::model::Direction::In => "in",
        wfwc_core::model::Direction::Out => "out",
    };
}

/// What:
/// `fn protocol_word` turns an IP protocol number into `"ICMP"`,
/// `"TCP"`,
/// `"UDP"`,
/// `"ICMPv6"`,
/// `"any"` or the number itself.
/// Why:
/// tables and diagnostics should show protocol names where Windows uses well-known numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function protocolWord(protocol: number): string;
/// ```
pub fn protocol_word(protocol: i32) -> String {
    // `.to_string()` converts each literal or number into an owned `String`; `match` arms cover known protocol numbers.
    return match protocol {
        1 => "ICMP".to_string(),
        6 => "TCP".to_string(),
        17 => "UDP".to_string(),
        58 => "ICMPv6".to_string(),
        256 => "any".to_string(),
        other => other.to_string(),
    };
}

/// What:
/// `fn local_time` formats an ISO timestamp in this computer's time zone,
/// or returns the input when unreadable.
/// Why:
/// event times should read in local time without hiding a malformed stored value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function localTime(iso: string): string;
/// ```
pub fn local_time(iso: &str) -> String {
    // `let Ok(instant) = ... else { return ... }` is a let-else binding; `Ok` is the success variant and the else branch returns the original text.
    let Ok(instant) = iso.parse::<jiff::Timestamp>() else {
        return iso.to_string();
    };
    // `.to_datetime(instant)` attaches the system time zone; `.strftime(...)` formats it; `.to_string()` owns the result.
    return jiff::tz::TimeZone::system()
        .to_datetime(instant)
        .strftime("%m-%d %H:%M:%S")
        .to_string();
}

/// What:
/// `fn file_name` returns the text after the last backslash or slash in a path,
/// or the path itself when there is none.
/// Why:
/// listings show just the program name while rules keep the full path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileName(path: string): string { return path.split(/[\\/]/).pop() ?? path; }
/// ```
pub fn file_name(path: &str) -> &str {
    // `rsplit(['\\', '/']).next()` yields the last segment as a borrowed slice; `unwrap_or(path)` falls back to the whole path.
    return path.rsplit(['\\', '/']).next().unwrap_or(path);
}
