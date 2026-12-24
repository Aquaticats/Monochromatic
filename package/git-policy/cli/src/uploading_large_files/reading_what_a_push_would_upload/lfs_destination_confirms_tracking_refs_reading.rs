//! What:
//!  One tracking ref this clone holds,
//!  and whether a field of its listing holds text.
//! Why:
//!  A tracking ref names the branch it came from and the commit it holds,
//!  and a listing field is evidence only when it holds something.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type TrackingRef = { branch: string; oid: string };
//! const isFilled = (field) => field.length > 0;
//! ```

/// One of this clone's tracking refs:
/// the branch it came from and the commit it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TrackingRef = { branch: string; oid: string };
/// ```
pub(super) struct TrackingRef {
    /// The branch on the other side,
    /// without `refs/heads/`.
    pub(super) branch: String,
    /// The commit this clone believes that branch holds.
    pub(super) oid: String,
}

/// What:
///  How many tracked branches the destination names at another commit than the one held here.
///  `&[TrackingRef]` borrows a list;
///  `HashMap<String, String>` is a `Map` from ref name to commit.
/// Why:
///   `git-lfs` would stop at such a ref's commit,
///  which the destination may not hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standingElsewhere = (tracked, heads) => tracked.filter(({ branch, oid }) => (heads.get(`refs/heads/${branch}`) ?? oid) !== oid).length;
/// ```
pub(super) fn standing_elsewhere(
    tracked: &[TrackingRef],
    heads: &std::collections::HashMap<String, String>,
) -> usize {
    let mut elsewhere: usize = 0;
    for tracked_ref in tracked {
        let wanted: String = format!("refs/heads/{}", tracked_ref.branch);
        // `if let Some(x) = ... && ...` runs the block only when the branch is named and its commit differs.
        if let Some(oid) = heads.get(wanted.as_str())
            && *oid != tracked_ref.oid
        {
            elsewhere += 1;
        }
    }
    return elsewhere;
}

/// Whether a listing field holds text,
/// which for `%(symref)` means the ref is symbolic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isFilled = (field) => field.length > 0;
/// ```
pub(super) fn is_filled(field: &str) -> bool {
    return !field.is_empty();
}
