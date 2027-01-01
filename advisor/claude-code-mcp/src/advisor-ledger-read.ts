/**
 Reading complete lines from the Claude Code advisor call ledger.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  INVALID_LEDGER_LINE,
  LEDGER_FILE_ABSENT,
  ledgerLogger,
} from './advisor-ledger-constants.ts';
import { AdvisorLedgerError, } from './advisor-ledger-error.ts';
import { parseLedgerLine, } from './advisor-ledger-line.ts';
import type {
  AdvisorLedgerEntry,
  AdvisorLedgerRead,
} from './advisor-ledger-types.ts';
import {
  advisorLedgerFilePath,
  type AdvisorUserPathOptions,
} from './advisor-user-paths.ts';

//region Helpers

/**
 Whether a filesystem failure reports a missing path.

 @param error - caught read failure

 @returns whether the operating system reported `ENOENT`

 @example
 ```ts
 isMissingFileError(Object.assign(new Error('gone'), { code: 'ENOENT' })); // true
 ```
 */
function isMissingFileError(error: unknown,): boolean {
  return ((typeof error) === 'object')
    && (error !== null)
    && ('code' in error)
    && (error.code === 'ENOENT');
}

/**
 Read the call ledger text, distinguishing absence from an unreadable file.

 @param filePath - absolute call ledger path

 @returns ledger text, or the absence sentinel when no ledger exists

 @throws {@link AdvisorLedgerError} when the ledger exists but cannot be read

 @example
 ```ts
 await readLedgerSource({ filePath: '/home/owner/.local/state/monochromatic-dev/advisor/calls.jsonl' });
 ```
 */
async function readLedgerSource(
  {
    filePath,
  }: {
    readonly filePath: string;
  },
): Promise<string | typeof LEDGER_FILE_ABSENT> {
  /**
   Function-scoped logger naming this read boundary.
   */
  const l = tagged({
    tag: readLedgerSource.name,
    l: ledgerLogger,
  },);
  try {
    return await readFile(
      filePath,
      'utf8',
    );
  }
  catch (error) {
    if (isMissingFileError(error,)) {
      l.debug(`no call ledger at ${filePath}; no calls recorded yet`,);
      return LEDGER_FILE_ABSENT;
    }
    /**
     Failure text from the filesystem read.
     */
    const failure = caughtValueText(error,);
    l.warn(`call ledger at ${filePath} is unreadable: ${failure}`,);
    throw new AdvisorLedgerError({
      filePath,
      message: `${filePath}: could not read the call ledger (${failure}); check that the file is readable`,
      cause: error,
    },);
  }
}

/**
 Split ledger text into complete lines, dropping a torn final line.

 @param filePath - ledger path named in the warning

 @param text - raw ledger text

 @returns complete lines and whether a torn last line was dropped

 @example
 ```ts
 splitCompleteLedgerText({ filePath, text: '{"a":1}\n' });
 ```
 */
function splitCompleteLedgerText(
  {
    filePath,
    text,
  }: {
    readonly filePath: string;
    readonly text: string;
  },
): {
  readonly lines: readonly string[];
  readonly skippedTornLastLine: boolean;
} {
  if ((text.length === 0) || text.endsWith('\n',)) {
    return {
      lines: text.split('\n',),
      skippedTornLastLine: false,
    };
  }
  /**
   Function-scoped logger naming this split.
   */
  const l = tagged({
    tag: splitCompleteLedgerText.name,
    l: ledgerLogger,
  },);
  l.warn(`skipping torn last line of call ledger ${filePath}`,);
  /**
   Offset of the newline before the torn line, or minus one when none exists.
   */
  const lastNewline = text.lastIndexOf('\n',);
  /**
   Text holding only newline-terminated lines.
   */
  const completeText = lastNewline === (-1)
    ? ''
    : text.slice(
      0,
      lastNewline + 1,
    );
  return {
    lines: completeText.split('\n',),
    skippedTornLastLine: true,
  };
}

//endregion Helpers

//region Reading

/**
 Read complete lines from the owner's call ledger.

 Absence returns no entries. A half-written last line without its newline is
 skipped, logged and reported through `skippedTornLastLine`. Any other line
 that is not a valid ledger entry is logged and skipped so one damaged line
 never hides the calls around it.

 @param options - owner's home folder and environment overrides

 @returns complete entries in write order and whether a torn last line was skipped

 @throws {@link AdvisorLedgerError} when the ledger exists but cannot be read

 @example
 ```ts
 const { entries, skippedTornLastLine } = await readAdvisorLedger({ home: '/home/owner', environment: {} });
 ```
 */
export async function readAdvisorLedger(
  options: AdvisorUserPathOptions = {},
): Promise<AdvisorLedgerRead> {
  /**
   Absolute ledger path derived from the injected or runtime home.
   */
  const filePath = advisorLedgerFilePath(options,);
  /**
   Raw ledger text or the absence sentinel.
   */
  const text = await readLedgerSource({ filePath, },);
  if (text === LEDGER_FILE_ABSENT) {
    return {
      entries: [],
      skippedTornLastLine: false,
    };
  }
  /**
   Complete lines and whether a torn last line was dropped.
   */
  const {
    lines,
    skippedTornLastLine,
  } = splitCompleteLedgerText({
    filePath,
    text,
  },);
  /**
   Complete entries collected in line order.
   */
  const entries: AdvisorLedgerEntry[] = [];
  for (const [index, line,] of lines.entries()) {
    if (line.trim() === '')
      continue;
    /**
     Parsed and validated line, or the invalid-line sentinel.
     */
    const entry = parseLedgerLine({
      filePath,
      line,
      lineNumber: index + 1,
    },);
    if (entry !== INVALID_LEDGER_LINE)
      entries.push(entry,);
  }
  return {
    entries,
    skippedTornLastLine,
  };
}

//endregion Reading
