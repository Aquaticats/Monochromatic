/**
 The `shell` and `exec` subcommand parsers: open a serial console to a running
 VM, or run a command inside one.

 @module
 */

// TODO: deprecate Optique
import { object, } from '@optique/core/constructs';
// TODO: deprecate Optique
import { message, } from '@optique/core/message';
// TODO: deprecate Optique
import {
  map,
  multiple,
} from '@optique/core/modifiers';
// TODO: deprecate Optique
import {
  argument,
  command,
} from '@optique/core/primitives';
// TODO: deprecate Optique
import {
  string,
  type ValueParser,
} from '@optique/core/valueparser';

import { standardInputOption, } from './index-parsers-run-options.ts';
import type {
  MvmArgs,
  SubcommandParser,
} from './index-parsers.ts';

/**
 TODO: deprecate Optique
 Value parser for VM name arguments, displayed as NAME in help
 */
export const name: ValueParser<'sync', string> = string({ metavar: 'NAME', },);

/**
 TODO: deprecate Optique
 Value parser for individual command tokens after `--`, displayed as COMMAND in help
 */
export const commandToken: ValueParser<'sync', string> = string({ metavar: 'COMMAND', },);

//region Subcommand parsers

/**
 TODO: deprecate Optique
 Parser for `shell <name>`
 */
export const shellCmd: SubcommandParser = command(
  'shell',
  map(
    object({ name: argument(name,), },),
    function toShellArgs(v: { readonly name: string; },): MvmArgs {
      return {
        cmd: 'shell',
        ...v,
      };
    },
  ),
  { brief: message`Open a serial console to a running VM`, },
);

/**
 TODO: deprecate Optique
 Parser for `exec [--stdin] <name> -- <words...>` -- run a command in an existing VM

 The words stay words here: the backend that knows the guest's shell builds the
 line it reads, from one word the whole line or from several words of their own.
 */
export const execCmd: SubcommandParser = command(
  'exec',
  map(
    object({
      name: argument(name,),
      standardInput: standardInputOption,
      args: multiple(argument(commandToken,),),
    },),
    function toExecArgs(v: {
      readonly name: string;
      readonly standardInput: boolean;
      readonly args: readonly string[];
    },): MvmArgs {
      return {
        cmd: 'exec',
        name: v.name,
        standardInput: v.standardInput,
        words: v.args,
      };
    },
  ),
  { brief: message`Run a command inside a named VM: one word is the whole shell line the guest reads, several words are that command's words`, },
);

//endregion Subcommand parsers
