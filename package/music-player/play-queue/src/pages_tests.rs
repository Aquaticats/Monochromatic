//! Tests of the shared page table.

/// Import everything from the parent module.
/// What:
///     `use super::*;` brings `Page` and `Pages` into the test scope.
/// Why:
///     the tests build a two-page list and ask for its pages and scopes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * from "./pages";
/// ```
use super::*;

/// What:
///     `#[test]` marks the next function as a test case.
/// Why:
///     both apps ask which page a track is on,
///     which page has an identity and what scope a missing page gives.
#[test]
fn pages_find_a_track_and_a_scope_by_identity() {
    // What: build two pages from scopes of load-order positions.
    // Why:  the fixture has a scattered page so the start table is exercised across stretches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pages = Pages.new(4, [Page("folder:A", Scope.within([0, 1], 4)), Page("folder:B", Scope.within([2, 3], 4))]);
    // ```
    let pages: Pages = Pages::new(
        4,
        vec![
            Page {
                identity: "folder:A".to_string(),
                scope: Scope::within([0, 1], 4),
            },
            Page {
                identity: "folder:B".to_string(),
                scope: Scope::within([2, 3], 4),
            },
        ],
    );
    // What: assert that each position maps to its page and the identity lookup finds the same page.
    // Why:  both lookups serve the displayed page and the page-based modes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(pages.pageOf(1)).toBe(0); expect(pages.pageOf(2)).toBe(1);
    // expect(pages.pageWithIdentity("folder:B")).toBe(1);
    // ```
    assert_eq!(pages.page_of(1), Some(0));
    assert_eq!(pages.page_of(2), Some(1));
    assert_eq!(pages.page_with_identity("folder:B"), Some(1));
    // What: assert the scope of a missing page is empty and a position past the list has no page.
    // Why:  the queue falls back to the whole list for a position no page holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(pages.scopeOf(9).isEmpty()).toBe(true); expect(pages.pageOf(9)).toBeNull();
    // ```
    assert!(pages.scope_of(9).is_empty());
    assert_eq!(pages.page_of(9), None);
    // What: assert the whole-list fallback for a position no page names.
    // Why:  an off-table position still gets a playable scope.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(pages.scopeForPosition(9).toVec()).toEqual([0, 1, 2, 3]);
    // ```
    assert_eq!(pages.scope_for_position(9).to_vec(), vec![0, 1, 2, 3]);
}
