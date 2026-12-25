/**
 Records every module URL a child program loads into the file named by
 `MVM_LOADED_MODULE_LOG`, so a test can tell which backend folders it loaded.

 @module
 */

import { appendFileSync, } from 'node:fs';

/**
 Records a module URL when the test named a log file and loads the module.

 @param url - module URL being loaded

 @param context - load context handed to the next hook

 @param nextLoad - next hook that reads the module

 @returns what the next hook answered
 */
export async function load(
  url: string,
  context: Record<string, unknown>,
  nextLoad: (
    url: string,
    context?: Record<string, unknown>,
  ) => Promise<unknown>,
): Promise<unknown> {
  /**
   Path of the log file the test named, or empty text when it named none.
   */
  const logPath = process.env.MVM_LOADED_MODULE_LOG ?? '';
  if ((logPath !== '') && url.startsWith('file:',))
    appendFileSync(logPath, `${url}\n`,);
  return await nextLoad(url, context,);
}
