/**
 Parsing and validating one call ledger line.

 @module
 */

import * as v from 'valibot';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  INVALID_LEDGER_LINE,
  ledgerLogger,
} from './advisor-ledger-constants.ts';
import {
  issueFieldName,
} from './advisor-ledger-normalize.ts';
import { LedgerEntrySchema, } from './advisor-ledger-schema.ts';
import type { AdvisorLedgerEntry, } from './advisor-ledger-types.ts';

//region Line parsing

/**
 Json text one line parsed to, wrapped so the sentinel stays distinct from JSON values.

 @example
 ```ts
 const parsed = { value: JSON.parse(line) };
 ```
 */
type ParsedLedgerJson = {
  /**
   Parsed JSON value for this line.
   */
  readonly value: unknown;
};

/**
 Parse one JSON ledger line, returning a sentinel when JSON parsing fails.

 @param filePath - ledger path named in the warning

 @param line - one complete ledger line

 @param lineNumber - one-based line number in the ledger

 @returns wrapped parsed value, or the invalid-line sentinel

 @example
 ```ts
 parseLedgerJson({ filePath, line: '{"time":"t"}', lineNumber: 1 });
 ```
 */
export function parseLedgerJson(
  {
    filePath,
    line,
    lineNumber,
  }: {
    readonly filePath: string;
    readonly line: string;
    readonly lineNumber: number;
  },
): ParsedLedgerJson | typeof INVALID_LEDGER_LINE {
  /**
   Function-scoped logger naming this parse.
   */
  const l = tagged({
    tag: parseLedgerJson.name,
    l: ledgerLogger,
  },);
  try {
    /**
     Parsed JSON value for this line.
     */
    const parsed: unknown = JSON.parse(line,);
    return { value: parsed, };
  }
  catch (error) {
    l.warn(`skipping unreadable call ledger line ${String(lineNumber,)} of ${filePath}: ${caughtValueText(error,)}`,);
    return INVALID_LEDGER_LINE;
  }
}

/**
 Parse and validate one ledger line.

 @param filePath - ledger path named in diagnostics

 @param line - one complete ledger line

 @param lineNumber - one-based line number in the ledger

 @returns validated entry, or the invalid-line sentinel

 @example
 ```ts
 parseLedgerLine({ filePath, line, lineNumber: 1 });
 ```
 */
export function parseLedgerLine(
  {
    filePath,
    line,
    lineNumber,
  }: {
    readonly filePath: string;
    readonly line: string;
    readonly lineNumber: number;
  },
): AdvisorLedgerEntry | typeof INVALID_LEDGER_LINE {
  /**
   Parsed JSON outcome for this line.
   */
  const parsed = parseLedgerJson({
    filePath,
    line,
    lineNumber,
  },);
  if (parsed === INVALID_LEDGER_LINE)
    return INVALID_LEDGER_LINE;
  /**
   Validation outcome for the parsed line.
   */
  const result = v.safeParse(
    LedgerEntrySchema,
    parsed.value,
  );
  if (!result.success) {
    /**
     Function-scoped logger naming this validation failure.
     */
    const l = tagged({
      tag: parseLedgerLine.name,
      l: ledgerLogger,
    },);
    /**
     First issue explaining why this line is not a ledger entry.
     */
    const [firstIssue,] = result.issues;
    l.warn(`skipping malformed call ledger line ${String(lineNumber,)} of ${filePath}: field "${firstIssue === undefined ? 'entry' : issueFieldName(firstIssue,)}" is invalid`,);
    return INVALID_LEDGER_LINE;
  }
  return result.output;
}

//endregion Line parsing
