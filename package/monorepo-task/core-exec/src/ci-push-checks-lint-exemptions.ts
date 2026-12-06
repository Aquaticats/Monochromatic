/**
 The two blocked families of findings the push-checks lint check stops counting, and the status the check decides for
 itself from the linter's own JSONL.

 `monochromatic-lint` prints one compact JSON object per finding on standard output and ends with a status of its own
 (`package/linter/monochromatic-lint/src/diagnostic.rs` for the line, `run_output.rs` for the status). The step reads
 those lines, still prints them, and answers with the status this module decides, so that a finding the project has
 decided to carry cannot turn a commit red.

 The owner's decision of 2026-12-06T18:54Z, "Exempt the two (Recommended)", names exactly two families and no others:
 a `core/processing-failure` from `rust/avoidable-closure` while Dylint cannot compile on the toolchain the lock pins, and
 `package/git-policy/cli`'s `rust/folder-uses-links` and `rust/max-lines` findings until the crate split. Everything else
 must be zero. Each family is one record here, with the condition that matches it, the record that decides it, and what
 removes it, and every run prints all three beside the count it absorbed.

 A run whose findings cannot be read is a failure: a linter that crashed, printed something that is not a finding, or
 reported a processing failure it printed no finding for is never read as a pass.

 @module
 */

//region One finding as the linter prints it

/**
 One finding, as much of the linter's own JSONL record as the check reads.
 */
export type LintFinding = {
  /**
   The rule's code, or `core/processing-failure` for a package the linter could not check.
   */
  readonly code: string;
  /**
   `error` or `warn`; only an error finding can fail this check.
   */
  readonly severity: string;
  /**
   The repository-relative path the finding is about.
   */
  readonly filename: string;
  /**
   The finding's own sentence, which is what tells one processing failure from another.
   */
  readonly message: string;
};

/**
 The severity the linter gives a finding that does not fail a run
 (`Severity` in `package/linter/monochromatic-lint/src/diagnostic.rs`).
 */
const WARNING_SEVERITY = 'warn';

/**
 The severity the linter gives a finding that fails a run.
 */
const ERROR_SEVERITY = 'error';

/**
 The two severities a finding's line may carry, exactly; anything else is output this step cannot read.
 */
const SEVERITIES: ReadonlySet<string> = new Set([
  ERROR_SEVERITY,
  WARNING_SEVERITY,
],);

/**
 The code the linter gives a package it could not check.
 */
const PROCESSING_FAILURE_CODE = 'core/processing-failure';

/**
 How much of an unreadable line the failure names, so a message that quotes one stays a line a reader can read.
 */
const QUOTED_LINE_LIMIT = 200;

/**
 The linter printed something the check cannot read as a finding, so nothing about the run can be concluded.

 A crash, a line that is not JSON, and a JSON line without the four fields every finding carries all end here: a run whose
 output cannot be read is a failure, never a pass with no findings.
 */
export class LintOutputError extends Error {
  /**
   Creates the failure.

   @param message - which line, why it is not a finding, and what began it
   */
  public constructor(message: string,) {
    super(message,);
    this.name = 'LintOutputError';
  }
}

/**
 Reads one line as a finding.

 @param line - the line, without its line break

 @param number - the line's place in the output, counted from 1

 @returns the finding

 @throws {@link LintOutputError} When the line is not JSON, or is JSON without the four fields a finding carries

 @example
 ```ts
 const finding = findingOf({ line: '{"code":"rust/max-lines",...}', number: 1 });
 ```
 */
function findingOf({
  line,
  number,
}: {
  readonly line: string;
  readonly number: number;
},): LintFinding {
  /**
   What the line parsed as, which is nothing a finding can be until it passes the check below.
   */
  const parsed: unknown = parsedLineOf({
    line,
    number,
  },);
  if (!isFindingFields(parsed,)) {
    /**
     How the unreadable line began, which a reader needs to find it in the log above.
     */
    const quoted = quotedOf({ line, },);
    throw new LintOutputError(
      `The linter's output line ${String(number,)} is not a finding: it carries no code, severity, filename and message that are all strings. The line began: ${quoted}`,
    );
  }
  if (!SEVERITIES.has(parsed.severity,)) {
    /**
     How the unreadable line began, which a reader needs to find it in the log above.
     */
    const quoted = quotedOf({ line, },);
    throw new LintOutputError(
      `The linter's output line ${String(number,)} carries the severity "${parsed.severity}", which the linter never prints (${[...SEVERITIES,].join(' and ',)}), so this step cannot tell whether the finding fails the check. The line began: ${quoted}`,
    );
  }
  return {
    code: parsed.code,
    severity: parsed.severity,
    filename: parsed.filename,
    message: parsed.message,
  };
}

/**
 Parses one line of the linter's output.

 @param line - the line, without its line break

 @param number - the line's place in the output, counted from 1

 @returns what the line parsed as, which may be anything JSON holds

 @throws {@link LintOutputError} When the line is not JSON

 @example
 ```ts
 const parsed = parsedLineOf({ line: '{"code":"rust/max-lines"}', number: 1 });
 ```
 */
function parsedLineOf({
  line,
  number,
}: {
  readonly line: string;
  readonly number: number;
},): unknown {
  try {
    return JSON.parse(line,);
  }
  catch (error) {
    /**
     How the unreadable line began, which a reader needs to find it in the log above.
     */
    const quoted = quotedOf({ line, },);
    throw new LintOutputError(
      `The linter's output line ${String(number,)} is not JSON (${String(error,)}), so this step cannot read its findings. The line began: ${quoted}`,
    );
  }
}

/**
 Cuts a line down to the part a failure message quotes.

 @param line - the line the linter printed

 @returns the line's first {@link QUOTED_LINE_LIMIT} characters

 @example
 ```ts
 const quoted = quotedOf({ line: 'error: could not compile' });
 ```
 */
function quotedOf({ line, }: { readonly line: string; },): string {
  return line.slice(
    0,
    QUOTED_LINE_LIMIT,
  );
}

/**
 What a finding's line carries, once it is known to be a finding.

 It is the four fields, and the parsed line's other keys are left out.
 */
type FindingFields = {
  /**
   The rule's code.
   */
  readonly code: string;
  /**
   The finding's severity.
   */
  readonly severity: string;
  /**
   The file the finding is about.
   */
  readonly filename: string;
  /**
   The finding's own sentence.
   */
  readonly message: string;
};

/**
 Tells whether a parsed line is a finding the check can read.

 @param parsed - what one line of the linter's output parsed as

 @returns true when the line carries all four fields as strings

 @example
 ```ts
 const readable = isFindingFields(parsed);
 ```
 */
function isFindingFields(parsed: unknown,): parsed is FindingFields {
  if (((typeof parsed) !== 'object') || (parsed === null))
    return false;
  /**
   The four keys a finding's line carries, which must each hold a string.
   */
  const keys = [
    'code',
    'severity',
    'filename',
    'message',
  ];
  return keys.every(function isString(key,) {
    /**
     What the line carries under this key.
     */
    const held: unknown = Reflect.get(
      parsed,
      key,
    );
    return (typeof held) === 'string';
  },);
}

/**
 Reads the findings one linter run printed.

 @param text - the linter's standard output

 @returns one finding per line, in the order the linter printed them, without the empty tail a run ends with

 @throws {@link LintOutputError} When a line is not JSON, or is JSON without the four fields a finding carries

 @example
 ```ts
 const findings = findingsOf({ text: linterOutput });
 ```
 */
export function findingsOf({ text, }: { readonly text: string; },): readonly LintFinding[] {
  /**
   The findings read so far, in the order the linter printed them.
   */
  const findings: LintFinding[] = [];
  /**
   The output's lines, the last of which is empty when the run ended with a line break.
   */
  const lines = text.split('\n',);
  for (const [index, line] of lines.entries()) {
    if (line === '')
      continue;
    findings.push(findingOf({
      line,
      number: index + 1,
    },),);
  }
  return findings;
}

//endregion One finding as the linter prints it

//region The two blocked families

/**
 What one family's findings are told apart by.
 */
export type ExemptionCondition =
  | {
    /**
     The finding's message is the linter's own sentence for one rule, and the rest of it says which failure.
     */
    readonly kind: 'message-starts-with';
    /**
     The exact opening of the message, which names one rule and never another.
     */
    readonly text: string;
  }
    | {
      /**
       The finding's file is under one package, because the debt is that package's.
       */
      readonly kind: 'path-starts-with';
      /**
       The exact package path the finding's file must start with.
       */
      readonly text: string;
    };

/**
 One family of findings the check stops counting, with everything a reader needs to decide whether it may go.
 */
export type LintExemption = {
  /**
   What the family is, in the words the log prints every run.
   */
  readonly name: string;
  /**
   The finding codes this family covers, exactly; a code it does not name is never exempted.
   */
  readonly codes: readonly string[];
  /**
   The condition every finding of this family meets, and nothing else does.
   */
  readonly condition: ExemptionCondition;
  /**
   The records that decide the family, whose paths name why it exists.
   */
  readonly records: readonly string[];
  /**
   What removes the family, which is the event that makes its findings fixable.
   */
  readonly removeWhen: string;
};

/**
 The two families the owner's decision of 2026-12-06T18:54Z exempts, and no others.

 The first is `dylint_linting` 6.4.0 not compiling on the nightly `toolchain.lock.json` pins
 (`package/linter/monochromatic-lint-closure/README.md`), measured on 2026-11-29
 (`package/linter/monochromatic-lint/doc/dylint-on-this-machine-2026-11-29/README.md`). The linter's own sentence for it is
 built at `package/linter/monochromatic-lint/src/closure_step_package.rs:227`, and no other rule's failure carries it.

 The second is the git wrapper's layout debt: uses inside loops the allow list may not record, and files over the line
 budget whose split the crate split owns
 (`package/git-policy/cli/doc/the-lint-debt-this-package-still-carries-2026-12-06-and-what-blocks-each-family.md`), merged
 red by the owner's answer of 2026-11-28 "Merge red, untangle later"
 (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`), with the untangling in
 `doc/planning/cli-git-source-layout-target-tree.md`.
 */
export const LINT_EXEMPTIONS: readonly LintExemption[] = [
  {
    name: 'the closure rule cannot build its Dylint driver on the locked nightly',
    codes: [PROCESSING_FAILURE_CODE,],
    condition: {
      kind: 'message-starts-with',
      text: 'rust/avoidable-closure could not check this package:',
    },
    records: [
      'package/linter/monochromatic-lint-closure/README.md',
      'package/linter/monochromatic-lint/doc/dylint-on-this-machine-2026-11-29/README.md',
    ],
    removeWhen: 'an upstream cargo-dylint release compiles on the nightly toolchain.lock.json names',
  },
  {
    name: 'the git wrapper keeps its folder loops and long files until the crate split',
    codes: [
      'rust/folder-uses-links',
      'rust/max-lines',
    ],
    condition: {
      kind: 'path-starts-with',
      text: 'package/git-policy/cli/',
    },
    records: [
      'package/git-policy/cli/doc/the-lint-debt-this-package-still-carries-2026-12-06-and-what-blocks-each-family.md',
      'doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md',
      'doc/planning/cli-git-source-layout-target-tree.md',
    ],
    removeWhen: 'the crate split of package/git-policy/cli lands',
  },
];

/**
 Tells whether one family covers one finding, by its code and its condition together.

 @param exemption - the family

 @param finding - the finding the linter printed

 @returns true only when the family names the finding's code and the finding meets its condition

 @example
 ```ts
 const covered = exemptionCovers({ exemption: LINT_EXEMPTIONS[0], finding });
 ```
 */
function exemptionCovers({
  exemption,
  finding,
}: {
  readonly exemption: LintExemption;
  readonly finding: LintFinding;
},): boolean {
  /**
   The codes this family covers, which the finding's code must be one of.
   */
  const { codes } = exemption;
  if (!codes.includes(finding.code,))
    return false;
  /**
   The condition this family states, which the finding must meet as it is written.
   */
  const { condition } = exemption;
  /**
   The message the finding carries, which a message condition reads.
   */
  const { message } = finding;
  /**
   The file the finding is about, which a path condition reads instead.
   */
  const { filename } = finding;
  return condition.kind === 'message-starts-with'
    ? message.startsWith(condition.text,)
    : filename.startsWith(condition.text,);
}

/**
 Finds which family a finding belongs to.

 @param finding - the finding the linter printed

 @returns the family's place in {@link LINT_EXEMPTIONS}, or `-1` when no family covers it

 @example
 ```ts
 const place = exemptionIndexOf({ finding }); // 0 for the closure rule's processing failure
 ```
 */
export function exemptionIndexOf({ finding, }: { readonly finding: LintFinding; },): number {
  return LINT_EXEMPTIONS.findIndex(function covers(exemption,) {
    return exemptionCovers({
      exemption,
      finding,
    },);
  },);
}

/**
 Says what one family covers, in the words of its own condition.

 @param exemption - the family

 @returns the sentence's predicate, without a closing period

 @example
 ```ts
 const text = conditionTextOf({ exemption: LINT_EXEMPTIONS[0] });
 ```
 */
function conditionTextOf({ exemption, }: { readonly exemption: LintExemption; },): string {
  /**
   The condition this family states.
   */
  const { condition } = exemption;
  /**
   The field of a finding this family's condition reads.
   */
  const field = condition.kind === 'message-starts-with' ? 'message' : 'file';
  /**
   The codes this family covers.
   */
  const { codes } = exemption;
  /**
   Those codes as one sentence's worth of text.
   */
  const codesText = codes.join(' and ',);
  return `${codesText} whose ${field} starts with "${condition.text}"`;
}

/**
 Says what one family absorbed, the records that decide it and what removes it.

 @param exemption - the family

 @param absorbed - how many findings it absorbed in this run

 @returns the family's lines, in the order the step says them

 @example
 ```ts
 const lines = blockOf({ exemption: LINT_EXEMPTIONS[0], absorbed: 1 });
 ```
 */
function blockOf({
  exemption,
  absorbed,
}: {
  readonly exemption: LintExemption;
  readonly absorbed: number;
},): readonly string[] {
  /**
   The records that decide this family.
   */
  const { records } = exemption;
  /**
   Those records as one sentence's worth of text.
   */
  const recordsText = records.join(', ',);
  return [
    absorbed === 0
      ? `Lint exemption, ${exemption.name}: absorbed no finding, so it may be due for removal`
      : `Lint exemption, ${exemption.name}: absorbed ${String(absorbed,)} finding(s)`,
    `  It covers ${conditionTextOf({ exemption, },)}.`,
    `  Record: ${recordsText}.`,
    `  Remove when: ${exemption.removeWhen}.`,
  ];
}

/**
 Says, for each family, what it absorbed, the records that decide it and what removes it.

 @param absorbedCounts - how many findings each family absorbed, in the order of {@link LINT_EXEMPTIONS}

 @returns the lines, in the order the step says them

 @example
 ```ts
 const lines = exemptionLinesOf({ absorbedCounts: [1, 50] });
 ```
 */
export function exemptionLinesOf({ absorbedCounts, }: { readonly absorbedCounts: readonly number[]; },): readonly string[] {
  /**
   One block of lines per family, the count and the three things a reader needs to decide its future.
   */
  const blocks = LINT_EXEMPTIONS.map(function placeOf(exemption,) {
    /**
     How many findings this family absorbed in this run.
     */
    const absorbed = absorbedCounts[LINT_EXEMPTIONS.indexOf(exemption,)] ?? 0;
    return blockOf({
      exemption,
      absorbed,
    },);
  },);
  return blocks.flat();
}

//endregion The two blocked families

//region The status the check decides

/**
 The linter's own status for `rust/avoidable-closure` left out because its Dylint driver is missing
 (`DRIVER_GAP_STATUS` in `package/linter/monochromatic-lint/src/run_output.rs`).

 It is not an exemption: the two families cover a rule that ran and failed, never a rule that never ran, and the owner's
 answer of 2026-11-29 gives that cause a status so no run reads a lint that checked nothing as a pass.
 */
export const CLOSURE_DRIVER_GAP_STATUS = 3;

/**
 The statuses a linter ends with when it completed a lint and printed its findings
 (`exit_status` in `package/linter/monochromatic-lint/src/run_output.rs`): nothing to report, an error finding or too many
 warnings, and a package it could not check.
 */
const COMPLETED_STATUSES: ReadonlySet<number> = new Set([
  0,
  1,
  2,
],);

/**
 The linter's own status for a package it could not check, which is one of the completed statuses above.
 */
const PROCESSING_FAILURE_STATUS_OF_LINTER = 2;

/**
 The status this check answers when an error finding is outside every exemption, which is the status the linter gives an
 error finding of its own.
 */
const FINDINGS_OUTSIDE_STATUS = 1;

/**
 How many of the findings outside the exemptions the failure line names, so a reader has a place to look above it in a log
 that already printed every one of them.
 */
const NAMED_FINDING_LIMIT = 5;

/**
 What the check decides, and the lines it says about it.
 */
export type LintJudgement = {
  /**
   The status the check ends with: 0 when nothing outside the exemptions is an error.
   */
  readonly status: number;
  /**
   The lines the step says to standard output, before its own ending.
   */
  readonly lines: readonly string[];
  /**
   The lines the step says to standard error, which are the reasons a run fails.
   */
  readonly errorLines: readonly string[];
};

/**
 Names findings for a failure line.

 @param findings - the findings outside every exemption

 @returns one `code path` per finding, the first few only, and how many were left unnamed

 @example
 ```ts
 const text = namedOf({ findings: outside }); // 'rust/max-lines a.rs'
 ```
 */
function namedOf({ findings, }: { readonly findings: readonly LintFinding[]; },): string {
  /**
   The findings this line names.
   */
  const named = findings.slice(
    0,
    NAMED_FINDING_LIMIT,
  );
  /**
   The named ones as `code path`, so a long list stays one readable line.
   */
  const namedText = named
    .map(function textOf(finding,) {
      return `${finding.code} ${finding.filename}`;
    },)
    .join('; ',);
  return findings.length > named.length ? `${namedText}; and ${String(findings.length - named.length,)} more` : namedText;
}

/**
 Escapes text for the data of a GitHub Actions command, so no value can end the command or start another line.

 A workflow command ends at a line break, and GitHub reads `%`, a carriage return and a line feed in its data as `%25`,
 `%0D` and `%0A`. A finding's file name is the linter's own text, so a name holding either character must not reach the
 log as two lines.

 @param text - text to place inside an `::error::` command

 @returns the text with those three sequences encoded

 @example
 ```ts
 const data = annotationDataOf({ text: 'a\nb' }); // 'a%0Ab'
 ```
 */
function annotationDataOf({ text, }: { readonly text: string; },): string {
  return text
    .replaceAll(
    '%',
    '%25',
    )
    .replaceAll(
    '\r',
    '%0D',
    )
    .replaceAll(
    '\n',
    '%0A',
    );
}

/**
 Decides the check's status from what the linter printed and the status it ended with.

 @param linterStatus - the status the linter ended with

 @param findings - the findings it printed, as {@link findingsOf} read them

 @returns the status, the lines that say what each family absorbed, and the reason when the run fails

 @example
 ```ts
 const judgement = judgementOf({ linterStatus: 2, findings });
 ```
 */
export function judgementOf({
  linterStatus,
  findings,
}: {
  readonly linterStatus: number;
  readonly findings: readonly LintFinding[];
},): LintJudgement {
  /**
   How many findings each family absorbed, in the order of {@link LINT_EXEMPTIONS}.
   */
  const absorbedCounts = LINT_EXEMPTIONS.map(function countOf(exemption,) {
    return findings
      .filter(function belongs(finding,) {
        return exemptionCovers({
          exemption,
          finding,
        },);
      },)
      .length;
  },);
  /**
   The error findings no family covers, which are what fails the check.
   */
  const outside = findings.filter(function isOutside(finding,) {
    return (finding.severity === ERROR_SEVERITY) && (exemptionIndexOf({ finding, },) < 0);
  },);
  /**
   How many processing failures the linter printed at all, which its status 2 promises it did.
   */
  const processingFailures = findings
    .filter(function isProcessingFailure(finding,) {
      return finding.code === PROCESSING_FAILURE_CODE;
    },)
    .length;
  /**
   The lines that say what each family absorbed, which every run prints.
   */
  const lines = exemptionLinesOf({ absorbedCounts, },);
  if (linterStatus === CLOSURE_DRIVER_GAP_STATUS) {
    return {
      status: CLOSURE_DRIVER_GAP_STATUS,
      lines,
      errorLines: [
        `::error::The linter ended with status ${String(CLOSURE_DRIVER_GAP_STATUS,)}, which means it left rust/avoidable-closure out because its Dylint driver is missing. That rule is not one of the exemptions: they cover findings it printed, never a rule that never ran. Build the driver, or give this job the Rust toolchain and the rust-src component the closure rule reads.`,
      ],
    };
  }
  if (!COMPLETED_STATUSES.has(linterStatus,)) {
    return {
      status: linterStatus,
      lines,
      errorLines: [
        `::error::The linter ended with status ${String(linterStatus,)}, which is no completed lint (${[...COMPLETED_STATUSES,].join(', ',)}), so this step cannot conclude anything about the files it read.`,
      ],
    };
  }
  if (outside.length > 0) {
    return {
      status: FINDINGS_OUTSIDE_STATUS,
      lines,
      errorLines: [
        `::error::The lint printed ${String(findings.length,)} finding(s); ${String(outside.length,)} error finding(s) are outside the two exemptions, so this check fails. They are: ${annotationDataOf({ text: namedOf({ findings: outside, },), },)}.`,
      ],
    };
  }
  if ((linterStatus === PROCESSING_FAILURE_STATUS_OF_LINTER) && (processingFailures === 0)) {
    return {
      status: PROCESSING_FAILURE_STATUS_OF_LINTER,
      lines,
      errorLines: [
        `::error::The linter ended with status ${String(PROCESSING_FAILURE_STATUS_OF_LINTER,)}, which says a package could not be checked, and printed no processing failure for it, so this step cannot read why.`,
      ],
    };
  }
  if ((linterStatus === FINDINGS_OUTSIDE_STATUS) && (findings.length === 0)) {
    return {
      status: FINDINGS_OUTSIDE_STATUS,
      lines,
      errorLines: [
        `::error::The linter ended with status ${String(FINDINGS_OUTSIDE_STATUS,)}, which says it printed an error finding, and printed no finding at all, so this step cannot read what it failed on.`,
      ],
    };
  }
  return {
    status: 0,
    lines: [
      ...lines,
      `The lint printed ${String(findings.length,)} finding(s), none of them an error finding outside the two exemptions, so this check passes`,
    ],
    errorLines: [],
  };
}

//endregion The status the check decides
