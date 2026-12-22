//! Git wrapper release checks,
//! test images and gate evidence.
//!
//! Uses the same process supervisor as the Git wrapper to run verification commands.
//! See the accepted comparison and removal protocol in
//! `doc/planning/git-policy-cli-typescript-to-rust.md`.

/// What:
///  Path resolution and path text helpers shared by the fuzz plan modules.
/// Why:
///  Executable discovery and symlink copying must spell paths as Node does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { resolve } from 'node:path';
/// ```
mod fuzz_options_paths;

/// What:
///  The ECMAScript string-to-number conversion for the per-target seconds option.
/// Why:
///  The TypeScript parser accepts hexadecimal,
///  exponent and whitespace spellings through `Number`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Number(text);
/// ```
mod fuzz_options_javascript_number;

/// What:
///  The registered fuzz target names and dictionaries in campaign order.
/// Why:
///  Option parsing filters this table without duplicating target names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const targets: readonly FuzzTarget[] = [ ... ];
/// ```
pub mod fuzz_options_targets;

/// What:
///  Recursive file,
///  directory and verbatim-symlink copying for the fuzz build context.
/// Why:
///  The input copy preserves relative links and file modes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { cp } from 'node:fs/promises';
/// ```
mod fuzz_options_copy_entry;

/// What:
///  PATH executable discovery and package input copying for the fuzz build context.
/// Why:
///  The frontend copies only package inputs and the PATH-selected tools.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { copyInputs, executable } from './fuzz-inputs.ts';
/// ```
pub mod fuzz_options_inputs;

/// What:
///  The wrapper crate and entry list every container snapshot copies.
/// Why:
///  Input copying and image snapshots share one crate source table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { wrapperSnapshotEntries } from './native-wrapper-snapshot.ts';
/// ```
pub mod fuzz_options_snapshot;

/// What:
///  Fuzz campaign option parsing with clap and typed rejections.
/// Why:
///  The frontend validates every option before any container starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { parseOptions } from './fuzz-options.ts';
/// ```
pub mod fuzz_options;

/// What:
///  Fuzz image names and container bound argument rendering.
/// Why:
///  Build and run phases share image selection and container limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { buildImage, runImage, limits, buildLimits } from './fuzz-images.ts';
/// ```
pub mod fuzz_options_images;

/// What:
///  Module file discovery by a module's own file name.
/// Why:
///  Planted controls find a source file without naming its folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { sourceFileOfModule } from './source-file-of-module.ts';
/// ```
pub mod fuzz_options_source_file;
