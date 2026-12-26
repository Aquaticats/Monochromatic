/**
 Gives the window tests of a job a folder for their sockets, in `XDG_RUNTIME_DIR`.

 The nested compositor starts a message bus whose socket lies two folders below it, and the path of a socket may hold a
 little over a hundred bytes. A folder inside `RUNNER_TEMP` was too deep for that: the bus answered "Socket name too
 long" in release run 51929334572. So the folder a runner has is kept, and one made here lies directly in the folder for
 temporary files.

 Imports only `node:` modules, because the jobs run it with the runner's own Node.

 @module
 */

import { mkdtemp, } from 'node:fs/promises';
import { tmpdir, } from 'node:os';
import { join, } from 'node:path';

/**
 Makes the folder on a GitHub Actions runner that names none. Everywhere else the variable is left as it is, so a
 developer's window tests use the folder of the login session.

 @example
 ```ts
 await giveRuntimeFolder();
 ```
 */
export async function giveRuntimeFolder(): Promise<void> {
  if (process.env
    .GITHUB_ACTIONS
    !== 'true') return;
  if ((process.env
    .XDG_RUNTIME_DIR
    ?? '') !== '') return;
  // mkdtemp makes a folder only this account can open, as the specification of the variable asks.
  process.env
    .XDG_RUNTIME_DIR = await mkdtemp(join(
      tmpdir(),
      'wt-',
    ),);
}
