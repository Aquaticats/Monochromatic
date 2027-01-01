//! What:
//!  The POSIX path rules of Node's `path.posix`,
//!  as a Rust library:
//!  which segments `.` and `..` keep or drop,
//!  how repeated separators collapse,
//!  and when a trailing slash stays.
//! Why:
//!  The Git packages and the mutation tooling reproduce TypeScript path code,
//!  whose answers come from Node's `path.posix` functions.
//!  Rust's own `Path` keeps `..` and drops a trailing slash that Node keeps,
//!  so every user asks this crate and gets one answer.
//!  [The README](../README.md) lists what the crate holds and why.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `basename.rs`:
//!   the last component of one path after trailing slashes drop.
//! - `normalize.rs`:
//!   one path with `.` and `..` folded and repeated separators collapsed.
//! - `join.rs`:
//!   `path.posix.join` over several path parts.
//! - `resolve.rs`:
//!   `path.posix.resolve` against an explicit working directory.
//! - `relative.rs`:
//!   `path.posix.relative` between two paths of the same kind.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './basename.ts';
//! export * from './normalize.ts';
//! export * from './join.ts';
//! export * from './resolve.ts';
//! export * from './relative.ts';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///  `basename` takes the last component of a path as Node's `path.posix.basename` does.
/// Why:
///  A trailing slash drops,
///  a root or empty path answers empty text,
///  and `.` and `..` stay a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as basename from './basename.ts';
/// ```
pub mod basename;

/// What:
///  `normalize` and `normalize_bytes` fold repeated separators and dot segments.
/// Why:
///  Every other function of the crate borrows this rule so it is defined once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as normalize from './normalize.ts';
/// ```
pub mod normalize;

/// What:
///  `join` and `join_bytes` concatenate path parts and normalize the result.
/// Why:
///  Node's `path.join` and the two kinds of argument run this crate's own rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as join from './join.ts';
/// ```
pub mod join;

/// What:
///  `resolve` resolves a relative path against an explicit working directory.
/// Why:
///  A caller that cannot read the process's working directory passes its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as resolve from './resolve.ts';
/// ```
pub mod resolve;

/// What:
///  `relative` names the path from one path to another.
/// Why:
///  Error sentences and source keys compare paths relative to a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as relative from './relative.ts';
/// ```
pub mod relative;

/// What:
///  `basename` takes the last component of one path as `path.posix.basename` does.
/// Why:
///  Callers naming a file inside its folder get Node's trailing-slash and `..` answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename } from './basename.ts';
/// ```
pub use basename::basename;

/// What:
///  `normalize` folds one text path the way `path.posix.normalize` does.
/// Why:
///  Text callers get Node's answer without touching the filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { normalize } from './normalize.ts';
/// ```
pub use normalize::normalize;

/// What:
///  `normalize_bytes` folds one byte path the way `path.posix.normalize` does.
/// Why:
///  A caller whose path may hold bytes that are not UTF-8 keeps every such byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node has no byte-path form: it refuses a Buffer.
/// ```
pub use normalize::normalize_bytes;

/// What:
///  `join` concatenates text parts with `/` and normalizes the result.
/// Why:
///  Callers reproducing `path.posix.join` get one answer from one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from './join.ts';
/// ```
pub use join::join;

/// What:
///  `join_bytes` concatenates byte parts with `/` and normalizes the result.
/// Why:
///  A caller whose paths are bytes joins them without losing invalid UTF-8 bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node has no byte-path form: it refuses a Buffer.
/// ```
pub use join::join_bytes;

/// What:
///  `resolve` resolves a path against an explicit working directory.
/// Why:
///  Launcher options and install paths resolve relative values without reading the process directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from './resolve.ts';
/// ```
pub use resolve::resolve;

/// What:
///  `relative` names one path from another.
/// Why:
///  Callers that print or key paths need Node's `path.posix.relative` spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { relative } from './relative.ts';
/// ```
pub use relative::relative;

/// What:
///  The tests that hold the answers a real Node run gave.
/// Why:
///  They fail if the crate drops a trailing slash or resolves a dot segment differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // describe('node answers', () => { ... });
/// ```
#[cfg(test)]
#[path = "node_answers_tests.rs"]
mod node_answers_tests;
