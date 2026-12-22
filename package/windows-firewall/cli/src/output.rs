//! What the commands print:
//! lines,
//! tables,
//! colour and JSON.
//!
//! Colour is dropped when the output is not a terminal or `NO_COLOR` is set,
//! and a closed pipe ends quietly instead of crashing.

use anstyle::{
    AnsiColor,
    Style,
};
use comfy_table::{
    Cell,
    Color,
    ContentArrangement,
    Table,
    presets,
};

/// `println!` that ignores a closed pipe.
macro_rules! outln {
    () => {{
        use std::io::Write;
        let _ = writeln!(anstream::stdout());
    }};
    ($($arg:tt)*) => {{
        use std::io::Write;
        let _ = writeln!(anstream::stdout(), $($arg)*);
    }};
}

/// Text styles used across commands.
pub const GOOD: Style = AnsiColor::Green.on_default();
/// Something to look at.
pub const WARN: Style = AnsiColor::Yellow.on_default();
/// Refused or broken.
pub const BAD: Style = AnsiColor::Red.on_default();
/// Section titles.
pub const TITLE: Style = Style::new().bold();
/// Secondary detail.
pub const DIM: Style = Style::new().dimmed();

/// The text wrapped in a style.
pub fn paint(
    style: Style,
    text: &str,
) -> String {
    return format!("{style}{text}{style:#}");
}

/// A suggested next command.
pub fn hint(text: &str) {
    outln!("{}", paint(DIM, text));
}

/// Print an error to standard error.
pub fn error(message: &str) {
    use std::io::Write;
    let _ = writeln!(anstream::stderr(), "{} {message}", paint(BAD, "error:"));
}

/// Print a value as indented JSON.
pub fn json<T: serde::Serialize>(value: &T) -> wfwc_core::Result<()> {
    outln!("{}", serde_json::to_string_pretty(value)?);
    return Ok(());
}

/// A borderless table that wraps to the terminal's width.
pub fn table(header: &[&str]) -> Table {
    let mut table = Table::new();
    table
        .load_style(presets::NOTHING)
        .set_content_arrangement(ContentArrangement::Dynamic);
    table.set_header(header.iter().map(|h| {
        return Cell::new(h).add_attribute(comfy_table::Attribute::Bold);
    }));
    return table;
}

/// A table cell saying allow or block,
/// coloured.
pub fn action_cell(action: wfwc_core::model::Action) -> Cell {
    return match action {
        wfwc_core::model::Action::Allow => Cell::new("allow").fg(Color::Green),
        wfwc_core::model::Action::Block => Cell::new("block").fg(Color::Red),
    };
}

/// "in" or "out".
pub fn direction_word(direction: wfwc_core::model::Direction) -> &'static str {
    return match direction {
        wfwc_core::model::Direction::In => "in",
        wfwc_core::model::Direction::Out => "out",
    };
}

/// "TCP",
/// "UDP" or the protocol number.
pub fn protocol_word(protocol: i32) -> String {
    return match protocol {
        1 => "ICMP".to_string(),
        6 => "TCP".to_string(),
        17 => "UDP".to_string(),
        58 => "ICMPv6".to_string(),
        256 => "any".to_string(),
        other => other.to_string(),
    };
}

/// An event time shown in this computer's time zone,
/// or the original text if unreadable.
pub fn local_time(iso: &str) -> String {
    let Ok(instant) = iso.parse::<jiff::Timestamp>() else {
        return iso.to_string();
    };
    return jiff::tz::TimeZone::system()
        .to_datetime(instant)
        .strftime("%m-%d %H:%M:%S")
        .to_string();
}

/// Just the file name of a program path.
pub fn file_name(path: &str) -> &str {
    return path.rsplit(['\\', '/']).next().unwrap_or(path);
}
