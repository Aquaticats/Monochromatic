//! What:
//!     The screens that say in plain words why an older wfwc was not taken over
//!     and what the plan could not read,
//!     with what to do and no question.
//! Why:
//!     A refused watch list,
//!     a made-up record and an unreadable part stop takeover before any question.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function takeoverRefusalScreen(offer: OlderTakeover): Screen
//! export function takeoverUnreadableScreen(offer: OlderTakeover, elevated: boolean): Screen
//! ```

/// What:
///     `crate::screen::takeover_alerts::classify_takeover_alerts` groups the raw planner messages
///     into the plain problem kinds these screens show.
/// Why:
///     The refusal and unreadable screens never show raw words from the service program,
///     only the classified alert kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { classifyTakeoverAlerts } from './takeover_alerts.ts';
/// ```
use super::takeover_alerts::classify_takeover_alerts;
/// What:
///     `crate::screen::Screen` is the screen value these builders return:
///     its lines and no question.
/// Why:
///     A refused plan and an unreadable part stop before any question,
///     so the returned `Screen` carries `None` as its question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from '../screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::command_values::{ Alert, OlderTakeover }` are the values these screens read.
/// Why:
///     The refusal wording depends only on the plain plan and alert kinds passed in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Alert, OlderTakeover } from './command_values.ts';
/// ```
use crate::screen::command_values::{
    Alert,
    OlderTakeover,
};
/// What:
///     `crate::screen::layout::{ Emphasis, Line, Span }` build plain and warning lines.
/// Why:
///     The refusal screens use the shared wrapping and emphasis path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Emphasis, Line, Span } from './layout.ts';
/// ```
use crate::screen::layout::{
    Emphasis,
    Line,
    Span,
};
/// What:
///     `crate::screen::text::sanitize_external` escapes paths from outside before one line.
/// Why:
///     A path in a refusal or unreadable line must not fake a line or change styling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::sanitize_external;

/// What:
///     `warning_line` builds one warning line with its leading spaces kept as written.
/// Why:
///     Refusal and failure screens emphasise their heading as a warning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function warningLine(text: string): Line { return new Line([Span.styled(text, 'warning')]); }
/// ```
pub(super) fn warning_line(text: &str) -> Line {
    // `Span::styled` marks the run as a warning before colour is applied.
    let span: Span = Span::styled(text, Emphasis::Warning);
    // `Vec::from([span])` wraps the one span as the line's runs.
    let spans: Vec<Span> = Vec::from([span]);
    return Line::new(spans);
}

/// What:
///     `has_other_program_alert` says whether any alert is another program's service.
/// Why:
///     The refusal heading and advice start with the other-program case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasOtherProgramAlert(alerts: Alert[]): boolean
/// ```
fn has_other_program_alert(alerts: &[Alert]) -> bool {
    for alert in alerts {
        // `matches!` checks one variant without reading its path.
        if matches!(alert, Alert::AnotherServiceProgram { .. }) {
            return true;
        }
    }
    return false;
}

/// What:
///     `has_record_alert` says whether any alert concerns the unfinished record.
/// Why:
///     The refusal heading and advice use the record words for those alerts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasRecordAlert(alerts: Alert[]): boolean
/// ```
fn has_record_alert(alerts: &[Alert]) -> bool {
    for alert in alerts {
        // `matches!` accepts either untrusted or linked record kinds.
        if matches!(alert, Alert::UntrustedRecord | Alert::NotOrdinaryFileRecord) {
            return true;
        }
    }
    return false;
}

/// What:
///     `push_refusal_alert` adds the plain problem lines for one alert.
/// Why:
///     Each alert kind has its own plain words and records which advice fits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushRefusalAlert(lines: Line[], alert: Alert, isRecord: boolean): RefusalParts
/// ```
fn push_refusal_alert(
    lines: &mut Vec<Line>,
    alert: &Alert,
    is_record: bool,
) -> (bool, bool, bool) {
    let mut other_program: bool = false;
    let mut record: bool = false;
    let mut watch: bool = false;
    // `match` writes the plain lines for each alert kind.
    match alert {
        Alert::OtherAccountsCanChangeWatchList => {
            lines.push(Line::plain(
                "  An ordinary account on this PC can change the older wfwc's watch list.",
            ));
            watch = true;
        }
        Alert::OtherAccountsCanChangeFolder => {
            lines.push(Line::plain(
                "  An ordinary account on this PC can change the folder that holds the older wfwc's files.",
            ));
            watch = !is_record;
        }
        Alert::NotOrdinaryFileWatchList | Alert::NotOrdinaryFileFolder => {
            lines.push(Line::plain(
                "  The older wfwc's files are links, junctions or not ordinary files, so they cannot be read safely.",
            ));
            watch = true;
        }
        Alert::DamagedWatchList => {
            lines.push(Line::plain(
                "  The older version's watch list is damaged or from another version.",
            ));
            watch = true;
        }
        Alert::UntrustedRecord => {
            lines.push(Line::plain(
                "  The record of an earlier take-over belongs to an account other than Windows or administrators.",
            ));
            record = true;
        }
        Alert::NotOrdinaryFileRecord => {
            lines.push(Line::plain(
                "  The record of an earlier take-over is a link or not an ordinary file, so it cannot be read safely.",
            ));
            record = true;
        }
        Alert::AnotherServiceProgram {
            path,
        } => {
            let safe: String = sanitize_external(path);
            lines.push(Line::plain(
                "  The Windows service called wfwc runs a different program, not wfwc.",
            ));
            lines.push(Line::new(Vec::from([
                Span::plain("  That program is "),
                Span::unbreakable(&safe),
                Span::plain("."),
            ])));
            other_program = true;
        }
        Alert::NeedsAdministrator {
            ..
        }
        | Alert::CannotRead {
            ..
        } => {
            lines.push(Line::plain(
                "  Part of what the older version keeps could not be read.",
            ));
        }
        Alert::Unknown => {
            lines.push(Line::plain(
                "  The older version's files did not pass a safety check.",
            ));
        }
    }
    return (other_program, record, watch);
}

/// What:
///     `takeover_refusal_screen` explains in plain words why the plan was refused and what to do.
/// Why:
///     A refused watch list,
///     made-up record or another program's service stops takeover before any question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverRefusalScreen(offer: OlderTakeover): Screen
/// ```
pub fn takeover_refusal_screen(offer: &OlderTakeover) -> Screen {
    let alerts: Vec<Alert> = classify_takeover_alerts(offer.problems.as_slice());
    let is_other_program: bool = has_other_program_alert(alerts.as_slice());
    let is_record: bool = has_record_alert(alerts.as_slice());
    let heading: &str = if is_other_program {
        "  wfwc will not take over another program's service."
    } else if is_record {
        "  wfwc will not use what it reads as the older version's record."
    } else {
        "  wfwc will not take over the older version."
    };
    // `Vec::new()` starts the refusal lines with the heading.
    let mut lines: Vec<Line> = Vec::from([warning_line(heading)]);
    lines.push(Line::empty());
    let mut has_other_program: bool = false;
    let mut has_record: bool = false;
    let mut has_watch: bool = false;
    for alert in &alerts {
        let (other_program, record, watch) = push_refusal_alert(&mut lines, alert, is_record);
        has_other_program = has_other_program || other_program;
        has_record = has_record || record;
        has_watch = has_watch || watch;
    }
    if lines.len() == 2 {
        lines.push(Line::plain(
            "  The older version's files did not pass a safety check.",
        ));
    }
    lines.push(Line::empty());
    if has_other_program {
        lines.push(Line::plain(
            "  If that service is not yours, leave it alone. Otherwise ask an administrator to put the wfwc service back on wfwc or remove it, then try again.",
        ));
    } else {
        if has_record {
            lines.push(Line::plain(
                "  Remove the record and the folder used by wfwc by hand, or ask an administrator to, then try again.",
            ));
        }
        if has_watch {
            lines.push(Line::plain(
                "  Ask an administrator to give the older wfwc's folder and watch list back to administrators only, or remove them by hand, then try again.",
            ));
        }
        if !has_record && !has_watch {
            lines.push(Line::plain(
                "  Ask an administrator to look at the older wfwc's files by hand, then try again.",
            ));
        }
    }
    lines.push(Line::plain("  Nothing was changed."));
    return Screen::new(lines, None);
}

/// What:
///     `push_unreadable_alert` adds the plain lines for one unreadable alert.
/// Why:
///     An unreadable file or folder is named plainly without raw service wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushUnreadableAlert(lines: Line[], alert: Alert): void
/// ```
fn push_unreadable_alert(
    lines: &mut Vec<Line>,
    alert: &Alert,
) {
    // `match` writes the plain unreadable lines for each alert kind.
    match alert {
        Alert::NeedsAdministrator {
            path,
        } => {
            if path.is_empty() {
                lines.push(Line::plain(
                    "  Windows did not let wfwc read part of the older version's files.",
                ));
            } else {
                lines.push(Line::plain(&format!(
                    "  wfwc could not read {}.",
                    sanitize_external(path)
                )));
            }
        }
        Alert::CannotRead {
            path,
        } => {
            if path.is_empty() {
                lines.push(Line::plain(
                    "  Part of what the older version keeps could not be read.",
                ));
            } else {
                lines.push(Line::plain(&format!(
                    "  wfwc could not read {}.",
                    sanitize_external(path)
                )));
            }
        }
        Alert::DamagedWatchList => {
            lines.push(Line::plain(
                "  The older version's watch list is damaged or from another version.",
            ));
        }
        Alert::UntrustedRecord | Alert::NotOrdinaryFileRecord => {
            lines.push(Line::plain(
                "  The record of an earlier take-over could not be read safely.",
            ));
        }
        Alert::OtherAccountsCanChangeWatchList
        | Alert::OtherAccountsCanChangeFolder
        | Alert::NotOrdinaryFileWatchList
        | Alert::NotOrdinaryFileFolder => {
            lines.push(Line::plain(
                "  Part of the older version's files cannot be trusted.",
            ));
        }
        Alert::AnotherServiceProgram {
            path,
        } => {
            let safe: String = sanitize_external(path);
            lines.push(Line::new(Vec::from([
                Span::plain("  The wfwc service runs "),
                Span::unbreakable(&safe),
                Span::plain(", which is not wfwc."),
            ])));
        }
        Alert::Unknown => {
            lines.push(Line::plain(
                "  Part of what the older version keeps could not be read.",
            ));
        }
    }
}

/// What:
///     `takeover_unreadable_screen` names what could not be read and what to do.
/// Why:
///     A person without enough rights sees that an administrator is needed and no question is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverUnreadableScreen(offer: OlderTakeover, elevated: boolean): Screen
/// ```
pub fn takeover_unreadable_screen(
    offer: &OlderTakeover,
    elevated: bool,
) -> Screen {
    let alerts: Vec<Alert> = classify_takeover_alerts(offer.unreadable.as_slice());
    // `Vec::from` starts the screen with its warning heading and a blank line.
    let mut lines: Vec<Line> = Vec::from([
        warning_line("  wfwc could not read all it needs from the older version."),
        Line::empty(),
    ]);
    for alert in &alerts {
        push_unreadable_alert(&mut lines, alert);
    }
    if lines.len() == 2 {
        lines.push(Line::plain(
            "  Part of what the older version keeps could not be read.",
        ));
    }
    lines.push(Line::empty());
    if elevated {
        lines.push(Line::plain(
            "  Try again from an administrator terminal, or ask an administrator to look at the older wfwc by hand.",
        ));
    } else {
        lines.push(Line::plain(
            "  An administrator is needed to read it. Try again from an administrator terminal.",
        ));
    }
    lines.push(Line::plain("  Nothing was changed."));
    return Screen::new(lines, None);
}
