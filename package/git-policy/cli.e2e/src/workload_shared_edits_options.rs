//! What:
//!  Repository options and scenario names for the shared-file workloads.
//! Why:
//!  Both TypeScript scenario definition files seed one shared text file with the same text shape,
//!  while each draws its own scenario-specific suffix range.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { repositoryOptions } from './scenario-helper-fixture.ts';
//! import { joinLines } from './content-fixture.ts';
//! ```

/// Import the repository option records and the default-building helper.
/// What:
///     `RepositoryOptions` is the scenario setup record,
///     `RepositoryOverrides` carries optional overrides,
///     `SeedFile` holds one path and exact bytes,
///     and `repository_options` fills the defaults.
/// Why:
///     Both scenario repositories return the same default main-worktree,
///     no-hook,
///     unsigned option record with one seeded shared file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repositoryOptions } from './scenario-helper-fixture.ts';
/// import type { RepositoryOptions } from './repository-fixture.ts';
/// ```
use crate::concurrent_repository_model::{
    RepositoryOptions,
    SeedFile,
};
/// What:
/// `RepositoryOverrides` carries only the non-default repository options,
/// and `repository_options` (imported as `options_with_defaults`) fills every other field.
/// Why:
/// the two scenario option builders share one override record and one defaults builder.
use crate::scenario_worker_plans_repository_options::{
    RepositoryOverrides,
    repository_options as options_with_defaults,
};
/// Import the canonical line joiner used by the TypeScript `joinLines` helper.
/// What:
///     `join_lines` joins lines with LF and adds one final LF,
///     treating an empty list as the literal line `empty`.
/// Why:
///     The scenario seed file bytes come from the same canonical join as the TypeScript helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { joinLines } from './content-fixture.ts';
/// ```
use crate::trace_replay_content::join_lines;
/// Import the shared-file hunk constants.
/// What:
///     `SHARED_LINES`,
/// `LINE_SUFFIX_MAX` and `SHARED_PATH` describe the shared file of the hunk scenario pair.
/// Why:
///     The repository options must draw the exact same line count and suffix range as TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SHARED_LINES, LINE_SUFFIX_MAX, SHARED_PATH } from './shared-file-hunk-fixture.ts';
/// ```
use crate::scenario_file_hunks::{
    LINE_SUFFIX_MAX as HUNK_LINE_SUFFIX_MAX,
    SHARED_LINES as HUNK_SHARED_LINES,
    SHARED_PATH as HUNK_SHARED_PATH,
};
/// Import the adjacent-edit scenario constants.
/// What:
///     `SHARED_LINES`,
/// `LINE_SUFFIX_MAX` and `SHARED_PATH` describe the shared file of the adjacent-edit scenario.
/// Why:
///     The adjacent scenario uses its own exported constants and label names in the same shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SHARED_LINES, LINE_SUFFIX_MAX, SHARED_PATH } from './subsumption-adjacent-edits-fixture.ts';
/// ```
use crate::scenario_neighbor_edits_adjacent_edits::{
    LINE_SUFFIX_MAX as ADJACENT_LINE_SUFFIX_MAX,
    SHARED_LINES as ADJACENT_SHARED_LINES,
    SHARED_PATH as ADJACENT_SHARED_PATH,
};
/// Import the seeded random source and its error type.
/// What:
///     `SeededRandom` draws deterministic integers,
///     and `SeededRandomError` carries the captured JavaScript-style message.
/// Why:
///     Seed line suffixes are drawn from the repository fork of the scenario's seeded source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random-fixture.ts';
/// ```
use crate::seeded_random::{
    SeededRandom,
    SeededRandomError,
};

/// What:
///  Scenario name of the far-apart shared-file hunk pair.
/// Why:
///  `repository_options` and `run` recognize this exact catalog name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'shared-file-non-overlapping-hunks'
/// ```
pub const NON_OVERLAPPING_HUNKS_SCENARIO: &str = "shared-file-non-overlapping-hunks";

/// What:
///  Scenario name of the overlapping shared-file hunk pair.
/// Why:
///  `repository_options` and `run` recognize this exact catalog name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'shared-file-overlapping-hunks'
/// ```
pub const OVERLAPPING_HUNKS_SCENARIO: &str = "shared-file-overlapping-hunks";

/// What:
///  Scenario name of the adjacent-edit subsumption scenario.
/// Why:
///  `repository_options` and `run` recognize this exact catalog name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'shared-file-adjacent-edits'
/// ```
pub const ADJACENT_EDITS_SCENARIO: &str = "shared-file-adjacent-edits";

/// What:
///  The three shared-file workloads this module implements.
/// Why:
///  A closed enum keeps name dispatch explicit instead of repeating string comparisons in two entry points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SharedEditsWorkload = 'non-overlapping' | 'overlapping' | 'adjacent';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SharedEditsWorkload {
    /// Two independent far-apart hunks in one file.
    NonOverlappingHunks,
    /// Two independent overlapping hunks in one file.
    OverlappingHunks,
    /// Two adjacent edits in one file.
    AdjacentEdits,
}

/// What:
///  Resolve a catalog name to one shared-file workload.
/// Why:
///  Unknown names must be rejected instead of silently returning a default repository or result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workloadOf(name: string): SharedEditsWorkload | undefined
/// ```
pub(crate) fn workload_of(name: &str) -> Option<SharedEditsWorkload> {
    // What: Match the three assigned TypeScript scenario names exactly.
    // Why: The catalog name is the stable public selector shared with reports.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (name === 'shared-file-non-overlapping-hunks') return ...
    // ```
    return match name {
        NON_OVERLAPPING_HUNKS_SCENARIO => Some(SharedEditsWorkload::NonOverlappingHunks),
        OVERLAPPING_HUNKS_SCENARIO => Some(SharedEditsWorkload::OverlappingHunks),
        ADJACENT_EDITS_SCENARIO => Some(SharedEditsWorkload::AdjacentEdits),
        _ => None,
    };
}

/// What:
///  Build the rejection text for an unknown shared-file scenario name.
/// Why:
///  Both repository options and workload dispatch report the same clear diagnostic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `unknown shared-file scenario: ${name}`
/// ```
pub(crate) fn unknown_scenario_message(name: &str) -> String {
    // What: Spell the unknown input name in the diagnostic sentence.
    // Why: The caller needs to see which selector was refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `unknown shared-file scenario: ${name}`;
    // ```
    return format!("unknown shared-file scenario: {name}");
}

/// What:
///  Build the seeded shared-file text bytes with the given line and suffix bounds.
/// Why:
///  The TypeScript `sharedRepository` generates one line per index with a seeded suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// joinLines(Array.from({ length: lines }, (_, i) => `shared base line ${String(i)} ${String(random.integer({ min: 0, max: max }))}`))
/// ```
fn shared_base_bytes(
    random: &mut SeededRandom,
    lines: usize,
    suffix_max: i64,
) -> Result<Vec<u8>, String> {
    // What: Reserve one generated line per shared-file line.
    // Why: The seed file always has the exported line count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: string[] = [];
    // ```
    let mut generated: Vec<String> = Vec::with_capacity(lines);
    // What: Draw one suffix per line in index order.
    // Why: The seeded source's draw order determines the captured seed bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < lines; index++) { ... }
    // ```
    for index in 0..lines {
        // What: Draw the suffix inclusively from zero through the exported maximum.
        // Why: This is the exact integer range the TypeScript scenario passes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const suffix = random.integer({ min: 0, max });
        // ```
        let suffix_result: Result<i64, SeededRandomError> =
            random.integer(0.0, suffix_max as f64);
        // What: Convert a seeded draw failure into the public `String` error channel.
        // Why: The workload API returns `Result<_, String>` like the rest of the Rust sidecar.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // throws SeededRandomError
        // ```
        let suffix: i64 = match suffix_result {
            Ok(value) => value,
            Err(error) => return Err(error.message().to_owned()),
        };
        // What: Format the line with the decimal index and suffix.
        // Why: TypeScript template strings use the same `String(index)` spelling for these integers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // generated.push(`shared base line ${index} ${suffix}`);
        // ```
        generated.push(format!("shared base line {index} {suffix}"));
    }
    // What: Join the generated lines into canonical text bytes.
    // Why: The repository setup writes these exact bytes into the seed commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return joinLines(generated);
    // ```
    return Ok(join_lines(generated.as_slice()));
}

/// What:
///  Build the repository options for one assigned shared-file scenario.
/// Why:
///  The scenario's repository fork must produce exactly the TypeScript option record and seed bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return repositoryOptions({ seedFiles: [{ path: SHARED_PATH, bytes: ... }] });
/// ```
pub fn options_for(
    name: &str,
    random: &mut SeededRandom,
) -> Result<RepositoryOptions, String> {
    // What: Resolve the scenario name to a known workload.
    // Why: Unknown names are refused before drawing anything from the seeded source.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workload = workloadOf(name);
    // ```
    let workload: SharedEditsWorkload = match workload_of(name) {
        Some(found) => found,
        None => return Err(unknown_scenario_message(name)),
    };
    // What: Select the module-owned path and suffix bounds for the workload.
    // Why: Both TypeScript definitions export their own constants even though the values currently match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { path, lines, suffixMax } = workload === 'adjacent' ? adjacent : hunk;
    // ```
    let (path, lines, suffix_max): (&str, usize, i64) = match workload {
        SharedEditsWorkload::NonOverlappingHunks
        | SharedEditsWorkload::OverlappingHunks => (
            HUNK_SHARED_PATH,
            HUNK_SHARED_LINES,
            HUNK_LINE_SUFFIX_MAX as i64,
        ),
        SharedEditsWorkload::AdjacentEdits => (
            ADJACENT_SHARED_PATH,
            ADJACENT_SHARED_LINES,
            ADJACENT_LINE_SUFFIX_MAX,
        ),
    };
    // What: Generate the exact seeded bytes for the shared path.
    // Why: Repository creation commits this file before the workload edits it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = sharedBaseBytes(random, lines, suffixMax);
    // ```
    let bytes: Vec<u8> = shared_base_bytes(random, lines, suffix_max)?;
    // What: Wrap the one seed file into the option overrides.
    // Why: `repositoryOptions` supplies all defaults and keeps the required seed file list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return repositoryOptions({ seedFiles: [{ path, bytes }] });
    // ```
    let overrides: RepositoryOverrides = RepositoryOverrides {
        worktree: None,
        hooks: None,
        hook_events: None,
        hook_mode: None,
        signing: None,
        editor_trailer: None,
        after_commit_records: None,
        seed_files: vec![SeedFile {
            path: path.to_owned(),
            bytes,
        }],
    };
    // What: Return the complete default-plus-override options record.
    // Why: The scenario runner passes this record into repository creation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return options;
    // ```
    return Ok(options_with_defaults(overrides));
}
