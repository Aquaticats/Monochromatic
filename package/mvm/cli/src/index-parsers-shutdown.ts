/**
 Command-line parser for the `shutdown` command.

 @module
 */

import { object, } from '@optique/core/constructs';
import { message, } from '@optique/core/message';
import { map, } from '@optique/core/modifiers';
import { command, } from '@optique/core/primitives';

import type {
  MvmArgs,
  SubcommandParser,
} from './index-parsers.ts';

/**
 Parser for `shutdown`
 */
export const shutdownCmd: SubcommandParser = command(
  'shutdown',
  map(
    object({},),
    function toShutdownArgs(): MvmArgs {
      return { cmd: 'shutdown', };
    },
  ),
  { brief: message`End the account's server: it finishes any command it is running, takes no new command and then ends`, },
);
