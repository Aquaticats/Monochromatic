//! What:
//!  The command-line flags of the latency program and their validated options.
//! Why:
//!  `clap` parses the same flags as the reference command,
//!  and validation produces the captured rejection messages before any measurement starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { values } = parseArgs({ options: { binary: { type: 'string' }, samples: { type: 'string', default: '30' }, ... } });
//! ```

/// What:
///  `MeasureGitError` is the shared failure for option validation.
/// Why:
///  invalid flags report one typed message to the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new Error(message);
/// ```
use crate::measure_git_error::MeasureGitError;
/// What:
///  `parse_js_number` and `resolve_path` read numeric flags and normalize paths.
/// Why:
///  the reference converts text options through Number and resolve before use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// const samples = Number(values.samples);
/// ```
use crate::measure_git_paths::{
    parse_js_number,
    resolve_path,
};
/// What:
///  `Parser` derives clap's option parser from the command struct.
/// Why:
///  the accepted port plan parses the new flags with clap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// What:
///  `HashSet` holds the comma-separated scenario names selected by `--only`.
/// Why:
///  membership decides whether a scenario or commit arm runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const only = values.only === undefined ? undefined : new Set(values.only.split(','));
/// ```
use std::collections::HashSet;
/// What:
///  `Path` and `PathBuf` name the binary,
///  output,
///  shape and tool paths.
/// Why:
///  validated options own every path the program later uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `MeasureGitCommand` is the raw clap command line of the latency program.
/// Why:
///  every long flag and default matches the reference `parseArgs` options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Values = { binary?: string; samples: string; output?: string; shape?: string; 'hooks-from'?: string; tool?: string[]; only?: string; 'trace-directory'?: string; cold?: boolean; files?: string; 'new-files'?: string; 'change-rules'?: boolean; pause?: string };
/// ```
#[derive(Debug, Parser)]
#[command(name = "measure_git")]
pub struct MeasureGitCommand {
    /// Path of the release wrapper executable to measure.
    #[arg(long)]
    pub binary: Option<String>,
    /// Samples per scenario,
    /// an integer of at least five.
    #[arg(long, default_value = "30")]
    pub samples: String,
    /// Report JSON file written after the run.
    #[arg(long)]
    pub output: Option<String>,
    /// Prepared repository the fixtures are reflink copies of.
    #[arg(long)]
    pub shape: Option<String>,
    /// Git directory whose policy hooks a shaped copy receives.
    #[arg(long = "hooks-from")]
    pub hooks_from: Option<String>,
    /// Executable a hook needs on PATH,
    /// linked into the scratch tools directory.
    #[arg(long = "tool")]
    pub tools: Vec<String>,
    /// Comma-separated scenario names;
    /// absent measures every scenario.
    #[arg(long)]
    pub only: Option<String>,
    /// Directory receiving one strace record per sample and service.
    #[arg(long = "trace-directory")]
    pub trace_directory: Option<String>,
    /// Drop fixture cache pages before every sample on both sides.
    #[arg(long)]
    pub cold: bool,
    /// Number of tracked text files every commit sample edits.
    #[arg(long)]
    pub files: Option<String>,
    /// Number of new files every commit sample creates and stages.
    #[arg(long = "new-files")]
    pub new_files: Option<String>,
    /// Append one local rules line in every commit sample.
    #[arg(long = "change-rules")]
    pub change_rules: bool,
    /// Milliseconds to wait after each sample.
    #[arg(long)]
    pub pause: Option<String>,
}

/// What:
///  `ProgramOptions` holds the validated inputs of one run.
///       Every path is an owned `PathBuf` (sibling `&Path`) because options outlive the run.
/// Why:
///  the program reads one record instead of reparsing strings in each step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramOptions = { binary: string; samples: number; output?: string; shape?: string; hooksFrom?: string; tools: readonly string[]; only?: ReadonlySet<string>; traceDirectory?: string; cold: boolean; files?: string; newFiles?: string; changeRules: boolean; pauseMilliseconds?: number };
/// ```
#[derive(Clone, Debug)]
pub struct ProgramOptions {
    /// Resolved wrapper executable to copy and measure.
    pub binary: PathBuf,
    /// Validated sample count per scenario.
    pub samples: i64,
    /// Output report path as given.
    pub output: Option<PathBuf>,
    /// Resolved prepared shape repository.
    pub shape: Option<PathBuf>,
    /// Resolved Git directory supplying policy hooks.
    pub hooks_from: Option<PathBuf>,
    /// Raw tool paths resolved when the scratch root is made.
    pub tools: Vec<PathBuf>,
    /// Selected scenario names;
    /// absent measures all.
    pub only: Option<HashSet<String>>,
    /// Resolved trace directory after it was created.
    pub trace_directory: Option<PathBuf>,
    /// Whether every sample evicts cached pages.
    pub cold: bool,
    /// Raw `--files` text passed to sample edits.
    pub files: Option<String>,
    /// Raw `--new-files` text passed to sample edits.
    pub new_files: Option<String>,
    /// Whether every commit sample appends a local rules line.
    pub change_rules: bool,
    /// Parsed pause milliseconds;
    /// absent starts the next sample immediately.
    pub pause_milliseconds: Option<f64>,
}

/// What:
///  `impl ProgramOptions` answers whether a scenario name was selected.
/// Why:
///  both forwarded scenarios and commit arms use the same `--only` filter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wanted(name: string): boolean { return only === undefined || only.has(name); }
/// ```
impl ProgramOptions {
    /// What:
    ///  Return true when no filter exists or it names the scenario.
    /// Why:
    ///  an absent `--only` measures every scenario.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return only === undefined || only.has(name);
    /// ```
    pub fn wanted(&self, name: &str) -> bool {
        // What: Match the optional selected-name set.
        // Why:
        //  only a present filter restricts the scenario.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return (only === undefined) || only.has(name);
        // ```
        return match self.only.as_ref() {
            Some(names) => names.contains(name),
            None => true,
        };
    }
}

/// What:
///  Validate the parsed command line and resolve its paths in reference order.
/// Why:
///  trace directory creation and output-directory checking happen before any fixture work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const samples = Number(values.samples); if (!Number.isInteger(samples) || samples < MINIMUM_SAMPLES) throw new Error(...);
/// ```
pub fn validate_command(command: MeasureGitCommand) -> Result<ProgramOptions, MeasureGitError> {
    // What: Resolve and create the trace directory when one was given.
    // Why:  the reference makes the trace directory before checking the binary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const traceDirectory = values['trace-directory'] === undefined ? undefined : resolve(values['trace-directory']);
    // if (traceDirectory !== undefined) await mkdir(traceDirectory, { recursive: true });
    // ```
    let trace_directory: Option<PathBuf> = match command.trace_directory.as_deref() {
        Some(text) => {
            // What: Resolve the trace directory path against the current directory.
            // Why:  all later trace joins use an absolute directory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // resolve(text)
            // ```
            let resolved: PathBuf = resolve_path(Path::new(text))?;
            std::fs::create_dir_all(resolved.as_path())?;
            Some(resolved)
        }
        None => None,
    };
    // What: Require the binary option and keep its text.
    // Why:  the run cannot copy or start a wrapper without it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (values.binary === undefined) throw new Error('--binary <path to the release monochromatic-git-policy-cli> is required');
    // ```
    let Some(binary_text) = command.binary else {
        return Err(MeasureGitError::message(
            "--binary <path to the release monochromatic-git-policy-cli> is required",
        ));
    };
    // What: Parse the sample count through the reference Number conversion.
    // Why:  the run needs an integer of at least five samples per scenario.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const samples = Number(values.samples);
    // ```
    let samples_number: f64 = parse_js_number(command.samples.as_str());
    if !samples_number.is_finite()
        || samples_number.fract() != 0.0
        || samples_number < 5.0
    {
        // What: Reject a sample count below the minimum or not an integer.
        // Why:  the reference throws the captured sample validation sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`--samples must be an integer of at least ${String(MINIMUM_SAMPLES)}`);
        // ```
        return Err(MeasureGitError::message(
            "--samples must be an integer of at least 5",
        ));
    }
    // What: Convert the validated sample count to a signed integer.
    // Why:  the measure loop iterates a signed round number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const samples = Number(values.samples);
    // ```
    let samples: i64 = samples_number as i64;
    // What: Keep the output path text when one was given.
    // Why:  writeFile uses the option path as given while the check resolves its parent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = values.output === undefined ? undefined : values.output;
    // ```
    let output: Option<PathBuf> = command.output.map(PathBuf::from);
    if let Some(output_path) = output.as_ref() {
        // What: Resolve the output path to find its parent directory.
        // Why:  the reference checks the directory before starting fixtures.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outputDirectory = dirname(resolve(values.output));
        // ```
        let resolved_output: PathBuf = resolve_path(output_path.as_path())?;
        let output_directory: &Path = match resolved_output.parent() {
            Some(parent) => parent,
            None => Path::new("/"),
        };
        if std::fs::metadata(output_directory).is_err() {
            // What: Build the recorded missing-output-directory refusal.
            // Why:  a report cannot be written into an absent directory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`the directory of --output does not exist: ${outputDirectory}`);
            // ```
            let message: String = format!(
                "the directory of --output does not exist: {}",
                output_directory.display()
            );
            return Err(MeasureGitError::message(message));
        }
    }
    // What: Resolve the binary path.
    // Why:  makeRoot copies the absolute wrapper path and the report names it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const binary = resolve(values.binary);
    // ```
    let binary: PathBuf = resolve_path(Path::new(binary_text.as_str()))?;
    // What: Resolve the optional shape repository and hooks directory.
    // Why:  fixture creation reads those absolute paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shape = values.shape === undefined ? undefined : resolve(values.shape);
    // const hooksFrom = values['hooks-from'] === undefined ? undefined : resolve(values['hooks-from']);
    // ```
    let shape: Option<PathBuf> = match command.shape.as_deref() {
        Some(text) => Some(resolve_path(Path::new(text))?),
        None => None,
    };
    let hooks_from: Option<PathBuf> = match command.hooks_from.as_deref() {
        Some(text) => Some(resolve_path(Path::new(text))?),
        None => None,
    };
    // What: Build the selected scenario set from comma-separated text.
    // Why:  membership decides which scenarios and commit arms run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const only = values.only === undefined ? undefined : new Set(values.only.split(','));
    // ```
    let only: Option<HashSet<String>> = command.only.map(|text| {
        return text
            .split(',')
            .map(String::from)
            .collect::<HashSet<String>>();
    });
    // What: Parse the optional post-sample pause through Number.
    // Why:  the measure loop passes the number to the reference timer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pauseMilliseconds: values.pause === undefined ? undefined : Number(values.pause)
    // ```
    let pause_milliseconds: Option<f64> = command
        .pause
        .as_deref()
        .map(parse_js_number);
    // What: Return the validated options record.
    // Why:  the program runs from this one checked configuration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = { binary, samples, output, shape, hooksFrom, tools, only, traceDirectory, cold, files, newFiles, changeRules, pauseMilliseconds };
    // ```
    return Ok(ProgramOptions {
        binary,
        samples,
        output,
        shape,
        hooks_from,
        tools: command.tools.into_iter().map(PathBuf::from).collect(),
        only,
        trace_directory,
        cold: command.cold,
        files: command.files,
        new_files: command.new_files,
        change_rules: command.change_rules,
        pause_milliseconds,
    });
}
