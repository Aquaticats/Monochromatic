/**
 The status the push-checks lint check decides from the linter's own JSONL.

 `monochromatic-lint` prints one compact JSON object per finding on standard output and ends with a status of its own
 (`package/linter/monochromatic-lint/src/diagnostic.rs` for the line, `run_output.rs` for the status). The step reads
 those lines, still prints them, and answers with the status this module decides, so that every error finding fails the
 check wherever its file stands.

 A run whose findings cannot be read is a failure: a linter that crashed, printed something that is not a finding, or
 reported a processing failure it printed no finding for is never read as a pass.

 @module
 */

import {
  ERROR_SEVERITY,
  type LintFinding,
  PROCESSING_FAILURE_CODE,
} from './ci-push-checks-lint-findings.ts';
import { annotationDataOf, } from './github-actions-step-support.ts';

export {
  findingsOf,
  LintOutputError,
  type LintFinding,
} from './ci-push-checks-lint-findings.ts';

//region The status the check decides

/**
 The linter's own status for `rust/avoidable-closure` left out because its Dylint driver is missing
 (`DRIVER_GAP_STATUS` in `package/linter/monochromatic-lint/src/run_output.rs`).

 The owner's answer of 2026-11-29 gives that cause a status of its own so no run reads a lint that checked nothing as a
 pass; a rule that never ran is no pass.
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
 The status this check answers when the linter printed an error finding, which is the status the linter gives an error
 finding of its own.
 */
const ERROR_FINDING_STATUS = 1;

/**
 How many of the error findings the failure line names, so a reader has a place to look above it in a log that already
 printed every one of them.
 */
const NAMED_FINDING_LIMIT = 5;

/**
 What the check decides, and the lines it says about it.
 */
export type LintJudgement = {
  /**
   The status the check ends with: 0 when no finding is an error.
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

 @param findings - the error findings the linter printed

 @returns one `code path` per finding, the first few only, and how many were left unnamed

 @example
 ```ts
 const text = namedOf({ findings: errors }); // 'rust/max-lines a.rs'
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
 Decides the check's status from what the linter printed and the status it ended with.

 @param linterStatus - the status the linter ended with

 @param findings - the findings it printed, as `findingsOf` read them

 @returns the status, the line a clean run says, and the reason when the run fails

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
   Every error finding the linter printed, wherever its file stands.
   */
  const errors = findings.filter(function isError(finding,) {
    return finding.severity === ERROR_SEVERITY;
  },);
  /**
   How many processing failures the linter printed at all, which its status 2 promises it did.
   */
  const processingFailures = findings
    .filter(function isProcessingFailure(finding,) {
      return finding.code === PROCESSING_FAILURE_CODE;
    },)
    .length;
  if (linterStatus === CLOSURE_DRIVER_GAP_STATUS) {
    return {
      status: CLOSURE_DRIVER_GAP_STATUS,
      lines: [],
      errorLines: [
        `::error::The linter ended with status ${String(CLOSURE_DRIVER_GAP_STATUS,)}, which means it left rust/avoidable-closure out because its Dylint driver is missing. A rule that never ran is no pass. Build the driver, or give this job the Rust toolchain and the rust-src component the closure rule reads.`,
      ],
    };
  }
  if (!COMPLETED_STATUSES.has(linterStatus,)) {
    return {
      status: linterStatus,
      lines: [],
      errorLines: [
        `::error::The linter ended with status ${String(linterStatus,)}, which is no completed lint (${[...COMPLETED_STATUSES,].join(', ',)}), so this step cannot conclude anything about the files it read.`,
      ],
    };
  }
  if (errors.length > 0) {
    return {
      status: ERROR_FINDING_STATUS,
      lines: [],
      errorLines: [
        `::error::The lint printed ${String(findings.length,)} finding(s); ${String(errors.length,)} error finding(s), so this check fails. They are: ${annotationDataOf({ text: namedOf({ findings: errors, },), },)}.`,
      ],
    };
  }
  if ((linterStatus === PROCESSING_FAILURE_STATUS_OF_LINTER) && (processingFailures === 0)) {
    return {
      status: PROCESSING_FAILURE_STATUS_OF_LINTER,
      lines: [],
      errorLines: [
        `::error::The linter ended with status ${String(PROCESSING_FAILURE_STATUS_OF_LINTER,)}, which says a package could not be checked, and printed no processing failure for it, so this step cannot read why.`,
      ],
    };
  }
  if ((linterStatus === ERROR_FINDING_STATUS) && (findings.length === 0)) {
    return {
      status: ERROR_FINDING_STATUS,
      lines: [],
      errorLines: [
        `::error::The linter ended with status ${String(ERROR_FINDING_STATUS,)}, which says it printed an error finding, and printed no finding at all, so this step cannot read what it failed on.`,
      ],
    };
  }
  return {
    status: 0,
    lines: [
      `The lint printed ${String(findings.length,)} finding(s), none of them an error finding, so this check passes`,
    ],
    errorLines: [],
  };
}

//endregion The status the check decides
