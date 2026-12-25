/**
 Registers a synchronous module load hook that writes each loaded file URL to
 standard error with a marker, so a test that captures a child's standard error
 can tell which backend folders the program loaded.

 @module
 */

import {
  registerHooks,
  type LoadFnOutput,
} from 'node:module';

registerHooks({
  load: function load(
    url: string,
    _context: object,
    nextLoad: (url: string,) => LoadFnOutput,
  ): LoadFnOutput {
    if (url.startsWith('file:',)) {
      process.stderr
        .write(
          `MVM-LOADED-MODULE ${url}\n`,
        );
    }
    return nextLoad(url,);
  },
},);
