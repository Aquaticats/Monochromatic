//! What:
//!  Which of two release texts of this program is the newer one:
//!  `0.6.1-alpha.13` against `0.6.2`,
//!  and `0.6.1-alpha.13` against `0.6.1-alpha.14`.
//! Why:
//!  A client that meets a service of another release decides one thing:
//!  keep it or replace it.
//!  Until this round the answer was always "replace",
//!  because the service was started by the manager from a unit that named a program an upgrade replaced,
//!  so a service of another release could be a program that was no longer there.
//!  The wrapper starts and replaces its own service now
//!  (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`,
//!  "the commit service is started,
//!  found,
//!  replaced and stopped by the wrapper itself"),
//!  so a service of a newer release is a better program that is running,
//!  and asking it to leave is what makes a changeover spend a commit:
//!  the newer service exits,
//!  the account's manager starts the newer program again,
//!  and the older client asks again;
//!  an audit of that state measured one client sending a hundred asks in ten seconds to a healthy service.
//!  So the client keeps a service that is at least as new as its own,
//!  and replaces one that is older,
//!  which is the direction that removes faults and never the direction that brings them back.
//!  A text this program cannot order is not proven newer,
//!  and the old answer stands:
//!  the service is asked to leave,
//!  because keeping a service whose version cannot be read is how a broken service outlives its fix.
//!  The base needs no manager for any of this
//!  (the same record,
//!  "the base's behaviour is what happens whenever the manager is absent").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! compare('0.6.1-alpha.13', '0.6.1-alpha.14') // 'less'
//! compare('0.6.2', '0.6.1-alpha.99') // 'greater'
//! compare('nonsense', '0.6.1') // undefined
//! ```

/// What:
///  What one release text says:
///  the three numbers every release of this program starts with,
///  and the pre-release after them,
///  which is a name and a number.
/// Why:
///  Every release this program ships is `major.minor.patch` with an optional `-name.number` after it,
///  so the order is read from two numbers and a name and from nothing else;
///  a text that does not parse is a text no rule of this file orders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Release = { numbers: [number, number, number]; preRelease?: { name: string; number: number } };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
struct Release {
    /// The three numbers,
    /// in order.
    numbers: [u64; 3],
    /// The pre-release's name and number,
    /// and nothing for a final release.
    pre_release: Option<(String, u64)>,
}

/// What:
///  The order of two release texts,
///  and nothing when either cannot be read.
/// Why:
///  `Ordering::Greater` means the first text names the newer release,
///  which the caller reads as "keep that service";
///  `None` means the two cannot be compared,
///  which the caller reads as "not proven newer".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// compare(one, other) // 'less' | 'equal' | 'greater' | undefined
/// ```
pub(crate) fn compare(
    one: &str,
    other: &str,
) -> Option<std::cmp::Ordering> {
    let left: Release = parse(one)?;
    let right: Release = parse(other)?;
    let numbers: std::cmp::Ordering = left.numbers.cmp(&right.numbers);
    // The numbers decide before anything else does, so a text that differs in one of them needs no more reading.
    if numbers != std::cmp::Ordering::Equal {
        return Some(numbers);
    }
    return match (&left.pre_release, &right.pre_release) {
        // A final release is newer than any pre-release of the same numbers.
        (None, None) => Some(std::cmp::Ordering::Equal),
        (None, Some(_)) => Some(std::cmp::Ordering::Greater),
        (Some(_), None) => Some(std::cmp::Ordering::Less),
        // Two pre-releases: the name in the order they are spelled, then the number as a number, so `alpha.9` comes before
        //  `alpha.13`.
        (Some((left_name, left_number)), Some((right_name, right_number))) => {
            let names: std::cmp::Ordering = left_name.cmp(right_name);
            if names != std::cmp::Ordering::Equal {
                return Some(names);
            }
            return Some(left_number.cmp(right_number));
        }
    };
}

/// What:
///  The sentence a command says when a service announces a release text this build cannot order.
/// Why:
///  A person reading a slow or failed commit has to know why a service that answered was asked to leave,
///  and which two texts could not be compared,
///  so the sentence names both and states the uncertainty it acts on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// not_orderable_notice('nonsense', '0.6.1-alpha.60') // '... cannot order the two ...'
/// ```
pub(crate) fn not_orderable_notice(
    theirs: &str,
    ours: &str,
) -> String {
    return format!(
        "the commit service of this worktree announces the release {theirs:?}, which this git wrapper ({ours}) cannot \
         order against its own, so that service is not proven newer and is asked to leave"
    );
}

/// What:
///  One release text as its parts,
///  or nothing when it is not one.
/// Why:
///  A text that is not a release this program ships must not be ordered by accident,
///  so every part is read explicitly and anything left over refuses the whole text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parse('0.6.1-alpha.13') // { numbers: [0,6,1], preRelease: { name: 'alpha', number: 13 } }
/// parse('nonsense') // undefined
/// ```
fn parse(spelled: &str) -> Option<Release> {
    let (numbers, tail): (&str, Option<&str>) = match spelled.split_once('-') {
        Some((numbers, tail)) => (numbers, Some(tail)),
        None => (spelled, None),
    };
    let mut parts: std::str::Split<'_, char> = numbers.split('.');
    let mut found: [u64; 3] = [0; 3];
    // `?` hands the absence to the caller at once: a number that is missing or not a number leaves no release.
    for slot in &mut found {
        *slot = parts.next()?.parse().ok()?;
    }
    // A fourth number is not a release this program ships.
    if parts.next().is_some() {
        return None;
    }
    let pre_release: Option<(String, u64)> = match tail {
        None => None,
        Some(spelling) => {
            let (name, number): (&str, &str) = spelling.rsplit_once('.')?;
            if name.is_empty() {
                return None;
            }
            Some((name.to_string(), number.parse().ok()?))
        }
    };
    return Some(Release {
        numbers: found,
        pre_release,
    });
}

/// Controls of the order stay out of the release executable.
#[cfg(test)]
#[path = "service_release_order_tests.rs"]
mod tests;
