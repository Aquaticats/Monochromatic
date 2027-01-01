//! Tests of the scope's stretches.

/// Import everything from the parent module.
/// What:
///     `use super::*;` brings `Scope` and its builder into the test scope.
/// Why:
///     the tests call the scope's constructors and accessors directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * from "./scope";
/// ```
use super::*;

/// What:
///     `#[test]` marks the next function as a test case.
/// Why:
///     a page of neighbouring positions costs one stretch,
///     while scattered positions stay separate and keep their order.
#[test]
fn a_scope_joins_neighbours_and_keeps_scattered_positions() {
    // What: `Scope::whole(5)` covers every position of five tracks as one stretch.
    // Why:  a whole queue in load order is the cheapest scope to copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const whole = Scope.whole(5);
    // ```
    let whole: Scope = Scope::whole(5);
    // What: assert its length, first position and stretch count.
    // Why:  all three describe one stretch from zero to five.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(whole.len()).toBe(5); expect(whole.first()).toBe(0); expect(whole.stretchStarts()).toEqual([0]);
    // ```
    assert_eq!(whole.len(), 5);
    assert_eq!(whole.first(), Some(0));
    assert_eq!(whole.stretch_starts(), vec![0]);
    // What: `Scope::within([0, 1, 4], 5)` joins 0 and 1 but leaves 4 apart.
    // Why:  a page may skip tracks that belong to another folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const page = Scope.within([0, 1, 4], 5);
    // ```
    let page: Scope = Scope::within([0, 1, 4], 5);
    // What: assert the positions and where the stretches start.
    // Why:  the page keeps three positions in two stretches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(page.toVec()).toEqual([0, 1, 4]); expect(page.stretchStarts()).toEqual([0, 4]);
    // ```
    assert_eq!(page.to_vec(), vec![0, 1, 4]);
    assert_eq!(page.stretch_starts(), vec![0, 4]);
    // What: assert the place of each held position and of one outside.
    // Why:  the shuffle history maps tracks through these places.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(page.placeOf(1)).toBe(1); expect(page.placeOf(4)).toBe(2); expect(page.placeOf(2)).toBeNull();
    // ```
    assert_eq!(page.place_of(1), Some(1));
    assert_eq!(page.place_of(4), Some(2));
    assert_eq!(page.place_of(2), None);
    // What: `Scope::within([9], 5)` drops a position past the list.
    // Why:  a page scope must never name a track the queue does not hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(Scope.within([9], 5).isEmpty()).toBe(true);
    // ```
    assert!(Scope::within([9], 5).is_empty());
}
