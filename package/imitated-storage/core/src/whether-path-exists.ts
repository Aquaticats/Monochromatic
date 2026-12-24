/**
 Asks whether something stands at a path, without waiting on the event loop's own thread.

 This file imports only Node's own modules: the guest of the imitated storage run gets this folder alone.

 @packageDocumentation
 */

import { stat, } from 'node:fs/promises';

/**
 Tells whether a path leads to something. Like `existsSync`, every failure to look, a refused permission included, counts
 as nothing being there.

 @param path - path to look at

 @returns whether `stat` succeeds on it

 @example
 ```ts
 await pathExists('/dev/kvm',);
 ```
 */
export async function pathExists(path: string,): Promise<boolean> {
  /**
   What came of looking.
   */
  const [looked,] = await Promise.allSettled([stat(path,),],);
  return looked.status === 'fulfilled';
}
