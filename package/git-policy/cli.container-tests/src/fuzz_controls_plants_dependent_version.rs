//! What:
//!  The three planted defects for the dependent-version planner invariants.
//! Why:
//!  The planted table spreads these entries into its single ordered list.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { dependentVersionPlants } from './planted-dependent-version.ts';
//! ```

/// What:
///  `Plant` and `PlantEdit` are the defect records each entry constructs.
/// Why:
///  Every table row names its defect and one exact edit pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Plant } from './planted-table.ts';
/// ```
use crate::fuzz_controls_plant::{
    DEPENDENT_VERSION_CRATE,
    Plant,
    PlantEdit,
};

/// What:
///  `DEPENDENT_VERSION_PLANTS` lists the nested-key,
///  subpath-import and escaped-quote defects in table order.
/// Why:
///  The capture compares these three rows and the combined table keeps their order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dependentVersionPlants: readonly Plant[] = [ ... ];
/// ```
pub const DEPENDENT_VERSION_PLANTS: &[Plant] = &[
    Plant {
        name: r"a nested version key is rewritten",
        crate_name: DEPENDENT_VERSION_CRATE,
        module: r"dependent_version_text",
        edits: &[
            PlantEdit {
                from: r"if depth == 1",
                to: r"if depth >= 1",
            },
        ],
    },
    Plant {
        name: r"a subpath import is missed",
        crate_name: DEPENDENT_VERSION_CRATE,
        module: r"dependent_version_imports",
        edits: &[
            PlantEdit {
                from: r"(following == Some(&quote) || following == Some(&b'/'))",
                to: r"(following == Some(&quote))",
            },
        ],
    },
    Plant {
        name: r"an escaped quote ends a string literal",
        crate_name: DEPENDENT_VERSION_CRATE,
        module: r"dependent_version_text",
        edits: &[
            PlantEdit {
                from: r"escaped = true;",
                to: r"escaped = false;",
            },
        ],
    },
];
