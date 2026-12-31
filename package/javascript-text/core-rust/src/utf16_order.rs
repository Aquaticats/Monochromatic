//! What:
//!  UTF-16 code-unit order,
//!  the order JavaScript compares and sorts strings in.
//! Why:
//!  Rust compares strings by UTF-8 bytes and code points,
//!  which differs for supplementary-plane
//!  characters:
//!  `Array.prototype.sort()` and the `<` operator read UTF-16 code units.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! left < right ? -1 : left > right ? 1 : 0; values.toSorted();
//! ```

use std::cmp::Ordering;

/// What:
///  Order two strings by UTF-16 code units,
///  as JavaScript's `<` and default sort do.
/// Why:
///  A list sorted by a ported program must come out in the same order the TypeScript gave it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// left < right ? -1 : left > right ? 1 : 0;
/// ```
pub fn javascript_order(
    left: &str,
    right: &str,
) -> Ordering {
    let _ = (left, right);
    todo!("the implementation lands after the red test run");
}

/// What:
///  Order two owned names by UTF-16 code units,
///  for a `sort_by` over names.
/// Why:
///  `sort_by` hands its function references to the items,
///  and a generic function over
///  `AsRef<str>` takes them without a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// names.toSorted();
/// ```
pub fn by_javascript_order<Name: AsRef<str>>(
    left: &Name,
    right: &Name,
) -> Ordering {
    let _ = (left, right);
    todo!("the implementation lands after the red test run");
}

/// What:
///  Sort names by UTF-16 code units,
///  as `Array.prototype.sort()` does.
/// Why:
///  Manifest,
///  journal and report lines that a ported program writes are compared in JavaScript order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// values.sort();
/// ```
pub fn sort_javascript_order(values: &mut [String]) {
    let _ = values;
    todo!("the implementation lands after the red test run");
}
