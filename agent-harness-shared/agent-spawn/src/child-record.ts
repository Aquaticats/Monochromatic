/**
 Child-session records shared by Pi and Claude Code. Existing files retain
 the transcript field of the host that created them. Unrecognized fields
 survive updates so a pending result can span a package upgrade.
 */

import { join, } from 'node:path';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

//region Record types

/**
 Session identifiers and final assistant text common to both host formats.
 */
type SessionState = {
  readonly spawnId: string;
  readonly parentSessionId: string;
  readonly sessionId: string;
  readonly status: 'running' | 'stopped';
  readonly lastMessage: string;
};

/**
 Pi uses the session file as a transcript and keeps the parent context.
 */
export type PiChild = SessionState & {
  readonly sessionFile: string;
  readonly parentSessionFile: string;
  readonly cwd: string;
};

/**
 Claude Code supplies the transcript path in its session hook.
 */
export type ClaudeChild = SessionState & {
  readonly transcriptPath: string;
};

/**
 The two products can share operations while retaining their existing fields.
 */
export type SpawnRecord = PiChild | ClaudeChild;

/**
 An operation that could not safely read or change one record.
 */
export class SpawnStateError extends Error {
  /**
   Identify the failed state operation in host error handlers.
   */
  override readonly name = 'SpawnStateError';
}

//endregion Record types

//region Names and decoding

/**
 Active file and the marker that replaces it when the result is consumed.

 @param directory - injected spawns directory owned by the host

 @param spawnId - name carried in the child's environment

 @returns sibling paths used to claim and consume the result

 @throws SpawnStateError for a missing name or a path instead of a single component

 @example
 ```ts
 spawnFiles({ directory, spawnId });
 ```
 */
export function spawnFiles({
  directory,
  spawnId,
}: {
  readonly directory: string;
  readonly spawnId: string;
},): {
  readonly active: string;
  readonly reported: string
} {
  if ((spawnId === '') || (spawnId === '.')
    || (spawnId === '..')
    || spawnId.includes('/',)
    || spawnId.includes('\\',)
    || spawnId.includes('\0',))
    throw new SpawnStateError(`Expected one child session identifier, received ${JSON.stringify(spawnId,)}. Check the spawn environment variable.`,);
  return {
    active: join(
      directory,
      `${spawnId}.json`,
    ),
    reported: join(
      directory,
      `${spawnId}.reported`,
    ),
  };
}

/**
 Recognize both on-disk schemas without trusting the names supplied by the file.

 @param record - decoded value from a state file

 @returns whether the fields used for a report are present with the expected types
 */
function isSpawnRecord(record: unknown,): record is SpawnRecord {
  if ((!isRecord(record,)) || ((typeof record.spawnId) !== 'string')
    || ((typeof record.sessionId) !== 'string')
    || ((typeof record.parentSessionId) !== 'string')
    || ((typeof record.lastMessage) !== 'string')
    || ((record.status !== 'running') && (record.status !== 'stopped'))) return false;
  if ('sessionFile' in record) return ((typeof record.sessionFile) === 'string')
    && ((typeof record.parentSessionFile) === 'string')
    && ((typeof record.cwd) === 'string');
  return (typeof record.transcriptPath) === 'string';
}

/**
 Parse a record without including private transcript text in errors.

 @param text - bytes decoded as UTF-8

 @returns existing child session record

 @throws SpawnStateError on invalid JSON or an unknown state shape

 @example
 ```ts
 const state = parseChildRecord(text);
 ```
 */
export function parseChildRecord(text: string,): SpawnRecord {
  try {
    /**
     Each file has exactly one top-level object.
     */
    const value: unknown = JSON.parse(text,);
    if (isSpawnRecord(value,)) return value;
  } catch (error) {
    if (!(error instanceof SyntaxError)) throw error;
    throw new SpawnStateError(`Invalid child record (${error.name}). Check the JSON in the named spawn file.`,);
  }
  throw new SpawnStateError('Incomplete child record. Check the session identifiers, status, transcript and message fields.',);
}

//endregion Names and decoding
