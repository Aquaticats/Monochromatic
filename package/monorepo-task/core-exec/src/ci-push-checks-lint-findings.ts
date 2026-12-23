/**
 Reading one finding from the linter's own JSONL output, and refusing output that is not a finding.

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
export const WARNING_SEVERITY = 'warn';

/**
 The severity the linter gives a finding that fails a run.
 */
export const ERROR_SEVERITY = 'error';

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
export const PROCESSING_FAILURE_CODE = 'core/processing-failure';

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
