//! What:
//!     Splitting one guest reading into command,
//!     after-command and flush spans.
//! Why:
//!     The guest marks when its command ended and when a flush ended,
//!     and the summary names those parts separately from the command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! commandSpansOf({ commandEndUptimeSeconds, endUptimeSeconds, markUptimeSeconds, syncEndUptimeSeconds });
//! ```

/// What:
///     Command,
///     after-command and flush seconds a guest reading marks.
/// Why:
///     The usage keeps each span apart so the summary can name a slow flush.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Spans = { afterCommandSeconds?: number; commandSeconds: number; syncSeconds?: number };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct CommandSpans {
    /// Seconds after the command ended and before the wrapper finished.
    pub after_command_seconds: Option<f64>,
    /// Seconds from the command's mark to its own end mark.
    pub command_seconds: f64,
    /// Seconds from the command's end to the flush's end.
    pub sync_seconds: Option<f64>,
}

/// What:
///     Split a guest reading's uptimes into spans,
///     never below zero.
/// Why:
///     A command-end mark ends the command time,
///     and a flush mark names the flush span.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// commandSpansOf({ commandEndUptimeSeconds, endUptimeSeconds, markUptimeSeconds, syncEndUptimeSeconds });
/// ```
pub fn command_spans_of(
    command_end_uptime_seconds: Option<f64>,
    end_uptime_seconds: f64,
    mark_uptime_seconds: f64,
    sync_end_uptime_seconds: Option<f64>,
) -> CommandSpans {
    // Guest uptime the command ended at: its own mark when written, else the wrapper's end.
    let command_end = command_end_uptime_seconds.unwrap_or(end_uptime_seconds);
    // Command seconds after the mark and up to the command's own end.
    let command_seconds = 0.0_f64.max(command_end - mark_uptime_seconds);
    // Seconds after the command ended and before the wrapper finished.
    let after_command_seconds = command_end_uptime_seconds.map(|command_end_mark| {
        return 0.0_f64.max(end_uptime_seconds - mark_uptime_seconds.max(command_end_mark));
    });
    // Seconds from the command's end to the flush's end.
    let sync_seconds = sync_end_uptime_seconds
        .map(|sync_end| return 0.0_f64.max(sync_end - mark_uptime_seconds.max(command_end)));
    return CommandSpans {
        after_command_seconds,
        command_seconds,
        sync_seconds,
    };
}

/// What:
///     Convert milliseconds to seconds,
///     never below zero.
/// Why:
///     The host measures its machine create in milliseconds and the record keeps seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.max(0, milliseconds) / 1000;
/// ```
pub fn seconds_from_milliseconds(milliseconds: f64) -> f64 {
    return 0.0_f64.max(milliseconds) / 1000.0;
}
