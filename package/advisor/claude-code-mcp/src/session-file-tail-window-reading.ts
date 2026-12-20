/**
 Cached tail-window reading of one Claude Code session file from its end, keyed
 by file size and modification time.

 @module
 */

import {
  readSessionTranscript,
  type KnownSessionRecord,
} from '@monochromatic-dev/claude-code-plugin-session-transcript/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import {
  NO_SESSION_ID_FIELD,
  readFileMetadata,
  sessionIdFieldOf,
  type FileMetadataPresent,
} from './session-file-records.ts';
import { clampedTailWindowBytes, } from './session-file-tail-bounds.ts';
import type {
  CachedTailWindow,
  TailWindowRead,
} from './session-file-tail-types.ts';

//region Types

/**
 Result of reading a transcript file's metadata before any open.
 */
type FilePresence =
  | Readonly<{
    /**
     The file is not present now.
     */
    readonly kind: 'absent';
  }>
    | FileMetadataPresent;

/**
 Window reader holding the per-file cache for one finder call.
 */
type TailWindowReader = Readonly<{
  /**
   Reads a file's tail window, reusing a cached window of the same file version
   that already reaches as far back as requested.

   @param options - file, current metadata and wanted tail byte count

   @returns window records and session-id flags, or absence
   */
  readonly readTailWindow: (options: {
    readonly transcriptPath: string;
    readonly metadata: FileMetadataPresent;
    readonly requestedBytes: number;
  },) => Promise<TailWindowRead>;
  /**
   Reads current metadata and reports absence before any open.

   @param options - file to stat

   @returns present metadata or absence
   */
  readonly presentMetadataOf: (options: {
    readonly transcriptPath: string;
  },) => Promise<FilePresence>;
}>;

//endregion Types

//region Public API

/**
 Creates a cached tail-window reader for one finder call.

 @param sessionId - environment's session id to detect in each record's `session_id`

 @param logger - logger receiving read diagnostics

 @returns reader with metadata and tail-window methods

 @example
 ```ts
 const tailReader = createTailWindowReader({ sessionId, logger });
 await tailReader.presentMetadataOf({ transcriptPath: '/session.jsonl' });
 ```
 */
function createTailWindowReader({
  sessionId,
  logger,
}: {
  readonly sessionId: string;
  readonly logger: Logger;
},): TailWindowReader {
  /**
   Logger tagged for tail-window reads.
   */
  const log = tagged({
    l: logger,
    tag: createTailWindowReader.name,
  },);
  /**
   Cached tail windows keyed by transcript path.
   */
  const cache = new Map<string, CachedTailWindow>();

  /**
   Reads current metadata and reports absence before any open.

   @param transcriptPath - file to stat

   @returns present metadata or absence

   @example
   ```ts
   await presentMetadataOf({ transcriptPath: '/session.jsonl' });
   ```
   */
  function presentMetadataOf({
    transcriptPath,
  }: {
    readonly transcriptPath: string;
  },): Promise<FilePresence> {
    return readFileMetadata({
      transcriptPath,
      logger: log,
    },);
  }

  /**
   Reads a file's tail window, reusing a cached window of the same file version
   that already reaches as far back as requested.

   @param transcriptPath - file to read

   @param metadata - current file metadata

   @param requestedBytes - wanted tail byte count

   @returns window records and session-id flags, or absence

   @throws the filesystem or record-read failure when it is not absence

   @example
   ```ts
   await readTailWindow({ transcriptPath: '/session.jsonl', metadata, requestedBytes: 262_144 });
   ```
   */
  async function readTailWindow({
    transcriptPath,
    metadata,
    requestedBytes,
  }: {
    readonly transcriptPath: string;
    readonly metadata: FileMetadataPresent;
    readonly requestedBytes: number;
  },): Promise<TailWindowRead> {
    /**
     Wanted window after clamping to the file size and search limit.
     */
    const wantedBytes = clampedTailWindowBytes({
      size: metadata.size,
      requestedBytes,
    },);
    /**
     Cached window for this path, when one exists.
     */
    const cached = cache.get(transcriptPath,);
    if ((cached !== undefined)
      && (cached.size === metadata.size)
      && (cached.mtimeMs === metadata.mtimeMs)
      && (cached.windowBytes >= wantedBytes)) {
      return {
        kind: 'present',
        windowBytes: cached.windowBytes,
        records: cached.records,
        namesSessionId: cached.namesSessionId,
        namesOtherSessionId: cached.namesOtherSessionId,
        coveredWholeFile: cached.windowBytes >= metadata.size,
      };
    }
    cache.delete(transcriptPath,);
    /**
     Known records collected from the window in file order.
     */
    const records: KnownSessionRecord[] = [];
    /**
     Session-id flags kept mutable while entries stream past.
     */
    const naming = {
      sessionId: false,
      otherSessionId: false,
    };
    try {
      await readSessionTranscript({
        transcriptPath,
        logger: log,
        tailBytes: wantedBytes,
        onEntry: function collectEntry(entry,) {
          if (entry.kind === 'known') {
            records.push(entry.record,);
          }
          if (entry.kind === 'unreadable') return;
          /**
           Record's `session_id` string or the absence sentinel.
           */
          const sessionIdValue = sessionIdFieldOf({ record: entry.record, },);
          if (sessionIdValue === NO_SESSION_ID_FIELD) return;
          if (sessionIdValue === sessionId) naming.sessionId = true;
          else naming.otherSessionId = true;
        },
      },);
    }
    catch (error: unknown) {
      if (hasErrorCode({
        error,
        code: 'ENOENT',
      },)) {
        log.debug(`transcript file is not present: ${transcriptPath}`,);
        return { kind: 'absent', };
      }
      log.error(`could not read transcript file ${transcriptPath}: ${caughtValueText(error,)}`,);
      throw error;
    }
    /**
     Newly read window stored for this file version.
     */
    const window: CachedTailWindow = {
      size: metadata.size,
      mtimeMs: metadata.mtimeMs,
      windowBytes: wantedBytes,
      records,
      namesSessionId: naming.sessionId,
      namesOtherSessionId: naming.otherSessionId,
    };
    cache.set(
      transcriptPath,
      window,
    );
    return {
      kind: 'present',
      windowBytes: window.windowBytes,
      records: window.records,
      namesSessionId: window.namesSessionId,
      namesOtherSessionId: window.namesOtherSessionId,
      coveredWholeFile: window.windowBytes >= metadata.size,
    };
  }

  return {
    readTailWindow,
    presentMetadataOf,
  };
}

//endregion Public API

export type {
  FilePresence,
  TailWindowReader,
};

export { createTailWindowReader, };
