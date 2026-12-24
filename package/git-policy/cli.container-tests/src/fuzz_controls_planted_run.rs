//! What:
//!  One planted-defect run in a fresh disposable copy and its typed observation record.
//!  The runner reads the module file found by crate and file name,
//!  plants the defect,
//!  runs the generator controls,
//!  restores the file and writes the evidence log.
//! Why:
//!  The planted controls need one typed observation per plant with status,
//!  failing names and notice verdict,
//!  and all edits stay inside the disposable copy root.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // async function runPlant({ root, evidence, plant, index }): Promise<PlantObservation>;
//! ```

/// What:
///  `Serialize` writes the planted observation record in the captured field order.
///  Its sibling `Deserialize` is not needed because replay tests read `serde_json::Value`.
/// Why:
///  The results artifact is compared byte for byte with the TypeScript artifact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(observation)
/// ```
use serde::Serialize;
/// What:
///  `fmt` supplies `Display` and `Formatter` for the workflow's refusal sentences.
/// Why:
///  The planted workflow reports these errors with their TypeScript class names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
use std::fmt;
/// What:
///  `Path` and `PathBuf` are borrowed and owned filesystem paths.
/// Why:
///  The copy root and evidence folder are borrowed while a failure owns its path.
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
///  `Duration` is the controls run ceiling the supervised runner receives.
///  Its sibling `Instant` is a clock reading instead of a span.
/// Why:
///  The test and production runners both carry one deadline for each controls run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineMilliseconds = 60_000;
/// ```
use std::time::Duration;

/// What:
///  `ControlsOutcome` and `controls_noticed` are the parsed run outcome and its notice verdict.
/// Why:
///  The observation records both and tests compare them with the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noticed = (run.status !== 0) && (run.failed.length > 0);
/// ```
use crate::fuzz_controls_outcome::{
    ControlsOutcome,
    controls_noticed,
};
/// What:
///  `Plant`,
///  `PlantEdit`,
///  `apply_plant` and `PlantedEditError` are the defect record,
///  edit pair,
///  edit application and its refusal.
/// Why:
///  One plant's edits must match exactly once in the disposable file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planted } from './planted-controls.ts';
/// ```
use crate::fuzz_controls_plant::{
    Plant,
    PlantEdit,
    PlantedEditError,
    apply_plant,
};
/// What:
///  `GeneratorControlsError` and the two runner functions are the controls execution API.
/// Why:
///  The typed seam runs the production cargo word or an inert test stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { controls } from './running-the-generator-controls-in-a-copy.ts';
/// ```
use crate::fuzz_controls_runner::{
    GeneratorControlsError,
    run_generator_controls_with_program,
};
/// What:
///  `FuzzInputsError` is the typed snapshot copy refusal a top-level copy can return.
/// Why:
///  The planted workflow copies inputs before baseline controls run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FuzzInputsError } from './fuzz_options_inputs.rs';
/// ```
use crate::fuzz_options_inputs::FuzzInputsError;
/// What:
///  `path_text` spells a filesystem path with forward slashes.
/// Why:
///  Captured observation paths and evidence messages use that spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.toString();
/// ```
use crate::fuzz_options_paths::path_text;
/// What:
///  `FuzzSourceFileFinder` caches each crate's source list across plants in one copy root.
///  `SourceFileError` is its typed not-found,
///  duplicate and unreadable refusal.
/// Why:
///  The planted run finds a module file by its own name without rewalking folders for every plant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sourceFileOfModule } from './source-file-of-module.ts';
/// ```
use crate::fuzz_options_source_file::{
    FuzzSourceFileFinder,
    SourceFileError,
};

/// What:
///  `RunsGeneratorControls` is the seam that runs generator controls in one disposable root.
///  Its siblings are the supervised cargo runner and a test stand-in program struct.
/// Why:
///  The workflow tests the file editing and evidence logic without starting real cargo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ControlsRunner { controls(root: string): Promise<ControlsOutcome>; }
/// ```
pub trait RunsGeneratorControls {
    /// Run the generator controls in one disposable root and return their parsed outcome.
    fn run_controls(
        &self,
        root: &Path,
    ) -> Result<ControlsOutcome, GeneratorControlsError>;
}

/// What:
///  `SupervisedGeneratorControls` runs controls through the shared supervisor with one program word and deadline.
///  Its siblings are a recorded outcome stand-in and a test trait implementation.
/// Why:
///  Production passes `cargo` and tests pass an inert stand-in executable path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SupervisedControls = { program: string; deadlineMilliseconds: number };
/// ```
pub struct SupervisedGeneratorControls {
    /// The program word started for the controls run.
    program: String,
    /// How long the shared supervisor allows the run before stopping it.
    deadline: Duration,
}

/// What:
///  `impl SupervisedGeneratorControls` builds the production runner for the `cargo` program word.
/// Why:
///  production passes `cargo` and tests pass an inert stand-in executable path;
///  `new` makes the production one asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const controls = { program: 'cargo', deadlineMilliseconds: 1_800_000 };
/// ```
impl SupervisedGeneratorControls {
    /// What:
    ///  Build a runner for the production program word `cargo`.
    /// Why:
    ///  Production callers name only the deadline the shared supervisor needs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new SupervisedGeneratorControls('cargo', deadline);
    /// ```
    pub fn cargo(deadline: Duration) -> SupervisedGeneratorControls {
        // What: Wrap the default cargo runner with the given deadline.
        // Why:  Callers do not repeat the program word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return SupervisedGeneratorControls.program('cargo', deadline);
        // ```
        return SupervisedGeneratorControls::program(
            crate::fuzz_controls_runner::GENERATOR_CONTROLS_PROGRAM,
            deadline,
        );
    }

    /// What:
    ///  Build a runner for an injected program word or stand-in executable path.
    /// Why:
    ///  Tests run the recorded stand-in with the real shared supervisor.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new SupervisedGeneratorControls(programPath, deadline);
    /// ```
    pub fn program(
        program: &str,
        deadline: Duration,
    ) -> SupervisedGeneratorControls {
        // What: Own the program word and keep the ceiling.
        // Why:  The runner outlives the borrowed string.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { program, deadline };
        // ```
        return SupervisedGeneratorControls {
            program: String::from(program),
            deadline,
        };
    }
}

/// What:
///  `impl RunsGeneratorControls for SupervisedGeneratorControls` runs one controls command through the shared supervisor
///  with this runner's program word and deadline.
/// Why:
///  the planted run asks its injected runner for the controls outcome,
///  and this is the real one the entry point hands it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runGeneratorControls({ root, program, deadlineMilliseconds });
/// ```
impl RunsGeneratorControls for SupervisedGeneratorControls {
    /// Run one controls command with this runner's program word and deadline.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// controls({ root });
    /// ```
    fn run_controls(
        &self,
        root: &Path,
    ) -> Result<ControlsOutcome, GeneratorControlsError> {
        // What: Run the configured program word in the root.
        // Why:  The seam shares one command construction across production and tests.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return controls({ root });
        // ```
        return run_generator_controls_with_program(root, self.program.as_str(), self.deadline);
    }
}

/// What:
///  `PlantObservation` is what one planted run observed and recorded in results.json.
///  Its `edits` keep borrowed static table rows in the captured `{ from, to }` order,
///  and `file` is the copied module file's path text.
/// Why:
///  The evidence artifact and the console line both read this one typed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantObservation = {
///   readonly name: string;
///   readonly file: string;
///   readonly edits: readonly PlantEdit[];
///   readonly status?: number;
///   readonly failed: readonly string[];
///   readonly noticed: boolean;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct PlantObservation {
    /// Defect name from the plant table.
    pub name: String,
    /// The disposable module file path the plant edited.
    pub file: String,
    /// The edits applied to that file.
    pub edits: Vec<PlantEdit>,
    /// Exit status of the controls run,
    /// omitted from JSON when a signal ended it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i32>,
    /// Distinct failing test names the controls run reported.
    pub failed: Vec<String>,
    /// Whether the run failed and named at least one failing test.
    pub noticed: bool,
}

/// What:
///  `PlantedControlsError` is the typed failure of copying inputs or running one plant.
///  Its variants name the stage:
///  input copy,
///  source file lookup,
///  edit application,
///  controls execution,
///  file or evidence IO,
///  unplanted baseline and unnoticed defects.
/// Why:
///  The workflow exposes one typed error whose name and sentence match the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedControlsError =
///   | { kind: 'edit'; error: PlantedEditError }
///   | { kind: 'source'; error: SourceFileError }
///   | { kind: 'controls'; error: GeneratorControlsError }
///   | { kind: 'copy'; error: FuzzInputsError }
///   | { kind: 'io'; operation: string; path: string; message: string }
///   | { kind: 'unplanted'; evidence: string }
///   | { kind: 'unnoticed'; names: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PlantedControlsError {
    /// An edit did not match exactly once.
    Edit {
        /// The edit refusal naming plant,
        /// count and file.
        error: PlantedEditError,
    },
    /// A module file was absent,
    /// duplicated or under an unreadable source folder.
    Source {
        /// The module discovery refusal.
        error: SourceFileError,
    },
    /// The controls command refused to start or reached its deadline.
    Controls {
        /// The runner's typed failure.
        error: GeneratorControlsError,
    },
    /// Copying repository inputs into the disposable copy failed.
    Copy {
        /// The snapshot copy refusal.
        error: FuzzInputsError,
    },
    /// A filesystem read,
    /// write or folder creation failed.
    Io {
        /// Which filesystem operation failed.
        operation: &'static str,
        /// The affected path.
        path: PathBuf,
        /// The operating system error text.
        message: String,
    },
    /// Baseline controls did not pass or passed no control.
    Unplanted {
        /// The evidence folder named in the refusal.
        evidence: PathBuf,
    },
    /// One or more planted defects were not noticed.
    Unnoticed {
        /// The unnoticed plant names in table order.
        names: Vec<String>,
    },
}

/// What:
///  `impl PlantedControlsError` names and explains each planted-run refusal:
///  `name` gives the TypeScript class name and `message` the sentence without it.
/// Why:
///  the captured output prints both for a failed source read,
///  controls run,
///  copy,
///  file operation or unnoticed plant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.message;
/// ```
impl PlantedControlsError {
    /// What:
    ///  Return the TypeScript error class name for this failure.
    /// Why:
    ///  Planted controls throw `NativeVerificationError` for each named refusal,
    ///  while a bare filesystem failure is a plain `Error`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name; // 'NativeVerificationError' or 'Error'
    /// ```
    pub fn name(&self) -> &'static str {
        // What: Match the failure stages to their class names.
        // Why:  The planted capture compares name beside the sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (kind === 'io') return 'Error';
        // return 'NativeVerificationError';
        // ```
        match self {
            PlantedControlsError::Edit {
                ..
            }
            | PlantedControlsError::Source {
                ..
            }
            | PlantedControlsError::Controls {
                ..
            }
            | PlantedControlsError::Unplanted {
                ..
            }
            | PlantedControlsError::Unnoticed {
                ..
            } => {
                return "NativeVerificationError";
            }
            PlantedControlsError::Copy {
                error,
            } => {
                return error.name();
            }
            PlantedControlsError::Io {
                ..
            } => {
                return "Error";
            }
        }
    }
}

/// What:
///  `impl Display for PlantedControlsError` writes the exact refusal sentence for this failure.
/// Why:
///  the captured output compares the sentence word for word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for PlantedControlsError {
    /// What:
    ///  Write the exact refusal sentence for this failure.
    /// Why:
    ///  Captured rejection paths compare the message text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// override toString(): string { return this.message; }
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: Match each failure stage to its sentence.
        // Why:  Wrapped refusals keep their own exact sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (error.kind) { ... }
        // ```
        match self {
            PlantedControlsError::Edit {
                error,
            } => {
                return write!(formatter, "{error}");
            }
            PlantedControlsError::Source {
                error,
            } => {
                return write!(formatter, "{error}");
            }
            PlantedControlsError::Controls {
                error,
            } => {
                return write!(formatter, "{error}");
            }
            PlantedControlsError::Copy {
                error,
            } => {
                return write!(formatter, "{error}");
            }
            PlantedControlsError::Io {
                operation,
                path,
                message,
            } => {
                return write!(
                    formatter,
                    "{operation} {} failed: {message}",
                    path_text(path)
                );
            }
            PlantedControlsError::Unplanted {
                evidence,
            } => {
                return write!(
                    formatter,
                    "Unplanted generator controls did not pass; inspect {}.",
                    path_text(evidence)
                );
            }
            PlantedControlsError::Unnoticed {
                names,
            } => {
                return write!(
                    formatter,
                    "Planted defects were not noticed: {}.",
                    names.join("; ")
                );
            }
        }
    }
}

/// What:
///  `impl Error for PlantedControlsError` makes the planted-run refusal a standard Rust error so `?` accepts it.
/// Why:
///  `run_planted_controls` answers `Result<_, PlantedControlsError>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
impl std::error::Error for PlantedControlsError {}

/// What:
///  `observation_line` formats the console line one observation prints.
/// Why:
///  The captured stdout prints noticed tests after the colon and NOT noticed otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(`Planted defect "${plant.name}": ${noticed ? `noticed by ${run.failed.join(', ')}` : 'NOT noticed'}`);
/// ```
pub fn observation_line(observation: &PlantObservation) -> String {
    if observation.noticed {
        // What: List the distinct failing control names after the prefix.
        // Why:  The capture prints the same joined list the outcome carried.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `Planted defect "${name}": noticed by ${failed.join(', ')}`;
        // ```
        return format!(
            "Planted defect \"{}\": noticed by {}",
            observation.name,
            observation.failed.join(", ")
        );
    }
    // What: Print the not-noticed sentence when the run did not observe the defect.
    // Why:  The capture prints this exact phrase for unnoticed plants.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `Planted defect "${name}": NOT noticed`;
    // ```
    return format!("Planted defect \"{}\": NOT noticed", observation.name);
}

/// What:
///  `run_plant_in_copy` plants one defect in a fresh disposable copy,
///  runs the controls,
///  restores the file and writes the evidence log.
///  The source finder caches crate walks across plants in the same root.
/// Why:
///  The TypeScript `runPlant` performs these steps in this order and counts a defect noticed
///  only when the run failed and named a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runPlant({ root, evidence, plant, index }) {
///   const path = join(root, await sourceFileOfModule({ root, crate: plant.crate, module: plant.module }));
///   const original = await readFile(path, 'utf8');
///   await writeFile(path, planted({ plant, file: path, original }));
///   const run = await controls({ root });
///   await writeFile(path, original);
///   const noticed = (run.status !== 0) && (run.failed.length > 0);
///   await writeFile(join(evidence, `planted-${index}.log`), run.output);
///   return { name: plant.name, file: path, edits: plant.edits, ...(run.status === undefined ? {} : { status: run.status }),
///     failed: run.failed, noticed };
/// }
/// ```
pub fn run_plant_in_copy<C: RunsGeneratorControls + ?Sized>(
    root: &Path,
    evidence: &Path,
    plant: &Plant,
    index: usize,
    finder: &mut FuzzSourceFileFinder,
    controls: &C,
) -> Result<PlantObservation, PlantedControlsError> {
    // What: Find the module file's path relative to the copy root.
    // Why:  The table names crate and module, never the folder the file stands in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const relative = await sourceFileOfModule({ root, crate: plant.crate, module: plant.module });
    // ```
    let relative: String = match finder.source_file_of_module(root, plant.crate_name, plant.module)
    {
        Ok(found) => found,
        Err(error) => {
            // What: Propagate the module discovery refusal as the source stage.
            // Why:  A missing or duplicate file stops before any edit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            return Err(PlantedControlsError::Source {
                error,
            });
        }
    };
    // What: `path` is the absolute module path inside the disposable copy.
    // Why:  Every read, edit and restore touches this one file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(root, relative);
    // ```
    let path: PathBuf = root.join(relative.as_str());
    // What: `file_text` spells the path as the observation and refusal sentences record it.
    // Why:  The captured results use forward-slash path text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = path;
    // ```
    let file_text: String = path_text(path.as_path());
    // What: `original` reads the unedited bytes decoded as UTF-8.
    // Why:  The plant function needs text and the restore writes these bytes back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const original = await readFile(path, 'utf8');
    // ```
    let original: String = match std::fs::read(path.as_path()) {
        Ok(bytes) => String::from_utf8_lossy(bytes.as_slice()).into_owned(),
        Err(error) => {
            return Err(PlantedControlsError::Io {
                operation: "read",
                path: path.clone(),
                message: error.to_string(),
            });
        }
    };
    // What: `planted_text` applies every edit in table order.
    // Why:  A wrong occurrence count refuses before the file changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const changed = planted({ plant, file: path, original });
    // ```
    let planted_text: String = match apply_plant(plant, file_text.as_str(), original.as_str()) {
        Ok(changed) => changed,
        Err(error) => {
            return Err(PlantedControlsError::Edit {
                error,
            });
        }
    };
    // What: Write the planted text into the disposable file.
    // Why:  The controls run reads the edited copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(path, changed);
    // ```
    if let Err(error) = std::fs::write(path.as_path(), planted_text.as_bytes()) {
        return Err(PlantedControlsError::Io {
            operation: "write",
            path: path.clone(),
            message: error.to_string(),
        });
    }
    // What: `run` is the controls outcome with the defect planted.
    // Why:  Its status, failing names and output decide notice and evidence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const run = await controls({ root });
    // ```
    let run: ControlsOutcome = match controls.run_controls(root) {
        Ok(outcome) => outcome,
        Err(error) => {
            return Err(PlantedControlsError::Controls {
                error,
            });
        }
    };
    // What: Put the original file bytes back after the controls returned.
    // Why:  The next plant starts from the unedited copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(path, original);
    // ```
    if let Err(error) = std::fs::write(path.as_path(), original.as_bytes()) {
        return Err(PlantedControlsError::Io {
            operation: "write",
            path: path.clone(),
            message: error.to_string(),
        });
    }
    // What: Judge whether the run noticed the defect.
    // Why:  A nonzero status needs at least one failing test name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const noticed = (run.status !== 0) && (run.failed.length > 0);
    // ```
    let noticed: bool = controls_noticed(&run);
    // What: `log_path` is this plant's evidence log file.
    // Why:  Every plant keeps its whole captured output beside the results artifact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logPath = join(evidence, `planted-${index}.log`);
    // ```
    let log_path: PathBuf = evidence.join(format!("planted-{index}.log"));
    // What: Write the run's combined output into the log.
    // Why:  A failure reader can inspect the exact nextest output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(logPath, run.output);
    // ```
    if let Err(error) = std::fs::write(log_path.as_path(), run.output.as_bytes()) {
        return Err(PlantedControlsError::Io {
            operation: "write",
            path: log_path,
            message: error.to_string(),
        });
    }
    // What: Return the typed observation for results.json and the console line.
    // Why:  The workflow records one observation per plant in table order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name: plant.name, file: path, edits: plant.edits, ...(run.status === undefined ? {} : { status: run.status }),
    //   failed: run.failed, noticed };
    // ```
    return Ok(PlantObservation {
        name: String::from(plant.name),
        file: file_text,
        edits: plant.edits.to_vec(),
        status: run.status,
        failed: run.failed,
        noticed,
    });
}
