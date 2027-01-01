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
import type { MvmArgs, } from './index-parsers.ts';

//region The command

/**
 The parsed arguments of one `destroy`, which the union narrows to that command.
 */
type DestroyArgs = Extract<MvmArgs, { cmd: 'destroy'; }>;

/**
 Ends the machines one `destroy` names.

 @param args - the parsed command: `--all`, the one word, and the reading asked for

 @param backend - the backend the command was resolved to, which owns what a
 reading means and which of them it has

 @throws Error when `--by` stands beside `--all`, which has no word to read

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
        `--by names which reading the one word of a destroy takes, so it cannot stand beside --all: write mvm destroy --all to end every machine the backend manages, or mvm destroy --by ${args.by} <word> to end the machines one word names`,
      );
    }
    await backend.destroyAll();
    return;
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
