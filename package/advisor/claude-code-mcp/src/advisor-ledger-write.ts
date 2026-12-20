/**
 Appending one call line to the Claude Code advisor call ledger.

 @module
 */

import {
  mkdir,
  open,
} from 'node:fs/promises';
import { dirname, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  ledgerLogger,
  NEWLINE_BYTE,
} from './advisor-ledger-constants.ts';
import { AdvisorLedgerError, } from './advisor-ledger-error.ts';
import { normalizeEntry, } from './advisor-ledger-normalize.ts';
import type {
  AdvisorLedgerEntry,
  AppendAdvisorLedgerEntryOptions,
} from './advisor-ledger-types.ts';
import { advisorLedgerFilePath, } from './advisor-user-paths.ts';

//region Writing

/**
 Append one call line to the owner's call ledger, creating its folder.

 The write opens the ledger in append mode and writes the whole line and its
 newline in one call so concurrent writers do not interleave. When an earlier
 writer left a torn last line without a newline, a newline precedes this line
 so the earlier complete lines stay readable.

 @param options - call entry plus the owner's home folder and environment overrides

 @returns the entry as written, with its time resolved

 @throws {@link AdvisorLedgerError} when the entry is invalid or the line cannot be written

 @example
 ```ts
 await appendAdvisorLedgerEntry({
   home: '/home/owner',
   environment: {},
   entry: { sessionId: 's', toolCallId: 't', serializedTextBytes: 10, tokens: 5, seconds: 0.2, outcome: 'answered' },
 });
 ```
 */
export async function appendAdvisorLedgerEntry(
  options: AppendAdvisorLedgerEntryOptions,
): Promise<AdvisorLedgerEntry> {
  /**
   Function-scoped logger naming this boundary in every record.
   */
  const l = tagged({
    tag: appendAdvisorLedgerEntry.name,
    l: ledgerLogger,
  },);
  /**
   Call entry to append.
   */
  const { entry, } = options;
  /**
   Absolute ledger path derived from the injected or runtime home.
   */
  const filePath = advisorLedgerFilePath(options,);
  /**
   Validated entry ready to serialize.
   */
  const normalized = normalizeEntry({
    filePath,
    entry,
  },);
  /**
   One complete ledger line including its trailing newline.
   */
  const line = `${JSON.stringify(normalized,)}\n`;
  try {
    await mkdir(
      dirname(filePath,),
      { recursive: true, },
    );
    /**
     Open ledger handle in append mode for this line's single write.
     */
    await using handle = await open(
      filePath,
      'a+',
    );
    /**
     Current ledger size, zero when this is its first line.
     */
    const { size, } = await handle.stat();
    /**
     Whether the existing last line lacks a newline and needs one first.
     */
    let needsLeadingNewline = false;
    if (size > 0) {
      /**
       One-byte buffer holding the ledger's last byte.
       */
      const lastByte = Buffer.alloc(1,);
      /**
       Read outcome for that last byte.
       */
      const read = await handle.read(
        lastByte,
        0,
        1,
        size - 1,
      );
      needsLeadingNewline = (read.bytesRead === 1) && (lastByte[0] !== NEWLINE_BYTE);
    }
    /**
     Whole bytes to append in one write.
     */
    const buffer = Buffer.from(
      `${needsLeadingNewline ? '\n' : ''}${line}`,
      'utf8',
    );
    /**
     Write outcome for the single append call.
     */
    const write = await handle.write(
      buffer,
      0,
      buffer.length,
      null,
    );
    if (write.bytesWritten !== buffer.length) {
      throw new AdvisorLedgerError({
        filePath,
        message: `${filePath}: wrote only ${String(write.bytesWritten,)} of ${String(buffer.length,)} ledger bytes; the next reader skips the torn line`,
      },);
    }
  }
  catch (error) {
    if (error instanceof AdvisorLedgerError) {
      l.warn(`could not append ledger line to ${filePath}: ${error.message}`,);
      throw error;
    }
    /**
     Failure text from the append.
     */
    const failure = caughtValueText(error,);
    l.warn(`could not append ledger line to ${filePath}: ${failure}`,);
    throw new AdvisorLedgerError({
      filePath,
      message: `${filePath}: could not append the call ledger line (${failure}); check that the folder is writable and its disk has room`,
      cause: error,
    },);
  }
  l.debug(`appended call ledger line to ${filePath}`,);
  return normalized;
}

//endregion Writing
