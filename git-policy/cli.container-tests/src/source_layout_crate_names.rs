//! What:
//!  The crate names the planning data spells and the program crate's own name.
//! Why:
//!  A move must not type the program crate's name:
//!  it is the one crate the placement data uses that the libraries file does not name.
//!  Captured from `package/git-policy/cli/bin/native-source-layout.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { dataCrateNames, programCrate } from './native-source-layout.ts';
//! ```

/// Import the layout refusal type.
use crate::source_layout_error::SourceLayoutError;
/// Import the UTF-16 comparison JavaScript's default sort uses.
use monochromatic_javascript_text::javascript_order as compare_utf16;

/// What:
///  Every crate name the planning data spells,
///  once each in code-unit order.
/// Why:
///  Rows name crates directly and folder targets name their crate before the slash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// dataCrateNames({ placements, folderPlacement });
/// ```
pub fn data_crate_names(
    placement_crates: &[&str],
    folder_targets: &[&str],
) -> Vec<String> {
    // The crate names found so far.
    let mut names: Vec<String> = Vec::new();
    for crate_name in placement_crates {
        if !names.iter().any(|one| return one == crate_name) {
            names.push((*crate_name).to_string());
        }
    }
    for target in folder_targets {
        if let Some(slash) = target.find('/')
            && slash > 0
        {
            let crate_name: &str = &target[..slash];
            if !names.iter().any(|one| return one == crate_name) {
                names.push(crate_name.to_string());
            }
        }
    }
    names.sort_by(|left, right| return compare_utf16(left, right));
    return names;
}

/// What:
///  The program crate's name,
///  the one data crate the libraries file does not name.
/// Why:
///  A data set that leaves zero or several such names is refused with the counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// programCrate({ dataCrates, lifts });
/// ```
pub fn program_crate(
    data_crates: &[String],
    lifted: &[String],
    folded: &[String],
) -> Result<String, SourceLayoutError> {
    // The library file's names, once each, in the order it reads them.
    let mut named: Vec<String> = Vec::new();
    for crate_name in lifted.iter().chain(folded.iter()) {
        if !named.iter().any(|one| return one == crate_name) {
            named.push(crate_name.clone());
        }
    }
    // The data's crate names the libraries file does not name.
    let alone: Vec<String> = data_crates
        .iter()
        .filter(|crate_name| return !named.iter().any(|one| return one == *crate_name))
        .cloned()
        .collect();
    if alone.len() != 1 {
        // The library names in code-unit order for the refusal.
        let mut sorted_named: Vec<String> = named;
        sorted_named.sort_by(|left, right| return compare_utf16(left, right));
        // The alone names' text, or `none` when there are none.
        let alone_text: String = if alone.is_empty() {
            "none".to_string()
        } else {
            alone.join(", ")
        };
        return Err(SourceLayoutError::new(format!(
            "the planning data uses {} crate names ({}) and the libraries file names {} ({}): the program crate's name is the one name the libraries file does not, and this data leaves {} ({})",
            data_crates.len(),
            data_crates.join(", "),
            sorted_named.len(),
            sorted_named.join(", "),
            alone.len(),
            alone_text,
        )));
    }
    // The single name the filter left, which the length check proved present.
    let one: String = match alone.first() {
        Some(found) => found.clone(),
        None => {
            return Err(SourceLayoutError::new(
                "the planning data names no program crate",
            ));
        }
    };
    return Ok(one);
}
