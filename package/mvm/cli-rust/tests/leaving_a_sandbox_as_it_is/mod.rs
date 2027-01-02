#![allow(dead_code)]
//! What:
//!     Leaves a sandbox as its builder made it,
//!     as the preparation of many cases does.
//! Why:
//!     These helpers stood as copies in the tests of this package and are kept here once.

/// Import a type the helpers in this module use.
use crate::Sandbox;

/// Leave a case's provider-record folder as `make_sandbox` made it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leaveAsItIs = (_sandbox) => {};
/// ```
pub(crate) fn leave_as_it_is(_sandbox: &Sandbox) {}
