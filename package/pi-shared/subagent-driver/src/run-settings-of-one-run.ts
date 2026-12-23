/**
 The option words a start command takes and the worktree launcher, the pool gate and the retrying start share: one list, so an
 option added to it is accepted by all three. Options one command alone takes stay beside that command's own parser.

 @module
 */

import type {
  OptionSpecs,
} from './parse-command-line-options.ts';
import { TASK_TIME_LIMIT_NOT_ENFORCED_OPTION, } from './the-time-limit-of-one-task.ts';

/**
 The option specs shared by `start-pi-run-in-a-worktree`, `start-pi-run-when-a-pool-has-room` and
 `retry-pi-run-start-until-a-pool-has-room`.

 Each command composes its accepted options from this list and keeps only the options it alone reads beside its parser. The
 worktree launcher accepts every option of this list and none outside it; the pool gate adds `--counts-only`, `--session-of` and
 the old `--cpu` it forwards; the retrying start adds the gate's options and its own two durations.
 */
export const SHARED_START_OPTION_SPECS: OptionSpecs = {
  name: { type: 'string', },
  branch: { type: 'string', },
  base: { type: 'string', },
  prompt: { type: 'string', },
  'cpu-percent': { type: 'string', },
  memory: { type: 'string', },
  tasks: { type: 'string', },
  wall: { type: 'string', },
  [TASK_TIME_LIMIT_NOT_ENFORCED_OPTION]: { type: 'boolean', },
  run: { type: 'string', },
  session: { type: 'string', },
  provider: { type: 'string', },
  model: { type: 'string', },
  'turn-cap': { type: 'string', },
  'idle-seconds': { type: 'string', },
  'runs-folder': { type: 'string', },
  'checkout-folder': { type: 'string', },
  'wait-for-the-git-wrapper': { type: 'boolean', },
};

/**
 Builds one command's option specs with its own options inserted after one shared option, so a refusal names every option in the
 order that command has always named them.

 @param options - the option specs in their declared order

 @param after - the option the inserted options follow

 @param inserted - the command's own options, in their order

 @returns the specs with the inserted options after the named one

 @throws Error when the option named by `after` is not among the given specs

 @example
 ```ts
 const specs = optionSpecsWithOptionsInsertedAfter({
   options: SHARED_START_OPTION_SPECS,
   after: 'prompt',
   inserted: { cpu: { type: 'string' }, },
 },);
 ```
 */
export function optionSpecsWithOptionsInsertedAfter({
  options,
  after,
  inserted,
}: {
  readonly options: OptionSpecs;
  readonly after: string;
  readonly inserted: OptionSpecs;
},): OptionSpecs {
  /**
   The option entries in their declared order.
   */
  const entries = Object.entries(options,);
  /**
   Where the named option stands in that order.
   */
  const at = Object.keys(options,)
    .indexOf(after,);
  if (at === (-1)) {
    throw new Error(`no option named --${after} to insert options after`,);
  }
  return Object.fromEntries([
    ...entries.slice(
      0,
      at + 1,
    ),
    ...Object.entries(inserted,),
    ...entries.slice(at + 1,),
  ],);
}
