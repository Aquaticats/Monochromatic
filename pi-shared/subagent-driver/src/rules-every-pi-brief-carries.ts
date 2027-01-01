/**
 The rules every Pi brief carries: the file each brief names first, and the sentence every brief quotes about synthetic host
 load.

 The rules themselves live in `doc/rules-every-pi-brief-carries.md` beside this package, so a run reads them from the file rather
 than from a copy that can drift. This module holds only the path to that file, and the parts of a brief that the project asks
 every brief to carry.

 @module
 */

import { join, } from 'node:path';

/**
 The rules file's path from the top of the checkout: this package's own doc folder, which every worktree of this checkout holds.
 */
export const RULES_FILE_IN_THE_CHECKOUT: string = join(
  'package',
  'pi-shared',
  'subagent-driver',
  'doc',
  'rules-every-pi-brief-carries.md',
);

/**
 The sentence every brief quotes, which binds every run on this machine: synthetic host load is banned, and a test that needs
 load sizes its own container.
 */
export const NO_SYNTHETIC_HOST_LOAD: string =
  'Never generate synthetic host load in any session or subagent: no `stress-ng`, busy loops, `--stress-count`, or repeated '
    + 'full test runs; cap the test\'s own container (`--cpus` sized to the test) instead.';

/**
 The sentence every brief quotes about the memory a command may hold: a run's unit caps the memory and the swap its whole cgroup may
 hold, a unit at both caps has its largest process ended by the kernel, the unit goes on, and the command's tool result says it was
 killed.

 It is what tells a run's agent to bound every script and search it starts, and how to read the one that was killed: a `Killed` line
 and exit status 137 in its tool result are the cap working, not the run failing. The victim is the unit's largest process rather
 than a process that itself ran past the cap, so the sentence says what the unit reached, which is what a reader can act on.
 */
export const EVERY_SCRIPT_AND_SEARCH_IS_BOUNDED: string = 'Every script and search a round starts is bounded, and a command '
  + 'killed for memory died as its unit reached both caps and the kernel ended its largest process: write a smaller one and go on.';

/**
 Reads the rules file's path in one checkout.

 @param checkoutFolder - the top of the checkout the run works in

 @returns the rules file's path

 @example
 ```ts
 const rules = rulesFileIn({ checkoutFolder: '/repo', },);
 ```
 */
export function rulesFileIn({ checkoutFolder, }: { readonly checkoutFolder: string },): string {
  return join(
    checkoutFolder,
    RULES_FILE_IN_THE_CHECKOUT,
  );
}
