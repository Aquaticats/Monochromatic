/**
 Validation and normalization for one call ledger entry.

 @module
 */

import * as v from 'valibot';

import { AdvisorLedgerError, } from './advisor-ledger-error.ts';
import { LedgerEntrySchema, } from './advisor-ledger-schema.ts';
import type {
  AdvisorLedgerEntry,
  AdvisorLedgerEntryInput,
} from './advisor-ledger-types.ts';

//region Helpers

/**
 Name the invalid ledger field from the first validation issue.

 @param issue - first valibot issue for a ledger line

 @returns field name or `entry`

 @example
 ```ts
 issueFieldName(issue); // 'tokens'
 ```
 */
export function issueFieldName(issue: v.BaseIssue<unknown>,): string {
  /**
   Path segments of the issue, absent when the issue names no field.
   */
  const issuePath = issue.path;
  if (issuePath === undefined)
    return 'entry';
  /**
   Last path segment of the issue, naming its nested object key when present.
   */
  const lastSegment = issuePath.at(-1,);
  if ((lastSegment !== undefined) && ('key' in lastSegment))
    return String(lastSegment.key,);
  return 'entry';
}

/**
 Validate one writer input and resolve its time.

 @param filePath - ledger file path named in diagnostics

 @param entry - call entry to validate

 @returns complete validated entry

 @throws {@link AdvisorLedgerError} when a required field has the wrong value

 @example
 ```ts
 normalizeEntry({ filePath, entry });
 ```
 */
export function normalizeEntry(
  {
    filePath,
    entry,
  }: {
    readonly filePath: string;
    readonly entry: AdvisorLedgerEntryInput;
  },
): AdvisorLedgerEntry {
  /**
   Candidate entry with its time resolved.
   */
  const candidate = {
    time: entry.time ?? new Date()
      .toISOString(),
    sessionId: entry.sessionId,
    toolCallId: entry.toolCallId,
    ...(entry.model === undefined ? {} : { model: entry.model, }),
    ...(entry.fallbackReason === undefined ? {} : { fallbackReason: entry.fallbackReason, }),
    serializedTextBytes: entry.serializedTextBytes,
    tokens: entry.tokens,
    seconds: entry.seconds,
    outcome: entry.outcome,
  };
  /**
   Validation outcome for the candidate line.
   */
  const result = v.safeParse(
    LedgerEntrySchema,
    candidate,
  );
  if (!result.success) {
    /**
     First issue explaining why the entry cannot be written.
     */
    const [firstIssue,] = result.issues;
    /**
     Field name derived from the first issue.
     */
    const field = firstIssue === undefined ? 'entry' : issueFieldName(firstIssue,);
    throw new AdvisorLedgerError({
      filePath,
      message: `${filePath}: ledger entry field "${field}" is invalid (${firstIssue?.message ?? 'unknown problem'}); fix the field before writing a call line`,
    },);
  }
  return result.output;
}

//endregion Helpers
