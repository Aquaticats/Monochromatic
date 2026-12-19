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
 Option parser for `--quota-wait-seconds SECONDS`, the longest a Beam create
 refused by the account's processor quota waits for room before failing.
 */
const quotaWaitSecondsOption = optional(
  option(
    '--quota-wait-seconds',
    integer({
      metavar: 'SECONDS',
      min: 0,
    },),
    {
      description:
        message`Longest a Beam create refused by the account's processor quota waits for room before failing, in seconds; omitted waits until Beam accepts the request or the process receives SIGINT or SIGTERM, and 0 fails at once on the refusal`,
    },
  ),
);

/**
 TODO: deprecate Optique
 Option parser for repeatable `--pull PATH`: guest files to copy to the
 caller's working folder before the machine is destroyed.
 */
const pullOption = multiple(
  option(
    '--pull',
    string({ metavar: 'PATH', },),
    {
      description:
        message`Copy this guest file to the caller's working folder before the machine is destroyed; repeat for more files, and a relative path starts at the checkout root`,
    },
  ),
);

/**
 TODO: deprecate Optique
 Parser for `run-commit [--name NAME] [--prefix LETTERS] [--vcpus COUNT] [--memory GIB] [--pull PATH]... -- <words...>`:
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
              message`Name the persistent Beam template that keeps the prepared toolchain, checkout and ignored build folders between runs; omitted derives a stable name from the worktree's canonical path`,
          },
        ),
      ),
      prefixOption: optional(
        option(
          '--prefix',
          string({ metavar: 'LETTERS', },),
          {
            description:
              message`Two lowercase letters prefixed to the worktree-derived template name and the ephemeral machine name, such as a round's qd- prefix`,
          },
        ),
      ),
      quotaWaitSeconds: quotaWaitSecondsOption,
      vcpus: vcpusOption,
      memory: memoryOption,
      pull: pullOption,
      args: multiple(argument(commandToken,),),
    },),
    function toRunCommitArgs(v,): MvmArgs {
      return {
        cmd: 'runCommit',
        words: v.args,
        ...(v.nameOption === undefined ? {} : { name: v.nameOption, }),
        ...(v.prefixOption === undefined ? {} : { prefix: v.prefixOption, }),
        ...(v.quotaWaitSeconds === undefined ? {} : { quotaWaitSeconds: v.quotaWaitSeconds, }),
        ...(v.vcpus === undefined ? {} : { vcpus: v.vcpus, }),
        ...(v.memory === undefined ? {} : { memoryGiB: v.memory, }),
        pull: v.pull,
      };
    },
  ),
  { brief: message`Run a command line on a Beam machine in a checkout of the caller's pushed commit`, },
);
