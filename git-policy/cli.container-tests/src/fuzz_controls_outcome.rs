//! What:
//!  Reading the nextest result lines and judging what one generator-control run observed.
//! Why:
//!  The planted controls need the failed test names and pass count from one combined output,
//!  and a defect counts as noticed only when the run failed and named a failing test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { controls, type ControlsOutcome } from './running-the-generator-controls-in-a-copy.ts';
//! ```

/// What:
///  `javascript_trimmed` removes the same whitespace as JavaScript's `String.prototype.trim`.
///  Its sibling `str::trim` trims U+0085 instead of U+FEFF,
///  so a captured nextest line can disagree.
/// Why:
//  `resultLines` trims every line with the JavaScript rule before its prefix check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line.trim();
/// ```
use monochromatic_javascript_text::trim_javascript as javascript_trimmed;

/// What:
///  `NextestResultKind` names the two result line prefixes the reader counts.
///  `Fail` and `Pass` replace a plain `&str` keyword so only those two exist.
/// Why:
///  A caller cannot ask for an unrelated keyword by mistake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Keyword = 'FAIL' | 'PASS';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NextestResultKind {
    /// A failed test line,
    /// including `FAIL + LEAK`.
    Fail,
    /// A passing test line.
    Pass,
}

/// What:
///  `impl NextestResultKind` answers the nextest keyword word (`FAIL` or `PASS`) for one result kind.
/// Why:
///  `result_lines_of` takes the word to match from the kind rather than from a guessed string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// kind === 'failed' ? 'FAIL' : 'PASS';
/// ```
impl NextestResultKind {
    /// What:
    ///  Return the word nextest prints for this result kind.
    /// Why:
    ///  The reader checks the word followed by one space at the start of a trimmed line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// keyword; // 'FAIL' or 'PASS'
    /// ```
    fn word(&self) -> &'static str {
        // What: Match the two enum variants to their printed word.
        // Why:  The prefix check uses the exact uppercase word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return kind === 'fail' ? 'FAIL' : 'PASS';
        // ```
        match self {
            NextestResultKind::Fail => {
                return "FAIL";
            }
            NextestResultKind::Pass => {
                return "PASS";
            }
        }
    }
}

/// What:
///  `ControlsOutcome` is what one generator-control run reported.
///  `status` is `None` when a signal ended the run,
///  and `failed` keeps distinct test names in first-seen order.
/// Why:
///  The planted run judges notice from `status` and `failed`,
///  and the captured fixtures compare all four fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ControlsOutcome = {
///   readonly status?: number;
///   readonly failed: readonly string[];
///   readonly passed: number;
///   readonly output: string;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ControlsOutcome {
    /// Exit status,
    /// absent when a signal ended the run.
    pub status: Option<i32>,
    /// Distinct failing test names in output order.
    pub failed: Vec<String>,
    /// Count of passing result lines.
    pub passed: usize,
    /// Standard output,
    /// one line feed and standard error concatenated.
    pub output: String,
}

/// What:
///  `result_lines_of` selects trimmed lines that start with the kind's word and a space
///  and hold an opening bracket.
///  The returned `Vec<String>` owns copies of the trimmed slices
///  because the caller keeps them after the output text moves into the outcome.
/// Why:
///  nextest prints `FAIL [ ...` and `PASS [ ...`,
///  and a near-miss line without a bracket is ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resultLines({ output, keyword }) {
///   return output.split('\n').map((line) => line.trim())
///     .filter((line) => line.startsWith(`${keyword} `) && line.includes('['));
/// }
/// ```
pub fn result_lines_of(
    output: &str,
    kind: NextestResultKind,
) -> Vec<String> {
    // What: `prefix` is the result word followed by one space.
    // Why:  A word ending another word must not start a result line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefix = `${keyword} `;
    // ```
    let prefix: String = format!("{} ", kind.word());
    // What: `lines` collects the matching trimmed lines in output order.
    // Why:  The failed names and pass count keep source order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: string[] = [];
    // ```
    let mut lines: Vec<String> = Vec::<String>::new();
    // What: Split on line feed, as JavaScript's split does.
    // Why:  A trailing line feed produces a final empty piece that is filtered out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const rawLine of output.split('\n')) { ... }
    // ```
    for raw_line in output.split('\n') {
        // What: `line` is the raw line without surrounding JavaScript whitespace.
        // Why:  nextest indents result lines and the trim exposes the word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const line = rawLine.trim();
        // ```
        let line: &str = javascript_trimmed(raw_line);
        // What: Keep a line with the result prefix and an opening bracket.
        // Why:  An ordinary message or bracketless near miss is not a result line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (line.startsWith(prefix) && line.includes('[')) lines.push(line);
        // ```
        if line.starts_with(prefix.as_str()) && line.contains('[') {
            // What: Clone the kept trimmed line into the owned result list.
            // Why:  The output text may be moved while this list stays.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // lines.push(line);
            // ```
            lines.push(line.to_string());
        }
    }
    // What: Return the selected trimmed lines.
    // Why:  The parse step takes failed names from them and counts passing ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines;
    // ```
    return lines;
}

/// What:
///  `parse_controls_outcome` builds the outcome from one run's status and both streams.
///  It joins the streams with one line feed,
///  collects distinct failing test names and counts passing result lines from the join.
/// Why:
///  The TypeScript `controls` function reports those fields and tests compare them with the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseControlsOutcome(status: number | undefined, stdout: string, stderr: string): ControlsOutcome {
///   const output = `${stdout}\n${stderr}`;
///   const failedNames = resultLines({ output, keyword: 'FAIL' })
///     .map((line) => line.slice(line.lastIndexOf(' ') + 1));
///   return { ...(status === undefined ? {} : { status }), failed: [...new Set(failedNames)],
///     passed: resultLines({ output, keyword: 'PASS' }).length, output };
/// }
/// ```
pub fn parse_controls_outcome(
    status: Option<i32>,
    stdout: &str,
    stderr: &str,
) -> ControlsOutcome {
    // What: `output` joins both streams with exactly one line feed.
    // Why:  The result-line scan reads this combined text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = `${stdout}\n${stderr}`;
    // ```
    let mut output: String = String::from(stdout);
    output.push('\n');
    output.push_str(stderr);
    // What: `failed_lines` holds every failing result line, recap repeats included.
    // Why:  Each line's last space-separated word is the test name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failedLines = resultLines({ output, keyword: 'FAIL' });
    // ```
    let failed_lines: Vec<String> = result_lines_of(output.as_str(), NextestResultKind::Fail);
    // What: `failed` collects distinct test names in first-seen order.
    // Why:  nextest repeats failures in its closing recap, and the outcome lists each once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failed: string[] = [];
    // ```
    let mut failed: Vec<String> = Vec::<String>::new();
    for line in &failed_lines {
        // What: `name` is the text after the line's last space.
        // Why:  The test name ends the nextest result line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = line.slice(line.lastIndexOf(' ') + 1);
        // ```
        let name: String = match line.rfind(' ') {
            Some(index) => String::from(&line[index + 1..]),
            None => line.clone(),
        };
        // What: Add the name only when no earlier failure line named it.
        // Why:  Set insertion order keeps the first occurrence's position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!failed.includes(name)) failed.push(name);
        // ```
        if !failed.contains(&name) {
            failed.push(name);
        }
    }
    // What: Count the passing result lines in the combined output.
    // Why:  The baseline check needs at least one passing control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const passed = resultLines({ output, keyword: 'PASS' }).length;
    // ```
    let passed: usize = result_lines_of(output.as_str(), NextestResultKind::Pass).len();
    // What: Return the four-field outcome record.
    // Why:  Callers inspect status, failed names, pass count and output together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ...(status === undefined ? {} : { status }), failed, passed, output };
    // ```
    return ControlsOutcome {
        status,
        failed,
        passed,
        output,
    };
}

/// What:
///  `controls_noticed` tells whether a run noticed a planted defect.
///  A run with no status (ended by a signal) is not status zero,
///  and it needs at least one failing name.
/// Why:
///  A compile error or empty failure list is not an observation that a control noticed the defect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noticed = (run.status !== 0) && (run.failed.length > 0);
/// ```
pub fn controls_noticed(outcome: &ControlsOutcome) -> bool {
    // What: Check both the status condition and the failed-name condition.
    // Why:  The TypeScript expression requires both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return outcome.status !== 0 && outcome.failed.length > 0;
    // ```
    return outcome.status != Some(0) && !outcome.failed.is_empty();
}
