//! What:
//! The controls of the one line `prune --toolchain` says about the versions of a tool it keeps only because it cannot
//! tell which of two names is newer,
//! held as its exact text.
//! Why:
//! The sentence is the only thing that tells a person those folders are theirs to remove,
//! so a change of one word is a change of what the command promises,
//! and a test that read only part of it would let the rest drift.

/// Imports the sorted collection the names are stated in.
/// Why:
/// The line reads the names from a set,
/// so a control states them the way the pass holds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import: `Set` is built in.
/// ```
use std::collections::BTreeSet;

/// Imports the record the line is written from,
/// and the line itself.
use super::the_names_kept_for_want_of_an_order::{
    AVersionKeptForWantOfAnOrder,
    the_kept_name_line,
};

/// What:
/// One tool's versions the order cannot place,
/// with the tool directory's name and the names in name order.
/// Why:
/// Every control here states its own names and tool,
/// so the line it expects is the whole of what the pass promised and nothing of the test's own context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aKeptName(tool: string, versions: string[]): AVersionKeptForWantOfAnOrder {
///   return { tool, versions: new Set(versions) };
/// }
/// ```
fn a_kept_name(
    tool: &str,
    versions: &[&str],
) -> AVersionKeptForWantOfAnOrder {
    let mut names: BTreeSet<String> = BTreeSet::new();
    for version in versions {
        names.insert((*version).to_string());
    }
    return AVersionKeptForWantOfAnOrder {
        tool: tool.to_string(),
        versions: names,
    };
}

/// What:
/// The line names the tool,
/// the version names it kept,
/// the reason they stayed instead of the two newest,
/// and what a person can do about them.
/// Why:
/// A name kept for want of an order is a folder no later pass removes either,
/// and a line that named the tool without the names,
/// or the names without saying why,
/// would leave the person holding a folder they cannot identify or account for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theKeptNameLine({ tool: 'github-lemonade-sdk-llamacpp-rocm', versions: new Set(['b1398', 'b1399']) })).toBe('mpm-shadow: kept b1398, b1399 of github-lemonade-sdk-llamacpp-rocm: this cleanup cannot tell which of them is the newer, so it kept them instead of the two newest; delete a directory by hand if no lock of yours wants it');
/// ```
#[test]
fn the_line_names_the_tool_the_names_the_reason_and_the_remedy() {
    assert_eq!(
        the_kept_name_line(&a_kept_name(
            "github-lemonade-sdk-llamacpp-rocm",
            &["b1398", "b1399"]
        )),
        "mpm-shadow: kept b1398, b1399 of github-lemonade-sdk-llamacpp-rocm: this cleanup cannot tell which of them \
         is the newer, so it kept them instead of the two newest; delete a directory by hand if no lock of yours \
         wants it"
    );
}

/// What:
/// A name that holds a character nobody can see is shown as that character,
/// so the line stays one line and names the folder that is there.
/// Why:
/// A folder's name is the account's own text,
/// and a line break or a terminal escape inside it would end this line or change what a terminal shows of it;
/// the same rule shows every path this tool prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theKeptNameLine({ tool: 'uv', versions: new Set(['alpha\nbeta']) })).toContain('kept alpha\\nbeta of uv:');
/// ```
#[test]
fn a_character_nobody_sees_in_a_name_is_shown_as_that_character() {
    assert!(
        the_kept_name_line(&a_kept_name("uv", &["alpha\nbeta"]))
            .contains("kept alpha\\nbeta of uv:"),
        "a line break in a name is written as the two characters a reader can see"
    );
}
