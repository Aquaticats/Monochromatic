//! Git wrapper mutation controls.
//!
//! Checks the shape and ownership of the mutation inputs. Campaigns remain on hold under issue 6359.
//! See the accepted comparison and removal protocol in
//! `doc/planning/git-policy-cli-typescript-to-rust.md`.

/// What:
///  The native wrapper's mutation option defaults over the shared parsers.
/// Why:
///  The Git wrapper owns its source prefix,
///  Rust suffix,
///  timeout bounds and baseline-skip variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { parseTimeout, parseScopes, baselineSkipArguments } from './native-mutation-options.ts';
/// ```
pub mod git_mutation_options;

/// What:
///  Pass-one test selection for a two-pass native mutation campaign.
/// Why:
///  It finds the modules and test targets that reach the mutated files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { passOneFor, slowTestTargets } from './native-pass-one.ts';
/// ```
pub mod git_mutation_pass_one;

/// What:
///  The gate image values the Git mutation runners name.
/// Why:
///  The environment reader belongs to another port group,
///  so callers hand the repository and tag in as one typed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { launcherImageArguments, nativeTestImageRepository } from './native-gate-image-tag.ts';
/// ```
pub mod git_mutation_gate_image_arguments;

/// What:
///  The campaign command request and the Git wrapper's command tail.
/// Why:
///  The shared command builder is a typed integration point while its Rust port is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // campaignCommand({ outputDirectory: containerReport, timeoutSeconds, buildTimeoutSeconds, additionalExclusions: [], tail });
/// ```
pub mod git_mutation_campaign_command;

/// What:
///  The campaign manifest record the native wrapper builds.
/// Why:
///  The manifest names the images,
///  command,
///  pass-one summary,
///  scopes and limits under the captured keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // manifest({ baseImage, toolSha256, container, command, baselineProof, pass });
/// ```
pub mod git_mutation_campaign_manifest;

/// What:
///  Launch preparation of the native wrapper's parallel mutation launcher.
/// Why:
///  It prepends the gate image options,
///  parses the shared launcher options and orders the launch steps through typed effects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const options = parseLauncherOptions({ argv: [...launcherImageArguments(process.env), ...process.argv.slice(2)], ... });
/// ```
pub mod git_mutation_parallel_launch;

/// What:
///  Launch preparation of the native wrapper's container mutation campaign.
/// Why:
///  It parses the wrapper's options,
///  builds the command request and tail,
///  resolves the evidence root and prepares pass one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const command = campaignCommand({ outputDirectory: containerReport, timeoutSeconds, buildTimeoutSeconds, additionalExclusions: [], tail });
/// ```
pub mod git_mutation_container_campaign;
