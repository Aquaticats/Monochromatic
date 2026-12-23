//! What:
//!  The whole planted-control workflow over one fresh disposable repository copy.
//!  It proves baseline controls pass,
//!  plants every defect in table order,
//!  writes results.json and every planted log,
//!  and refuses unplanted or unnoticed defects.
//! Why:
//!  The TypeScript top level performs those steps over a disposable copy and evidence folder,
//!  and its typed result lets a caller bind the same behavior without running a real campaign.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const baseline = await controls({ root });
//! // for await (const result of observations({ root, evidence })) results.push(result);
//! // await writeFile(join(evidence, 'results.json'), JSON.stringify({ baselinePassed, results }, null, 2) + '\n');
//! ```

/// What:
///  `Serialize` writes the saved results document with the captured top-level key names.
///  Its sibling `Deserialize` is not needed because tests read `serde_json::Value`.
/// Why:
///  The artifact records `baselinePassed` and the ordered observation list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify({ baselinePassed: baseline.passed, results }, null, 2)
/// ```
use serde::Serialize;
/// What:
///  `Path` and `PathBuf` are borrowed and owned filesystem paths.
/// Why:
///  The workflow accepts a copy root and evidence folder and returns the retained evidence path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `FuzzSourceFileFinder` caches crate file walks shared by every plant in one copy.
/// Why:
///  The TypeScript finder caches files by root and crate across the whole plant loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // sourceFileOfModule({ root, crate, module })
/// ```
use crate::fuzz_options_source_file::FuzzSourceFileFinder;
/// What:
///  `path_text` renders evidence paths with forward slashes in console lines.
/// Why:
///  The captured stdout names the evidence folder in that spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// evidence.toString();
/// ```
use crate::fuzz_options_paths::path_text;
/// What:
///  `plants` returns the complete defect table in captured order.
/// Why:
///  Evidence log indices and the unnoticed name list follow this order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { plants } from './planted-table.ts';
/// ```
use crate::fuzz_controls_plant_table::plants;
/// What:
///  `ControlsOutcome` is the baseline run outcome the workflow checks.
/// Why:
///  A baseline must exit zero and pass at least one control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ControlsOutcome } from './fuzz_controls_outcome.rs';
/// ```
use crate::fuzz_controls_outcome::ControlsOutcome;
/// What:
///  `copy_planted_inputs` copies wrapper entries and cli.fuzz inputs into the fresh copy.
/// Why:
///  The workflow starts only after the disposable copy has every input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copySnapshotEntries, wrapperSnapshotEntries } from './native-wrapper-snapshot.ts';
/// ```
use crate::fuzz_controls_planted_inputs::{
    copy_planted_inputs,
    evidence_root,
    scratch_base,
};
/// What:
///  `PlantedControlsError`,
///  `PlantObservation`,
///  `RunsGeneratorControls`,
///  `observation_line` and `run_plant_in_copy` are the per-plant workflow pieces.
/// Why:
///  The workflow combines the runner seam with the observation and evidence logic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runsGeneratorControls, observationLine, runPlant, type PlantObservation } from './fuzz_controls_planted_run.rs';
/// ```
use crate::fuzz_controls_planted_run::{
    PlantObservation,
    PlantedControlsError,
    RunsGeneratorControls,
    observation_line,
    run_plant_in_copy,
};

/// What:
///  `ResultsDocument` is the saved results artifact record.
///  `baseline_passed` uses serde's rename to the captured key `baselinePassed`.
/// Why:
///  The artifact is a durable oracle compared with the TypeScript results.json.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ResultsDocument = { readonly baselinePassed: number; readonly results: readonly PlantObservation[] };
/// ```
#[derive(Serialize)]
struct ResultsDocument {
    /// Number of passing controls the unplanted baseline reported.
    #[serde(rename = "baselinePassed")]
    baseline_passed: usize,
    /// Every plant's observation in table order.
    results: Vec<PlantObservation>,
}

/// What:
///  `PlantedControlsReport` is what a successful workflow run observed and wrote.
///  Its sibling `PlantedControlsFailure` carries the typed error and console lines printed before it.
/// Why:
///  A binding prints `lines` and keeps `evidence` and the observation records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedControlsReport = {
///   readonly baselinePassed: number;
///   readonly results: readonly PlantObservation[];
///   readonly evidence: string;
///   readonly lines: readonly string[];
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlantedControlsReport {
    /// Passing control count from the unplanted baseline run.
    pub baseline_passed: usize,
    /// Observed plant runs in table order.
    pub observations: Vec<PlantObservation>,
    /// Retained evidence folder holding baseline/planted logs and results.json.
    pub evidence: PathBuf,
    /// Console lines the TypeScript script prints in order.
    pub lines: Vec<String>,
}

/// What:
///  `PlantedControlsFailure` is a typed workflow refusal and the console lines printed before it.
/// Why:
///  A binding can print every prior line and report the error name and message as TypeScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedControlsFailure = { readonly error: PlantedControlsError; readonly lines: readonly string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlantedControlsFailure {
    /// The typed refusal that ended the workflow.
    pub error: PlantedControlsError,
    /// Console lines already printed before the refusal.
    pub lines: Vec<String>,
}

/// What:
///  `run_planted_controls_in_copy` proves baseline controls pass,
///  runs every plant in order,
///  writes results.json and returns the typed report or failure.
///  Every file write stays below the given root and evidence folder.
/// Why:
///  This is the typed body of the TypeScript top-level loop over one fresh disposable copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runPlantedControlsInCopy({ root, evidence, controls }) {
///   const baseline = await controls({ root });
///   if (baseline.status !== 0 || baseline.passed === 0) { await writeFile(join(evidence, 'baseline.log'), baseline.output); throw ...; }
///   const results = [];
///   for (const [index, plant] of plants.entries()) results.push(await runPlant({ root, evidence, plant, index }));
///   await writeFile(join(evidence, 'results.json'), `${JSON.stringify({ baselinePassed: baseline.passed, results }, null, 2)}\n`);
///   const unnoticed = results.filter((result) => !result.noticed);
///   if (unnoticed.length > 0) throw ...;
///   return { baselinePassed: baseline.passed, results, evidence };
/// }
/// ```
pub fn run_planted_controls_in_copy<C: RunsGeneratorControls + ?Sized>(
    root: &Path,
    evidence: &Path,
    controls: &C,
) -> Result<PlantedControlsReport, PlantedControlsFailure> {
    // What: `lines` collects console lines in the order the TypeScript prints them.
    // Why:  Failure paths return the lines printed before the refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: string[] = [];
    // ```
    let mut lines: Vec<String> = Vec::<String>::new();
    // What: Run controls on the unplanted disposable copy.
    // Why:  A plant failure means nothing unless the unplanted controls pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const baseline = await controls({ root });
    // ```
    let baseline: ControlsOutcome = match controls.run_controls(root) {
        Ok(outcome) => outcome,
        Err(error) => {
            return Err(PlantedControlsFailure {
                error: PlantedControlsError::Controls {
                    error,
                },
                lines,
            });
        }
    };
    if baseline.status != Some(0) || baseline.passed == 0 {
        // What: Keep the baseline output in baseline.log before refusing.
        // Why:
        //  The TypeScript error sentence tells the reader to inspect that evidence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await writeFile(join(evidence, 'baseline.log'), baseline.output);
        // ```
        let baseline_log: PathBuf = evidence.join("baseline.log");
        if let Err(error) =
            std::fs::write(baseline_log.as_path(), baseline.output.as_bytes())
        {
            return Err(PlantedControlsFailure {
                error: PlantedControlsError::Io {
                    operation: "write",
                    path: baseline_log,
                    message: error.to_string(),
                },
                lines,
            });
        }
        // What: Return the unplanted refusal naming the evidence folder.
        // Why:  No plant runs when the baseline is not green.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(`Unplanted generator controls did not pass; inspect ${evidence}.`);
        // ```
        return Err(PlantedControlsFailure {
            error: PlantedControlsError::Unplanted {
                evidence: evidence.to_path_buf(),
            },
            lines,
        });
    }
    // What: Record the baseline pass line.
    // Why:  The TypeScript script prints this count before planting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`Unplanted controls: ${baseline.passed} passed`);
    // ```
    lines.push(format!(
        "Unplanted controls: {} passed",
        baseline.passed
    ));
    // What: Create one finder shared by every plant in this copy.
    // Why:  It caches each crate's source list like the TypeScript finder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // sourceFileOfModule keeps its module-level cache.
    // ```
    let mut finder: FuzzSourceFileFinder = FuzzSourceFileFinder::new();
    // What: `observations` collects one typed result per plant in table order.
    // Why:  Results.json and the unnoticed check both read this list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const results: PlantObservation[] = [];
    // ```
    let mut observations: Vec<PlantObservation> = Vec::<PlantObservation>::new();
    // What: `table` is the complete defect list in captured order.
    // Why:  Its index names each evidence log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = plants;
    // ```
    let table: Vec<crate::fuzz_controls_plant::Plant> = plants();
    for (index, plant) in table.iter().enumerate() {
        // What: Run one plant and keep its observation.
        // Why:  A refusal stops the loop with the lines printed so far.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = await runPlant({ root, evidence, plant, index });
        // ```
        match run_plant_in_copy(
            root,
            evidence,
            plant,
            index,
            &mut finder,
            controls,
        ) {
            Ok(observation) => {
                // What: Print the plant's observation line in order.
                // Why:  The capture stdout has one line for every completed plant.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.log(observationLine(result));
                // ```
                lines.push(observation_line(&observation));
                // What: Keep the observation for results.json.
                // Why:  The artifact lists every plant's status and notice verdict.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // results.push(result);
                // ```
                observations.push(observation);
            }
            Err(error) => {
                return Err(PlantedControlsFailure {
                    error,
                    lines,
                });
            }
        }
    }
    // What: Build the results document with the captured key order.
    // Why:  The evidence artifact must match the TypeScript bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const document = { baselinePassed: baseline.passed, results };
    // ```
    let document: ResultsDocument = ResultsDocument {
        baseline_passed: baseline.passed,
        results: observations.clone(),
    };
    // What: `results_path` is the results artifact under the evidence folder.
    // Why:  The TypeScript writes this one file after all plants finish.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resultsPath = join(evidence, 'results.json');
    // ```
    let results_path: PathBuf = evidence.join("results.json");
    // What: Serialize the document with two-space pretty printing.
    // Why:  JSON.stringify's third argument was two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = JSON.stringify(document, null, 2) + '\n';
    // ```
    let mut results_text: String =
        match serde_json::to_string_pretty(&document) {
            Ok(text) => text,
            Err(error) => {
                return Err(PlantedControlsFailure {
                    error: PlantedControlsError::Io {
                        operation: "serialize results",
                        path: results_path,
                        message: error.to_string(),
                    },
                    lines,
                });
            }
        };
    results_text.push('\n');
    // What: Write the results artifact into the evidence folder.
    // Why:  The file is the durable record of every plant observation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(resultsPath, text);
    // ```
    if let Err(error) =
        std::fs::write(results_path.as_path(), results_text.as_bytes())
    {
        return Err(PlantedControlsFailure {
            error: PlantedControlsError::Io {
                operation: "write",
                path: results_path,
                message: error.to_string(),
            },
            lines,
        });
    }
    // What: Print the evidence folder line.
    // Why:  The TypeScript script names the retained evidence after writing results.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`Planted-control evidence: ${evidence}`);
    // ```
    lines.push(format!(
        "Planted-control evidence: {}",
        path_text(evidence)
    ));
    // What: Collect every plant whose run did not notice the defect.
    // Why:  The workflow refuses when any plant went unnoticed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unnoticed = results.filter((result) => !result.noticed);
    // ```
    let mut unnoticed_names: Vec<String> = Vec::<String>::new();
    for observation in &observations {
        if !observation.noticed {
            // What: Keep each unnoticed plant's name in table order.
            // Why:  The refusal joins these names with a semicolon and space.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // names.push(observation.name);
            // ```
            unnoticed_names.push(observation.name.clone());
        }
    }
    if !unnoticed_names.is_empty() {
        // What: Return the unnoticed refusal after the artifact and evidence line.
        // Why:  The TypeScript writes results.json before throwing this error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(`Planted defects were not noticed: ${unnoticed.map((r) => r.name).join('; ')}.`);
        // ```
        return Err(PlantedControlsFailure {
            error: PlantedControlsError::Unnoticed {
                names: unnoticed_names,
            },
            lines,
        });
    }
    // What: Return the successful typed report.
    // Why:  The caller can print its lines and read its observations and evidence path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { baselinePassed: baseline.passed, results, evidence };
    // ```
    return Ok(PlantedControlsReport {
        baseline_passed: baseline.passed,
        observations,
        evidence: evidence.to_path_buf(),
        lines,
    });
}

/// What:
///  `run_planted_controls` creates the disposable copy root and retained evidence folder,
///  copies the repository inputs and runs the planted workflow.
///  The copy root is removed when this returns;
///  the evidence folder stays under `working_directory/target/verification`.
/// Why:
///  This matches the TypeScript top level's mkdtempDisposable root and retained mkdtemp evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = await mkdtempDisposable(join(scratchBase, 'cli-git-fuzz-planted-'));
/// const evidence = await mkdtemp(join(evidenceRoot, 'planted-'));
/// await copySnapshotEntries({ context: root.path, entries: [...] });
/// const baseline = await controls({ root: root.path });
/// ...
/// ```
pub fn run_planted_controls<C: RunsGeneratorControls + ?Sized>(
    repository: &Path,
    working_directory: &Path,
    controls: &C,
) -> Result<PlantedControlsReport, PlantedControlsFailure> {
    // What: `scratch` is the gitignored scratch parent under the repository's cli.fuzz package.
    // Why:  The disposable copy lands on the checkout's filesystem, never `/tmp`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = join(import.meta.dirname, '..', 'node_modules', '.monochromatic', 'git-policy-fuzz');
    // await mkdir(scratch, { recursive: true });
    // ```
    let scratch: PathBuf = scratch_base(repository);
    if let Err(error) = std::fs::create_dir_all(scratch.as_path()) {
        return Err(PlantedControlsFailure {
            error: PlantedControlsError::Io {
                operation: "create folder",
                path: scratch,
                message: error.to_string(),
            },
            lines: Vec::<String>::new(),
        });
    }
    // What: `evidence_parent` is `target/verification` under the working directory.
    // Why:  The retained evidence folder is created inside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const evidenceRoot = join(process.cwd(), 'target', 'verification');
    // await mkdir(evidenceRoot, { recursive: true });
    // ```
    let evidence_parent: PathBuf = evidence_root(working_directory);
    if let Err(error) = std::fs::create_dir_all(evidence_parent.as_path()) {
        return Err(PlantedControlsFailure {
            error: PlantedControlsError::Io {
                operation: "create folder",
                path: evidence_parent,
                message: error.to_string(),
            },
            lines: Vec::<String>::new(),
        });
    }
    // What: Create the disposable root with the captured prefix.
    // Why:  Dropping this guard removes the copy when the workflow returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = await mkdtempDisposable(join(scratch, 'cli-git-fuzz-planted-'));
    // ```
    let root = match tempfile::Builder::new()
        .prefix("cli-git-fuzz-planted-")
        .tempdir_in(scratch.as_path())
    {
        Ok(folder) => folder,
        Err(error) => {
            return Err(PlantedControlsFailure {
                error: PlantedControlsError::Io {
                    operation: "create folder",
                    path: scratch,
                    message: error.to_string(),
                },
                lines: Vec::<String>::new(),
            });
        }
    };
    // What: Create the retained evidence folder with the captured prefix.
    // Why:  `keep` prevents its removal when the workflow returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const evidence = await mkdtemp(join(evidenceRoot, 'planted-'));
    // ```
    let evidence: PathBuf = match tempfile::Builder::new()
        .prefix("planted-")
        .tempdir_in(evidence_parent.as_path())
    {
        Ok(folder) => folder.keep(),
        Err(error) => {
            return Err(PlantedControlsFailure {
                error: PlantedControlsError::Io {
                    operation: "create folder",
                    path: evidence_parent,
                    message: error.to_string(),
                },
                lines: Vec::<String>::new(),
            });
        }
    };
    // What: Copy every wrapper snapshot entry and cli.fuzz input into the fresh root.
    // Why:  The baseline controls need a complete repository-shaped copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await copySnapshotEntries({ context: root.path, entries: [...] });
    // ```
    if let Err(error) = copy_planted_inputs(repository, root.path()) {
        return Err(PlantedControlsFailure {
            error: PlantedControlsError::Copy {
                error,
            },
            lines: Vec::<String>::new(),
        });
    }
    // What: Run the planted workflow inside the fresh copy and kept evidence folder.
    // Why:
    //  The root guard drops when this function returns, leaving only the evidence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await runPlantedControlsInCopy({ root: root.path, evidence, controls });
    // ```
    return run_planted_controls_in_copy(
        root.path(),
        evidence.as_path(),
        controls,
    );
}
