/**
 The file-transfer subcommand parsers: `push` and `pull`.

 They live apart from the other subcommands so neither file grows past what one
 reader can hold, and they carry their own two value parsers for the name and the
 path they take, which the other commands spell the same way.
 
 @module
 */

// TODO: deprecate Optique
import {
  object,
} from '@optique/core/constructs';
// TODO: deprecate Optique
import { message, } from '@optique/core/message';
// TODO: deprecate Optique
import { map, } from '@optique/core/modifiers';
// TODO: deprecate Optique
import type { Parser, } from '@optique/core/parser';
// TODO: deprecate Optique
import {
  argument,
  command,
} from '@optique/core/primitives';
// TODO: deprecate Optique
import { string, } from '@optique/core/valueparser';

import type { MvmArgs, } from './index-parsers.ts';

/**
 TODO: deprecate Optique
 Subcommand parser producing {@link MvmArgs}.
 Uses `any` for TState because Parser is invariant in TState
 and the deeply-nested state types are opaque implementation details.
 */
// oxlint-disable-next-line typescript/no-explicit-any -- Parser is invariant in TState; opaque nested state types can't use unknown
type SubcommandParser = Parser<'sync', MvmArgs, any>;

/**
 TODO: deprecate Optique
 Value parser for VM name arguments, displayed as NAME in help
 */
const name = string({ metavar: 'NAME', },);

/**
 TODO: deprecate Optique
 Value parser for file path arguments, displayed as PATH in help.
 */
const path = string({ metavar: 'PATH', },);

/**
 TODO: deprecate Optique
 Parser for `push <name> <hostPath> <guestPath>` -- copy file from host into VM.
 */
export const pushCmd: SubcommandParser = command(
  'push',
  map(
    object({
      name: argument(name,),
      hostPath: argument(path,),
      guestPath: argument(path,),
    },),
    function toPushArgs(
      v: {
        readonly name: string;
        readonly hostPath: string;
        readonly guestPath: string;
      },
    ): MvmArgs {
      return {
        cmd: 'push',
        name: v.name,
        hostPath: v.hostPath,
        guestPath: v.guestPath,
      };
    },
  ),
  { brief: message`Copy a file from the host into a running VM; a Google Cloud path below /root is written as root`, },
);

/**
 TODO: deprecate Optique
 Parser for `pull <name> <guestPath> <hostPath>` -- copy file from VM to host.
 */
export const pullCmd: SubcommandParser = command(
  'pull',
  map(
    object({
      name: argument(name,),
      guestPath: argument(path,),
      hostPath: argument(path,),
    },),
    function toPullArgs(
      v: {
        readonly name: string;
        readonly guestPath: string;
        readonly hostPath: string;
      },
    ): MvmArgs {
      return {
        cmd: 'pull',
        name: v.name,
        guestPath: v.guestPath,
        hostPath: v.hostPath,
      };
    },
  ),
  { brief: message`Copy a file from a running VM to the host; a Google Cloud path below /root is read as root`, },
);

//endregion Subcommand parsers
