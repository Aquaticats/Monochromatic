/**
 Tells a session daemon that is gone apart from a listener that is there.

 A launch that could not verify its listener asks this: only a gone daemon is a
 reason to start one and check again, while a listener that is there stays
 refused.

 @module
 */

import { once, } from 'node:events';
import { lstat, } from 'node:fs/promises';
import { connect, } from 'node:net';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

//region Asking the socket itself

/**
 Asks the kernel whether anything still listens on a Unix socket file, by
 connecting and closing at once. No libvirt request is sent, and connecting
 starts nothing.

 Only a socket file that refuses the connection counts as left: every other
 answer, such as a full backlog or a denied permission, leaves the listener
 standing so that it is refused rather than replaced. A file that is not a
 socket is not a daemon's leftover either.

 @param pinned - private hard link to the socket that was checked

 @returns whether the socket file has no listener behind it

 @example
 ```ts
 await listenerHasLeft('/run/user/1000/mvm-abc/s');
 ```
 */
export async function listenerHasLeft(pinned: string,): Promise<boolean> {
  /**
   Logger scoped to the question so its outcome is attributable.
   */
  const rl = tagged({ tag: listenerHasLeft.name, },);
  if (!(await lstat(pinned,)).isSocket())
    return false;
  /**
   Connection that is only opened and closed.
   */
  const connection = connect(pinned,);
  /**
   Closes the connection however the question ends.
   */
  using _closing = {
    [Symbol.dispose](): void {
      connection.destroy();
    },
  };
  try {
    await once(
      connection,
      'connect',
    );
    return false;
  }
  catch (error) {
    rl.debug(`connecting to ${pinned}: ${String(error,)}`,);
    return Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ECONNREFUSED');
  }
}

//endregion Asking the socket itself
