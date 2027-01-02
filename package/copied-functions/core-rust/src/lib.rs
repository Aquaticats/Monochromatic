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
