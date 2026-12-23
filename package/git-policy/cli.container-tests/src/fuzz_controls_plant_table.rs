//! What:
//!  The single ordered table of every planted defect and its three source families.
//! Why:
//!  The planted run applies wrapper plants first,
//!  then dependent-version plants,
//!  then Markdown plants,
//!  matching the TypeScript spread order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export const plants = [...wrapperPlants, ...dependentVersionPlants, ...markdownPlants];
//! ```

/// What:
///  `Plant` is the defect record each family table returns.
/// Why:
///  The combined function returns owned rows of this one type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Plant } from './planted-table.ts';
/// ```
use crate::fuzz_controls_plant::Plant;
/// What:
///  The three family tables are the single sources of every plant row.
/// Why:
///  Combining them here avoids duplicating any defect in the combined list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dependentVersionPlants } from './planted-dependent-version.ts';
/// import { markdownPlants } from './planted-markdown.ts';
/// ```
use crate::fuzz_controls_plants_dependent_version::DEPENDENT_VERSION_PLANTS;
/// Import the Markdown family's plant table.
///
/// What:
///  `MARKDOWN_PLANTS` is the constant list of planted defects in the Markdown files.
/// Why:
///  `plants` copies this family last,
///  so these rows occupy the table's final indices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { markdownPlants } from './planted-markdown.ts';
/// ```
use crate::fuzz_controls_plants_markdown::MARKDOWN_PLANTS;
/// Import the wrapper family's plant table.
///
/// What:
///  `WRAPPER_PLANTS` is the constant list of planted defects in the wrapper's source.
/// Why:
///  `plants` copies this family first,
///  so these rows occupy the table's first indices and evidence logs 1 onward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wrapperPlants } from './planted-wrapper.ts';
/// ```
use crate::fuzz_controls_plants_wrapper::WRAPPER_PLANTS;

/// What:
///  `plants` returns every planted defect in the captured table order.
///  The returned `Vec<Plant>` is owned,
///  where a borrowed `&[Plant]` would need one static allocation to join three family slices.
/// Why:
///  The runner indexes plants to name its evidence logs and applies them sequentially.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plants: readonly Plant[] = [
///   ...wrapperPlants,
///   ...dependentVersionPlants,
///   ...markdownPlants,
/// ];
/// ```
pub fn plants() -> Vec<Plant> {
    // What: `all` collects the family tables in their captured order.
    // Why:  The spread order decides evidence log numbers and error order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const all: Plant[] = [];
    // ```
    let mut all: Vec<Plant> = Vec::<Plant>::new();
    // What: Copy the wrapper plants first.
    // Why:  They occupy the table's first indices.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // all.push(...wrapperPlants);
    // ```
    all.extend_from_slice(WRAPPER_PLANTS);
    // What: Copy the dependent-version plants second.
    // Why:  They follow every wrapper plant in the captured list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // all.push(...dependentVersionPlants);
    // ```
    all.extend_from_slice(DEPENDENT_VERSION_PLANTS);
    // What: Copy the Markdown plants last.
    // Why:  They end the captured table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // all.push(...markdownPlants);
    // ```
    all.extend_from_slice(MARKDOWN_PLANTS);
    // What: Return the combined owned list.
    // Why:  Callers iterate and index the whole defect set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return all;
    // ```
    return all;
}
