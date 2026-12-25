/**
 Records every module URL a child program loads into the file named by
 `MVM_LOADED_MODULE_LOG`, so a test can tell which backend folders it loaded.

 @module
 */

import { appendFile, } from 'node:fs/promises';
import type { ReadonlyDeep, } from 'type-fest';

/**
 Records a module URL when the test named a log file and loads the module.

 @param url - module URL being loaded

 @param context - load context handed to the next hook

 @param nextLoad - next hook that reads the module

 @returns what the next hook answered

 @example
 ```ts
 export const load = async function load(url, context, nextLoad) { return await nextLoad(url, context); };
 ```
 */
export const load = async function load(
  url: string,
  context: ReadonlyDeep<Record<string, unknown>>,
  nextLoad: (
    url: string,
    context?: ReadonlyDeep<Record<string, unknown>>,
  ) => Promise<unknown>,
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
};
