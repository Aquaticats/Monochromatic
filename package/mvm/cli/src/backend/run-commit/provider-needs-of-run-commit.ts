/**
 Turns one `run-commit` job's command line and `--needs` values into every
 provider need it asks, so the chain and every named provider refuse from one
 list.

 @module
 */

import type { VirtualMachineNeed, } from '../machine-kind.ts';
import type { ProviderNeed, } from '../which-providers-meet-a-need.ts';
import { runCommitNeedsOf, } from './run-commit-work-needs.ts';

//region Reading

/**
 The provider needs one `run-commit` job declares, its virtual-machine needs
 followed by the package-system needs its command asks for.

 @param addedNeeds - things named by `--needs`, each a known name or a package folder

 @param needs - virtual-machine needs the caller declared

 @param root - any folder inside the worktree

 @param words - the command line words after `--`

 @returns the needs a provider rule answers

 @example
 ```ts
 await providerNeedsOfRunCommit({ addedNeeds: ['desktop'], needs: [], root: process.cwd(), words: ['kwin_wayland', '--version'] });
 ```
 */
export async function providerNeedsOfRunCommit({
  addedNeeds,
  needs = [],
  root,
  words,
}: {
  readonly addedNeeds?: readonly string[];
  readonly needs?: readonly VirtualMachineNeed[];
  readonly root: string;
  readonly words: readonly string[];
},): Promise<readonly ProviderNeed[]> {
  /**
   What the command asks the machine preparation for.
   */
  const needsOfJob = await runCommitNeedsOf({
    ...(addedNeeds === undefined ? {} : { addedNeeds, }),
    root,
    words,
  },);
  /**
   Reasons the command asked for each thing.
   */
  const { reasons: { pinnedTools, }, } = needsOfJob;
  return [
    ...needs,
    ...(needsOfJob.needsDesktop ? ['desktop',] as const : []),
    ...(needsOfJob.needsQmlRuntime ? ['qml',] as const : []),
    ...(pinnedTools.length > 0 ? ['pinned-tools',] as const : []),
  ];
}

//endregion Reading
