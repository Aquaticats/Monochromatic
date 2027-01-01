/**
 Spawn-pi coordination state reads and writes.
 
 @module
 */

import {
  mkdir,
  readdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  claimChild,
  completeChild,
  completedChildren,
  NOTHING_TO_REPORT,
  writeInitialChild,
} from '@monochromatic-dev/agent-harness-shared-agent-spawn/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  byPidDir,
  type Environment,
  type PidMapping,
  spawnsDir,
  type SpawnState,
} from './paths.ts';

//region Module logger

/**
 Module logger tagged for spawn-pi coordination-state IO.
 */
const l = tagged({ tag: 'pi-spawn:state', },);

//endregion Module logger

//region PID mapping

/**
 Serializes state that may expose JSON hooks.
 
 @param value - State value to serialize.
 
 @returns compact JSON text.
 
 @mutates value - `JSON.stringify` may invoke `toJSON`, getters, or proxy traps.
 
 @example
 ```typescript
 serializeStateValue({ ready: true });
 ```
 */
function serializeStateValue(value: unknown,): string {
  return JSON.stringify(value,) ?? 'null';
}

/**
 Writes parent process identity so spawn-pi CLI can find current Pi session.
 
 @param pid - process id to map.
 
 @param mapping - Pi session {@link PidMapping} identity to write.
 
 @param env - {@link Environment} values controlling destination directory.
 
 @mutates mapping - `JSON.stringify` may invoke hooks on PID mapping values.
 
 @example
 ```typescript
 writePidMapping({ pid: process.pid, mapping });
 ```
 */
async function writePidMapping(
  {
    pid,
    mapping,
    env = process.env,
  }: {
    readonly pid: number;
    mapping: PidMapping;
    readonly env?: Environment;
  },
): Promise<void> {
  /**
   Directory receiving PID mapping files.
   */
  const dir = byPidDir(env,);
  await mkdir(
    dir,
    { recursive: true, },
  );
  await writeFile(
    join(
      dir,
      String(pid,),
    ),
    serializeStateValue(mapping,),
  );
}

//endregion PID mapping

//region Spawn state writes

/**
 Writes initial spawn state before terminal process is launched.
 
 @param state - initial {@link SpawnState} to persist.
 
 @param env - {@link Environment} values controlling destination directory.
 
 @mutates state - `JSON.stringify` may invoke hooks on spawn state values.
 
 @example
 ```typescript
 writeInitialSpawnState({ state });
 ```
 */
async function writeInitialSpawnState(
  {
    state,
    env = process.env,
  }: {
    state: SpawnState;
    readonly env?: Environment;
  },
): Promise<void> {
  await writeInitialChild({
    directory: spawnsDir(env,),
    record: state,
  },);
}

/**
 Claims a pre-created spawn state for child Pi session.
 
 @param spawnId - spawn identifier from environment.
 
 @param sessionId - child Pi session identifier.
 
 @param sessionFile - child Pi session file path.
 
 @param env - {@link Environment} values controlling source directory.
 
 @example
 ```typescript
 claimSpawn({ spawnId: 'abc', sessionId: 'child', sessionFile: '/tmp/s.jsonl' });
 ```
 */
async function claimSpawn(
  {
    spawnId,
    sessionId,
    sessionFile,
    env = process.env,
  }: {
    readonly spawnId: string;
    readonly sessionId: string;
    readonly sessionFile: string;
    readonly env?: Environment;
  },
): Promise<void> {
  try {
    await claimChild({
      directory: spawnsDir(env,),
      spawnId,
      sessionId,
      transcript: sessionFile,
    },);
  }
  catch (error: unknown) {
    // Stale environment or consumed state file: continue without claiming.
    tagged({
      tag: claimSpawn.name,
      l,
    },)
      .debug(`Could not claim spawn state for ${spawnId}: ${String(error,)}`,);
  }
}

/**
 Marks child spawn as completed after a child Pi agent loop, overwriting any earlier result.
 
 @param spawnId - spawn identifier from environment.
 
 @param sessionId - child Pi session identifier.
 
 @param lastMessage - assistant text to forward to parent.
 
 @param env - {@link Environment} values controlling source directory.
 
 @example
 ```typescript
 completeSpawn({ spawnId: 'abc', sessionId: 'child', lastMessage: 'done' });
 ```
 */
async function completeSpawn(
  {
    spawnId,
    sessionId,
    lastMessage,
    env = process.env,
  }: {
    readonly spawnId: string;
    readonly sessionId: string;
    readonly lastMessage: string;
    readonly env?: Environment;
  },
): Promise<void> {
  try {
    await completeChild({
      directory: spawnsDir(env,),
      spawnId,
      sessionId,
      lastMessage,
    },);
  }
  catch (error: unknown) {
    // Missing or already-consumed spawn state: continue without completing.
    tagged({
      tag: completeSpawn.name,
      l,
    },)
      .debug(`Could not complete spawn state for ${spawnId}: ${String(error,)}`,);
  }
}

//endregion Spawn state writes

//region Completed child consumption

/**
 Reads spawn state directory, handling missing directories as empty state.
 
 @param env - {@link Environment} values controlling source directory.
 
 @returns directory entries, or {@link NOTHING_TO_REPORT} when directory is absent.
 
 @example
 ```typescript
 readSpawnsDir();
 ```
 */
async function readSpawnsDir(
  env: Environment = process.env,
): Promise<readonly string[] | typeof NOTHING_TO_REPORT> {
  try {
    return await readdir(spawnsDir(env,),);
  }
  catch (error: unknown) {
    // Absent spawn directory is the normal empty state.
    tagged({
      tag: readSpawnsDir.name,
      l,
    },)
      .debug(`No spawn directory to read: ${String(error,)}`,);
    return NOTHING_TO_REPORT;
  }
}

/**
 Detects JSON spawn state filenames without regex.
 
 @param filename - directory entry name.
 
 @returns whether filename names active spawn JSON.
 
 @example
 ```typescript
 isSpawnJsonFilename('abc.json'); // true
 ```
 */
function isSpawnJsonFilename(filename: string,): boolean {
  return filename.endsWith('.json',);
}

/**
 Drops `.json` suffix from spawn state filename.
 
 @param filename - JSON filename to trim.
 
 @returns spawn identifier derived from filename.
 
 @example
 ```typescript
 spawnIdFromJsonFilename('abc.json'); // 'abc'
 ```
 */
function spawnIdFromJsonFilename(filename: string,): string {
  return filename.slice(
    0,
    filename.length - '.json'.length,
  );
}

/**
 Scans the spawn directory concurrently for stopped children of a parent session and optionally
 consumes them.
 
 @param parentSessionId - parent Pi session identifier to match.
 
 @param consume - whether matching JSON files are renamed to reported markers.
 
 @param env - {@link Environment} values controlling source directory.
 
 @returns joined formatted results, or {@link NOTHING_TO_REPORT}.
 
 @example
 ```typescript
 await checkCompletedChildren({ parentSessionId: 'parent', consume: true });
 ```
 */
async function checkCompletedChildren(
  {
    parentSessionId,
    consume,
    env = process.env,
  }: {
    readonly parentSessionId: string;
    readonly consume: boolean;
    readonly env?: Environment;
  },
): Promise<string | typeof NOTHING_TO_REPORT> {
  return await completedChildren({
    directory: spawnsDir(env,),
    parentSessionId,
    consume,
  },);
}

//endregion Completed child consumption

export {
  checkCompletedChildren,
  claimSpawn,
  completeSpawn,
  isSpawnJsonFilename,
  readSpawnsDir,
  spawnIdFromJsonFilename,
  writeInitialSpawnState,
  writePidMapping,
};

export {
  formatSpawnResult,
  NOTHING_TO_REPORT,
} from '@monochromatic-dev/agent-harness-shared-agent-spawn/ts';
