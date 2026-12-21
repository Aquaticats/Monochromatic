/**
 An outer launcher writes its own identity only after the session slice is live.
 A nested launcher must find the same marker, process and actual cgroup.
 */

import {
  lstat,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  ownGroup,
  ResourceSetupError,
} from './cgroup.ts';
import { sessionSlice, } from './profiles.ts';
import { runtimeDirectory, } from './runtime-directory.ts';

//region Session identity

/**
 The environment points to a private record, never to arbitrary unit names.
 */
export const SESSION_VARIABLE = 'MONOCHROMATIC_PI_SESSION';

/**
 Independent proof required before inheriting another invocation's session.
 */
export const NONCE_VARIABLE = 'MONOCHROMATIC_PI_LAUNCH';

/**
 A launch token is the hex spelling of a UUID without separators.
 */
const TOKEN_LENGTH = 32;

/**
 Owner read and write only for the private session proof.
 */
const MARKER_MODE = 0o600;

/**
 Start time is field 22 of proc_pid_stat(5).
 The first field after the parenthesized command name is field 3.
 */
const START_TIME_FIELD = 22;

/**
 The command name ends just before the state field.
 */
const STATE_FIELD = 3;

/**
 Field offset in the suffix that follows the command name.
 */
const START_TICKS_INDEX = START_TIME_FIELD - STATE_FIELD;

/**
 User, group and other access bits, leaving file type bits out.
 */
const ACCESS_MODE = 0o777;

/**
 The controller, its kernel start identity and the validated runtime paths.
 */
export type Session = {
  readonly id: string;
  readonly nonce: string;
  readonly pid: number;
  readonly start: string;
  readonly group: string;
  readonly root: string;
};

/**
 Reject any identifier that could change the path or the unit hierarchy.

 @param value - token read from the runtime directory or process environment

 @returns whether the component is an exact launch token

 @example
 ```ts
 isToken('../other');
 ```
 */
export function isToken(value: unknown,): value is string {
  if (((typeof value) !== 'string') || (value.length !== TOKEN_LENGTH)) return false;
  for (const character of value) {
    if (!'0123456789abcdef'.includes(character,)) return false;
  }
  return true;
}

/**
 Get process birth ticks without inspecting its environment or arguments.

 @param pid - launcher process whose identity is being verified

 @returns start clock reading stable across a single process lifetime

 @throws ResourceSetupError for an unreadable start time

 @example
 ```ts
 await startTicks(process.pid);
 ```
 */
export async function startTicks(pid: number,): Promise<string> {
  /**
   The command name itself can include a closing parenthesis or spaces.
   */
  const row = await readFile(
    `/proc/${pid}/stat`,
    'utf8',
  );
  /**
   Everything after the final closing parenthesis is a fixed sequence.
   */
  const split = row.lastIndexOf(') ',);
  /**
   Kernel tick reading. Retain the original decimal string.
   */
  const ticks = row.slice(split + ') '.length,)
    .split(' ',)[START_TICKS_INDEX];
  if ((split === (-1)) || (ticks === undefined)
    || (!Number.isSafeInteger(Number(ticks,),))
    || (Number(ticks,) <= 0))
    throw new ResourceSetupError(`Cannot identify Pi's launcher in /proc/${pid}/stat.`,);
  return ticks;
}

/**
 The launcher's file belongs only to its session.

 @param session - validated runtime root and launch identifier

 @returns marker path for the one owned session

 @example
 ```ts
 markerPath(session);
 ```
 */
export function markerPath(session: Pick<Session, 'root' | 'id'>,): string {
  if (!isToken(session.id,)) throw new ResourceSetupError('Invalid Pi session identifier.',);
  return join(
    session.root,
    `${session.id}.json`,
  );
}

/**
 Record exactly one owner without overwriting a live marker.

 @param session - validated group and independent launcher identity

 @example
 ```ts
 await publishOwner(session);
 ```
 */
export async function publishOwner(session: Session,): Promise<void> {
  await writeFile(
    markerPath(session,),
    JSON.stringify(session,),
    {
      flag: 'wx',
      mode: MARKER_MODE,
    },
  );
}

//endregion Session identity

//region Validate stored and inherited state

/**
 A group must be the session slice under the fixed parent tree.

 @param group - kernel control group path to check

 @param id - session token from the marker's filename

 @returns whether the supplied path identifies the expected session

 @example
 ```ts
 matchesSessionGroup({ group, id });
 ```
 */
export function matchesSessionGroup({
  group,
  id,
}: {
  readonly group: string;
  readonly id: string
},): boolean {
  return isToken(id,)
    && group.startsWith('/',)
    && (!group.includes('/../',))
    && (!group.includes('/./',))
    && group.endsWith(`/pi.slice/pi-resource.slice/${sessionSlice(id,)}`,);
}

/**
 Load only a private regular file with a matching path and unit.

 @param root - trusted login runtime directory

 @param id - session token selected by the child or stale marker scan

 @returns confirmed marker contents

 @throws ResourceSetupError when a purported record does not establish ownership

 @example
 ```ts
 await readOwner({ root, id });
 ```
 */
export async function readOwner({
  root,
  id,
}: Pick<Session, 'root' | 'id'>,): Promise<Session> {
  /**
   A validated token cannot escape the runtime directory.
   */
  const path = markerPath({
    root,
    id,
  },);
  /**
   Check owner and permissions before parsing.
   */
  const facts = await lstat(path,);
  if ((!facts.isFile()) || (facts.uid !== process.getuid?.())
    || ((facts.mode & ACCESS_MODE) !== MARKER_MODE))
    throw new ResourceSetupError(`Pi does not own a private marker at ${path}.`,);
  /**
   Session fields stay untrusted until their shape and cross references agree.
   */
  const data: unknown = JSON.parse(await readFile(
    path,
    'utf8',
  ),);
  if (((typeof data) !== 'object') || (data === null)
    || (!('root' in data))
    || (data.root !== root)
    || (!('id' in data))
    || (data.id !== id)
    || (!('nonce' in data))
    || (!isToken(data.nonce,))
    || (!('pid' in data))
    || ((typeof data.pid) !== 'number')
    || (!Number.isSafeInteger(data.pid,))
    || (data.pid <= 0)
    || (!('start' in data))
    || ((typeof data.start) !== 'string')
    || (!Number.isSafeInteger(Number(data.start,),))
    || (Number(data.start,) <= 0)
    || (!('group' in data))
    || ((typeof data.group) !== 'string')
    || (!matchesSessionGroup({
      group: data.group,
      id,
    },)))
    throw new ResourceSetupError(`Pi cannot verify the session record at ${path}.`,);
  return {
    id,
    root,
    group: data.group,
    nonce: data.nonce,
    pid: data.pid,
    start: data.start,
  };
}

/**
 A reused process number is not a live owner. Other read failures are inconclusive.

 @param session - identity from a private session record

 @returns whether the original launcher is still present

 @example
 ```ts
 await launcherAlive(session);
 ```
 */
export async function launcherAlive(session: Session,): Promise<boolean> {
  try {
    return (await startTicks(session.pid,)) === session.start;
  } catch (error) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT')) {
      tagged({ tag: launcherAlive.name, },)
        .debug(String(error,),);
      return false;
    }
    throw error;
  }
}

/**
 A copied environment alone does not put the child in a controlled session.

 @returns verified session containing this process

 @throws ResourceSetupError if this invocation has no live containing session

 @example
 ```ts
 const session = await inheritedSession();
 ```
 */
export async function inheritedSession(): Promise<Session> {
  /**
   The id is never used as a path before validating its spelling.
   */
  const id = process.env[SESSION_VARIABLE];
  if (!isToken(id,)) throw new ResourceSetupError('No active Pi session marker was inherited.',);
  /**
   The value is authoritative only in the matching kernel slice.
   */
  const session = await readOwner({
    root: await runtimeDirectory(),
    id,
  },);
  if ((session.nonce !== process.env[NONCE_VARIABLE]) || (!await launcherAlive(session,))
    || (!(await ownGroup()).startsWith(`${session.group}/`,)))
    throw new ResourceSetupError('The Pi launch marker and process membership do not agree.',);
  return session;
}

//endregion Validate stored and inherited state
