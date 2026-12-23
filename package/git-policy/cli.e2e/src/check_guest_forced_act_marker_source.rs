//! Source readers holding the driver's marker list and the arm's phases together.
//!
//! What:
//!  Reads the marker list from the driver source,
//!  reads every `phase_line` literal from the arm's sources and reports missing or stray markers.
//! Why:
//!  The arm and the driver share no constant,
//!  so a phase the arm adds or a marker nobody prints must fail without a guest round.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! driverMarkers(source);
//! phasesNoMarkerNames({ phases, markers });
//! ```

/// Import this driver's error type.
/// What:
///     `CheckGuestForcedActError` is the driver's failure value,
///     carrying the original error class name and the refusal sentence;
///     `plain` builds a plain `Error`.
/// Why:
///     The source readers refuse a missing list,
///     an unclosed literal or a stray marker with a plain-error sentence naming what the guard could not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error('the forced-act driver no longer declares EXPECTED_MARKERS as pub const EXPECTED_MARKERS = [...]');
/// ```
use crate::check_guest_forced_act_error::CheckGuestForcedActError;

/// The declaration prefix the driver's marker list opens with.
const LIST_OPENS: &str = "pub const EXPECTED_MARKERS";
/// The assignment that starts the marker array.
const LIST_ASSIGN_OPENS: &str = "= [";
/// How the marker array closes.
const LIST_CLOSES: &str = "];";
/// The comment prefix of an explanatory line inside the list.
const COMMENT_OPENS: &str = "//";
/// The quote that stands on each side of one marker entry.
const ENTRY_QUOTE: char = '"';
/// The comma that follows every entry.
const ENTRY_SEPARATOR: char = ',';
/// What every marker starts with.
const MARKER_OPENS: &str = "FORCEDACT phase=";
/// How the arm opens a phase-line call.
const PHASE_LINE_OPENS: &str = "phase_line(";
/// The quote of a Rust string literal.
const LITERAL_QUOTE: u8 = b'"';
/// The escape byte inside a Rust string literal.
const LITERAL_ESCAPE: u8 = b'\\';
/// The bracket that opens a nested argument expression.
const ARGUMENT_OPENS: u8 = b'(';
/// The bracket that closes one.
const ARGUMENT_CLOSES: u8 = b')';
/// The separator that ends an argument at depth zero.
const ARGUMENT_SEPARATOR: u8 = b',';
/// What the arm's last line opens its phase count with.
const THE_PHASES_FIELD_OPENS: &str = "(\"phases\", \"";
/// What that phase count closes with.
const THE_PHASES_FIELD_CLOSES: &str = "\")";

/// Read the markers the driver's own source lists,
/// in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function driverMarkers(source: string): readonly string[]
/// ```
pub fn driver_markers(source: &str) -> Result<Vec<String>, CheckGuestForcedActError> {
    let Some(opens_at) = source.find(LIST_OPENS) else {
        return Err(CheckGuestForcedActError::plain(String::from(
            "the forced-act driver no longer declares EXPECTED_MARKERS as pub const EXPECTED_MARKERS = [...]",
        )));
    };
    let Some(assign_at) = source[opens_at..].find(LIST_ASSIGN_OPENS) else {
        return Err(CheckGuestForcedActError::plain(String::from(
            "the forced-act driver no longer declares EXPECTED_MARKERS as pub const EXPECTED_MARKERS = [...]",
        )));
    };
    let list_start: usize = opens_at + assign_at + LIST_ASSIGN_OPENS.len();
    let Some(closes_at) = source[list_start..].find(LIST_CLOSES) else {
        return Err(CheckGuestForcedActError::plain(String::from(
            "the forced-act driver no longer declares EXPECTED_MARKERS as pub const EXPECTED_MARKERS = [...]",
        )));
    };
    let mut markers: Vec<String> = Vec::new();
    for raw_line in source[list_start..list_start + closes_at].split('\n') {
        let line: &str = raw_line.trim();
        if line.is_empty() || line.starts_with(COMMENT_OPENS) {
            continue;
        }
        if !(line.starts_with(ENTRY_QUOTE) && line.ends_with(ENTRY_SEPARATOR)) {
            return Err(CheckGuestForcedActError::plain(format!(
                "the forced-act driver writes a marker this guard does not read: {line}"
            )));
        }
        let inner: &str = &line[1..line.len() - 2];
        markers.push(inner.to_owned());
    }
    return Ok(markers);
}

/// Read one phase-line call's literals and where its first argument ends.
fn phase_names_at(
    source: &str,
    from: usize,
) -> Result<(Vec<String>, usize), CheckGuestForcedActError> {
    let bytes: &[u8] = source.as_bytes();
    let mut names: Vec<String> = Vec::new();
    let mut at: usize = from;
    let mut depth: usize = 0;
    while at < bytes.len() {
        let character: u8 = bytes[at];
        if character == LITERAL_QUOTE {
            let start: usize = at + 1;
            let mut scan: usize = start;
            let mut escaped: bool = false;
            while scan < bytes.len() {
                let inner: u8 = bytes[scan];
                if !escaped && inner == LITERAL_QUOTE {
                    break;
                }
                escaped = !escaped && inner == LITERAL_ESCAPE;
                scan += 1;
            }
            if scan >= bytes.len() {
                return Err(CheckGuestForcedActError::plain(String::from(
                    "a string literal of the forced act's phases is never closed",
                )));
            }
            if depth == 0 {
                names.push(source[start..scan].to_owned());
            }
            at = scan + 1;
            continue;
        }
        if character == ARGUMENT_OPENS {
            depth += 1;
        } else if character == ARGUMENT_CLOSES {
            if depth == 0 {
                return Ok((names, at + 1));
            }
            depth -= 1;
        } else if character == ARGUMENT_SEPARATOR && depth == 0 {
            return Ok((names, at + 1));
        }
        at += 1;
    }
    return Err(CheckGuestForcedActError::plain(String::from(
        "a `phase_line` call of the forced act's arm is never closed",
    )));
}

/// Read every phase name one arm source writes through `phase_line`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function phaseNamesOf(source: string): readonly string[]
/// ```
pub fn phase_names_of(source: &str) -> Result<Vec<String>, CheckGuestForcedActError> {
    let mut names: Vec<String> = Vec::new();
    let mut at: usize = 0;
    while at < source.len() {
        let Some(relative) = source[at..].find(PHASE_LINE_OPENS) else {
            break;
        };
        let call_at: usize = at + relative;
        let read = phase_names_at(source, call_at + PHASE_LINE_OPENS.len())?;
        if read.0.is_empty() {
            return Err(CheckGuestForcedActError::plain(String::from(
                "a `phase_line` call of the forced act's arm hands no literal this guard reads",
            )));
        }
        names.extend(read.0);
        at = read.1;
    }
    return Ok(names);
}

/// The phase name one marker names,
/// after the formatter's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function phaseNameOf({ marker }): string
/// ```
pub fn phase_name_of(marker: &str) -> Result<String, CheckGuestForcedActError> {
    let Some(name) = marker.strip_prefix(MARKER_OPENS) else {
        return Err(CheckGuestForcedActError::plain(format!(
            "a marker of the forced-act driver names no phase: {marker}"
        )));
    };
    return Ok(name.to_owned());
}

/// The arm's phases that no marker of the list names,
/// in arm order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function phasesNoMarkerNames({ phases, markers }): readonly string[]
/// ```
pub fn phases_no_marker_names(
    phases: &[String],
    markers: &[String],
) -> Result<Vec<String>, CheckGuestForcedActError> {
    let mut named: Vec<String> = Vec::new();
    for marker in markers {
        named.push(phase_name_of(marker)?);
    }
    let mut missing: Vec<String> = Vec::new();
    for phase in phases {
        let mut held: bool = false;
        for name in &named {
            if phase.starts_with(name.as_str()) {
                held = true;
                break;
            }
        }
        if !held {
            missing.push(phase.clone());
        }
    }
    return Ok(missing);
}

/// The markers of a list that name no phase of the arm,
/// in list order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markersNamingNoPhase({ markers, phases }): readonly string[]
/// ```
pub fn markers_naming_no_phase(
    markers: &[String],
    phases: &[String],
) -> Result<Vec<String>, CheckGuestForcedActError> {
    let mut stray: Vec<String> = Vec::new();
    for marker in markers {
        let name: String = phase_name_of(marker)?;
        let mut names_one: bool = false;
        for phase in phases {
            if phase.starts_with(name.as_str()) {
                names_one = true;
                break;
            }
        }
        if !names_one {
            stray.push(marker.clone());
        }
    }
    return Ok(stray);
}

/// Whether one word is decimal digits and nothing else.
fn is_decimal_count(word: &str) -> bool {
    if word.is_empty() {
        return false;
    }
    for character in word.chars() {
        if !character.is_ascii_digit() {
            return false;
        }
    }
    return true;
}

/// Read the phase count the arm's last line states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePhasesTheArmStates(source: string): number
/// ```
pub fn the_phases_the_arm_states(source: &str) -> Result<usize, CheckGuestForcedActError> {
    let Some(at) = source.find(THE_PHASES_FIELD_OPENS) else {
        return Err(CheckGuestForcedActError::plain(format!(
            "the forced act's arm states no phase count as {THE_PHASES_FIELD_OPENS}"
        )));
    };
    let value_start: usize = at + THE_PHASES_FIELD_OPENS.len();
    let Some(relative_end) = source[value_start..].find(THE_PHASES_FIELD_CLOSES) else {
        return Err(CheckGuestForcedActError::plain(String::from(
            "the phase count the forced act's arm states is never closed",
        )));
    };
    let stated: &str = &source[value_start..value_start + relative_end];
    if !is_decimal_count(stated) {
        return Err(CheckGuestForcedActError::plain(format!(
            "the forced act's arm states a phase count this guard does not read: {stated}"
        )));
    }
    return match stated.parse::<usize>() {
        Ok(value) => Ok(value),
        Err(_) => Err(CheckGuestForcedActError::plain(format!(
            "the forced act's arm states a phase count this guard does not read: {stated}"
        ))),
    };
}
