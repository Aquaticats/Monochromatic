//! What:
//!  Starting the copied fuzz controls executable in an isolated process and reading its artifacts.
//! Why:
//!  The CLI tests prove real process stdout,
//!  stderr and exit statuses,
//!  then normalize evidence and invocation paths for corpus comparison.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // spawnSync(binary, args, { cwd, env }); read evidence and invocations
//! ```

/// What:
///  `NormalizationPaths`,
///  `normalize_text` and `normalize_value` replace disposable paths with placeholders.
/// Why:
///  Temporary root names differ between runs while captured text stays stable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { normalizeText, normalizeValue } from './fuzz_controls_executable_support.rs';
/// ```
use crate::fuzz_controls_executable_support::{
    NormalizationPaths,
    collect_relative_files,
    normalize_text,
    normalize_value,
};
/// What:
///  `Value` holds normalized invocation records as JSON.
///  Its sibling typed structs would duplicate every optional field.
/// Why:
///  Invocation records are compared directly with the captured JSON array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Value = unknown;
/// ```
use serde_json::Value;
/// What:
///  `fs` reads evidence and invocation files and lists scratch entries.
/// Why:
///  Captured evidence is compared content by content after each process exits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, readdirSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///  `Path` and `PathBuf` are borrowed and owned paths used by the process and artifact readers.
///  Their sibling `&str` would lose path joining.
/// Why:
///  The executable,
///  working folders and evidence paths arrive as filesystem paths.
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
///  `Output` and `Command` start one program without a shell and collect its streams and status.
///  Their sibling `spawn` alone would need manual stream reads and waits.
/// Why:
///  Every captured case runs the actual compiled executable over fixture paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
    Stdio,
};

/// What:
///  `ExecutableProcess` holds the copied binary and the isolated environment for one process start.
///  Its sibling a bare function with many arguments would blur which folder serves which role.
/// Why:
///  Each captured case runs one executable with its own PATH,
///  HOME,
///  runtime directory and temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExecutableProcess = { executable; workingDirectory; programDirectory; home; runtimeDirectory; temporaryDirectory };
/// ```
pub struct ExecutableProcess {
    /// The copied binary path inside the fixture repository.
    pub executable: PathBuf,
    /// The fixture working directory the caller starts in.
    pub working_directory: PathBuf,
    /// The folder holding only the inert cargo program or no cargo.
    pub program_directory: PathBuf,
    /// The disposable home directory handed to the child.
    pub home: PathBuf,
    /// The owner-only XDG runtime directory handed to the child.
    pub runtime_directory: PathBuf,
    /// The disposable TMPDIR handed to the child.
    pub temporary_directory: PathBuf,
}

impl ExecutableProcess {
    /// What:
    ///  Start the copied executable with the captured arguments and isolated environment.
    /// Why:
    ///  Reproduces the TypeScript process boundary with real streams and exit status.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spawnSync(executable, arguments, { cwd: workingDirectory, env: { PATH: programDirectory, HOME: home, XDG_RUNTIME_DIR: runtime, TMPDIR: tmp } });
    /// ```
    pub fn run(
        &self,
        arguments: &[String],
    ) -> Output {
        // What: Build the child command from the copied executable path.
        // Why:  No shell interprets any argument word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = spawn(executable, arguments);
        // ```
        let mut command: Command = Command::new(self.executable.as_path());
        // What: Add every captured command word in order.
        // Why:  The arguments-ignored case must reach the binary unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // arguments.forEach((word) => child.pushArgument(word));
        // ```
        for argument in arguments {
            command.arg(argument);
        }
        // What: Set the fixture working directory as the child's cwd.
        // Why:  Evidence is located under `<cwd>/target/verification`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // cwd: workingDirectory;
        // ```
        command.current_dir(self.working_directory.as_path());
        // What: Clear inherited environment variables before setting fixture ones.
        // Why:  The capture ran with a minimal isolated environment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // env: { PATH, HOME, XDG_RUNTIME_DIR, TMPDIR };
        // ```
        command.env_clear();
        command.env("PATH", self.program_directory.as_path());
        command.env("HOME", self.home.as_path());
        command.env("XDG_RUNTIME_DIR", self.runtime_directory.as_path());
        command.env("TMPDIR", self.temporary_directory.as_path());
        // What: Ignore standard input for this noninteractive command.
        // Why:  No test case reads terminal input.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stdio: ['ignore', 'pipe', 'pipe'];
        // ```
        command.stdin(Stdio::null());
        // What: Run the child to its end and return its captured result.
        // Why:  The fake cargo answers immediately with recorded outcomes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return spawnSync(...);
        // ```
        return match command.output() {
            Ok(output) => output,
            Err(error) => panic!(
                "start fixture executable {}: {error}",
                self.executable.display()
            ),
        };
    }
}

/// What:
///  `find_evidence_directory` locates the one retained `planted-*` evidence folder under the working directory.
/// Why:
///  Every captured case records the evidence the executable retained there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readdirSync(join(cwd, 'target/verification')).find((name) => name.startsWith('planted-'));
/// ```
pub fn find_evidence_directory(working_directory: &Path) -> Option<PathBuf> {
    // What: `verification` is the fixed evidence parent folder under cwd.
    // Why:  The executable creates its retained evidence directory there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verification = join(workingDirectory, 'target/verification');
    // ```
    let verification: PathBuf = working_directory.join("target").join("verification");
    // What: Read the verification folder entries or treat an absent folder as none.
    // Why:  Cases where location setup fails before creation would have no folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let entries; try { entries = readdirSync(verification); } catch { return undefined; }
    // ```
    let entries = match fs::read_dir(verification.as_path()) {
        Ok(found) => found,
        Err(_) => return None,
    };
    // What: `names` collects sorted `planted-` directory names.
    // Why:  One case creates exactly one evidence folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = entries.filter((name) => name.startsWith('planted-')).sort();
    // ```
    let mut names: Vec<String> = Vec::<String>::new();
    for entry_result in entries {
        // What: Read one directory entry name.
        // Why:  The evidence folder name carries the planted prefix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = entries[i];
        // ```
        let entry = match entry_result {
            Ok(found) => found,
            Err(error) => panic!("read verification entry: {error}"),
        };
        // What: `name` is the entry's own name as lossy text.
        // Why:  Fixture evidence names are ASCII.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = entry.name;
        // ```
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("planted-") {
            names.push(name);
        }
    }
    names.sort();
    if names.is_empty() {
        // What: Return none when no evidence directory exists.
        // Why:  Callers distinguish an absent evidence folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    if names.len() > 1 {
        panic!(
            "multiple evidence folders under {}: {names:?}",
            verification.display()
        );
    }
    // What: Return the one evidence folder path.
    // Why:  The caller reads its files and normalizes its path in output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(verification, names[0]);
    // ```
    return Some(verification.join(names[0].as_str()));
}

/// What:
///  `read_evidence_files` maps every evidence file's relative path to its normalized content.
/// Why:
///  Captured `evidenceFiles` compares every log and `results.json` content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(walkFiles(evidence).map((path) => [relative(evidence, path), normalizeText(readFileSync(path, 'utf8'))]));
/// ```
pub fn read_evidence_files(
    evidence: Option<&Path>,
    paths: &NormalizationPaths<'_>,
) -> Value {
    // What: `files` builds the JSON object of evidence file names and contents.
    // Why:  The expected fixture stores the same sorted object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files: Record<string, string> = {};
    // ```
    let mut files = serde_json::Map::new();
    if let Some(directory) = evidence {
        for relative in collect_relative_files(directory) {
            // What: Read one evidence file's text bytes.
            // Why:  The evidence files are captured logs and JSON text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const text = readFileSync(join(evidence, relative), 'utf8');
            // ```
            let text: String = match fs::read_to_string(directory.join(relative.as_str()).as_path())
            {
                Ok(found) => found,
                Err(error) => panic!("read evidence file {relative}: {error}"),
            };
            files.insert(
                relative,
                Value::String(normalize_text(text.as_str(), paths)),
            );
        }
    }
    // What: Return the evidence map as a JSON value.
    // Why:  The replay compares it with the expected object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return files;
    // ```
    return Value::Object(files);
}

/// What:
///  `read_invocations` parses the stand-in call log into normalized JSON records.
/// Why:
///  Captured invocations pin arguments,
///  cwd,
///  `CARGO_TARGET_DIR` and copied input presence for every run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim().split('\n').map((line) => normalizeValue(JSON.parse(line)));
/// ```
pub fn read_invocations(
    program_directory: &Path,
    paths: &NormalizationPaths<'_>,
) -> Value {
    // What: `path` is the stand-in invocation log beside the cargo link.
    // Why:  The shared stand-in appends one JSON line per call there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(programDirectory, 'invocations.jsonl');
    // ```
    let path: PathBuf = program_directory.join("invocations.jsonl");
    // What: Read the log text or treat an absent log as no invocations.
    // Why:  Copy and cargo-missing refusals never start the stand-in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = ''; try { text = readFileSync(path, 'utf8'); } catch {}
    // ```
    let text: String = match fs::read_to_string(path.as_path()) {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => panic!("read invocation log {}: {error}", path.display()),
    };
    // What: `records` collects one normalized JSON value per nonempty log line.
    // Why:  The expected fixture is a JSON array in call order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const records = [];
    // ```
    let mut records: Vec<Value> = Vec::<Value>::new();
    for line in text.lines() {
        if line.is_empty() {
            // What: Skip an empty line between JSON records.
            // Why:  Split text may leave a trailing empty line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            continue;
        }
        // What: Parse one invocation line as JSON.
        // Why:  The shared stand-in writes compact JSON per call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = JSON.parse(line);
        // ```
        let value: Value = match serde_json::from_str(line) {
            Ok(parsed) => parsed,
            Err(error) => panic!("parse invocation line {line}: {error}"),
        };
        records.push(normalize_value(&value, paths));
    }
    // What: Return the normalized records as a JSON array.
    // Why:  The replay compares invocation fields with the capture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return records;
    // ```
    return Value::Array(records);
}

/// What:
///  `scratch_entries` lists names left in the repository's fuzz scratch base after a run.
/// Why:
///  The disposable copy root must be removed while the empty scratch base remains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readdirSync(join(repository, 'package/git-policy/cli.fuzz/node_modules/.monochromatic/git-policy-fuzz')).sort();
/// ```
pub fn scratch_entries(repository: &Path) -> Vec<String> {
    // What: `scratch` is the fixed scratch base below the sidecar package.
    // Why:  The tested workflow creates its disposable copy root there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = join(repository, 'package/git-policy/cli.fuzz/node_modules/.monochromatic/git-policy-fuzz');
    // ```
    let scratch: PathBuf = repository
        .join("package")
        .join("git-policy")
        .join("cli.fuzz")
        .join("node_modules")
        .join(".monochromatic")
        .join("git-policy-fuzz");
    // What: Read the scratch folder entries or treat an absent folder as empty.
    // Why:  A failure before folder creation leaves no entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let entries; try { entries = readdirSync(scratch); } catch { return []; }
    // ```
    let entries = match fs::read_dir(scratch.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Vec::<String>::new(),
        Err(error) => panic!("read scratch folder {}: {error}", scratch.display()),
    };
    // What: Collect every remaining scratch entry name.
    // Why:  The expected fixture records no leftover disposable root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = [];
    // ```
    let mut names: Vec<String> = Vec::<String>::new();
    for entry_result in entries {
        let entry = match entry_result {
            Ok(found) => found,
            Err(error) => panic!("read scratch entry: {error}"),
        };
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    // What: Return the sorted scratch entry names.
    // Why:  The fixture comparison is order independent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return names;
    // ```
    return names;
}
