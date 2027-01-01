/**
 What `mvm destroy` does with the arguments it parsed: it ends every machine the
 backend manages, or hands the one word and its reading to the backend, which is
 where the readings are the provider's own business.

 The command is the only place that knows both forms, so the refusal of `--by`
 beside `--all` stands here: `--by` says how the one word is read, and a sweep has
 no word to read. The backend is the owner of what a reading means, so this module
 passes the reading on and decides nothing about it.

 @module
 */

import type { Backend, } from './backend/types.ts';
import { destroyListedMachines, } from './destroy-listed-machines.ts';
import type { MvmArgs, } from './index-parsers.ts';
import {
  printListing,
  printListingOutcome,
} from './list-command.ts';

//region The command

/**
 The parsed arguments of one `destroy`, which the union narrows to that command.
 */
type DestroyArgs = Extract<MvmArgs, { cmd: 'destroy'; }>;

/**
 Ends the machines one `destroy` names.

 @param args - the parsed command: `--all`, its prefix or bypass flag, the one word, and the reading asked for

 @param backend - the backend the command was resolved to, which owns what a
 reading means and which of them it has

 @throws Error when `--by` stands beside `--all`, which has no word to read

 @throws Error when `--prefix` stands beside `--no-enforce-one-round`, which name opposite sweeps

 @throws Error when bare `--all` finds machines standing, after printing them and both ways on

 @throws Error when neither `--all` nor a word was parsed, which the parser
 prevents and this guard keeps loud

 @example
 ```ts
 await runDestroy({ args: { all: false, cmd: 'destroy', name: 'dev' }, backend });
 ```
 */
export async function runDestroy({
  args,
  backend,
}: {
  readonly args: DestroyArgs;
  readonly backend: Backend;
},): Promise<void> {
  if (args.all) {
    if (args.by !== undefined) {
      throw new Error(
        `--by names which reading the one word of a destroy takes, so it cannot stand beside --all: write mvm destroy --all --prefix <words> to end one round's machines, or mvm destroy --by ${args.by} <word> to end the machines one word names`,
      );
    }
    if ((args.noEnforceOneRound === true) && (args.prefix !== undefined)) {
      throw new Error(
        '--prefix names one round and --no-enforce-one-round ends every machine, so the two cannot stand together: write one of them beside --all',
      );
    }
    if (args.noEnforceOneRound === true) {
      await backend.destroyAll();
      return;
    }
    if (args.prefix !== undefined) {
      /**
       The machines this round's prefix names, printed and then ended, and why a listing was incomplete.
       */
      const {
        incomplete,
        machines,
      } = await printListingOutcome({
        backend,
        prefix: args.prefix,
      },);
      await destroyListedMachines({
        backend,
        machines,
        ...(incomplete === undefined ? {} : { listingFailure: incomplete.summary, }),
      },);
      return;
    }
    /**
     The machines that stand, printed before refusing a bare --all.
     */
    const machines = await printListing({ backend, },);
    if (machines.length === 0)
      return;
    throw new Error(
      'destroy --all ends no machine without a prefix: the machines above stand. End one round\'s machines with `mvm destroy --all --prefix <words>` (the same prefix `mvm list --prefix` takes), or end every machine this backend manages with `mvm destroy --all --no-enforce-one-round`',
    );
  }
  if ((args.prefix !== undefined) || (args.noEnforceOneRound === true)) {
    throw new Error(
      '--prefix and --no-enforce-one-round choose what an --all sweep ends, so neither works without --all: write mvm destroy --all --prefix <words> to end one round\'s machines, or mvm destroy --all --no-enforce-one-round to end every machine this backend manages',
    );
  }
  if (args.name === undefined) {
    throw new Error('usage: mvm destroy [--by id|name|run-name] <word> | --all',);
  }
  await backend.destroy({
    word: args.name,
    ...(args.by === undefined ? {} : { by: args.by, }),
  },);
}

//endregion The command
