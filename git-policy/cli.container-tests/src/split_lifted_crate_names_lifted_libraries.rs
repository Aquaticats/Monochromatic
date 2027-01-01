//! What:
//!  The plan's lifted and folded library lists,
//!  read as an answer or a refusal.
//! Why:
//!  Rounds read the decision without ending on an uncaught error,
//!  and a caller that needs the lift order refuses with the decision's own sentence.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-lifted-libraries.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! liftedLibrariesReadingOf(context); liftedLibrariesIn(context); liftedLibrariesOf(context);
//! ```

/// Import the order-preserving JSON parser.
use crate::crate_loop_json_order::ordered_json_from_str;
/// Import the lifted libraries relative path.
use crate::source_groups_group_record::THE_LIFTED_LIBRARIES;
/// Import the refusal type.
use crate::split_lifted_crate_names_error::LiftedCrateNamesError;
/// Import the JavaScript object value readers.
use crate::split_lifted_crate_names_json_object_values::{
    is_an_object,
    texts_in,
};
/// Import the one-line folder.
use crate::split_lifted_crate_names_one_line::one_line;
/// Import serialization for captured answers.
use serde::Serialize;
/// Import path types for the injected root.
use std::path::Path;

/// Re-export the captured lifted libraries path.
pub use crate::source_groups_group_record::THE_LIFTED_LIBRARIES as LIFTED_LIBRARIES;
/// Re-export the shared two-list record from the layout port.
pub use crate::source_layout_lifted_crates::LiftedCrates as LiftedLibraries;

/// The member naming the libraries lifted in order.
const LIFTED_MEMBER: &str = "lifted, in the order of the lifts";
/// The member naming the crate names folded into the program.
const FOLDED_MEMBER: &str = "folded into the program";

/// What:
///  The lifted and folded lists and why no list could be read.
/// Why:
///  A round prints the refusal without catching an exception of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiftedLibrariesReading = { lifted: string[]; folded: string[]; problem?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiftedLibrariesReading {
    /// The libraries that become packages of their own,
    /// in lift order.
    pub lifted: Vec<String>,
    /// The crate names whose files fold into the program.
    pub folded: Vec<String>,
    /// Why no list of lifted libraries could be read,
    /// absent when one was read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
}

/// What:
///  The two lists as a placement reading carries them.
/// Why:
///  The placement data carries the refusal under its own member name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiftedLibrariesIn = { lifted: string[]; folded: string[]; liftedLibrariesProblem?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiftedLibrariesIn {
    /// The libraries that become packages of their own,
    /// in lift order.
    pub lifted: Vec<String>,
    /// The crate names whose files fold into the program.
    pub folded: Vec<String>,
    /// Why no list of lifted libraries could be read,
    /// absent when one was read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lifted_libraries_problem: Option<String>,
}

/// One answer carrying a refusal and empty lists.
fn refused(problem: String) -> LiftedLibrariesReading {
    return LiftedLibrariesReading {
        lifted: Vec::new(),
        folded: Vec::new(),
        problem: Some(problem),
    };
}

/// What:
///  Read the lifted and folded lists,
///  answering the refusal instead of throwing.
/// Why:
///  Every reader of the plan's decision shares one non-throwing path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await liftedLibrariesReadingOf({ root })
/// ```
pub fn lifted_libraries_reading_of(root: &Path) -> LiftedLibrariesReading {
    // The decision file's absolute path.
    let document = root.join(THE_LIFTED_LIBRARIES);
    // Whether a regular file stands at that path.
    let there = match std::fs::metadata(&document) {
        Ok(metadata) => metadata.is_file(),
        Err(_) => false,
    };
    if !there {
        return refused(format!(
            "no list of lifted libraries stands at {THE_LIFTED_LIBRARIES}"
        ));
    }
    // The file's whole text.
    let text: String = match std::fs::read_to_string(&document) {
        Ok(found) => found,
        Err(error) => {
            let detail: String = error.to_string();
            return refused(format!(
                "{THE_LIFTED_LIBRARIES} is not valid JSON: {}",
                one_line(detail.as_str())
            ));
        }
    };
    // The parsed JSON document.
    let parsed = match ordered_json_from_str(text.as_str()) {
        Ok(found) => found,
        Err(error) => {
            let detail: String = error.to_string();
            return refused(format!(
                "{THE_LIFTED_LIBRARIES} is not valid JSON: {}",
                one_line(detail.as_str())
            ));
        }
    };
    if !is_an_object(&parsed) {
        return refused(format!("{THE_LIFTED_LIBRARIES} is not a JSON object"));
    }
    // The two lists the decision's object members hold.
    let lifted: Vec<String> = texts_in(&parsed, LIFTED_MEMBER);
    let folded: Vec<String> = texts_in(&parsed, FOLDED_MEMBER);
    if lifted.is_empty() {
        return LiftedLibrariesReading {
            lifted,
            folded,
            problem: Some(format!("{THE_LIFTED_LIBRARIES} names no lifted library")),
        };
    }
    return LiftedLibrariesReading {
        lifted,
        folded,
        problem: None,
    };
}

/// What:
///  Read the lifted and folded lists for a placement reading.
/// Why:
///  The placement data carries the refusal under `liftedLibrariesProblem`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await liftedLibrariesIn({ root })
/// ```
pub fn lifted_libraries_in(root: &Path) -> LiftedLibrariesIn {
    let reading: LiftedLibrariesReading = lifted_libraries_reading_of(root);
    return LiftedLibrariesIn {
        lifted: reading.lifted,
        folded: reading.folded,
        lifted_libraries_problem: reading.problem,
    };
}

/// What:
///  Read the lifted and folded lists,
///  refusing when the decision cannot be used.
/// Why:
///  A round that needs the lift order ends with the decision's own sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await liftedLibrariesOf({ root })
/// ```
pub fn lifted_libraries_of(root: &Path) -> Result<LiftedLibraries, LiftedCrateNamesError> {
    let reading: LiftedLibrariesReading = lifted_libraries_reading_of(root);
    if let Some(problem) = reading.problem {
        return Err(LiftedCrateNamesError::new(problem));
    }
    return Ok(crate::source_layout_lifted_crates::LiftedCrates {
        lifted: reading.lifted,
        folded: reading.folded,
    });
}
