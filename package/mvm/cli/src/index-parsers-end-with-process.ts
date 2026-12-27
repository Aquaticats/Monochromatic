/**
 The parser for `--end-with-process PID`, which keeps a created machine only as
 long as the named process on this computer runs.

 @module
 */

// TODO: deprecate Optique
import { message, } from '@optique/core/message';
// TODO: deprecate Optique
import { optional, } from '@optique/core/modifiers';
// TODO: deprecate Optique
import type { Parser, } from '@optique/core/parser';
// TODO: deprecate Optique
import { option, } from '@optique/core/primitives';
// TODO: deprecate Optique
import { string, } from '@optique/core/valueparser';

/* oxlint-disable typescript/no-explicit-any -- Parser is invariant in TState; the option parser's state type is optique's own and no caller reads it */
/**
 TODO: deprecate Optique
 Option parser for `--end-with-process PID`, naming the process on this computer
 the machine ends with.
 */
export const endWithProcessOption: Parser<'sync', any, any> = optional(
  option(
    '--end-with-process',
    string({ metavar: 'PID', },),
    {
      description:
        message`Process number on this computer the machine ends with: its record names that process with its start time before the provider is asked, so the next mvm command on that provider ends the machine and its disk once the process is gone, and the machine is kept while the process runs; works with every rented backend and auto wherever the machine lands, on local backends where the sweep exists; refused before anything is made when no such process runs; may stand beside --delete-after, and whichever comes first ends the machine`,
    },
  ),
);
/* oxlint-enable typescript/no-explicit-any */
