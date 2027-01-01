/**
 Serialize a claim, completion or delivery on its own open record.
 util-linux flock inherits the open file description as stdin. The lock
 survives the helper's exit and is released by closing the handle, including
 on a crash. A waiter that opened an older inode must re-read the new file.
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { constants, } from 'node:fs';
import {
  lstat,
  open,
  type FileHandle,
} from 'node:fs/promises';

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import {
  parseChildRecord,
  type SpawnRecord,
  SpawnStateError,
} from './child-record.ts';

//region File ownership

/**
 Ask only for the kernel lock. The helper does no user work.
 Use the system search path even when a CLI receives an empty terminal PATH.

 @param handle - open file whose lifetime bounds the lock

 @throws SpawnStateError when this host cannot lock the record
 */
async function lockForUpdate(handle: FileHandle,): Promise<void> {
  /**
   The lock is attached to this descriptor, including in the parent.
   */
  const child = spawn(
    'flock',
    [
      '--exclusive',
      '0',
    ],
    {
      env: {},
      stdio: [
        handle.fd,
        'ignore',
        'inherit',
      ],
    },
  );
  /**
   A close after exit confirms the lock or reports the failed attempt.
   */
  const closed: readonly unknown[] = await once(
    child,
    'close',
  );
  /**
   Signal termination can leave the code absent.
   */
  const [code, signal,] = closed;
  if (code !== 0)
    throw new SpawnStateError(`flock could not lock a child session record (exit ${String(code,)}, signal ${String(signal,)}). Check util-linux and file locking on this filesystem.`,);
}

/**
 The record vanished between directory lookup and acquiring its descriptor.
 */
export const NO_CHILD: unique symbol = Symbol('agent-spawn/child-not-available-for-update',);

/**
 Read a verified record for one state transition. An update that replaces
 a file wakes any competing callers on the old inode. Those callers retry
 on the new inode, including when the operation moved the record to reported.

 @param active - host-selected state path

 @param work - state transition while the named record is exclusively held

 @returns result or sentinel for an absent record

 @throws SpawnStateError if the entry cannot safely be used

 @example
 ```ts
 await withCurrentChild({ active, work: consume });
 ```
 */
export async function withCurrentChild<Result>({
  active,
  work,
}: {
  readonly active: string;
  readonly work: (record: SpawnRecord,) => Promise<Result>;
},): Promise<Result | typeof NO_CHILD> {
  /**
   A state file is never a symlink or a pipe.
   */
  const flags = constants.O_RDONLY | constants.O_NOFOLLOW
    | constants.O_NONBLOCK;
  // Acquiring locks for multiple versions at once could deadlock. A stale
  // descriptor is always closed before the next open.
  /* oxlint-disable eslint/no-await-in-loop -- a changed inode means the last attempt must release its own lock before the next open. See doc/serial-child-state.md. */
  for (;;) {
    try {
      /**
       Keep the same handle through read, update and publication.
       */
      await using handle = await open(
        active,
        flags,
      );
      /**
       The identity of the inode this caller will lock.
       */
      const opened = await handle.stat({ bigint: true, },);
      if (!opened.isFile()) throw new SpawnStateError(`Expected a regular file at ${active}. Check the child session directory.`,);
      await lockForUpdate(handle,);
      /**
       Match the directory entry after waiting for an earlier operation.
       */
      const current = await lstat(
        active,
        { bigint: true, },
      );
      if ((opened.ino !== current.ino) || (opened.dev !== current.dev)) continue;
      /**
       Parse only the bytes from this locked and verified inode.
       */
      const text = await handle.readFile('utf8',);
      return await work(parseChildRecord(text,),);
    } catch (error) {
      if ((!hasErrorCode({
        error,
        code: 'ENOENT',
      },)) || (!(Error.isError(error,)))
        || (!('path' in error))
        || (error.path !== active)
        || (!('syscall' in error))
        || ((error.syscall !== 'open') && (error.syscall !== 'lstat'))) throw error;
      tagged({ tag: withCurrentChild.name, },)
        .debug(`Child entry ${active} changed during lookup (${String(error,)}).`,);
      return NO_CHILD;
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

//endregion File ownership
