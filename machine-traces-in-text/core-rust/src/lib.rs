//! What:
//!     Finds in a text the traces `mvm scan-a-branch` refuses:
//!     addresses,
//!     identifiers,
//!     project and account shapes,
//!     keys,
//!     live labels and kept listings.
//! Why:
//!     The Rust `mvm` must find the same places as the TypeScript scan without starting Node,
//!     so every classifier lives here once.
//!     [The README](../README.md) lists what the crate holds and why.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `characters.rs`:
//!   character questions and the words a line is cut into.
//! - `addresses.rs`:
//!   version-4 and version-6 addresses outside placeholder ranges.
//! - `identifiers.rs`:
//!   identifier shapes,
//!   identifier words and provider machine hosts.
//! - `projects_and_accounts.rs`:
//!   project and account handles and named numbers.
//! - `keys.rs`:
//!   key material,
//!   fingerprints,
//!   private headers and ephemeral names.
//! - `live_names.rs`:
//!   unbroken occurrences of a listing's live label.
//! - `listing_states.rs`:
//!   the printer state words of all three backends.
//! - `listing_line_shape.rs`:
//!   the printer's label,
//!   state,
//!   size and place shape,
//!   cut or whole.
//! - `listing_line_on_main.rs`:
//!   the older matcher kept as the second net.
//! - `additions.rs`:
//!   places in a diff's added lines,
//!   new file names and commit message lines.
//! - `kept_listings.rs`:
//!   the kept-listing class and its places.
//! - `tree_answer.rs`:
//!   places from a `git grep` answer without its matched text.
//! - `scan.rs`:
//!   classes of a line,
//!   findings,
//!   masking and their printed line.
//! - `report.rs`:
//!   count lines a scan reports.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './branch-scan.ts';
//! export * from './branch-scan-additions.ts';
//! export * from './branch-scan-addresses.ts';
//! export * from './branch-scan-identifiers.ts';
//! export * from './branch-scan-keys.ts';
//! export * from './branch-scan-projects-and-accounts.ts';
//! export * from './branch-scan-live-names.ts';
//! export * from './branch-scan-kept-listings.ts';
//! export * from './branch-scan-report.ts';
//! export * from './branch-scan-tree.ts';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///     Branch text cut into placed pieces.
/// Why:
///     A finding prints its place and never the text it matched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as additions from './additions.ts';
/// ```
mod additions;
/// What:
///     Version-4 and version-6 address classifiers.
/// Why:
///     The scan reports reachable addresses and leaves placeholders alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as addresses from './addresses.ts';
/// ```
mod addresses;
/// What:
///     Characters and words shared by every classifier.
/// Why:
///     A shape reader asks the same character questions and reads the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as characters from './characters.ts';
/// ```
mod characters;
/// What:
///     Provider identifier shapes and provider machine host names.
/// Why:
///     A provider's own identifier names a machine the branch may not publish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as identifiers from './identifiers.ts';
/// ```
mod identifiers;
/// What:
///     The kept-listing class and its places.
/// Why:
///     A kept listing names machines whether or not they are alive now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as kept_listings from './kept_listings.ts';
/// ```
mod kept_listings;
/// What:
///     Key material,
///     fingerprint,
///     private header and ephemeral name classifiers.
/// Why:
///     A key reaches the machine it was made for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as keys from './keys.ts';
/// ```
mod keys;
/// What:
///     The older kept-listing matcher as the second net.
/// Why:
///     No line the older matcher refused may slip through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as listing_line_on_main from './listing_line_on_main.ts';
/// ```
mod listing_line_on_main;
/// What:
///     The printer's line shape,
///     clause by clause.
/// Why:
///     A kept listing's line is refused by its own printed shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as listing_line_shape from './listing_line_shape.ts';
/// ```
mod listing_line_shape;
/// What:
///     The printer state words of every backend.
/// Why:
///     A kept listing is read by its printer's own states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as listing_states from './listing_states.ts';
/// ```
mod listing_states;
/// What:
///     Live label occurrence reader.
/// Why:
///     The listing decides which label is alive and the line decides if it is unbroken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as live_names from './live_names.ts';
/// ```
mod live_names;
/// What:
///     Project and account handle and number classifiers.
/// Why:
///     Both name something a provider could bill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as projects_and_accounts from './projects_and_accounts.ts';
/// ```
mod projects_and_accounts;
/// What:
///     Count reports of a scan.
/// Why:
///     A report line is safe to paste and names no trace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as report from './report.ts';
/// ```
mod report;
/// What:
///     One line's refusing classes and a branch's findings.
/// Why:
///     Calls that report what a branch publishes share these findings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as scan from './scan.ts';
/// ```
mod scan;
/// What:
///     Places read from a `git grep` answer.
/// Why:
///     The matched text holds a live label and only file and line stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as tree_answer from './tree_answer.ts';
/// ```
mod tree_answer;

/// What:
///     Branch text readers and their place types.
/// Why:
///     Callers cut a diff,
///     new file names and commit logs into scanned pieces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addedLinesIn, newFileNamesIn, commitMessageLinesIn } from './branch-scan-additions.ts';
/// ```
pub use additions::{
    ScanLocation,
    ScannedText,
    added_lines_in,
    commit_message_lines_in,
    new_file_names_in,
};
/// What:
///     Reachable IPv4 address classifier.
/// Why:
///     Callers ask whether a line holds an address a machine answered on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsIpv4Address } from './addresses.ts';
/// ```
pub use addresses::holds_ipv4_address;
/// What:
///     Reachable IPv6 address classifier.
/// Why:
///     Callers ask whether a line holds an address a machine answered on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsIpv6Address } from './addresses.ts';
/// ```
pub use addresses::holds_ipv6_address;
/// What:
///     Identifier shape types and readers.
/// Why:
///     Callers read identifier shapes and ask whether a line names one in words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { identifierShapesIn, holdsAMachineIdentifierWord } from './identifiers.ts';
/// ```
pub use identifiers::{
    IdentifierShape,
    IdentifierShapeInLine,
    holds_a_machine_identifier_word,
    holds_a_provider_machine_host_name,
    identifier_shapes_in,
};
/// What:
///     Kept-listing classifier and its places.
/// Why:
///     Callers ask whether a line is a listing's line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAListingLine, keptListingsIn } from './branch-scan-kept-listings.ts';
/// ```
pub use kept_listings::{
    is_a_listing_line,
    kept_listings_in,
};
/// What:
///     Key material classifier.
/// Why:
///     Callers ask whether a line holds a key or a key's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsKeyMaterial } from './keys.ts';
/// ```
pub use keys::holds_key_material;
/// What:
///     Live label classifier.
/// Why:
///     Callers ask whether a line names a machine the listing holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsALiveName } from './live_names.ts';
/// ```
pub use live_names::holds_a_live_name;
/// What:
///     Project and account classifiers.
/// Why:
///     Callers ask whether a line names a billable project or account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsAProjectOrAccountShape, holdsAProjectOrAccountWord } from './projects_and_accounts.ts';
/// ```
pub use projects_and_accounts::{
    holds_a_project_or_account_shape,
    holds_a_project_or_account_word,
};
/// What:
///     Count and class report lines.
/// Why:
///     Callers print how many places and classes a scan read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { classReportOf, countOfClass, readReportOf } from './branch-scan-report.ts';
/// ```
pub use report::{
    class_report_of,
    count_of_class,
    read_report_of,
};
/// What:
///     Refusing classes,
///     findings,
///     their printed line and formatting.
/// Why:
///     Callers get the same findings and printed lines as the TypeScript scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findingsIn, formatFinding, refusingClassesInLine } from './branch-scan.ts';
/// ```
pub use scan::{
    Finding,
    RefusingClass,
    findings_in,
    format_finding,
    refusing_classes_in_line,
};
/// What:
///     Places from a `git grep` answer.
/// Why:
///     Callers turn a tree search answer into places without its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { treeLabelPlacesIn } from './branch-scan-tree.ts';
/// ```
pub use tree_answer::{
    TreeLabelPlace,
    tree_label_places_in,
};
