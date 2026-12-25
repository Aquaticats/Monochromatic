/**
 Registers a module load hook that records every module URL a child program
 loads into the file named by `MVM_LOADED_MODULE_LOG`, so a test can tell which
 backend folders the program loaded.

 @module
 */

import { appendFile, } from 'node:fs/promises';
import { registerHooks, } from 'node:module';

registerHooks({
  async load(url, context, nextLoad,) {
    /**
     Path of the log file the test named, if it named one.
     */
    const { MVM_LOADED_MODULE_LOG: logPath, } = process.env;
    if (logPath === undefined)
      return await nextLoad(
        url,
        context,
      );
    if (logPath === '')
      return await nextLoad(
        url,
        context,
      );
    if (url.startsWith('file:',)) {
      await appendFile(
        logPath,
        `${url}\n`,
      );
    }
    return await nextLoad(
      url,
      context,
    );
  },
},);
