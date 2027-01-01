/**
 The parser for `--delete-after DURATION`, which asks a provider to delete a
 machine after a time whatever happens here.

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
 Option parser for `--delete-after DURATION`, asking the provider to delete a
 machine after that time whatever happens here.
 */
export const deleteAfterOption: Parser<'sync', any, any> = optional(
  option(
    '--delete-after',
    string({ metavar: 'DURATION', },),
    {
      description:
        message`After how long the provider deletes the machine whatever happens here, as the duration the provider's own flag takes (for example 30m or 1d2h3m4s); Google Cloud's Compute Engine machines support it, and every other backend refuses it`,
    },
  ),
);
/* oxlint-enable typescript/no-explicit-any */
