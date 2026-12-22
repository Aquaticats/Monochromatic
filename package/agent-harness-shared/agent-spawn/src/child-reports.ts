/**
 Read stopped child sessions in either host format. Non-consuming reads
 leave every file in place. Consumption rechecks the parent and final text
 under the same lock as a concurrent claim or stop.
 */

import { constants, } from 'node:fs';
import {
  lstat,
  open,
  readdir,
  rename,
} from 'node:fs/promises';

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import {
  parseChildRecord,
  spawnFiles,
  type SpawnRecord,
  SpawnStateError,
} from './child-record.ts';
import {
  NO_CHILD,
  withCurrentChild,
} from './current-child.ts';

//region Parent output

/**
 The public sentinel is the same for a skipped file and an empty scan.
 */
export const NOTHING_TO_REPORT: typeof NO_CHILD = NO_CHILD;

/**
 Both hosts separate completed children at a Markdown thematic break.
 */
const REPORT_SEPARATOR = '\n\n---\n\n';

/**
 Display the transcript reference and product name already used by the host.

 @param state - completed record from Pi or Claude Code

 @returns one child result for the parent transcript

 @example
 ```ts
 const message = formatSpawnResult(state);
 ```
 */
export function formatSpawnResult(state: SpawnRecord,): string {
  /**
   Retain both public labels and both historical record shapes.
   */
  const {
    product,
    label,
    path,
  } = ('sessionFile' in state)
    ? {
      product: 'Pi',
      label: 'Session file',
      path: state.sessionFile,
    }
    : {
      product: 'Claude',
      label: 'Transcript',
      path: state.transcriptPath,
    };
  return [
    `Spawned ${product} session completed (spawnId: ${state.spawnId}):`,
    `Session ID: ${state.sessionId}`,
    `${label}: ${path}`,
    state.lastMessage
      .length
      > 0
      ? `Last assistant message:\n${state.lastMessage}`
      : 'No assistant message was produced.',
  ].join('\n',);
}

//endregion Parent output

//region Matching and consuming

/**
 The parent can inspect without claiming, or move a matching result to reported.
 */
type Scan = {
  readonly directory: string;
  readonly parentSessionId: string;
  readonly consume: boolean;
};

/**
 Distinguish a consumed record from a missing marker without changing either file.

 @param reported - expected sibling of the active record

 @returns whether another caller already consumed the result

 @throws when the marker cannot be checked
 */
async function alreadyReported(reported: string,): Promise<boolean> {
  try {
    await lstat(reported,);
    return true;
  } catch (error) {
    if (!hasErrorCode({
      error,
      code: 'ENOENT',
    },)) throw error;
    tagged({ tag: alreadyReported.name, },)
      .debug(String(error,),);
    return false;
  }
}

/**
 Cheap preselection avoids running a lock helper for every unrelated child on each poll.

 @param active - active filename derived from directory contents

 @returns record for checking status and parent

 @throws on an invalid record or a special file
 */
async function inspectChild(active: string,): Promise<SpawnRecord> {
  /**
   Do not follow a link or wait on a named pipe while scanning.
   */
  await using file = await open(
    active,
    constants.O_RDONLY | constants.O_NOFOLLOW
      | constants.O_NONBLOCK,
  );
  if (!(await file.stat()).isFile())
    throw new SpawnStateError(`Expected a regular child session file at ${active}.`,);
  return parseChildRecord(await file.readFile('utf8',),);
}

/**
 Consider only the current parent's stopped children. A racing writer can
 change the message after the first read, so consume only the locked version.

 @param scan - active host directory, parent and delivery mode

 @param filename - one entry in the host directory

 @returns matching report or the empty sentinel when no delivery happened
 */
async function readChild({
  scan,
  filename,
}: {
  readonly scan: Scan;
  readonly filename: string;
},): Promise<string | typeof NO_CHILD> {
  /**
   Renamed reports and pending writes are never candidate notifications.
   */
  const suffix = '.json';
  if (!filename.endsWith(suffix,)) return NO_CHILD;
  try {
    /**
     Use only the observed filename when deciding what to move.
     */
    const {
      active,
      reported,
    } = spawnFiles({
      directory: scan.directory,
      spawnId: filename.slice(
        0,
        -suffix.length,
      ),
    },);
    /**
     The reported transcript belongs to this specific parent session.
     */
    const first = await inspectChild(active,);
    if ((first.parentSessionId !== scan.parentSessionId) || (first.status !== 'stopped')) return NO_CHILD;
    if (!scan.consume) return (await alreadyReported(reported,)) ? NO_CHILD : formatSpawnResult(first,);
    return await withCurrentChild({
      active,
      async work(record,) {
        if ((record.parentSessionId !== scan.parentSessionId) || (record.status !== 'stopped')
          || (record.spawnId !== first.spawnId)
          || (await alreadyReported(reported,))) return NO_CHILD;
        /**
         Build the report before consuming the only active record.
         */
        const text = formatSpawnResult(record,);
        await rename(
          active,
          reported,
        );
        return text;
      },
    },);
  } catch (error) {
    /**
     Another reader consuming the same child is expected.
     */
    const logger = tagged({ tag: readChild.name, },);
    if (hasErrorCode({
      error,
      code: 'ENOENT',
    },)) logger.debug(String(error,),);
    else logger.warn(`spawn state unreadable, so its result cannot be delivered: ${filename}: ${String(error,)}`,);
    return NO_CHILD;
  }
}

/**
 Combine all independent children in directory order, preserving unreadable files.

 @param scan - receiving parent's identity and selected directory

 @returns unreported completions or the same sentinel when none matched

 @example
 ```ts
 const text = await completedChildren({ directory, parentSessionId, consume: true });
 ```
 */
export async function completedChildren(scan: Scan,): Promise<string | typeof NO_CHILD> {
  /**
   Missing directories are normal until the first launch.
   */
  const state: { names?: string[]; } = {};
  try {
    state.names = await readdir(scan.directory,);
  } catch (error) {
    /**
     Keep failures off the caller's protocol stream.
     */
    const logger = tagged({ tag: completedChildren.name, },);
    if (hasErrorCode({
      error,
      code: 'ENOENT',
    },)) logger.debug(String(error,),);
    else logger.warn(`Could not read child results in ${scan.directory}: ${String(error,)}`,);
    return NO_CHILD;
  }
  /**
   Finish and close each record before starting another. A directory wider than the host's
   descriptor budget otherwise makes healthy files fail with EMFILE. Each reader still
   handles its own errors, so a bad entry leaves later siblings available.
   */
  const results = await Array.fromAsync(
    state.names,
    async function read(filename,) {
      return await readChild({
        scan,
        filename,
      },);
    },
  );
  /**
   The directory order stays stable across the asynchronous reads.
   */
  const reports = results.filter(function isMessage(value,): value is string {
    return (typeof value) === 'string';
  },);
  if (reports.length === 0) return NO_CHILD;
  return reports.join(REPORT_SEPARATOR,);
}

//endregion Matching and consuming
