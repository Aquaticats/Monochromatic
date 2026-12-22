//! Shared Rust support for mutation testing.
//!
//! Keeps the shared mutation operations separate from the Git-specific controls.
//! See the accepted comparison and removal protocol in
//! `doc/planning/git-policy-cli-typescript-to-rust.md`.

/// What:
///  Linear character-set checks and replacements for option validation.
/// Why:
///  The validators need one-pass membership tests and hyphenation before any command runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { usesOnly, startsThenUses, hyphenateOutside, isPositiveWholeNumber }
///   from '@monochromatic-dev/shell-argument-core/ts/character-set.ts';
/// ```
pub mod mutation_arguments_character_sets;
/// What:
///  Defaults,
///  option flags,
///  limits and accepted character sets of the shared mutation arguments.
/// Why:
///  Parsers and messages read one named source for every fixed value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as constants from './constants.ts';
/// ```
pub mod mutation_arguments_constants;
/// What:
///  The operational error carrying the exact message of a rejected option.
/// Why:
///  Callers print the message without a stack trace and fixtures compare its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CargoMutantsToolingError } from './error.ts';
/// ```
pub mod mutation_arguments_error;
/// What:
///  JavaScript-compatible quoting and optional text rendering for error messages.
/// Why:
///  Captured messages interpolate `JSON.stringify` and `undefined` exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value); String(optionalValue);
/// ```
pub mod mutation_arguments_json_text;
/// What:
///  Pure POSIX lexical path join and resolve matching Node's `path.posix`.
/// Why:
///  Defaults and relative flag paths resolve against an injected working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, resolve } from 'node:path';
/// ```
pub mod mutation_arguments_paths;
/// What:
///  The typed one-or-two pass campaign value and its exact rejection.
/// Why:
///  Launcher options and campaign parsers share one accepted grammar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Passes = 1 | 2; // passesOf(value)
/// ```
pub mod mutation_arguments_passes;
/// What:
///  Fallible validators for labels,
///  image names,
///  numbers and environment entries.
/// Why:
///  Every option is checked before a unit starts and names its rejected value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { plainName, systemdValue, positiveWholeNumber, nonEmptyText, environmentEntry, imageRepositoryName, imageTagName } from './validate.ts';
/// ```
pub mod mutation_arguments_validate;
/// What:
///  Builders for unit names,
///  log paths and image tags of one campaign file.
/// Why:
///  Hostile file names are sanitized and checked against systemd and Podman limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stemOf, buildUnitName, buildLogBase, buildImageTag } from './names.ts';
/// ```
pub mod mutation_arguments_names;
/// What:
///  Command-line arguments forwarded to a scoped campaign task.
/// Why:
///  The forwarded flags and their order are pinned by the captured fixture corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildTaskArguments } from './task-arguments.ts';
/// ```
pub mod mutation_arguments_task_arguments;
/// What:
///  The exact launcher usage text appended to every option error.
/// Why:
///  The rejection messages include this text byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { launcherUsage } from './launcher-usage.ts';
/// ```
pub mod mutation_arguments_launcher_usage;
/// What:
///  Campaign option parsers for timeouts,
///  examine patterns,
///  file scopes,
///  passes and baseline skips.
/// Why:
///  Product scoped tasks and the launcher share these validation rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as campaignOptions from './campaign-options.ts';
/// ```
pub mod mutation_arguments_campaign_options;
/// What:
///  The validated launcher options record and its parser error classification.
/// Why:
///  Callers consume typed option fields without rereading command-line text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Environment, LauncherOptions } from './options.ts';
/// ```
pub mod mutation_arguments_launcher_options;
/// What:
///  The typed raw launcher command-line fields clap reads.
/// Why:
///  Option flags and positionals become typed fields before any value is validated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseArgs({ args: argv, allowPositionals: true, strict: true, options })
/// ```
pub mod mutation_arguments_launcher_flags;
/// What:
///  Flag-or-environment fallbacks and usage-suffixed option error text.
/// Why:
///  Launcher options keep Node's nullish coalescing and shared usage suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// flag ?? environment[variable]; `${message}\n\n${launcherUsage}`
/// ```
pub mod mutation_arguments_option_fallbacks;
/// What:
///  The fallible launcher command-line parser built on clap.
/// Why:
///  It applies defaults,
///  environment fallbacks and every validator without executing commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseLauncherOptions } from './options.ts';
/// ```
pub mod mutation_arguments_options;
