//! What:
//!  Builds the report fields both the folder and file moves derive from a plan.
//! Why:
//!  Both moves convert the plan's item list and widening answer into the same report records.

/// Import the plan and report records.
use crate::source_move_model_records::WritePlan;
/// What:
///  The report records both movers fill:
///  the item list part,
///  the widened items,
///  the widened fields and the widening summary.
///  Their sibling the plan record `WritePlan` holds what was planned before reporting.
/// Why:
///  the two report builders return these records for both movers' reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parts: WideningSummary = wideningSummaryOf({ ... });
/// ```
use crate::source_move_model_report_records::{
    ReportItemList,
    Widened,
    WidenedField,
    WideningSummary,
};
/// Import the visibility widening answer and summary.
use crate::source_move_visibility_types::{
    WidenedField as VisibilityWidenedField,
    WidenedItem,
    WideningOfMoveAnswer,
};
/// What:
///  `widening_summary_of` reduces the widening answer to its reported line counts.
///  Its sibling `widening_of_the_move` computes the wider answer itself.
/// Why:
///  the report parts are derived from one widening answer without recounting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const summary = wideningSummaryOf(answer);
/// ```
use crate::source_move_visibility_widenings_of_move::widening_summary_of;
/// Import the path widening records.
use crate::source_move_path_types::{
    Widened as PathWidened,
    WidenedField as PathWidenedField,
};
/// Import the shared report conversions.
use crate::source_move_composition_conversions::{
    model_widened_field_from_path,
    model_widened_field_from_visibility,
    model_widened_from_path,
    model_widened_from_visibility,
};

/// Build the shared report item list from one plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path: plan.itemList.path, lines: plan.itemList.lines, renamed: plan.itemList.renamed }
/// ```
pub fn item_list_report(plan: &WritePlan) -> Option<ReportItemList> {
    return plan.item_list.as_ref().map(|list| {
        return ReportItemList {
            path: list.path.clone(),
            lines: list.lines,
            renamed: list.renamed,
        };
    });
}

/// Convert one visibility widening answer into the report's three fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { widened, widenedFields, widening }
/// ```
pub fn widening_parts(
    answer: WideningOfMoveAnswer,
) -> (Vec<Widened>, Vec<WidenedField>, WideningSummary) {
    // Each item in the shared report shape.
    let widened: Vec<Widened> = answer
        .widened
        .into_iter()
        .map(model_widened_from_visibility)
        .collect();
    // Each field in the shared report shape.
    let widened_fields: Vec<WidenedField> = answer
        .widened_fields
        .into_iter()
        .map(model_widened_field_from_visibility)
        .collect();
    // The counts the dry run and real move print.
    let widening = WideningSummary {
        lines: answer.widening.lines,
        outside_tests: answer.widening.outside_tests,
        fields: answer.widening.fields,
    };
    return (widened, widened_fields, widening);
}

/// Convert the path widening records into the report's three fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { widened, widenedFields, widening }
/// ```
pub fn path_widening_parts(
    widened: Vec<PathWidened>,
    fields: Vec<PathWidenedField>,
) -> (Vec<Widened>, Vec<WidenedField>, WideningSummary) {
    // The widened items in the visibility shape.
    let visibility_widened: Vec<WidenedItem> = widened
        .iter()
        .map(|item| {
            return WidenedItem {
                file: item.file.clone(),
                line: item.line,
                item: item.item.clone(),
                used_by: item.used_by.clone(),
                folder: item.folder.clone(),
            };
        })
        .collect();
    // The widened fields in the visibility shape.
    let visibility_fields: Vec<VisibilityWidenedField> = fields
        .iter()
        .map(|field| {
            return VisibilityWidenedField {
                file: field.file.clone(),
                line: field.line,
                type_name: field.field_type.clone(),
            };
        })
        .collect();
    // The widening totals in the visibility shape.
    let crate::source_move_visibility_types::WideningSummary {
        lines,
        outside_tests,
        fields: field_count,
    } = widening_summary_of(visibility_widened.as_slice(), visibility_fields.as_slice());
    // The widened items in the shared report shape.
    let widened_items: Vec<Widened> = widened
        .into_iter()
        .map(model_widened_from_path)
        .collect();
    // The widened fields in the shared report shape.
    let widened_fields: Vec<WidenedField> = fields
        .into_iter()
        .map(model_widened_field_from_path)
        .collect();
    return (
        widened_items,
        widened_fields,
        WideningSummary {
            lines,
            outside_tests,
            fields: field_count,
        },
    );
}
