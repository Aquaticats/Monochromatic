//! What:
//!  The ported guards that hold the driver's marker list to the guest arm's printed lines.
//! Why:
//!  The arm is Rust code of the wrapper's tests and the driver's marker list is a separate constant,
//!  so a changed word or a removed print must fail a control rather than a guest round.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! printedLines(source).filter((line) => families.some((family) => line.startsWith(family)))
//! ```

/// The words the arm's marker lines begin with,
/// one per family.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKER_FAMILIES = ['SLOT-STATE ', 'MOVE-REFUSAL ', 'REMOVAL ', 'PRUNE-POINTER ', 'REPAIR '];
/// ```
const MARKER_FAMILIES: [&str; 5] = [
    "SLOT-STATE ",
    "MOVE-REFUSAL ",
    "REMOVAL ",
    "PRUNE-POINTER ",
    "REPAIR ",
];

/// How the arm opens one printed line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'println!('
/// ```
const PRINTLN_OPENS: &str = "println!(";

/// What:
///  Every string literal the arm hands a `println!`,
///  in source order.
/// Why:
///  The guard reads the printed literal rather than the source line,
///  so text after the closing quote cannot stand in for the printed line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printedLines(source: string): readonly string[] { ... }
/// ```
pub fn printed_lines(source: &str) -> Result<Vec<String>, String> {
    let bytes: &[u8] = source.as_bytes();
    let mut lines: Vec<String> = Vec::new();
    let mut at: usize = 0;
    while at < bytes.len() {
        let rest: &str = &source[at..];
        let call_at: usize = match rest.find(PRINTLN_OPENS) {
            Some(found) => at.saturating_add(found),
            None => break,
        };
        let after_call: usize = call_at.saturating_add(PRINTLN_OPENS.len());
        let quote_at: usize = match source[after_call..].find('"') {
            Some(found) => after_call.saturating_add(found),
            None => return Err(String::from("the slot-state arm hands a println! no literal this guard reads")),
        };
        let mut index: usize = quote_at.saturating_add(1);
        let mut text: Vec<u8> = Vec::new();
        let mut escaped: bool = false;
        let mut closed: bool = false;
        while index < bytes.len() {
            let character: u8 = bytes[index];
            if !escaped && character == b'"' {
                closed = true;
                break;
            }
            text.push(character);
            escaped = !escaped && character == b'\\';
            index = index.saturating_add(1);
        }
        if !closed {
            return Err(String::from("a string literal of the slot-state arm is never closed"));
        }
        lines.push(String::from_utf8_lossy(text.as_slice()).into_owned());
        at = index.saturating_add(1);
    }
    return Ok(lines);
}

/// What:
///  The printed literals whose line names one marker family.
/// Why:
///  Only lines of these families are candidates for a marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lines.filter((line) => MARKER_FAMILIES.some((family) => line.startsWith(family)));
/// ```
pub fn marker_lines(lines: &[String]) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for line in lines {
        if MARKER_FAMILIES
            .iter()
            .any(|family| return line.starts_with(family))
        {
            kept.push(line.clone());
        }
    }
    return kept;
}

/// What:
///  The printed literals whose line names no marker family.
/// Why:
///  The only line outside the families must be the arm's own SKIP guard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lines.filter((line) => !MARKER_FAMILIES.some((family) => line.startsWith(family)));
/// ```
pub fn lines_outside_families(lines: &[String]) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for line in lines {
        if !MARKER_FAMILIES
            .iter()
            .any(|family| return line.starts_with(family))
        {
            kept.push(line.clone());
        }
    }
    return kept;
}

/// What:
///  The literals of one format string,
///  with the placeholders dropped.
/// Why:
///  A marker is a prefix of a printed line,
///  so each literal between placeholders is searched in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function literalsOf(line: string): readonly string[] { ... }
/// ```
pub fn literals_of(line: &str) -> Vec<String> {
    let mut literals: Vec<String> = Vec::new();
    let mut from: usize = 0;
    while let Some(found) = line[from..].find('{') {
        let opens: usize = from.saturating_add(found);
        let closes: usize = match line[opens..].find('}') {
            Some(found_close) => opens.saturating_add(found_close),
            None => break,
        };
        literals.push(line[from..opens].to_owned());
        from = closes.saturating_add(1);
    }
    literals.push(line[from..].to_owned());
    return literals;
}

/// What:
///  Whether a printed line's first literal reads past its family word.
/// Why:
///  A bare echo of a label would name every marker of that family and prove nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const first = (literals[0] ?? '').trim(); const family = first.split(' ')[0] ?? '';
/// return first.length > family.length;
/// ```
pub fn names_past_the_family(literals: &[String]) -> bool {
    let first: &str = literals.first().map(String::as_str).unwrap_or("").trim();
    let family: &str = first.split(' ').next().unwrap_or("");
    return first.len() > family.len();
}

/// What:
///  How many of a line's literals a marker holds in order,
///  or minus one when none.
/// Why:
///  A marker may stop inside a placeholder and still name the printed line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function literalsCovered({ marker, literals }): number { ... }
/// ```
pub fn literals_covered(
    marker: &str,
    literals: &[String],
) -> i32 {
    let first: &str = literals.first().map(String::as_str).unwrap_or("");
    if !marker.starts_with(first) {
        return -1;
    }
    let mut at: usize = first.len();
    let mut covered: i32 = 1;
    for literal in literals.iter().skip(1) {
        let position: Option<usize> = marker[at..].find(literal.as_str());
        let Some(found_at) = position else {
            return covered;
        };
        at = at.saturating_add(found_at).saturating_add(literal.len());
        covered = covered.saturating_add(1);
    }
    return covered;
}

/// What:
///  The printed lines one marker names.
/// Why:
///  The guard reports the pairing rather than a bare yes or no.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lines.filter((line) => namesPastTheFamily(literalsOf(line)) && literalsCovered({ marker, literals }) >= 1);
/// ```
pub fn lines_named_by(
    marker: &str,
    lines: &[String],
) -> Vec<String> {
    let mut named: Vec<String> = Vec::new();
    for line in lines {
        let literals: Vec<String> = literals_of(line.as_str());
        if names_past_the_family(literals.as_slice())
            && literals_covered(marker, literals.as_slice()) >= 1
        {
            named.push(line.clone());
        }
    }
    return named;
}

/// What:
///  Whether no line of the arm names the marker.
/// Why:
///  A marker naming nothing is the drift this guard exists for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// linesNamedBy({ marker, lines }).length === 0;
/// ```
pub fn names_nothing(
    marker: &str,
    lines: &[String],
) -> bool {
    return lines_named_by(marker, lines).is_empty();
}

/// What:
///  The markers a driver source lists between its list declaration lines.
/// Why:
///  The guard reads the TypeScript driver's own list and refuses a line it cannot read,
///  so a malformed list never passes with nothing read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function driverMarkers(source: string): readonly string[] { ... }
/// ```
pub fn markers_of_list_source(source: &str) -> Result<Vec<String>, String> {
    const LIST_OPENS: &str = "const EXPECTED_MARKERS = [";
    const LIST_CLOSES: &str = "] as const;";
    const ENTRY_OPENS: &str = "  '";
    const ENTRY_CLOSES: &str = "',";
    let opens: usize = source
        .find(LIST_OPENS)
        .ok_or_else(|| return String::from("the slot-state driver no longer declares EXPECTED_MARKERS"))?;
    let after_opens: usize = opens.saturating_add(LIST_OPENS.len());
    let closes: usize = source[after_opens..]
        .find(LIST_CLOSES)
        .map(|found| return after_opens.saturating_add(found))
        .ok_or_else(|| return String::from("the slot-state driver no longer closes EXPECTED_MARKERS"))?;
    let mut markers: Vec<String> = Vec::new();
    for line in source[after_opens..closes].split('\n') {
        if line.trim().is_empty() {
            continue;
        }
        if !(line.starts_with(ENTRY_OPENS) && line.ends_with(ENTRY_CLOSES)) {
            return Err(format!(
                "the slot-state driver writes a marker this guard does not read: {line}"
            ));
        }
        markers.push(
            line[ENTRY_OPENS.len()..line.len().saturating_sub(ENTRY_CLOSES.len())].to_owned(),
        );
    }
    return Ok(markers);
}

/// What:
///  The two unmounted-clone removal lines,
///  which must both be listed and printed.
/// Why:
///  A refusal and a removal answer different questions and both have to be checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_TWO_REMOVAL_LINES = ['... force=none ... clone=stands', '... force=one ... records=gone'];
/// ```
pub const THE_TWO_REMOVAL_LINES: [&str; 2] = [
    "REMOVAL wrapper class=known-unmounted-clone force=none status=refused clone=stands",
    "REMOVAL wrapper class=known-unmounted-clone force=one status=removed clone=gone records=gone",
];

/// What:
///  The arm's own line that says it runs only in the guest.
/// Why:
///  A line outside every marker family is allowed only when it is this guard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'SKIP worktree_clone_slot_state::guest:'
/// ```
pub const THE_ARMS_ONLY_LINE_OUTSIDE_THE_FAMILIES: &str =
    "SKIP worktree_clone_slot_state::guest:";
