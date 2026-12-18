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
