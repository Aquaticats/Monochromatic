//! What:
//!  The tracked files every commit sample edits,
//!  the new files it creates and stages,
//!  and the optional local rules change.
//! Why:
//!  Commit scenarios measure the snapshot edit size the run asks for,
//!  with every random text supplied by an injected random source.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { sampleEditsOf } from './native-perf-shape.ts';
//! ```

/// What:
///  `RunRequest` and `run_command` list tracked text files from the fixture index.
/// Why:
///  the repository's own Git reports the tracked text paths in index order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommand } from './native-perf-verification-process.ts';
/// ```
use crate::measure_git_command::{
    RunRequest,
    run_command,
};
/// What:
///  `Write` appends the sample's edit lines through the standard file writer.
/// Why:
///  a sample's preparation runs before its timer and edits real files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFile, writeFile } from 'node:fs/promises';
/// ```
use crate::measure_git_error::MeasureGitError;
/// What:
///  `setup` runs real Git to stage new sample files.
/// Why:
///  added files enter the commit only after `git add` records them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { setup } from './native-perf-git.ts';
/// ```
use crate::measure_git_git::setup;
/// What:
///  `PrepareSample` is the per-side preparation seam the measure loop awaits before timing.
/// Why:
///  commit samples prepare edits while forwarded samples use no preparation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScenarioPrepare = (request: { directory: string; sample: number }) => Promise<void>;
/// ```
use crate::measure_git_measure::PrepareSample;
/// What:
///  `format_js_number` prints the fixed random value the way JavaScript String does.
/// Why:
///  the appended edit line keeps the reference number text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(Math.random());
/// ```
use crate::measure_git_paths::{
    format_js_number,
    parse_js_number,
};
/// What:
///  `Read` reads eight bytes of system randomness for the production random source.
/// Why:
///  a real run needs fresh text for every appended edit line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Math.random()
/// ```
use std::io::Read;
/// What:
///  `Write` provides `write_all` on an opened fixture file.
/// Why:
///  appended lines are written as bytes to the fixture file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await appendFile(path, text);
/// ```
use std::io::Write;
/// What:
///  `AsyncWriteExt` and `PathBuf` write append lines and own the fixture paths.
/// Why:
///  preparation uses asynchronous file writes without blocking the runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFile, writeFile } from 'node:fs/promises';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `Arc` shares the random source with the sample edits record.
/// Why:
///  the record can be shared by the measure setting's command and prepare callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Math.random is process-wide.
/// ```
use std::sync::Arc;

/// What:
///  `RandomSource` supplies the fractional text of one edited line.
/// Why:
///  tests inject a fixed value while production reads system randomness.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RandomSource = { next(): number };
/// ```
pub trait RandomSource {
    /// What:
    ///  Return one value in `[0, 1)`.
    /// Why:
    ///  the edit line prints a finite decimal as the reference Math.random does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Math.random();
    /// ```
    fn next_random(&self) -> f64;
}

/// What:
///  `SystemRandom` reads 53 bits from `/dev/urandom` for each edit line.
/// Why:
///  production needs no extra dependency and keeps the random source outside the workspace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const random = { next: () => Math.random() };
/// ```
pub struct SystemRandom;

/// What:
///  `impl RandomSource for SystemRandom` produces a fraction from eight random bytes.
/// Why:
///  the benchmark only needs an unguessable decimal in the appended edit line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.random();
/// ```
impl RandomSource for SystemRandom {
    /// What:
    ///  Read a 64-bit value and keep its top 53 bits as a fraction.
    /// Why:
    ///  a double has 53 significant bits,
    ///  so the result stays in `[0, 1)`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return Math.random();
    /// ```
    fn next_random(&self) -> f64 {
        // What: `bytes` receives eight bytes of randomness.
        // Why:  one 64-bit draw has enough bits for a double fraction.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = new Uint8Array(8);
        // ```
        let mut bytes: [u8; 8] = [0; 8];
        if let Ok(mut source) = std::fs::File::open("/dev/urandom")
            && source.read_exact(&mut bytes).is_ok()
        {
            // What: `value` interprets the bytes as an unsigned 64-bit count.
            // Why:  shifting off eleven bits leaves the double's 53-bit mantissa.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const value = new DataView(bytes.buffer).getBigUint64(0);
            // ```
            let value: u64 = u64::from_le_bytes(bytes);
            // What: `fraction` divides the 53-bit value by two to the fifty-third.
            // Why:  every result is in `[0, 1)`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return Number(value >> 11n) / 2 ** 53;
            // ```
            let fraction: f64 = ((value >> 11) as f64) / 9_007_199_254_740_992.0;
            return fraction;
        }
        // What: Fall back to the process clock when the random device cannot be read.
        // Why:  the edit line still receives a changing finite decimal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Date.now() % 1000 / 1000;
        // ```
        let now: std::time::SystemTime = std::time::SystemTime::now();
        let elapsed = now
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        // What: Use the subsecond nanoseconds divided by one second.
        // Why:  the result stays within `[0, 1)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return elapsed.nanoseconds / 1e9;
        // ```
        return (elapsed.subsec_nanos() as f64) / 1_000_000_000.0;
    }
}

/// What:
///  `SampleEdits` holds the committed file names and the per-sample edit behavior.
/// Why:
///  the command closure asks for paths and the prepare callback writes the edits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SampleEdits = { pathsOf(sample: number): readonly string[]; prepare(target: { directory: string; sample: number }): Promise<void> };
/// ```
#[derive(Clone)]
pub struct SampleEdits {
    /// Tracked text files the sample edits.
    names: Vec<String>,
    /// How many new files each sample creates and stages.
    created: usize,
    /// Whether each sample also appends to the local rules file.
    change_rules: bool,
    /// Scratch root that holds the run's home and tools for staging.
    root: PathBuf,
    /// Random source for the edit line's decimal.
    random: Arc<dyn RandomSource + Send + Sync>,
}

/// What:
///  `impl SampleEdits` names the sample's files and prepares both fixture repositories.
/// Why:
///  the measure loop and program read one record for paths and preparation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const edits = await sampleEditsOf({ ... });
/// ```
impl SampleEdits {
    /// What:
    ///  Return the tracked names followed by the sample's new file names.
    /// Why:
    ///  the commit command passes these paths after `--`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pathsOf(sample) { return [...names, ...addedBy(sample)]; }
    /// ```
    pub fn paths_of(
        &self,
        sample: i64,
    ) -> Vec<String> {
        // What: `paths` starts with the tracked text files the sample edits.
        // Why:  the first commit paths are the tracked ones in index order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const paths = [...names];
        // ```
        let mut paths: Vec<String> = self.names.clone();
        for index in 0..self.created {
            // What: Build one new file name for this sample and index.
            // Why:  no two samples or indexes share a staged file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // paths.push(`perf-added-${sample}-${index}.txt`);
            // ```
            paths.push(format!("perf-added-{sample}-{index}.txt"));
        }
        return paths;
    }

    /// What:
    ///  Append edit lines,
    ///  optionally append the rules line,
    ///  create and stage new files for one sample.
    /// Why:
    ///  preparation runs before the timer and makes the next commit a real change.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// prepare({ directory, sample }) { ... }
    /// ```
    pub async fn prepare_sample(
        &self,
        directory: &Path,
        sample: i64,
    ) -> Result<(), MeasureGitError> {
        // What: Read one random decimal for this preparation.
        // Why:
        //  every file gets the same appended line as the reference's concurrent map sees one Math.random per file?
        //  Each file draws its own value in the reference; drawing per file below keeps that shape.
        for name in self.names.as_slice() {
            // What: Build the append line with a fresh draw for this file.
            // Why:  the edit line contains the sample number and decimal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await appendFile(join(target, name), `edit ${sample} ${Math.random()}\n`);
            // ```
            let value: f64 = self.random.next_random();
            let line: String = format!("edit {sample} {}\n", format_js_number(value));
            let path: PathBuf = directory.join(name);
            // What: Open the file for appending, creating it when missing.
            // Why:  preparation turns a tracked file into a changed file for the commit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await appendFile(path, line);
            // ```
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)?;
            file.write_all(line.as_bytes())?;
        }
        if self.change_rules {
            // What: Build the local-rules append line for this sample.
            // Why:  a configured rules file then sees uncached rules text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await appendFile(join(target, 'forbidden-strings.append.local.txt'), `# rules change of sample ${sample}\n`);
            // ```
            let rules_line: String = format!("# rules change of sample {sample}\n");
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(directory.join("forbidden-strings.append.local.txt"))?;
            file.write_all(rules_line.as_bytes())?;
        }
        if self.created > 0 {
            // What: `added_names` lists the new files this sample creates and stages.
            // Why:  the commit command names the same paths after preparation.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const added = addedBy(sample);
            // ```
            let mut added_names: Vec<String> = Vec::new();
            for index in 0..self.created {
                // What: Build one new file's name and text.
                // Why:  the staged addition has content worth committing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const name = `perf-added-${sample}-${index}.txt`; await writeFile(join(target, name), `new ${name}\n`);
                // ```
                let name: String = format!("perf-added-{sample}-{index}.txt");
                let content: String = format!("new {name}\n");
                std::fs::write(directory.join(name.as_str()), content)?;
                added_names.push(name);
            }
            // What: Build the `git add -- ...` argument list.
            // Why:  the added files are staged before the commit sample starts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await setup({ root, directory: target, arguments_: ['add', '--', ...added] });
            // ```
            let mut add_arguments: Vec<String> = vec![String::from("add"), String::from("--")];
            add_arguments.extend(added_names);
            setup(self.root.as_path(), directory, add_arguments.as_slice()).await?;
        }
        return Ok(());
    }
}

/// What:
///  `impl PrepareSample for SampleEdits` connects the record to the measure loop.
/// Why:
///  the setting's prepare seam calls the same preparation the TypeScript closure carried.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// prepare: edits.prepare;
/// ```
impl PrepareSample for SampleEdits {
    /// What:
    ///  Box the preparation future for the shared trait.
    /// Why:
    ///  the measure setting stores a type-erased prepare callback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return edits.prepare({ directory, sample });
    /// ```
    fn prepare<'a>(
        &'a self,
        directory: &'a Path,
        sample: i64,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), MeasureGitError>> + Send + 'a>>
    {
        // What: `Box::pin` allocates the preparation future with this record's lifetime.
        // Why:  the trait object keeps the future without naming its concrete type.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.prepareSample(directory, sample);
        // ```
        return Box::pin(self.prepare_sample(directory, sample));
    }
}

/// What:
///  Resolve the sample edit names and validation from the reference options.
/// Why:
///  both the program and captured fixtures need the checked names and prep record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function sampleEditsOf({ files, added, changeRules, root, shaped, directory }): Promise<SampleEdits>
/// ```
pub async fn sample_edits_of_with_random(
    root: &Path,
    shaped: bool,
    directory: &Path,
    files: Option<&str>,
    added: Option<&str>,
    change_rules: bool,
    random: Arc<dyn RandomSource + Send + Sync>,
) -> Result<SampleEdits, MeasureGitError> {
    // What: Parse the requested file count through the reference Number conversion.
    // Why:  the command line passes text and checks a positive integer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = Number(files ?? '1');
    // ```
    let count_number: f64 = parse_js_number(files.unwrap_or("1"));
    if !count_number.is_finite() || count_number.fract() != 0.0 || count_number < 1.0 {
        // What: Reject a count that is not a positive whole number.
        // Why:  the reference throws the captured validation sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('--files must be a positive integer');
        // ```
        return Err(MeasureGitError::message(
            "--files must be a positive integer",
        ));
    }
    // What: Convert the validated count into a bounded list length.
    // Why:  a huge numeric value still compares as fewer files than asked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = Math.trunc(count);
    // ```
    let count_limit: usize = if count_number > (usize::MAX as f64) {
        usize::MAX
    } else {
        count_number as usize
    };
    // What: `names` receives the tracked text file names of the sample.
    // Why:  the commit paths name those files in repository index order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = count === 1 ? [shaped ? 'README.md' : 'file-0.txt'] : listed.split('\0').filter(Boolean).slice(0, count);
    // ```
    let names: Vec<String> = if count_number == 1.0 {
        vec![String::from(if shaped {
            "README.md"
        } else {
            "file-0.txt"
        })]
    } else {
        // What: Ask Git for tracked Markdown, TypeScript, Rust and text files.
        // Why:  only text sources count as files an appended line meaningfully changes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listed = (await runCommand({ command: REAL_GIT, args: ['-C', directory, 'ls-files', '-z', '--', '*.md', '*.ts', '*.rs', '*.txt'], capture: true })).stdout;
        // ```
        let request: RunRequest = RunRequest {
            program: String::from(crate::measure_git_git::REAL_GIT),
            arguments: vec![
                String::from("-C"),
                directory.to_string_lossy().into_owned(),
                String::from("ls-files"),
                String::from("-z"),
                String::from("--"),
                String::from("*.md"),
                String::from("*.ts"),
                String::from("*.rs"),
                String::from("*.txt"),
            ],
            cwd: None,
            clear_environment: false,
            environment: Vec::new(),
            allow_failure: false,
        };
        let outcome = run_command(&request).await?;
        // What: Split the NUL-separated names and keep the first requested entries.
        // Why:  the reference filters empty entries before taking the count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // listed.split('\0').filter(Boolean).slice(0, count)
        // ```
        outcome
            .stdout
            .split('\0')
            .filter(|name| {
                return !name.is_empty();
            })
            .take(count_limit)
            .map(String::from)
            .collect::<Vec<String>>()
    };
    if (names.len() as f64) < count_number {
        // What: Build the recorded too-few-files rejection.
        // Why:  the message names the tracked count and the asked count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`the repository tracks ${names.length} text files, fewer than the ${count} asked for`);
        // ```
        let message: String = format!(
            "the repository tracks {} text files, fewer than the {} asked for",
            names.len(),
            format_js_number(count_number)
        );
        return Err(MeasureGitError::message(message));
    }
    // What: Parse the requested new-file count through the reference Number conversion.
    // Why:  zero is accepted and a negative or fractional count is rejected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const created = Number(added ?? '0');
    // ```
    let created_number: f64 = parse_js_number(added.unwrap_or("0"));
    if !created_number.is_finite() || created_number.fract() != 0.0 || created_number < 0.0 {
        // What: Reject a new-file count that is not a non-negative whole number.
        // Why:  the reference throws the captured validation sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('--new-files must be a non-negative integer');
        // ```
        return Err(MeasureGitError::message(
            "--new-files must be a non-negative integer",
        ));
    }
    // What: Convert the validated new-file count into a list length.
    // Why:  each sample creates that many files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const created = Math.trunc(created);
    // ```
    let created: usize = if created_number > (usize::MAX as f64) {
        usize::MAX
    } else {
        created_number as usize
    };
    // What: Assemble the sample edits record.
    // Why:  paths and preparation share one checked configuration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { pathsOf(sample) { ... }, async prepare({ directory: target, sample }) { ... } };
    // ```
    return Ok(SampleEdits {
        names,
        created,
        change_rules,
        root: root.to_path_buf(),
        random,
    });
}

/// What:
///  Resolve sample edits with the production random source.
/// Why:
///  the benchmark's commit scenarios call this one entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await sampleEditsOf({ files, added, changeRules, root, shaped, directory });
/// ```
pub async fn sample_edits_of(
    root: &Path,
    shaped: bool,
    directory: &Path,
    files: Option<&str>,
    added: Option<&str>,
    change_rules: bool,
) -> Result<SampleEdits, MeasureGitError> {
    // What: `random` is the production random source behind a shared trait object.
    // Why:  the record can outlive this call and draw per file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Math.random is used directly.
    // ```
    let random: Arc<dyn RandomSource + Send + Sync> = Arc::new(SystemRandom);
    return sample_edits_of_with_random(
        root,
        shaped,
        directory,
        files,
        added,
        change_rules,
        random,
    )
    .await;
}
