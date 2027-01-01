//! What:
//!  The install step plan and the texts an installation prints.
//! Why:
//!  The command's steps,
//!  summary filtering and commit-timing report are decided here without
//!  starting an installer or touching a real installation.
//!  Captured from `package/git-policy/cli/bin/native-install-steps.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { summaryLinesOf, newestTimingLine, timingReportLine, stepNameOf, installSteps } from './native-install-steps.ts';
//! ```

/// Import the shared refusal type used when a helper rejects input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // NativeGateError is thrown by the file helpers in this module.
/// ```
use crate::installation_gate_error::InstallationGateError;
/// Import the JavaScript trimming rule for timing lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // line.trim() !== ''
/// ```
use monochromatic_javascript_text::trim_javascript as javascript_trimmed;
/// Import `Serialize` and `Deserialize` for typed fixture records of one step and timing summary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type InstallStep = { program: string; args: readonly string[]; repository: string; markers: readonly string[] };
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// Import the captured release constants and the tools this plan names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMIT_TIMING_FILE_NAME, LOCK_FILE_NAME, SUMMARY_LINE_LIMIT, WRAPPER_TOOL_NAME } from './native-install-steps-the-release-version.ts';
/// ```
use crate::installation_release_version::{
    COMMIT_TIMING_FILE_NAME,
    LOCK_FILE_NAME,
    SUMMARY_LINE_LIMIT,
    WRAPPER_TOOL_NAME,
};

/// What:
///  `InstallStep` is one planned command with its checkout and summary markers.
///       `program`,
///  `repository` and `markers` own `String`/`Vec<String>` (siblings `&str`
///  and `&[String]`) because a planned step outlives the caller's borrowed text;
///  `args` owns each argument whole so no later splitting can alter it.
/// Why:
///  Refusals and the dry-run print name each step from this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InstallStep = { readonly program: string; readonly args: readonly string[]; readonly repository: string; readonly markers: readonly string[] };
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallStep {
    /// What:
    /// `program` is the executable to start.
    /// Why:
    ///  A refusal names it as part of the whole step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly program: string;
    /// ```
    pub program: String,
    /// What:
    /// `args` holds each argument as its own owned `String` (sibling `Vec<&str>` borrows).
    /// Why:
    ///  Starting a command passes each element without a shell.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly args: readonly string[];
    /// ```
    pub args: Vec<String>,
    /// What:
    /// `repository` is the checkout the step runs in.
    /// Why:
    ///  The dry run prints where the steps run and tools use it as working directory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly repository: string;
    /// ```
    pub repository: String,
    /// What:
    /// `markers` are the words summary lines carry for this step.
    /// Why:
    ///  The printed report keeps only lines holding one of them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly markers: readonly string[];
    /// ```
    pub markers: Vec<String>,
}

/// What:
///  `TimingRecord` is the newest non-empty line of the commit timing record and the count of its lines.
///       `line` owns a `String` (sibling `&str`) because it outlives the input buffer read from disk;
///  `count` is `usize` (siblings `u32` and `u64`) because it counts elements of a slice on this platform.
/// Why:
///  The report prints both the newest line and how many lines the record holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TimingRecord = { readonly line: string; readonly count: number };
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimingRecord {
    /// What:
    /// `line` is the newest non-whitespace line,
    /// unchanged.
    /// Why:
    ///  The report prints it verbatim under its heading.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly line: string;
    /// ```
    pub line: String,
    /// What:
    /// `count` is how many non-whitespace lines the record holds.
    /// Why:
    ///  The report names the count,
    /// and zero selects its empty-record sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly count: number;
    /// ```
    pub count: usize,
}

/// What:
///  `summary_lines_of` keeps lines of `output` holding one of `markers`,
///  at most `SUMMARY_LINE_LIMIT`.
/// Why:
///  The install report shows moved,
///  wrote and installed lines rather than a whole download log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function summaryLinesOf({ output, markers }: { output: string; markers: readonly string[] }): readonly string[] {
///   return output.split('\n').filter(line => markers.some(word => line.includes(word))).slice(0, summaryLineLimit);
/// }
/// ```
pub fn summary_lines_of(
    output: &str,
    markers: &[String],
) -> Vec<String> {
    // What:
    //  `kept` is an owned `Vec<String>` (sibling `Vec<&str>` borrows from `output`)
    //  collecting matching lines in output order.
    // Why:
    //  The step runner prints them after the command ends, so they must own their text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept: string[] = [];
    // ```
    let mut kept: Vec<String> = Vec::new();
    // What:
    //  `.split('\n')` yields every segment including a trailing empty one.
    // Why:
    //  The captured TypeScript treats a trailing newline as an empty final segment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of output.split('\n')) { ... }
    // ```
    for line in output.split('\n') {
        // What: `loan` borrows the current segment as `&str`.
        // Why:
        //  Marker checks and the length check read it without allocating.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const loan = line;
        // ```
        let loan: &str = line;
        // What:
        //  `carries_marker` records whether some marker is a substring of the line.
        // Why:
        //  One matching marker keeps the line once, regardless of duplicates.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let carriesMarker = false;
        // ```
        let mut carries_marker: bool = false;
        // What:
        //  `for` walks the borrowed marker list looking for a substring match.
        // Why:
        //  The line is kept when any requested word appears in it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const marker of markers) { if (line.includes(marker)) { carriesMarker = true; break; } }
        // ```
        for marker in markers {
            // What: `.contains(marker.as_str())` tests substring presence.
            // Why:
            //  The captured filter keeps lines that hold a marker anywhere in the line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (line.includes(marker)) { carriesMarker = true; break; }
            // ```
            if loan.contains(marker.as_str()) {
                carries_marker = true;
                break;
            }
        }
        // What:
        //  A matching line is copied into `kept` unless the screenful limit is reached.
        // Why:
        //  At most the captured forty lines are printed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (carriesMarker && kept.length < summaryLineLimit) kept.push(line);
        // ```
        if carries_marker && kept.len() < SUMMARY_LINE_LIMIT {
            // What:
            //  `loan.to_owned()` copies the borrowed segment into an owned `String`
            //  (sibling `String::from(loan)` does the same).
            // Why:
            //  The collected line outlives this iteration's loan.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // kept.push(line);
            // ```
            kept.push(loan.to_owned());
        }
        // What:
        //  Reaching the screenful limit stops scanning later lines.
        // Why:
        //  The captured `.slice(0, summaryLineLimit)` never needs later matches.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (kept.length >= summaryLineLimit) break;
        // ```
        if kept.len() >= SUMMARY_LINE_LIMIT {
            break;
        }
    }
    // What: `kept` returns the owned matching lines.
    // Why:
    //  The caller prints them without holding the command output buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return kept;
    // ```
    return kept;
}

/// What:
///  `newest_timing_line` returns the last non-whitespace line of a timing record and its line count.
/// Why:
///  An install prints the newest line of the wrapper's sample commit timing record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function newestTimingLine({ text }: { text: string }): TimingRecord {
///   const lines = text.split('\n').filter(line => line.trim() !== '');
///   return { line: lines.at(-1) ?? '', count: lines.length };
/// }
/// ```
pub fn newest_timing_line(text: &str) -> TimingRecord {
    // What:
    //  `count` counts non-whitespace segments seen so far.
    // Why:
    //  The report prints how many lines the record holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let count = 0;
    // ```
    let mut count: usize = 0;
    // What:
    //  `newest` owns the last kept segment as a `String` (sibling `&str` borrows from `text`).
    // Why:
    //  The returned record outlives the text read from disk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let newest = '';
    // ```
    let mut newest: String = String::new();
    // What:
    //  `.split('\n')` yields every line including an empty trailing segment.
    // Why:
    //  The captured filter checks whitespace trimming on each segment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of text.split('\n')) { ... }
    // ```
    for line in text.split('\n') {
        // What: `trimmed` borrows the segment with ECMAScript whitespace removed.
        // Why:
        //  A blank line does not count toward the record's lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trimmed = line.trim();
        // ```
        let trimmed: &str = javascript_trimmed(line);
        // What: A non-empty trimmed segment is one timing line.
        // Why:  It counts and becomes the newest candidate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (trimmed !== '') { ... }
        // ```
        if !trimmed.is_empty() {
            count += 1;
            // What: `.to_owned()` copies the full original line into `newest`.
            // Why:
            //  Surrounding spaces and carriage returns stay in the reported line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // newest = line;
            // ```
            newest = line.to_owned();
        }
    }
    // What:
    //  `TimingRecord { line: newest, count }` returns both values as a typed record.
    // Why:
    //  The report line reads either field without parsing text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { line: newest, count };
    // ```
    return TimingRecord {
        line: newest,
        count,
    };
}

/// What:
///  `timing_report_line` builds the report line for a commit timing record.
/// Why:
///  An install says either the newest timing line or that the commit left no record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function timingReportLine({ timing }: { timing: TimingRecord }): string {
///   return timing.count === 0
///     ? `== ${commitTimingFileName} holds no line yet, so the commit was answered without a record`
///     : `== newest timing line (${timing.count} lines in all)\n${timing.line}`;
/// }
/// ```
pub fn timing_report_line(timing: &TimingRecord) -> String {
    // What:
    //  A zero count selects the captured sentence saying no line was recorded.
    // Why:
    //  The commit was answered without a timing record in that case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (timing.count === 0) return `...holds no line yet...`;
    // ```
    if timing.count == 0 {
        // What:
        //  `format!` inserts the timing file name into the captured sentence.
        // Why:
        //  Both the heading and file name are exact.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `== ${commitTimingFileName} holds no line yet, so the commit was answered without a record`;
        // ```
        return format!(
            "== {COMMIT_TIMING_FILE_NAME} holds no line yet, so the commit was answered without a record"
        );
    }
    // What:
    //  `format!` writes the count heading, a newline and the newest line.
    // Why:
    //  The captured report prints both in one string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `== newest timing line (${timing.count} lines in all)\n${timing.line}`;
    // ```
    return format!(
        "== newest timing line ({} lines in all)\n{}",
        timing.count, timing.line
    );
}

/// What:
///  `step_name_of` names a planned step by its program and every argument.
/// Why:
///  A refusal or dry run shows the command as a person would have typed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function stepNameOf({ step }: { step: InstallStep }): string {
///   return `${step.program} ${step.args.join(' ')}`;
/// }
/// ```
pub fn step_name_of(step: &InstallStep) -> String {
    // What:
    //  `.join(" ")` concatenates the owned argument strings with single spaces.
    // Why:
    //  The captured name keeps a trailing space when there are no arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = step.args.join(' ');
    // ```
    let words: String = step.args.join(" ");
    // What:
    //  `format!` puts the program before one space and the joined arguments after it.
    // Why:
    //  The captured string always has the separating space, even for no arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${step.program} ${words}`;
    // ```
    return format!("{} {words}", step.program);
}

/// What:
///  `install_steps` plans the update,
///  install and lock commit steps in run order.
/// Why:
///  An install prints and runs exactly this order,
///  with the wrapper tool and lock file named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function installSteps({ repository, version }: { repository: string; version: string }): readonly [InstallStep, InstallStep, InstallStep] { ... }
/// ```
pub fn install_steps(
    repository: &str,
    version: &str,
) -> [InstallStep; 3] {
    // What:
    //  `program_name` is the wrapper executable name after removing the `cargo:` tool prefix.
    // Why:
    //  The lock commit message names the program, not the tool id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programName = wrapperToolName.slice('cargo:'.length);
    // ```
    let program_name: &str = WRAPPER_TOOL_NAME
        .strip_prefix("cargo:")
        .unwrap_or(WRAPPER_TOOL_NAME);
    // What:
    //  `update` is the toolchain re-resolution step, owning its strings.
    // Why:
    //  The first step moves the lock's wrapper row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const update: InstallStep = { program: 'pants', args: [...], repository, markers: ['moved', 'wrote'] };
    // ```
    let update: InstallStep = InstallStep {
        program: String::from("pants"),
        args: vec![
            String::from("--no-pantsd"),
            String::from("run"),
            String::from("//:chromapm.update"),
            String::from("--"),
            String::from(WRAPPER_TOOL_NAME),
        ],
        repository: repository.to_owned(),
        markers: vec![String::from("moved"), String::from("wrote")],
    };
    // What: `install` is the tool convergence step.
    // Why:  The second step installs the resolved tools.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const install: InstallStep = { program: 'pants', args: [...], repository, markers: ['installed'] };
    // ```
    let install: InstallStep = InstallStep {
        program: String::from("pants"),
        args: vec![
            String::from("--no-pantsd"),
            String::from("run"),
            String::from("//:chromapm.install"),
        ],
        repository: repository.to_owned(),
        markers: vec![String::from("installed")],
    };
    // What: `message` is the captured commit message naming the release.
    // Why:
    //  The lock commit records which release moved the lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message = `--message=chore(toolchain): ${programName} ${version}`;
    // ```
    let message: String = format!("--message=chore(toolchain): {program_name} {version}");
    // What: `commit` is the lockfile commit step with no summary markers.
    // Why:  The third step records the moved lock in the checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commit: InstallStep = { program: 'git', args: ['commit', message, '--', 'chromapm.lock.json'], repository, markers: [] };
    // ```
    let commit: InstallStep = InstallStep {
        program: String::from("git"),
        args: vec![
            String::from("commit"),
            message,
            String::from("--"),
            String::from(LOCK_FILE_NAME),
        ],
        repository: repository.to_owned(),
        markers: Vec::new(),
    };
    // What:
    //  `[update, install, commit]` returns a fixed three-element array (sibling `Vec` allows other lengths).
    // Why:
    //  Callers destructure the three steps the install always runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [update, install, commit];
    // ```
    return [update, install, commit];
}

/// What:
///  `read_or_empty` reads one file as UTF-8 text and answers empty text only when it is absent.
/// Why:
///  A timing record or lockfile that does not exist yet is an answer,
///  while an existing unreadable path is a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function readOrEmpty({ path }: { path: string }): Promise<string> { ... }
/// ```
pub fn read_or_empty(path: &std::path::Path) -> Result<String, InstallationGateError> {
    // What:
    //  `bytes` is the file's raw bytes in an owned `Vec<u8>` (sibling `String` requires valid UTF-8).
    // Why:
    //  Node's UTF-8 read decodes replacement characters for invalid bytes instead of failing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = await readFile(path);
    // ```
    let bytes: Vec<u8> = match std::fs::read(path) {
        Ok(content) => content,
        Err(error) => {
            // What: `NotFound` means the file is absent, which answers empty text.
            // Why:  A timing record the wrapper has not written is not an error.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error.code === 'ENOENT') return '';
            // ```
            if error.kind() == std::io::ErrorKind::NotFound {
                // What: `String::new()` allocates an empty owned string.
                // Why:  The caller receives no text for an absent file.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return '';
                // ```
                return Ok(String::new());
            }
            // What:
            //  The refusal names the path and the captured sentence, wrapping the error in `Err`.
            // Why:
            //  A directory or unreadable file is reported rather than mistaken for absence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeGateError(`the file ${path} is there and could not be read: ${String(error)}`);
            // ```
            return Err(InstallationGateError::new(format!(
                "the file {} is there and could not be read: {error}",
                path.display()
            )));
        }
    };
    // What:
    //  `String::from_utf8_lossy(&bytes)` decodes the borrowed bytes into text,
    //  replacing malformed sequences with U+FFFD.
    // Why:
    //  The captured Node read decodes UTF-8 without throwing on bad bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bytes.toString('utf8');
    // ```
    let decoded: std::borrow::Cow<'_, str> = String::from_utf8_lossy(&bytes);
    // What: `.into_owned()` yields an owned `String` from the borrowed-or-owned Cow.
    // Why:
    //  The bytes vector is about to be dropped while the returned text remains.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return decoded;
    // ```
    return Ok(decoded.into_owned());
}
