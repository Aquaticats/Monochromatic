//! What:
//!  Captured-fixture controls for the shared-file workload repository options and live report rows.
//! Why:
//!  The tests pin the exact per-scenario generator forks,
//!  seed bytes,
//!  option defaults and existing TypeScript suite verdicts for seeds zero,
//!  one and the largest unsigned seed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // workload_shared-edits/workload_shared_edits_cases.json controls
//! ```

/// Import the workload entry point and scenario names under test.
/// What:
///     `repository_options` is the public option builder and the constants name the three scenarios.
/// Why:
///     The fixture cases call the same option entry the suite runtime will call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repositoryOptions } from './scenario-helper-fixture.ts';
/// ```
use super::{
    workload_shared_edits_options::{
        ADJACENT_EDITS_SCENARIO,
        NON_OVERLAPPING_HUNKS_SCENARIO,
        OVERLAPPING_HUNKS_SCENARIO,
    },
    repository_options,
};
/// Import the reference document and existing report readers.
/// What:
///     `reference_document` parses the committed corpus and `seed_report` reads current-service rows.
/// Why:
///     Both oracles live in fixtures and are parsed through typed records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(...))
/// ```
use crate::workload_shared_edits_reference_fixtures::{
    reference_document,
    seed_report,
};
/// Import option conversion for exact record comparison.
/// What:
///     `options_from_reference` turns a captured option record into the production record.
/// Why:
///     Whole-record equality catches every changed field and seed byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(actual).toEqual(expected);
/// ```
use crate::workload_shared_edits_test_support::options_from_reference;
/// Import seeded random derivation and construction.
/// What:
///     `derive_seed_from_number` builds the scenario seed and `SeededRandom` holds its forks.
/// Why:
///     The suite derives a scenario seed from the run seed and `name@gitVersion`,
///     then forks `repository` and `workload`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const random = createSeededRandom(deriveSeed({ seed, label: `${name}@${gitVersion}` }));
/// ```
use crate::scenario_file_hunks::{
    FAR_HUNK,
    FIRST_HUNK,
    SHARED_PATH,
    overlapping_second_start,
    shared_hunk_content,
};
use crate::scenario_neighbor_edits_adjacent_edits::{
    FIRST_LINE_MAX,
    FIRST_LINE_MIN,
    PLACEMENTS,
    adjacent_edit_content,
};
use crate::seeded_random::{
    SeededRandom,
    derive_seed_from_number,
};
use crate::trace_replay_content::split_lines;
/// Import the captured seed numbers.
/// What:
///     `CAPTURE_SEEDS` lists the three suite seeds of the reference corpus.
/// Why:
///     The checks confirm every required seed and scenario row exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seeds = [0, 1, 4294967295];
/// ```
const CAPTURE_SEEDS: [u32; 3] = [0, 1, 4294967295];

/// What:
///  The three assigned scenario names in catalog order.
/// Why:
///  The metadata check confirms the corpus covers each assigned scenario under every seed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = ['shared-file-non-overlapping-hunks', 'shared-file-overlapping-hunks', 'shared-file-adjacent-edits'];
/// ```
const CAPTURE_SCENARIOS: [&str; 3] = [
    NON_OVERLAPPING_HUNKS_SCENARIO,
    OVERLAPPING_HUNKS_SCENARIO,
    ADJACENT_EDITS_SCENARIO,
];

/// What:
///  Check fixture metadata and the complete seed-by-scenario coverage.
/// Why:
///  An oracle missing a required seed or scenario would let the workload skip it silently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(fixture.source.revision).not.toBe('');
/// ```
#[test]
fn reference_metadata_and_rows_cover_every_required_seed_and_scenario() {
    // What: Parse the committed shared-file workload corpus.
    // Why: Every check in this module reads the same durable document.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const document = JSON.parse(readFileSync(...));
    // ```
    let document = reference_document();
    // What: Check the schema version and captured source metadata.
    // Why: The oracle must stay tied to its source commit and capture tools.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(document.schemaVersion).toBe(1);
    // expect(document.source.revision).toBe('63a2f3e1edf08e978d3cb8f015de90bc5863381d');
    // ```
    assert_eq!(document.schema_version, 1);
    assert_eq!(
        document.source.revision,
        "63a2f3e1edf08e978d3cb8f015de90bc5863381d"
    );
    assert!(!document.source.node.is_empty());
    assert_eq!(document.source.git, "2.56.1");
    assert!(
        document
            .source
            .files
            .contains(&String::from("package/git-policy/cli/e2e/scenario-shared-file-fixture.ts"))
    );
    assert!(
        document
            .source
            .files
            .contains(&String::from("package/git-policy/cli/e2e/scenario-subsumption-fixture.ts"))
    );
    // What: Check that the capture declares no normalized fields and keeps a note.
    // Why: The workload values are directly comparable with the Rust output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(document.normalization.normalizedFields).toEqual([]);
    // expect(document.normalization.note).not.toBe('');
    // ```
    assert!(document.normalization.normalized_fields.is_empty());
    assert!(!document.normalization.note.is_empty());
    // What: Check every required seed and scenario pair appears exactly once.
    // Why: Repository options and live comparisons depend on the complete corpus.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const seed of seeds) for (const name of names) expect(rows.some(...)).toBe(true);
    // ```
    for seed in CAPTURE_SEEDS {
        for name in CAPTURE_SCENARIOS {
            let matching: usize = document
                .rows
                .iter()
                .filter(|row| return row.seed == seed && row.scenario == name)
                .count();
            assert_eq!(matching, 1, "{seed}/{name} row count");
        }
    }
    // What: Check the row count equals the cartesian product of seeds and scenarios.
    // Why: An extra unexpected row would make the corpus ambiguous.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(rows.length).toBe(seeds.length * names.length);
    // ```
    assert_eq!(
        document.rows.len(),
        CAPTURE_SEEDS.len() * CAPTURE_SCENARIOS.len()
    );
}

/// What:
///  Check repository options and seed bytes for every captured row.
/// Why:
///  The suite runner passes `random.fork('repository')` to this entry and expects exact TypeScript bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(definition.repository(scenarioRandom.fork('repository'))).toEqual(row.repositoryOptions);
/// ```
#[test]
fn repository_options_match_typescript_for_every_captured_row() {
    // What: Parse the committed reference corpus.
    // Why: Each row carries the seed,
    //       scenario,
    //       fork seeds and exact expected options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const document = JSON.parse(readFileSync(...));
    // ```
    let document = reference_document();
    for row in &document.rows {
        // What: Derive the scenario seed with the exact `name@gitVersion` label.
        // Why: The fixture records the derived value so a changed label fails here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scenarioSeed = deriveSeed({ seed: row.seed, label: `${row.scenario}@${row.gitVersion}` });
        // ```
        let label: String = format!("{}@{}", row.scenario, row.git_version);
        let scenario_seed: u32 = derive_seed_from_number(f64::from(row.seed), label);
        assert_eq!(
            scenario_seed, row.scenario_seed,
            "{} seed {} scenario seed",
            row.scenario, row.seed
        );
        // What: Fork the repository and workload sources from the scenario source.
        // Why: The suite uses these same two labels and neither fork advances the other.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const random = createSeededRandom(scenarioSeed);
        // const repositoryRandom = random.fork('repository');
        // const workloadRandom = random.fork('workload');
        // ```
        let random: SeededRandom = SeededRandom::new(scenario_seed);
        let repository_random: SeededRandom = random.fork("repository");
        let workload_random: SeededRandom = random.fork("workload");
        assert_eq!(
            repository_random.seed(),
            f64::from(row.repository_seed),
            "{} seed {} repository seed",
            row.scenario,
            row.seed
        );
        assert_eq!(
            workload_random.seed(),
            f64::from(row.workload_seed),
            "{} seed {} workload seed",
            row.scenario,
            row.seed
        );
        // What: Call the workload's repository option builder with the repository fork.
        // Why: This is the exact call the future runtime dispatch will make.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = definition.repository(repositoryRandom);
        // ```
        let mut option_random: SeededRandom = repository_random;
        let actual = repository_options(row.scenario.as_str(), &mut option_random)
            .unwrap_or_else(|error| panic!("{} seed {}: {error}", row.scenario, row.seed));
        // What: Convert the captured options to the production shape and compare whole records.
        // Why: Whole-record equality covers defaults,
        //       optional fields and exact seed file bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(actual).toEqual(row.repositoryOptions);
        // ```
        let expected = options_from_reference(&row.repository_options);
        assert_eq!(
            actual, expected,
            "{} seed {} repository options",
            row.scenario, row.seed
        );
    }
}

/// What:
///  Check the seeded workload decisions and intended content for every captured row.
/// Why:
///  The workload fork must draw the same line,
///  placement and hunk starts and build the same prepared texts as TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const firstFrom = context.random.integer(FIRST_HUNK);
/// ```
#[test]
fn seeded_decisions_and_content_match_typescript_for_every_captured_row() {
    // What: Parse the reference corpus.
    // Why: Each row records its workload fork seed and expected decisions and content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const document = JSON.parse(readFileSync(...));
    // ```
    let document = reference_document();
    for row in &document.rows {
        // What: Find the captured shared seed file bytes and split them into lines.
        // Why: Both content builders prepare edits from these exact base lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const baseLines = splitLines(Buffer.from(row.repositoryOptions.seedFiles[0].bytes.data));
        // ```
        let seed_file = row
            .repository_options
            .seed_files
            .iter()
            .find(|file| return file.path == SHARED_PATH)
            .unwrap_or_else(|| panic!("{} seed {} shared seed file", row.scenario, row.seed));
        let base_lines = split_lines(seed_file.bytes.0.as_slice());
        // What: Recreate the workload fork from its captured seed.
        // Why: The draws below must match the recorded scenario decisions.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let random = createSeededRandom(row.workloadSeed);
        // ```
        let mut random: SeededRandom = SeededRandom::new(row.workload_seed);
        if row.scenario == NON_OVERLAPPING_HUNKS_SCENARIO {
            // What: Draw the first and far-apart second hunk starts in workload order.
            // Why: The non-overlapping scenario consumes both draws before running.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const firstFrom = random.integer(FIRST_HUNK);
            // const secondFrom = random.integer(FAR_HUNK);
            // ```
            let first_from: i64 = random
                .integer_i64(FIRST_HUNK.min as i64, FIRST_HUNK.max as i64)
                .expect("the first hunk draw succeeds");
            let second_from: i64 = random
                .integer_i64(FAR_HUNK.min as i64, FAR_HUNK.max as i64)
                .expect("the far hunk draw succeeds");
            assert_eq!(row.decisions.first_from, Some(first_from as usize));
            assert_eq!(row.decisions.second_from, Some(second_from as usize));
            let content = shared_hunk_content(
                base_lines.as_slice(),
                first_from as usize,
                second_from as usize,
            );
            assert_eq!(content.first, row.content.first);
            assert_eq!(content.second, row.content.second);
            assert_eq!(
                Some(content.combined),
                row.content.combined.clone(),
                "{} seed {} combined content",
                row.scenario,
                row.seed
            );
        } else if row.scenario == OVERLAPPING_HUNKS_SCENARIO {
            // What: Draw the first hunk start and derive the overlapping second start.
            // Why: The overlapping scenario draws once and uses the one-line offset.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const firstFrom = random.integer(FIRST_HUNK);
            // const secondFrom = overlappingSecondStart(firstFrom);
            // ```
            let first_from: i64 = random
                .integer_i64(FIRST_HUNK.min as i64, FIRST_HUNK.max as i64)
                .expect("the first hunk draw succeeds");
            let second_from: usize = overlapping_second_start(first_from as usize);
            assert_eq!(row.decisions.first_from, Some(first_from as usize));
            assert_eq!(row.decisions.second_from, Some(second_from));
            let content = shared_hunk_content(base_lines.as_slice(), first_from as usize, second_from);
            assert_eq!(content.first, row.content.first);
            assert_eq!(content.second, row.content.second);
            assert_eq!(
                Some(content.combined),
                row.content.combined.clone(),
                "{} seed {} combined content",
                row.scenario,
                row.seed
            );
        } else {
            // What: Draw the adjacent edited line and placement index in workload order.
            // Why: The adjacent scenario uses both draws to select its intended content.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const at = random.integer(FIRST_LINE);
            // const placement = PLACEMENTS[random.integer({ min: 0, max: PLACEMENTS.length - 1 })];
            // ```
            assert_eq!(row.scenario, ADJACENT_EDITS_SCENARIO);
            let at: i64 = random
                .integer_i64(FIRST_LINE_MIN, FIRST_LINE_MAX)
                .expect("the adjacent line draw succeeds");
            let placement_index: i64 = random
                .integer_i64(0, (PLACEMENTS.len() - 1) as i64)
                .expect("the placement draw succeeds");
            let placement = PLACEMENTS[placement_index as usize];
            assert_eq!(row.decisions.at, Some(at));
            assert_eq!(
                row.decisions.placement.as_deref(),
                Some(placement.as_str())
            );
            let content = adjacent_edit_content(base_lines.as_slice(), at, placement)
                .expect("the adjacent content builds");
            assert_eq!(content.first, row.content.first);
            assert_eq!(content.second, row.content.second);
            assert_eq!(row.content.combined, None);
        }
    }
}

/// What:
///  Check that an unknown scenario name is refused before advancing the seeded source.
/// Why:
///  A rejected name must not consume a random draw or return default options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => repositoryOptions('missing', random)).toThrow();
/// ```
#[test]
fn repository_options_reject_unknown_scenario_without_drawing() {
    // What: Build two identical seeded sources to compare state after rejection.
    // Why: A refused call must leave the source untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refused = createSeededRandom(123);
    // const fresh = createSeededRandom(123);
    // ```
    let mut refused: SeededRandom = SeededRandom::new(123);
    let mut fresh: SeededRandom = SeededRandom::new(123);
    // What: Ask for options under a name outside the three assigned scenarios.
    // Why: Unknown names must produce the explicit diagnostic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error = repositoryOptions('shared-file-missing', refused);
    // ```
    let error: String = match repository_options("shared-file-missing", &mut refused) {
        Ok(_unexpected) => panic!("an unknown scenario must be refused"),
        Err(message) => message,
    };
    assert_eq!(error, "unknown shared-file scenario: shared-file-missing");
    // What: Draw one float from both sources and compare them.
    // Why: Equal draws prove the rejection did not advance the generator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(refused.next()).toBe(fresh.next());
    // ```
    assert_eq!(refused.next_float(), fresh.next_float());
}

/// What:
///  Check the existing TypeScript current-service reports for every captured row.
/// Why:
///  Live comparisons must show the same scenario names,
///  verdicts,
///  exits and violations as the captured reference rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(reportRow.result).toBe('PASS');
/// ```
#[test]
fn current_service_reports_agree_with_captured_rows() {
    // What: Parse the committed shared-file reference corpus.
    // Why: Each seed map compares report rows with captured rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const document = JSON.parse(readFileSync(...));
    // ```
    let document = reference_document();
    for seed in CAPTURE_SEEDS {
        // What: Read the TypeScript suite report for this seed.
        // Why: The report is the durable live oracle for these scenarios.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const report = JSON.parse(await readFile(`seed-${seed}.json`, 'utf8'));
        // ```
        let report = seed_report(seed);
        assert_eq!(report.seed, seed, "report seed");
        // What: Inspect every captured reference row for this seed.
        // Why: Each row must find one matching passing report row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const row of document.rows.filter((row) => row.seed === seed)) { ... }
        // ```
        for row in document
            .rows
            .iter()
            .filter(|row| return row.seed == seed)
        {
            // What: Find the report row for this scenario and Git release.
            // Why: Report order is catalog order and names are unique.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const reportRow = report.rows.find((entry) => entry.scenario === row.scenario && entry.git === row.gitVersion);
            // ```
            let report_row = report
                .rows
                .iter()
                .find(|entry| return entry.scenario == row.scenario && entry.git == row.git_version)
                .unwrap_or_else(|| panic!("{} seed {seed} row missing", row.scenario));
            // What: Check the verdict and violations are the positive-control result.
            // Why: Every captured row is a passing scenario with no violations.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(reportRow.result).toBe('PASS'); expect(reportRow.violations).toEqual([]);
            // ```
            assert_eq!(
                report_row.result, "PASS",
                "{} seed {seed} result",
                row.scenario
            );
            assert!(
                report_row.violations.is_empty(),
                "{} seed {seed} violations",
                row.scenario
            );
            assert!(report_row.planted.is_none());
            assert!(report_row.reason.is_none());
            assert!(
                report_row
                    .workload
                    .as_deref()
                    .is_some_and(|digest| return !digest.is_empty()),
                "{} seed {seed} workload digest",
                row.scenario
            );
            // What: Spell the captured observed exits as report exit strings.
            // Why: The report keeps exit labels and codes in attempt order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const exits = row.observed.exits.map(({ label, exitCode }) => `${label}=${String(exitCode)}`);
            // ```
            let mut expected_exits: Vec<String> = Vec::with_capacity(row.observed.exits.len());
            for exit in &row.observed.exits {
                expected_exits.push(format!("{}={}", exit.label, exit.exit_code));
            }
            assert_eq!(
                report_row.exits, expected_exits,
                "{} seed {seed} exits",
                row.scenario
            );
        }
    }
}
