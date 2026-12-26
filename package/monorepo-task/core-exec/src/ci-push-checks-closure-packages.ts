/**
 The judgement of the closure rule check of `.github/workflows/push-checks.yml`: what one package's linter run must
 print to pass, and what makes it red.

 The linter runs over one package folder with the repository's own configuration, and the check reads from its output
 only findings of `rust/avoidable-closure` and runs that cannot be trusted: an unreadable output, a processing failure,
 a gap of the closure rule, and a status other than the linter's own finding statuses. Another rule's finding is the
 business of the step that lints the changed files. A package whose closure finding has error severity, or whose output
 names the rule as skipped or unable to run, turns the check red, even when the linter itself ended with status 0.

 @module
 */

import {
  ERROR_SEVERITY,
  findingsOf,
  type LintFinding,
  LintOutputError,
  PROCESSING_FAILURE_CODE,
  WARNING_SEVERITY,
} from './ci-push-checks-lint-findings.ts';
import {
  type CargoProgramAnswer,
  type CargoProgramRunner,
} from './cargo-fetch-locked-package.ts';

//region The words the check reads

/**
 The closure rule's code, which names a gap line on standard error and a skip finding on standard output.
 */
export const CLOSURE_RULE_CODE = 'rust/avoidable-closure';

//endregion The words the check reads

//region What the check runs

/**
 What one program this check starts answered.
 */
export type ClosureProgramAnswer = CargoProgramAnswer;

/**
 What runs one program for this check.

 Injection is how the tests reach the check without a checkout, a Cargo cache or a linter.
 */
export type ClosureProgramRunner = CargoProgramRunner;

/**
 Where the step's lines go.
 */
export type ClosureCheckPrinter = (line: string,) => void;

//endregion What the check runs

//region Judging one package's output

/**
 Whether one line names the closure rule as skipped or unable to run.

 @param line - one line of the linter's output

 @returns whether the line is a gap of the closure rule

 @example
 ```ts
 isClosureRuleGapLine('monochromatic-lint: rust/avoidable-closure could not run: missing driver'); // true
 ```
 */
function isClosureRuleGapLine(line: string,): boolean {
  if (!line.includes(CLOSURE_RULE_CODE,)) return false;
  return line.includes('could not run',) || line.includes('skipped',);
}

/**
 What judging one package's linter run answered.
 */
export type ClosureRunJudgement = {
  /**
   Why this package is red, or an empty string when it is clean.
   */
  readonly problem: string;
  /**
   How many `rust/avoidable-closure` findings the linter printed at warning severity.
   */
  readonly warnings: number;
};

/**
 Why a linter status does not describe a completed run this check can read.

 The linter ends 0 for a clean run, 1 when it printed an error finding of any rule, 2 for a processing failure, and 3
 when it left the closure rule out because its driver is missing. A status of 1 from another rule's error is the other
 step's business and is not this check's; every other status, and a 1 with no finding printed, is a run that cannot be
 trusted.

 @param status - the linter's exit status

 @param findings - the findings its output carried

 @returns the red reason, or an empty string for a status this check can read

 @example
 ```ts
 const problem = statusProblemOf({ status: 0, findings: [] }); // ''
 ```
 */
function statusProblemOf({
  status,
  findings,
}: {
  readonly status: number;
  readonly findings: readonly LintFinding[];
},): string {
  if (status === 0) return '';
  if ((status === 1) && (findings.length > 0)) return '';
  if (status === 1) return 'the linter ended with status 1 and printed no finding';
  return `the linter ended with status ${String(status,)}`;
}

/**
 The reason one package's linter run is red and its closure warning count.

 The linter's status alone is never trusted: it ends 0 when a package's own prerequisite is skipped, and prints the
 skip as a warning finding or names the rule as unable to run on standard error. A processing failure, an error finding
 of `rust/avoidable-closure`, a gap line of the rule, an unreadable output, and a status that is no completed lint turn
 the package red. Findings of other rules are left to the step that lints the changed files; the closure rule's own
 warning findings are counted and pass.

 @param answer - what the linter printed and its status

 @returns the red reason and the closure warning count

 @example
 ```ts
 const judgement = closureRunJudgementOf({ answer: { status: 0, stdout: '', stderr: '' } });
 ```
 */
export function closureRunJudgementOf({ answer, }: { readonly answer: ClosureProgramAnswer; },): ClosureRunJudgement {
  /**
   The findings the linter printed, or why its output cannot be read.
   */
  const read = findingsOrReason({ answer, },);
  if (!read.present) {
    return {
      problem: read.reason,
      warnings: 0,
    };
  }
  /**
   Every finding the linter printed for the closure rule.
   */
  const closureFindings = read.findings
    .filter(function isClosure(finding,) {
      return finding.code === CLOSURE_RULE_CODE;
    },);
  /**
   Every processing failure the linter printed, of any rule.
   */
  const processingFailures = read.findings
    .filter(function isProcessingFailure(finding,) {
      return finding.code === PROCESSING_FAILURE_CODE;
    },);
  if (processingFailures.length > 0) {
    /**
     The first processing failure, as code and file.
     */
    const [first,] = processingFailures;
    return {
      problem: `the linter reported ${String(processingFailures.length,)} processing failure finding(s), first ${first?.code ?? ''} at ${first?.filename ?? ''}`,
      warnings: 0,
    };
  }
  /**
   Every error finding the closure rule printed.
   */
  const closureErrors = closureFindings
    .filter(function isError(finding,) {
      return finding.severity === ERROR_SEVERITY;
    },);
  if (closureErrors.length > 0) {
    /**
     The first error finding, as code and file.
     */
    const [first,] = closureErrors;
    return {
      problem: `the linter printed ${String(closureErrors.length,)} ${CLOSURE_RULE_CODE} error finding(s), first ${first?.code ?? ''} at ${first?.filename ?? ''}`,
      warnings: 0,
    };
  }
  for (const finding of closureFindings) {
    if (isClosureRuleGapLine(finding.message,)) {
      return {
        problem: `the closure rule reported a gap: ${finding.message}`,
        warnings: 0,
      };
    }
  }
  for (const line of answer.stderr
    .split('\n',)) {
    if (!isClosureRuleGapLine(line,)) continue;
    return {
      problem: `the closure rule reported a gap: ${line.trim()}`,
      warnings: 0,
    };
  }
  /**
   Why the linter's status cannot be read, or an empty string when it can.
   */
  const statusProblem = statusProblemOf({
    status: answer.status,
    findings: read.findings,
  },);
  if (statusProblem !== '') {
    return {
      problem: statusProblem,
      warnings: 0,
    };
  }
  /**
   The closure rule's warning findings, which do not turn the check red.
   */
  const warnings = closureFindings
    .filter(function isWarning(finding,) {
      return (finding.severity === WARNING_SEVERITY) && (!isClosureRuleGapLine(finding.message,));
    },)
    .length;
  return {
    problem: '',
    warnings,
  };
}

/**
 The first reason one package's linter run is red, or an empty string when it is clean.

 @param answer - what the linter printed and its status

 @returns the red reason, or an empty string for a clean run

 @example
 ```ts
 const reason = closureRunProblemOf({ answer: { status: 0, stdout: '', stderr: '' } }); // ''
 ```
 */
export function closureRunProblemOf({ answer, }: { readonly answer: ClosureProgramAnswer; },): string {
  /**
   The judgement of this answer.
   */
  const judgement = closureRunJudgementOf({ answer, },);
  return judgement.problem;
}

/**
 What reading a linter run's findings answered.
 */
type ClosureFindingsRead =
  | {
    readonly present: true;
    readonly findings: ReturnType<typeof findingsOf>;
  }
    | {
      readonly present: false;
      readonly reason: string;
    };

/**
 Reads the linter's findings, or answers why its output cannot be read.

 @param answer - what the linter printed

 @returns the findings, or the unreadable-output reason

 @example
 ```ts
 const read = findingsOrReason({ answer });
 ```
 */
function findingsOrReason({ answer, }: { readonly answer: ClosureProgramAnswer; },): ClosureFindingsRead {
  try {
    return {
      present: true,
      findings: findingsOf({ text: answer.stdout, },),
    };
  }
  catch (error) {
    if (error instanceof LintOutputError) {
      return {
        present: false,
        reason: error.message,
      };
    }
    throw error;
  }
}

//endregion Judging one package's output
