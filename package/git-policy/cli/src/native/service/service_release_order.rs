//! What:
//!  The order of two release texts of this program:
//!  which of `0.6.1-alpha.13` and `0.6.2` is the newer one,
//!  and which of two pre-releases of the same numbers is.
//! Why:
//!  A client that meets a service of another release decides one thing:
//!  keep it or replace it.
//!  The parse the three answers are read from is not written yet,
//!  so every pair of texts answers what the client decided before this round:
//!  the service it met is the other one,
//!  and it is asked to leave.
//!  The controls of the order are committed before the parse,
//!  and this is the code they are red against.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! compare('0.6.1-alpha.13', '0.6.2') // 'greater', which is what this file answers for every pair
//! ```

/// What:
///  The order of two release texts,
///  and nothing when either cannot be read.
/// Why:
///  `Ordering::Greater` means the first text names the newer release;
///  the caller reads that as "keep that service".
///  This body is where the order stood before its parse landed,
///  so it answers one way for every pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// compare(one, other) // 'greater'
/// ```
pub(crate) fn compare(
    _one: &str,
    _other: &str,
) -> Option<std::cmp::Ordering> {
    // What: The answer a client gets while no text is read:
    // the service it met is the other one.
    // Why:  That is the service the code before this order asked to leave,
    // and the controls committed before the parse fail on it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'greater';
    // ```
    return Some(std::cmp::Ordering::Greater);
}

/// Controls of the order stay out of the release executable.
#[cfg(test)]
#[path = "service_release_order_tests.rs"]
mod tests;
