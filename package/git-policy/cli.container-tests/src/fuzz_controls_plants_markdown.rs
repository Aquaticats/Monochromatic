//! What:
//!  The seven planted defects for the Markdown policy invariants.
//! Why:
//!  The planted table spreads these entries into its single ordered list.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { markdownPlants } from './planted-markdown.ts';
//! ```

/// What:
///  `Plant`,
///  `PlantEdit` and `WRAPPER_CRATE` are the defect record,
///  edit pair and package folder each entry uses.
/// Why:
///  Every Markdown plant edits one file of the wrapper crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Plant } from './planted-table.ts';
/// ```
use crate::fuzz_controls_plant::{
    Plant,
    PlantEdit,
    WRAPPER_CRATE,
};

/// What:
///  `MARKDOWN_PLANTS` lists the linter-output,
///  event-path and linter-config defects in table order.
/// Why:
///  The capture compares these seven rows and the combined table keeps their order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const markdownPlants: readonly Plant[] = [ ... ];
/// ```
pub const MARKDOWN_PLANTS: &[Plant] = &[
    Plant {
        name: r"a linter finding of another severity is accepted",
        crate_name: WRAPPER_CRATE,
        module: r"markdown_linter_output",
        edits: &[
            PlantEdit {
                from: r"if finding.severity != Severity::Warn {",
                to: r"if false && finding.severity != Severity::Warn {",
            },
        ],
    },
    Plant {
        name: r"an empty fixed source for a file that is not empty is used",
        crate_name: WRAPPER_CRATE,
        module: r"markdown_linter_output",
        edits: &[
            PlantEdit {
                from: r"if run.fixed.is_empty() && !input.is_empty() {",
                to: r"if run.fixed.is_empty() && input.is_empty() {",
            },
        ],
    },
    Plant {
        name: r"a finding of a rule whose name only ends like the selected one is used",
        crate_name: WRAPPER_CRATE,
        module: r"markdown_linter_output",
        edits: &[
            PlantEdit {
                from: r#"if code.strip_prefix("markdown/") == Some(markdown_rule_name(*rule)) {"#,
                to: r"if code.ends_with(markdown_rule_name(*rule)) {",
            },
        ],
    },
    Plant {
        name: r"the last label of a finding gives its position",
        crate_name: WRAPPER_CRATE,
        module: r"markdown_linter_output",
        edits: &[
            PlantEdit {
                from: r"let Some(label) = finding.labels.first() else {",
                to: r"let Some(label) = finding.labels.last() else {",
            },
        ],
    },
    Plant {
        name: r"a name that is not UTF-8 keeps no exact bytes",
        crate_name: WRAPPER_CRATE,
        module: r"repository_path_in_an_event",
        edits: &[
            PlantEdit {
                from: r"exact: Some(bytes.to_vec()),",
                to: r"exact: None,",
            },
        ],
    },
    Plant {
        name: r"base64 fills the padding of a two-byte group",
        crate_name: WRAPPER_CRATE,
        module: r"repository_path_in_an_event",
        edits: &[
            PlantEdit {
                from: r"if group.len() > 2 {",
                to: r"if group.len() > 1 {",
            },
        ],
    },
    Plant {
        name: r"only the first exclude pattern reaches the linter configuration",
        crate_name: WRAPPER_CRATE,
        module: r"markdown_linter_config",
        edits: &[
            PlantEdit {
                from: r"for pattern in exclude {",
                to: r"for pattern in exclude.iter().take(1) {",
            },
        ],
    },
];
