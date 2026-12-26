//! Window test of the template editor's field list fitting inside its pane at both ends of the text-size range.

/// Import the parent test module's window helpers and constants.
use super::*;

/// Every row of the field list stays in the pane and its insert call keeps clear of the label.
#[test]
fn the_field_list_fits_at_both_ends_of_the_text_size_range() {
    for width in [NARROW_WIDTH, WIDE_WIDTH] {
        for sizes in sizes_at_both_ends() {
            let context = format!("width {width}, sizes {sizes:?}");
            let app = open_editor(width, sizes);
            let pane = editor_pane(&app);
            let rows = elements(&app, "TemplateEditor::field-touch");
            let headlines = elements(&app, "TemplateEditor::headline");
            let inserts = elements(&app, "TemplateEditor::insert-text");
            assert!(rows.len() >= 7, "the field rows are drawn ({context})");
            assert_eq!(
                rows.len(),
                headlines.len(),
                "one headline per row ({context})"
            );
            assert_eq!(
                rows.len(),
                inserts.len(),
                "one insert call per row ({context})"
            );
            for ((row, headline), insert) in rows.iter().zip(&headlines).zip(&inserts) {
                let row_box = box_of(row);
                let headline_box = box_of(headline);
                let insert_box = box_of(insert);
                assert_inside_pane(pane, row_box, "a field row", &context);
                assert_inside_pane(pane, headline_box, "a field label", &context);
                assert_inside_pane(pane, insert_box, "an insert call", &context);
                assert!(
                    headline_box.0 + headline_box.2 <= insert_box.0 + SLACK,
                    "the label ends at {} before the insert call starts at {} ({context})",
                    headline_box.0 + headline_box.2,
                    insert_box.0
                );
            }
        }
    }
}
