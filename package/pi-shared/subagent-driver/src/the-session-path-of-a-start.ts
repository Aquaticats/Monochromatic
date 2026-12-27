/**
 Reads the `PATH` a start gives its session's own processes: the checkout's folders from the list `chromapm install`
 writes, then the inherited path, each entry once.

 @module
 */

import { searchPathWithCheckoutFolders, } from '@monochromatic-dev/environment-checkout-folders-on-search-path/ts';
import { env, } from 'node:process';

/**
 Reads the `PATH` the session's own processes get, which a systemd unit does not inherit from the shell that started this command.

 It is read before any check that asks about the session, and reading it makes nothing: it is one question of the environment
 the run is about to be started with, and a start refused after it leaves no worktree, no run folder and no unit.

 @param checkoutFolder - the folder the session's environment is read in

 @param searchPath - search path the process inherited

 @returns the `PATH` the session's own processes get

 @throws Error when the checkout has no folder list or the list cannot be read

 @example
 ```ts
 const path = await sessionPathOfAStart({ checkoutFolder: '/repo', searchPath: '/usr/bin:/bin', });
 ```
 */
export async function sessionPathOfAStart({
  checkoutFolder,
  searchPath = env.PATH ?? '',
}: {
  readonly checkoutFolder: string;
  readonly searchPath?: string;
},): Promise<string> {
  return await searchPathWithCheckoutFolders({
    checkout: checkoutFolder,
    searchPath,
  },);
}
