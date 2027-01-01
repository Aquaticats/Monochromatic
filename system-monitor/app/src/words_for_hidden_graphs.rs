//! What:
//!     The sentence that says which graphs were just hidden or removed.
//!     The controls are in `page_tests.rs`,
//!     where a page hides its graphs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const putAwayText = ({ hidden, removed }: { hidden: string[]; removed: string[] }): string => ...;
//! ```

/// A number with the word that fits it.
fn counted(
    count: usize,
    one: &str,
    many: &str,
) -> String {
    return format!("{count} {}", if count == 1 { one } else { many });
}

/// What:
///     What became of the graphs that were put away,
///     in words.
///     Each list has the titles of its graphs.
/// Why:
///     A single graph is called by its title,
///     so a person sees that it was the right one,
///     and a screen reader says something new for the next one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const putAwayText = ({ hidden, removed }: { hidden: string[]; removed: string[] }): string => ...;
/// ```
pub fn put_away_text(
    hidden: &[String],
    removed: &[String],
) -> String {
    // A slice can be matched by how many items it has.
    return match (hidden, removed) {
        ([one], []) => format!("{one} hidden"),
        (_, []) => format!("{} hidden", counted(hidden.len(), "graph", "graphs")),
        ([], [one]) => format!("Copy of {one} removed"),
        ([], _) => format!("{} removed", counted(removed.len(), "copy", "copies")),
        _ => format!(
            "{} hidden, {} removed",
            counted(hidden.len(), "graph", "graphs"),
            counted(removed.len(), "copy", "copies")
        ),
    };
}
