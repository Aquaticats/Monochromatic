//! What:
//!     Finds the functions in one Rust or TypeScript file and gives each body a checksum.
//! Why:
//!     A commit's message must name two places when a function body stands word for word in both,
//!     so one small pass runs over each changed file's bytes.
//!     [The README](../README.md) states what the scanner takes and what it does not find.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './scan.ts';
//! export * from './function-found.ts';
//! export * from './language.ts';
//! ```

/// What:
///     The record of a found function.
/// Why:
///     Callers read its name,
///     first line,
///     code line count and body checksum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Function as FunctionRecord } from './function-found.ts';
/// ```
mod function_found;
/// What:
///     The two source languages the scanner recognizes.
/// Why:
///     Callers pass the language beside the file bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Language } from './language.ts';
/// ```
mod language;
/// What:
///     The line lexer that masks comments and string contents.
/// Why:
///     Braces and keywords inside strings or comments must not move function boundaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as lexer from './lexer.ts';
/// ```
mod lexer;
/// What:
///     The readers of raw strings and character literals.
/// Why:
///     Only Rust has them,
///     and the lexer asks them how far a literal reaches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as rustLiterals from './rust-literals.ts';
/// ```
mod rust_literals;
/// What:
///     The one-pass function scanner and its checksum.
/// Why:
///     It is the crate's only public operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as scan from './scan.ts';
/// ```
mod scan;

/// What:
///     The record of a found function.
/// Why:
///     Callers read its name,
///     first line,
///     code line count and body checksum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Function as FunctionRecord } from './function-found.ts';
/// ```
pub use function_found::Function;
/// What:
///     The two source languages the scanner recognizes.
/// Why:
///     Callers pass the language beside the file bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Language } from './language.ts';
/// ```
pub use language::Language;
/// What:
///     The one-pass function scanner.
/// Why:
///     Callers get the functions of one file's bytes,
///     its language and their smallest code-line count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { functionsIn } from './scan.ts';
/// ```
pub use scan::functions_in;

/// What:
///     Building canonical index bytes from files and their functions.
/// Why:
///     Equal final states give equal bytes whether built fresh or brought forward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as indexBuild from './index-build.ts';
/// ```
mod index_build;
/// What:
///     The one error answer for an unreadable index.
/// Why:
///     Callers rebuild the index when opening or reading refuses its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { IndexUnreadable } from './index-error.ts';
/// ```
mod index_error;
/// What:
///     Asking which committed functions stand elsewhere in the index or the same batch.
/// Why:
///     A commit looks up only the functions it brings by sorted checksum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as indexFind from './index-find.ts';
/// ```
mod index_find;
/// What:
///     The fixed byte layout and checksums of an index.
/// Why:
///     Writers and readers share one definition of every field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as indexFormat from './index-format.ts';
/// ```
mod index_format;
/// What:
///     Opening an index and reading one place or path record.
/// Why:
///     Asking reads only the records it needs and checks each one it trusts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as indexOpen from './index-open.ts';
/// ```
mod index_open;
/// What:
///     The reader trait the caller implements to hand in index bytes at a place.
/// Why:
///     The crate opens no file itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { IndexBytes } from './index-reader.ts';
/// ```
mod index_reader;

/// What:
///     One file and the functions found in it for index building.
/// Why:
///     A file handed in replaces everything the index knew of its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { IndexedFile } from './index-build.ts';
/// ```
pub use index_build::IndexedFile;
/// What:
///     Builds canonical index bytes from nothing for the given files and commit.
/// Why:
///     A caller with no old index writes the returned bytes to disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildIndex } from './index-build.ts';
/// ```
pub use index_build::build_index;
/// What:
///     The error value for bytes that are no index this crate can read.
/// Why:
///     Callers need one fixed answer to rebuild on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IndexUnreadable } from './index-error.ts';
/// ```
pub use index_error::IndexUnreadable;
/// What:
///     The fixed message an unreadable index formats.
/// Why:
///     Callers and tests can name the same sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UNREADABLE_INDEX_MESSAGE } from './index-error.ts';
/// ```
pub use index_error::UNREADABLE_INDEX_MESSAGE;
/// What:
///     One incoming function that stands elsewhere with all its other places.
/// Why:
///     The caller reports the incoming function beside every other place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FunctionCopy } from './index-find.ts';
/// ```
pub use index_find::FunctionCopy;
/// What:
///     One other place where an incoming function's body stands.
/// Why:
///     The caller names its path,
///     first line and checksum in a commit message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FunctionPlace } from './index-find.ts';
/// ```
pub use index_find::FunctionPlace;
/// What:
///     The open index type over a caller's reader.
/// Why:
///     Callers keep an open index and ask it about a commit's functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Index } from './index-open.ts';
/// ```
pub use index_open::Index;
/// What:
///     Opens an index from a caller's byte reader.
/// Why:
///     The caller hands in bytes at a place and the crate reads no file itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openIndex } from './index-open.ts';
/// ```
pub use index_open::open_index;
/// What:
///     The trait a caller implements to read index bytes at an offset.
/// Why:
///     The crate opens no file itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { IndexBytes } from './index-reader.ts';
/// ```
pub use index_reader::IndexBytes;
