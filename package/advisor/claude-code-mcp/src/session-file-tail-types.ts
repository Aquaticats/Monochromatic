/**
 Result types and the reader interface of the calling-conversation finder's
 bounded tail reading.

 @module
 */

import type {
  AssistantRecord,
  KnownSessionRecord,
} from '@monochromatic-dev/claude-code-plugin-session-transcript/ts';

import type { RunningScriptCandidate, } from './running-script-candidates.ts';
import type { FileMetadataPresent, } from './session-file-records.ts';

//region Types

/**
 A search that stopped at the tail search limit before the start of one file.
 */
type SearchBoundNote = Readonly<{
  /**
   Absolute path of the file whose earlier bytes were not read.
   */
  readonly transcriptPath: string;
  /**
   Count of bytes read from that file's end before stopping at the bound.
   */
  readonly searchedBytes: number;
}>;

/**
 Result of checking whether a recent file's records carry the environment's session id.
 */
type SessionIdMembership =
  | Readonly<{
    /**
     The file is not present now.
     */
    readonly kind: 'absent';
  }>
    | Readonly<{
    /**
     The file has not changed within the recent-file window, so it was not opened.
     */
      readonly kind: 'stale';
    }>
    | Readonly<{
    /**
     The file was read from its end far enough to decide or reach the search bound.
     */
      readonly kind: 'present';
    /**
     Whether a record in the read suffix carries the session id as `session_id`.
     */
      readonly names: boolean;
    /**
     Whether the read reached the start of the file.
     */
      readonly coveredWholeFile: boolean;
    /**
     Whether the search stopped at the byte bound before the file's start.
     */
      readonly reachedSearchLimit: boolean;
    /**
     Bytes read from the file's end.
     */
      readonly searchedBytes: number;
    }>;

/**
 Result of searching one file from its end for an assistant record holding a tool-call id.
 */
type AssistantCallFileSearch =
  | Readonly<{
    /**
     The file is not present now.
     */
    readonly kind: 'absent';
  }>
    | Readonly<{
    /**
     The file has not changed within the recent-file window, so it was not opened.
     */
      readonly kind: 'stale';
    }>
    | Readonly<{
    /**
     A complete assistant record holding the id was found in the read suffix.
     */
      readonly kind: 'found';
    /**
     The matching assistant record.
     */
      readonly record: AssistantRecord;
    /**
     Bytes read from the file's end.
     */
      readonly searchedBytes: number;
    }>
    | Readonly<{
    /**
     No complete assistant record holding the id appears in the read suffix.
     */
      readonly kind: 'not-found';
    /**
     Whether the read reached the start of the file.
     */
      readonly coveredWholeFile: boolean;
    /**
     Whether the search stopped at the byte bound before the file's start.
     */
      readonly reachedSearchLimit: boolean;
    /**
     Bytes read from the file's end.
     */
      readonly searchedBytes: number;
    }>;

/**
 Result of scanning one file from its end for running advisor REPL scripts.
 */
type ScriptCandidatesFileSearch =
  | Readonly<{
    /**
     The file is not present now.
     */
    readonly kind: 'absent';
  }>
    | Readonly<{
    /**
     The file has not changed within the recent-file window, so it was not opened.
     */
      readonly kind: 'stale';
    }>
    | Readonly<{
    /**
     The tail window was read.
     */
      readonly kind: 'present';
    /**
     Running script candidates found in the window.
     */
      readonly candidates: readonly RunningScriptCandidate[];
    /**
     Whether the window starts at the file's first byte.
     */
      readonly coveredWholeFile: boolean;
    /**
     Whether the search stopped at the byte bound before the file's start.
     */
      readonly reachedSearchLimit: boolean;
    /**
     Bytes read from the file's end.
     */
      readonly searchedBytes: number;
    }>;

/**
 Result of searching one file from its end for its newest started call and that
 call's assistant record.
 */
type StartedCallFileSearch =
  | Readonly<{
    /**
     The file is not present now.
     */
    readonly kind: 'absent';
  }>
    | Readonly<{
    /**
     The file has not changed within the recent-file window, so it was not opened.
     */
      readonly kind: 'stale';
    }>
    | Readonly<{
    /**
     The newest started call and its complete assistant record were found.
     */
      readonly kind: 'found';
    /**
     The complete assistant record holding the started call.
     */
      readonly record: AssistantRecord;
    /**
     Tool-call id of the newest started call.
     */
      readonly startedToolUseId: string;
    /**
     Bytes read from the file's end.
     */
      readonly searchedBytes: number;
    }>
    | Readonly<{
    /**
     No `call-started` record with a tool-call id appears in the read suffix.
     */
      readonly kind: 'no-call-started';
    /**
     Whether the read reached the start of the file.
     */
      readonly coveredWholeFile: boolean;
    /**
     Whether the search stopped at the byte bound before the file's start.
     */
      readonly reachedSearchLimit: boolean;
    /**
     Bytes read from the file's end.
     */
      readonly searchedBytes: number;
    }>
    | Readonly<{
    /**
     A newest started call exists but its complete assistant record was not found.
     */
      readonly kind: 'started-record-absent';
    /**
     Tool-call id of the newest started call seen.
     */
      readonly startedToolUseId: string;
    /**
     Whether the read reached the start of the file.
     */
      readonly coveredWholeFile: boolean;
    /**
     Whether the search stopped at the byte bound before the file's start.
     */
      readonly reachedSearchLimit: boolean;
    /**
     Bytes read from the file's end.
     */
      readonly searchedBytes: number;
    }>;

/**
 One file's cached tail window, keyed by size and modification time.
 */
type CachedTailWindow = Readonly<{
  /**
   File size in bytes at the read.
   */
  readonly size: number;
  /**
   Modification time in milliseconds at the read.
   */
  readonly mtimeMs: number;
  /**
   Bytes of the file's tail that were read.
   */
  readonly windowBytes: number;
  /**
   Known records in the read window, in file order.
   */
  readonly records: readonly KnownSessionRecord[];
  /**
   Whether a record in the window carries the session id as `session_id`.
   */
  readonly namesSessionId: boolean;
  /**
   Whether a record in the window carries a different string as `session_id`.
   */
  readonly namesOtherSessionId: boolean;
}>;

/**
 One tail-window read result.
 */
type TailWindowRead =
  | Readonly<{
    /**
     The file vanished before the window could be read.
     */
    readonly kind: 'absent';
  }>
    | Readonly<{
    /**
     The window was read.
     */
      readonly kind: 'present';
    /**
     Bytes of the file's tail read.
     */
      readonly windowBytes: number;
    /**
     Known records in the window, in file order.
     */
      readonly records: readonly KnownSessionRecord[];
    /**
     Whether a record in the window carries the session id as `session_id`.
     */
      readonly namesSessionId: boolean;
    /**
     Whether a record in the window carries a different string as `session_id`.
     */
      readonly namesOtherSessionId: boolean;
    /**
     Whether the window starts at the file's first byte.
     */
      readonly coveredWholeFile: boolean;
    }>;

/**
 Cache-backed reader for one finder call, answering each question from a file's end.
 */
type TranscriptRecordReader = Readonly<{
  /**
   Decides whether a recent file belongs to the calling process from its records' `session_id`.

   @param options - file to check and optional stat already taken by discovery

   @returns membership, absence, stale skip or the reached search bound
   */
  readonly sessionIdMembership: (options: {
    readonly transcriptPath: string;
    readonly metadata?: FileMetadataPresent;
  },) => Promise<SessionIdMembership>;
  /**
   Searches a recent file from its end for a complete assistant record holding one tool-call id.

   @param options - file to search and tool-call id to look for

   @returns matching record, absence, stale skip, or a bounded miss
   */
  readonly findAssistantCall: (options: {
    readonly transcriptPath: string;
    readonly toolUseId: string;
  },) => Promise<AssistantCallFileSearch>;
  /**
   Searches a recent file from its end for its newest started call and its assistant record.

   @param options - file to search

   @returns both records, absence, stale skip, or a bounded miss
   */
  readonly findStartedCall: (options: {
    readonly transcriptPath: string;
  },) => Promise<StartedCallFileSearch>;
  /**
   Scans a recent file from its end for running REPL scripts naming the advisor tool.

   @param options - file to search, advisor tool name and whether call-started is required

   @returns running candidates, absence, stale skip, or a bounded miss
   */
  readonly findScriptCandidates: (options: {
    readonly transcriptPath: string;
    readonly advisorToolName: string;
    readonly requireCallStarted: boolean;
  },) => Promise<ScriptCandidatesFileSearch>;
}>;

//endregion Types

export type {
  AssistantCallFileSearch,
  CachedTailWindow,
  ScriptCandidatesFileSearch,
  SearchBoundNote,
  SessionIdMembership,
  StartedCallFileSearch,
  TailWindowRead,
  TranscriptRecordReader,
};
