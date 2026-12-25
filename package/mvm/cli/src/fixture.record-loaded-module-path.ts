/**
 Records every module URL a child program loads into the file named by
 `MVM_LOADED_MODULE_LOG`, so a test can tell which backend folders it loaded.

 @module
 */

import { appendFile, } from 'node:fs/promises';
import type { LoadHookContext, } from 'node:module';
import type { ReadonlyDeep, } from 'type-fest';

/**
 Records a module URL when the test named a log file and loads the module.

 @param args - module URL, load context and the next hook, as Node's loader supplies them

 @returns what the next hook answered

 @example
 ```ts
 await load('file:///program.module.ts', context, nextLoad);
 ```
 */
export async function load(
  ...[url, context, nextLoad]: readonly [
    url: string,
    context: ReadonlyDeep<LoadHookContext>,
    nextLoad: (
      url: string,
      context?: ReadonlyDeep<Partial<LoadHookContext>>,
    ) => Promise<unknown>,
  ]
): Promise<unknown> {
  /**
   Path of the log file the test named, when it named one.
   */
  const { MVM_LOADED_MODULE_LOG: logPath, } = process.env;
  if ((logPath !== undefined) && (logPath !== '') && url.startsWith('file:',)) {
    await appendFile(
      logPath,
      `${url}\n`,
    );
  }
  return await nextLoad(
    url,
    context,
  );
}
