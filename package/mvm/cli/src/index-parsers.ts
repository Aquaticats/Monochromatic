/**
 CLI argument parser definitions for the mvm command.
 Defines the result type and combines subcommand parsers
 into a single top-level parser.
 */

// TODO: deprecate Optique
import { or, } from '@optique/core/constructs';
import { message, } from '@optique/core/message';
import { map, } from '@optique/core/modifiers';
import {
  command,
  passThrough,
} from '@optique/core/primitives';
// TODO: deprecate Optique
import type { Parser, } from '@optique/core/parser';

import type { VirtualMachineNeed, } from './backend/machine-kind.ts';
import type { DestroyReading, } from './backend/types.ts';
import {
  createCmd,
  execCmd,
  runCmd,
  shellCmd,
  sizesCmd,
} from './index-parsers-cmds.ts';
import {
  listCmd,
  lsCmd,
  screenshotCmd,
} from './index-parsers-list-and-screenshot.ts';
import {
  destroyCmd,
  rmCmd,
} from './index-parsers-destroy.ts';
import { runCommitCmd, } from './index-parsers-run-commit.ts';
import {
  leftoversCmd,
  removeNetworkCmd,
  removeTemplateCmd,
  updateCmd,
} from './index-parsers-maintenance.ts';
import {
  pullCmd,
  pushCmd,
} from './index-parsers-transfer.ts';
import type { NetworkMode, } from './network-mode.ts';
import type { ScreenMode, } from './screen-mode.ts';

//region Result types: discriminated union for subcommand dispatch

/**
 Discriminated union of all subcommand parse results
 */
export type MvmArgs =
  | {
    cmd: 'create';
    image?: string;
    name: string;
    from?: string;
    memoryGiB?: number;
    needs?: readonly VirtualMachineNeed[];
    network?: NetworkMode;
    serverType?: string;
    location?: string;
    quotaWaitSeconds?: number;
    screen?: ScreenMode;
    vcpus?: number;
  }
    | {
      cmd: 'shell';
      name: string;
    }
    | {
      cmd: 'list';
      prefix?: string;
    }
    | { cmd: 'leftovers'; }
    | {
      cmd: 'scan-a-branch';
      argv: readonly string[];
    }
    | {
      cmd: 'removeTemplate';
      name: string;
    }
    | {
      cmd: 'removeNetwork';
      name: string;
    }
    | { cmd: 'update'; }
    | {
      cmd: 'destroy';
      name?: string;
      all: boolean;
      /**
       Which reading the one word takes, absent when the caller named none.
       */
      by?: DestroyReading;
    }
    | {
      cmd: 'exec';
      name: string;
      /**
       Whether the guest's command may read this process's standard input.
       */
      standardInput: boolean;
      /**
       Words the caller gave after `--`: one word is the whole shell line the
       guest's shell reads, several are that command's words.
       */
      words: readonly string[];
    }
    | {
      cmd: 'run';
      from?: string;
      image?: string;
      memoryGiB?: number;
      needs?: readonly VirtualMachineNeed[];
      network?: NetworkMode;
      quotaWaitSeconds?: number;
      screen?: ScreenMode;
      vcpus?: number;
      /**
       Words the caller gave after `--`, read exactly as `exec` reads its own.
       */
      words: readonly string[];
    }
    | {
      cmd: 'runCommit';
      name?: string;
      needs?: readonly VirtualMachineNeed[];
      prefix?: string;
      quotaWaitSeconds?: number;
      vcpus?: number;
      memoryGiB?: number;
      /**
       Guest files to copy to the caller's working folder before the machine is destroyed.
       */
      pull?: readonly string[];
      /**
       Words the caller gave after `--`, read as `run` reads its own.
       */
      words: readonly string[];
    }
    | {
      cmd: 'sizes';
      image?: string;
      memoryGiB?: number;
      needs?: readonly VirtualMachineNeed[];
      serverType?: string;
      location?: string;
      vcpus?: number;
    }
    | {
      cmd: 'push';
      name: string;
      hostPath: string;
      guestPath: string;
    }
    | {
      cmd: 'screenshot';
      name: string;
      file: string;
    }
    | {
      cmd: 'pull';
      name: string;
      guestPath: string;
      hostPath: string;
    };

//endregion Result types

//region The type every subcommand is declared with

/* oxlint-disable typescript/no-explicit-any -- Parser is invariant in TState; opaque nested state types can't use unknown */
/**
 TODO: deprecate Optique
 Subcommand parser producing {@link MvmArgs}.
 A parser's state type is optique's own and no caller reads it, and `any` is what
 the parser combinators in this package were written with.
 */
export type SubcommandParser = Parser<'sync', MvmArgs, any>;
/* oxlint-enable typescript/no-explicit-any */

//endregion The type every subcommand is declared with

/**
 Leave option validation to the scanner's strict parser.
 It distinguishes an invalid invocation from a finding on the branch.
 */
const scanBranchCmd: SubcommandParser = command(
  'scan-a-branch',
  map(
    passThrough({ format: 'greedy', },),
    function toBranchScan(argv,): MvmArgs {
      return { cmd: 'scan-a-branch', argv, };
    },
  ),
  { brief: message`Check a Git branch for machine details that must stay out of a push`, },
);

/* oxlint-disable typescript-eslint/no-explicit-any -- Parser is invariant in TState; opaque nested state types can't use unknown */
/**
 TODO: deprecate Optique
 Combined top-level parser across all subcommands.
 
 @example
 ```ts
 const result = parser.parse(process.argv.slice(2,),);
 ```
 */
export const parser: Parser<'sync', MvmArgs, any> = or(
  or(
    createCmd,
    shellCmd,
    listCmd,
    leftoversCmd,
    lsCmd,
    updateCmd,
    scanBranchCmd,
    destroyCmd,
    rmCmd,
  ),
  or(
    execCmd,
    runCmd,
    runCommitCmd,
    sizesCmd,
    pushCmd,
    pullCmd,
    screenshotCmd,
    removeTemplateCmd,
    removeNetworkCmd,
  ),
);
/* oxlint-enable typescript-eslint/no-explicit-any */
