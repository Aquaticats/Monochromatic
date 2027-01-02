/**
 The run-commit places a job's package-system needs leave out, and the
 pass-over notes a container job records for them.

 @module
 */

import type {
  MachineKind,
  VirtualMachineNeed,
} from '../machine-kind.ts';
import { PROVIDER_NAMES, } from '../provider-record-types.ts';
import type { ProviderName, } from '../provider-records.ts';
import type { Passover, } from '../run-commit/run-commit-plan.ts';
import { providerNeedsOfRunCommit, } from '../run-commit/provider-needs-of-run-commit.ts';
import { providersWithoutTheNeed, } from '../which-providers-meet-a-need.ts';
import type { ImageExclusions, } from './image-exclusions.ts';
import type { VirtualRunCommitArgs, } from './run-commit-chain-arguments.ts';

//region Places left out

/**
 The places whose image cannot meet the command's system needs.

 @param args - parsed run-commit arguments carrying `--needs` and the command words

 @param kind - kind of machine the job runs on

 @param needs - validated virtual-machine needs

 @param notePassover - records one passed-over place for a container job

 @param root - worktree folder the run starts in

 @returns each place left out with why

 @example
 ```ts
 await runCommitSystemExclusions({ args: { words: ['pants', '--version'] }, kind: 'container', needs: [], notePassover, root: process.cwd() });
 ```
 */
export async function runCommitSystemExclusions({
  args,
  kind,
  needs,
  notePassover,
  root,
}: {
  readonly args: VirtualRunCommitArgs;
  readonly kind: MachineKind;
  readonly needs: readonly VirtualMachineNeed[];
  readonly notePassover: (passover: Passover,) => void;
  readonly root: string;
},): Promise<ImageExclusions> {
  /**
   Places whose system cannot meet a need of this command.
   */
  const exclusions: ReadonlyMap<ProviderName, string> = providersWithoutTheNeed({
    needs: await providerNeedsOfRunCommit({
      ...(args.addedNeeds === undefined ? {} : { addedNeeds: args.addedNeeds, }),
      needs,
      root,
      words: args.words,
    },),
    providers: PROVIDER_NAMES,
  },);
  if (kind === 'container') {
    for (const reason of exclusions.values())
      notePassover(reason,);
  }
  return exclusions;
}

//endregion Places left out
