//! What:
//!     Opens settings files that version 0.1.0 saved.
//! Why:
//!     That version kept sizes in percent,
//!     in steps of a tenth of the page.
//!     A twelfth has no whole number of percent,
//!     and a page of tenths does not fit twelfths,
//!     so its graphs are left out and the page starts anew.
//!     The other settings stay.
//!     Without this file the old one would count as one with a mistake,
//!     and those are never written over.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const withoutGraphsInPercent = (text: string): string | undefined => ...;
//! ```

/// What:
///     A TOML file that remembers its spaces and remarks:
///     `DocumentMut` is the whole file and `Item` what stands behind a name.
/// Why:
///     Everything beside the graphs has to stay as a person wrote it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Document } from 'a-toml-library-that-keeps-remarks';
/// ```
use toml_edit::{
    DocumentMut,
    Item,
};

/// The name under which the file lists its graphs.
const GRAPHS: &str = "graph";

/// The name only a graph of version 0.1.0 has.
const OLD_WIDTH: &str = "width_percent";

/// Whether a list of graphs has one with a size in percent.
/// The list can be written as `[[graph]]` or as `graph = [{ ... }]`.
fn has_sizes_in_percent(graphs: &Item) -> bool {
    // `clone` makes a copy, because the change into a list takes the original apart.
    // `unwrap_or_default` gives an empty list for anything that is no list of graphs.
    for graph in graphs.clone().into_array_of_tables().unwrap_or_default() {
        if graph.contains_key(OLD_WIDTH) {
            return true;
        }
    }
    return false;
}

/// What:
///     The text without its graphs when their sizes are in percent,
///     and `None` for every other text,
///     also for one that is no TOML.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutGraphsInPercent = (text: string): string | undefined => ...;
/// ```
pub fn without_graphs_in_percent(text: &str) -> Option<String> {
    // `parse` answers with an error for a mistake, `ok` turns that into `None`, and `?` ends the function with it.
    let mut file: DocumentMut = text.parse().ok()?;
    if !has_sizes_in_percent(file.get(GRAPHS)?) {
        return None;
    }
    file.remove(GRAPHS);
    return Some(file.to_string());
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "graphs_in_percent_tests.rs"]
mod tests;
