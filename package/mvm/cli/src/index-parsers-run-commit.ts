/**
 The `run-commit` subcommand parser: run a command line on a Beam machine in a
 checkout of the caller's pushed commit.

 It lives apart from the other subcommands so neither file grows past what one
 reader can hold, following the file-transfer parsers.

 @module
 */
import {
  object,
} from '@optique/core/constructs';
import { message, } from '@optique/core/message';
import {
  map,
  multiple,
  optional,
} from '@optique/core/modifiers';
import {
  argument,
  command,
  option,
} from '@optique/core/primitives';
import {
  integer,
  string,
} from '@optique/core/valueparser';

import {
  MINIMUM_MEMORY_GIB,
  MINIMUM_VCPUS,
} from './backend/size-request.ts';
import type {
  MvmArgs,
  SubcommandParser,
} from './index-parsers.ts';

/**
 TODO: deprecate Optique
 Value parser for individual command tokens after `--`, displayed as COMMAND in help.
 */
const commandToken = string({ metavar: 'COMMAND', },);

/**
 TODO: deprecate Optique
 Option parser for `--vcpus COUNT`, the fewest virtual CPUs a fresh Beam machine may have.
 */
const vcpusOption = optional(
  option(
    '--vcpus',
    integer({
      metavar: 'COUNT',
      min: MINIMUM_VCPUS,
    },),
    { description: message`Fewest virtual CPUs a fresh Beam machine may have`, },
  ),
);

/**
 TODO: deprecate Optique
 Option parser for `--memory GIB`, the least memory a fresh Beam machine may have.
 */
const memoryOption = optional(
  option(
    '--memory',
    integer({
      metavar: 'GIB',
      min: MINIMUM_MEMORY_GIB,
    },),
    { description: message`Least memory a fresh Beam machine may have, in gibibytes`, },
  ),
);

/**
 TODO: deprecate Optique
 Parser for `run-commit [--name NAME] [--prefix LETTERS] [--vcpus COUNT] [--memory GIB] -- <words...>`:
 run a command line on a Beam machine in a checkout of the caller's pushed commit.
 */
export const runCommitCmd: SubcommandParser = command(
  'run-commit',
  map(
    object({
      nameOption: optional(
        option(
          '--name',
          string({ metavar: 'NAME', },),
          {
            description:
              message`Name a standing Beam machine to reuse, keeping its checkout and ignored build folders; omitted derives a stable name from the worktree's canonical path`,
          },
        ),
      ),
      prefixOption: optional(
        option(
          '--prefix',
          string({ metavar: 'LETTERS', },),
          {
            description:
              message`Two lowercase letters prefixed to the worktree-derived machine name when --name is omitted, such as a round's qd- prefix`,
          },
        ),
      ),
      vcpus: vcpusOption,
      memory: memoryOption,
      args: multiple(argument(commandToken,),),
    },),
    function toRunCommitArgs(v,): MvmArgs {
      return {
        cmd: 'runCommit',
        words: v.args,
        ...(v.nameOption === undefined ? {} : { name: v.nameOption, }),
        ...(v.prefixOption === undefined ? {} : { prefix: v.prefixOption, }),
        ...(v.vcpus === undefined ? {} : { vcpus: v.vcpus, }),
        ...(v.memory === undefined ? {} : { memoryGiB: v.memory, }),
      };
    },
  ),
  { brief: message`Run a command line on a Beam machine in a checkout of the caller's pushed commit`, },
);
