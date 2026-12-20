/**
 Reading of a Claude Code session file or tail window into classified record entries,
 with counts of unknown record kinds and unreadable lines reported to the caller.
 
 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

import { diagnosticLogger, } from './diagnostic-logger.ts';
import {
  parseTranscriptLine,
  type TranscriptEntry,
} from './parse-transcript-line.ts';
import { readCompleteTranscriptLines, } from './read-complete-lines.ts';

/**
 What one transcript read met that it could not turn into a known record.
 */
type SessionTranscriptReadSummary = Readonly<{
  /**
   Count of unknown-kind records by their raw `type` string.
   */
  readonly unknownKindCounts: ReadonlyMap<string, number>;
  /**
   Count of complete lines that were not session records.
   */
  readonly unreadableLineCount: number;
}>;

/**
 Options for reading a session transcript into entries.
 */
type ReadSessionTranscriptOptions = Readonly<{
  /**
   Path of the session JSONL file.
   */
  readonly transcriptPath: string;
  /**
   Receives every classified entry in file order; keeping none here bounds memory by the longest line.
   */
  readonly onEntry: (entry: TranscriptEntry,) => void;
  /**
   Byte count of the tail window read from the file's end; whole file when absent.
   */
  readonly tailBytes?: number;
  /**
   Logger that receives warnings about unknown kinds and unreadable lines.
   */
  readonly logger?: Logger;
}>;

/**
 Reads a session file or its tail window, classifying every complete non-blank line.

 Blank lines are skipped silently, matching the cost-dismissal reader's treatment
 of them. An unterminated last line is not read yet, and a tail window's first
 line is dropped because the window may have cut it.
 
 @param transcriptPath - path of the session JSONL file
 
 @param onEntry - callback receiving every classified entry in file order
 
 @param tailBytes - byte count of the tail window, whole file when absent
 
 @param logger - logger that receives warnings about unknown kinds and unreadable lines
 
 @returns counts of unknown record kinds and unreadable lines met
 
 @throws RangeError when `tailBytes` is not a non-negative integer
 
 @example
 ```ts
 const entries: TranscriptEntry[] = [];
 const summary = await readSessionTranscript({
   transcriptPath: '/session.jsonl',
   onEntry: function collect(entry) { entries.push(entry); },
 });
 ```
 */
async function readSessionTranscript({
  transcriptPath,
  onEntry,
  tailBytes,
  logger = diagnosticLogger,
}: ReadSessionTranscriptOptions,): Promise<SessionTranscriptReadSummary> {
  /**
   Logger tagged for this read step.
   */
  const log = tagged({
    l: logger,
    tag: readSessionTranscript.name,
  },);
  /**
   Counts of unknown record kinds by raw type string, a Map so a hostile key cannot touch a prototype.
   */
  const unknownKindCounts = new Map<string, number>();
  /**
   Mutable read totals kept in one object instead of function-root bindings.
   */
  const totals = { unreadableLineCount: 0, };
  /**
   Reading options handed to the complete-line generator.
   */
  const lineOptions = {
    transcriptPath,
    ...(tailBytes === undefined ? {} : { tailBytes, }),
  };

  for await (const line of readCompleteTranscriptLines(lineOptions,)) {
    if (line.length === 0) continue;
    /**
     Classified entry of this complete line.
     */
    const entry = parseTranscriptLine({
      line,
      logger: log,
      warnOnUnknownRecordKind: false,
    },);
    if (entry.kind === 'unreadable') {
      totals.unreadableLineCount += 1;
    }
    else if (entry.kind === 'unknown') {
      unknownKindCounts.set(
        entry.type,
        (unknownKindCounts.get(entry.type,) ?? 0) + 1,
      );
    }
    onEntry(entry,);
  }

  for (const [recordType, count,] of unknownKindCounts) {
    log.warn(`transcript record kind is unknown: ${recordType} (${count} ${count === 1 ? 'record' : 'records'})`,);
  }

  return {
    unknownKindCounts,
    unreadableLineCount: totals.unreadableLineCount,
  };
}

export type {
  ReadSessionTranscriptOptions,
  SessionTranscriptReadSummary,
};

export { readSessionTranscript, };
