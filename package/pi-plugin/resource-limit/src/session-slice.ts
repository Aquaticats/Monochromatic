/**
 Start and retire one outer Pi session. Only this package's validated
 ownership records are eligible for crash cleanup. Containment is checked
 in the live kernel, separately from the service manager's acknowledgement.
 */

import { execFile, } from 'node:child_process';
import {
  readdir,
  unlink,
} from 'node:fs/promises';
import { promisify, } from 'node:util';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  emptyGroup,
  ResourceSetupError,
  verifyBudget,
} from './cgroup.ts';
import {
  launchToken,
  properties,
  sessionSlice,
} from './profiles.ts';
import { runtimeDirectory, } from './runtime-directory.ts';
import {
  isToken,
  launcherAlive,
  markerPath,
  matchesSessionGroup,
  publishOwner,
  readOwner,
  type Session,
  startTicks,
} from './session-owner.ts';

//region Manager operations

/**
 Node's specialized callback adapter keeps the returned child process out of
 the callback's return type. See `doc/troubleshooting/oxlint-promisify-void-return.md`.
 */
const promisifyExecFile: (original: typeof execFile,) => typeof execFile.__promisify__ = promisify;

/**
 Use an argument vector with the user manager. Never wait for a password prompt.
 */
const execute = promisifyExecFile(execFile,);

/**
 Request one manager operation, keeping command output away from Pi's stdout.

 @param args - operation and the specific owned unit

 @returns trimmed answer of the user manager
 */
async function manager(args: readonly string[],): Promise<string> {
  /**
   The manager's text is consumed only by the controller.
   */
  const { stdout, } = await execute(
    'systemctl',
    [
      '--user',
      '--no-ask-password',
      ...args,
    ],
    { encoding: 'utf8', },
  );
  return stdout.trim();
}

/**
 Find the actual controller path. Inactive units have no cgroup.

 @param id - validated random session identifier

 @returns group path reported for the named slice
 */
async function groupOf(id: string,): Promise<string> {
  return await manager([
    'show',
    '--property=ControlGroup',
    '--value',
    sessionSlice(id,),
  ],);
}

/**
 Stop before reverting runtime properties. Both operations are idempotent on
 an inactive transient slice. On a failure the marker must remain for a retry.

 @param id - id of an owned session
 */
async function retire(id: string,): Promise<void> {
  /**
   The fixed suffix and token cannot name an ancestor.
   */
  const unit = sessionSlice(id,);
  await manager([
    'stop',
    unit,
  ],);
  await manager([
    'revert',
    unit,
  ],);
}

//endregion Manager operations

//region Crash recovery

/**
 Ignore a stale marker unless both the original launcher and every remaining
 member are gone. Never infer an empty slice from a failed manager query.

 @param root - verified private directory for this user manager

 @param id - session recovered from one candidate filename
 */
async function reapOne({
  root,
  id,
}: {
  readonly root: string;
  readonly id: string
},): Promise<void> {
  /**
   Cross-check the name, directory, mode and stored launcher identity.
   */
  const session = await readOwner({
    root,
    id,
  },);
  if (await launcherAlive(session,)) return;
  /**
   An existing populated group can still be doing useful work.
   */
  const group = await groupOf(id,);
  if ((group !== '') && ((group !== session.group) || (!await emptyGroup(group,)))) return;
  await retire(id,);
  await unlink(markerPath(session,),);
}

/**
 Reap only dead and empty sessions. One unreadable marker need not break a new launch.

 @param root - verified private directory for the active login

 @param warn - visible diagnostic channel of the launcher

 @example
 ```ts
 await reapSessions({ root, warn });
 ```
 */
export async function reapSessions({
  root,
  warn,
}: {
  readonly root: string;
  readonly warn: (message: string,) => void;
},): Promise<void> {
  /**
   Each marker owns one independent slice.
   */
  const names = await readdir(root,);
  await Promise.all(names.map(async function inspect(name,) {
    if (!name.endsWith('.json',)) return;
    /**
     Remove exactly the known file extension.
     */
    const id = name.slice(
      0,
      -'.json'.length,
    );
    if (!isToken(id,)) return;
    try {
      await reapOne({
        root,
        id,
      },);
    } catch (error) {
      if (Error.isError(error,) && ('code' in error)
        && (error.code === 'ENOENT')) {
        tagged({ tag: inspect.name, },)
          .debug(String(error,),);
        return;
      }
      warn(`Could not verify or retire the Pi session ${name} in ${root} (${String(error,)}). Its record was left for inspection.`,);
    }
  },),);
}

//endregion Crash recovery

//region Owned session lifetime

/**
 Create one independently limited slice. No Pi work starts until every
 cgroup file agrees with the approved profile and the owner is recorded.

 @param warn - launcher diagnostic channel for a failed cleanup

 @returns validated session for host and child scopes

 @throws ResourceSetupError when the session cannot be established

 @example
 ```ts
 const session = await beginSession(warn);
 ```
 */
export async function beginSession(warn: (message: string,) => void,): Promise<Session> {
  /**
   A private login directory is a prerequisite for the handshake.
   */
  const root = await runtimeDirectory();
  await reapSessions({
    root,
    warn,
  },);
  /**
   Unique session name and independent proof for nested launchers.
   */
  const id = launchToken();
  /**
   Never install a shared aggregate property on an ancestor.
   */
  const unit = sessionSlice(id,);
  await manager([
    'start',
    unit,
  ],);
  try {
    await manager([
      'set-property',
      '--runtime',
      unit,
      ...properties('session',),
    ],);
    /**
     Actual unit path is owned by the user manager.
     */
    const group = await groupOf(id,);
    if (!matchesSessionGroup({
      group,
      id,
    },))
      throw new ResourceSetupError(`systemctl reported an unexpected group for ${unit} (${group}).`,);
    await verifyBudget({
      group,
      profile: 'session',
    },);
    /**
     Every child checks its membership and the outer launcher's start time.
     */
    const session: Session = {
      id,
      nonce: launchToken(),
      pid: process.pid,
      start: await startTicks(process.pid,),
      group,
      root,
    };
    await publishOwner(session,);
    return session;
  } catch (error) {
    try {
      await retire(id,);
    } catch (cleanupError) {
      warn(`Could not remove the partially configured Pi slice ${unit} (${String(cleanupError,)}).`,);
    }
    throw error;
  }
}

/**
 Clean up only the session started by this same live launcher.
 A later process reusing its number cannot impersonate the owner.

 @param session - session returned by this launcher's beginSession

 @throws ResourceSetupError when the marker no longer confirms ownership

 @example
 ```ts
 await endSession(session);
 ```
 */
export async function endSession(session: Session,): Promise<void> {
  /**
   Recheck ownership just before acting on a live unit.
   */
  const current = await readOwner(session,);
  if ((current.nonce !== session.nonce) || (current.pid !== process.pid)
    || (current.group !== session.group)
    || (!await launcherAlive(current,)))
    throw new ResourceSetupError('Pi session ownership changed during shutdown. The unit was left alone.',);
  await retire(current.id,);
  await unlink(markerPath(current,),);
}

//endregion Owned session lifetime
