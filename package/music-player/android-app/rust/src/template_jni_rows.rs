//! Evaluating row templates for Kotlin through JNI.
//!
//! What:
//! one batch entry answers the supporting lines of a list of tracks,
//! one single entry answers the deck line or validation of one track,
//! and one small entry tells whether a caret lies inside a formula.
//! Why:
//! the parser,
//! evaluator and mistake text live in the shared `row-templates` crate,
//! so Android never keeps a second copy.

/// Import the shared row-template engine and its model types.
/// Why:
/// every answer here comes from those functions.
use row_templates::{
    template_eval::evaluate_template,
    template_model::{
        PlayingTrackFields,
        TemplateResult,
        TemplateTrack,
        TrackFields,
        playing_template_fields,
        track_template_fields,
    },
    template_parse::{
        TemplatePart,
        formula_holds_caret,
        parse_template,
    },
    track_measure::{
        TrackMeasure,
        fields_with_measure,
    },
};

/// Name of the text that marks a row whose song could not be played.
/// Why:
/// a row with that mark shows no template line even while its fields exist.
pub(crate) const UNPLAYABLE_ROW_TEXT: &str = "Can't be played";

/// Build the base template fields of one track from its display path and folder name.
/// Why:
/// the row batch carries raw paths and measures,
/// so this splits them as the Android fields always have.
fn track_fields_for_row(
    display_path: &str,
    folder: &str,
) -> TrackFields {
    // What: `file_name` is the part of the path after its last slash.
    // Why: the title and extension are read from the file name.
    let file_name: &str = match display_path.rsplit_once('/') {
        Some((_, name)) => name,
        None => display_path,
    };
    // What: `title` drops the last extension unless its dot starts a hidden name.
    // Why: the title and file fields show that stem.
    let title: String = match file_name.rfind('.') {
        Some(dot) if dot > 0 => file_name[..dot].to_string(),
        _ => file_name.to_string(),
    };
    // What: `ext` is the text after the last extension dot, or empty.
    // Why: a hidden name has no extension.
    let ext: String = match file_name.rfind('.') {
        Some(dot) if dot > 0 => file_name[dot + 1..].to_string(),
        _ => String::new(),
    };
    return TrackFields {
        title: title.clone(),
        file: title,
        ext,
        folder: folder.to_string(),
        path: display_path.to_string(),
        len: None,
        peak: None,
    };
}

/// Build the template fields of one row from its path,
/// folder and measure values.
/// Why:
/// the peak and duration text follow the shared crate's measure rule.
fn fields_of_row(
    path: &str,
    folder: &str,
    length: f64,
    length_present: bool,
    peak_dbtp: f64,
    peak_present: bool,
    peak_exact: bool,
) -> TrackFields {
    // What: `base` holds the path and folder fields before the measure fills the rest.
    // Why: the same field rule is used by every row.
    let base: TrackFields = track_fields_for_row(path, folder);
    // What: `measure` holds the row's duration and exact peak.
    // Why: fields_with_measure turns it into the len and peak field texts.
    let measure: TrackMeasure = TrackMeasure {
        duration_secs: if length_present { Some(length) } else { None },
        peak_dbtp: if peak_present { Some(peak_dbtp) } else { None },
        peak_exact,
    };
    return fields_with_measure(base, Some(&measure));
}

/// Evaluate one track rows template over a batch of rows and return trimmed lines.
/// Why:
/// one JNI call fills a screen of rows instead of one crossing for every row.
pub(crate) fn row_lines(
    template: &str,
    paths: &[String],
    folders: &[String],
    lengths: &[f64],
    length_present: &[u8],
    peak_dbtps: &[f64],
    peak_present: &[u8],
    peak_exact: &[u8],
    unplayable: &[u8],
) -> Vec<String> {
    // What: `fields` is the track-row field list from the shared crate.
    // Why: a row template may read only those fields.
    let fields = track_template_fields();
    // What: `lines` collects one reply text per row.
    // Why: the reply array keeps the input order.
    let mut lines: Vec<String> = Vec::with_capacity(paths.len());
    for (index, path) in paths.iter().enumerate() {
        // What: `unplayable_now` is whether this row's song could not be played.
        // Why: an unplayable row says so instead of showing a template line.
        let unplayable_now: bool = unplayable.get(index).copied().unwrap_or(0) != 0;
        if unplayable_now {
            lines.push(UNPLAYABLE_ROW_TEXT.to_string());
            continue;
        }
        // What: `row_fields` are the fields this row evaluates with.
        // Why: each row carries its own path, folder and measure.
        let row_fields: TrackFields = fields_of_row(
            path,
            folders.get(index).map_or("", String::as_str),
            lengths.get(index).copied().unwrap_or(0.0),
            length_present.get(index).copied().unwrap_or(0) != 0,
            peak_dbtps.get(index).copied().unwrap_or(f64::NAN),
            peak_present.get(index).copied().unwrap_or(0) != 0,
            peak_exact.get(index).copied().unwrap_or(0) != 0,
        );
        // What: `line` is the shown row text, trimmed, or empty when refused or blank.
        // Why: a blank or refused row carries no second line.
        let line: String = match evaluate_template(template, &row_fields, &fields) {
            TemplateResult::Shown(text) => text.trim().to_string(),
            TemplateResult::Refused(_) => String::new(),
        };
        lines.push(line);
    }
    return lines;
}

/// Evaluate one template for one track and return `S` plus the shown text or `R` when refused.
/// Why:
/// the deck line and stored-template validation need the shown text and the refusal flag.
pub(crate) fn evaluate_one(
    template: &str,
    playing: bool,
    title: &str,
    file: &str,
    ext: &str,
    folder: &str,
    path: &str,
    length_present: bool,
    length: f64,
    peak_present: bool,
    peak: &str,
    place_present: bool,
    place: i32,
    total_present: bool,
    total: i32,
) -> String {
    // What: `track_fields` holds the one track's fields as passed by Kotlin.
    // Why: validation and the deck read the same struct the rows use.
    let track_fields = TrackFields {
        title: title.to_string(),
        file: file.to_string(),
        ext: ext.to_string(),
        folder: folder.to_string(),
        path: path.to_string(),
        len: if length_present { Some(length) } else { None },
        peak: if peak_present {
            Some(peak.to_string())
        } else {
            None
        },
    };
    // What: `result` is the engine's outcome for the chosen template kind.
    // Why: the playing template reads place and total, while track rows read the track alone.
    let result: TemplateResult = if playing {
        // What: `playing_fields` adds the place in the folder and folder total.
        // Why: only the playing template may read those two fields.
        let playing_fields = PlayingTrackFields {
            track: track_fields,
            place_in_folder: if place_present {
                Some(usize::try_from(place).unwrap_or(0))
            } else {
                None
            },
            tracks_in_folder: if total_present {
                Some(usize::try_from(total).unwrap_or(0))
            } else {
                None
            },
        };
        evaluate_template(
            template,
            &playing_fields as &dyn TemplateTrack,
            &playing_template_fields(),
        )
    } else {
        evaluate_template(
            template,
            &track_fields as &dyn TemplateTrack,
            &track_template_fields(),
        )
    };
    return match result {
        TemplateResult::Shown(text) => format!("S{text}"),
        TemplateResult::Refused(_) => String::from("R"),
    };
}

/// Tell whether a caret offset lies inside one of a template's formulas.
/// Why:
/// inserting a field wraps its call in dollar signs only outside a formula.
pub(crate) fn inside_formula(
    text: &str,
    caret: i32,
) -> bool {
    // What: `position` is the caret as a nonnegative UTF-16 offset.
    // Why: a negative JVM integer names no position inside the text.
    let position: usize = usize::try_from(caret).unwrap_or(usize::MAX);
    // What: `parsed` is the cached parse of the text.
    // Why: formula spans tell whether the caret sits inside one.
    let parsed = parse_template(text);
    for part in &parsed.parts {
        if let TemplatePart::Formula(formula) = part
            && formula_holds_caret(formula, position)
        {
            return true;
        }
    }
    return false;
}

/// Unit tests of the row field split and the single evaluation.
#[cfg(test)]
#[path = "template_jni_rows_tests.rs"]
mod tests;
