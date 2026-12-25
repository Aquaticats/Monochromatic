/**
 Registers a synchronous module load hook that writes each loaded file URL to
 standard error with a marker, so a test that captures a child's standard error
 can tell which backend folders the program loaded.

 @module
 */

import { registerHooks, } from 'node:module';

/**
 What this hook is handed beside the URL and passes on unread.
 */
type UnreadLoadContext = {
  readonly conditions: readonly string[];
};

registerHooks({
  load(
    url,
    _context: UnreadLoadContext,
    nextLoad,
  ) {
    if (url.startsWith('file:',)) {
      process.stderr
        .write(`MVM-LOADED-MODULE ${url}\n`,);
    }
    // Node hands the next hook this call's own context when none is named.
    return nextLoad(url,);
  },
},);
