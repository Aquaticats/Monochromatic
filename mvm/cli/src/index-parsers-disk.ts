/**
 Option parsers for `--disk-gib GIB`, shared by the subcommands that take it.
 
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
import { integer, } from '@optique/core/valueparser';

import {
  MINIMUM_DISK_GIB,
  type SizeRequest,
} from './backend/size-request.ts';

/* oxlint-disable typescript/no-explicit-any -- Parser is invariant in TState; the option parser's state type is optique's own and no caller reads it */
/**
 TODO: deprecate Optique
 Option parser for `--disk-gib GIB` on `create` and `sizes`.
 */
export const diskOption: Parser<'sync', SizeRequest['diskGiB'], any> = optional(
  option(
    '--disk-gib',
    integer({
      metavar: 'GIB',
      min: MINIMUM_DISK_GIB,
    },),
    {
      description:
        message`Least disk the machine may have, in gibibytes; machines on this computer, the Windows computer and the Mac, at Google Cloud and at Amazon get at least this much, and every other backend refuses it because it cannot choose a disk size`,
    },
  ),
);

/**
 TODO: deprecate Optique
 Option parser for `--disk-gib GIB` on `run-commit`.
 */
export const runCommitDiskOption: Parser<'sync', SizeRequest['diskGiB'], any> = optional(
  option(
    '--disk-gib',
    integer({
      metavar: 'GIB',
      min: MINIMUM_DISK_GIB,
    },),
    { description: message`Least disk a fresh machine may have, in gibibytes`, },
  ),
);
/* oxlint-enable typescript/no-explicit-any */
