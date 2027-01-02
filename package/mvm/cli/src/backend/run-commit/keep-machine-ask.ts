/**
 What one `run-commit --keep-machine` call asks of its machine, and the one
 plain line naming the first field that differs from what a kept machine was
 made for.

 @module
 */

import { DEFAULT_IMAGE, } from '../../registry.ts';
import { memoryGiBForProcessors, } from '../memory-for-a-rented-machine.ts';
import { DEFAULT_FLOOR_VCPUS, } from '../size-request.ts';
import { RUN_COMMIT_NORMAL_ACCOUNT, } from './normal-user.ts';
import type { RunCommitNeeds, } from './run-commit-work-needs.ts';

//region Shapes

/**
 The account a kept machine runs the command as.
 */
export type KeepMachineCommandUser = 'root' | typeof RUN_COMMIT_NORMAL_ACCOUNT;

/**
 What one call asks of the machine it keeps.
 */
export type KeepMachineAsk = {
  readonly commandUser: KeepMachineCommandUser;
  readonly image: string;
  readonly memoryGiB: number;
  readonly needs: readonly string[];
  readonly vcpus: number;
};

/**
 The resolved pieces of one call an ask is built from.
 */
export type KeepMachineCall = {
  readonly asNormalUser?: boolean;
  readonly image?: string;
  readonly memoryGiB?: number;
  readonly needs: RunCommitNeeds;
  readonly vcpus?: number;
};

//endregion Shapes

//region Building

/**
 Sorts the need names and drops each one named twice.

 @param names - need names in any order

 @returns the need names once each, sorted

 @example
 ```ts
 sortedNeedNamesOf(['rust', 'npm', 'rust']); // ['npm', 'rust']
 ```
 */
function sortedNeedNamesOf(names: readonly string[],): readonly string[] {
  /**
   Need names once each.
   */
  const unique = [...new Set(names,),];
  return unique.toSorted();
}

/**
 Builds the ask of one resolved call, filling the defaults its parser leaves.

 @param asNormalUser - whether the command runs as the normal account

 @param image - image the call named, or absent for the default

 @param memoryGiB - memory the call named, or absent for the ratio's number

 @param needs - what the command needs prepared

 @param vcpus - processors the call named, or absent for the default floor

 @returns what the call asks of its machine

 @example
 ```ts
 keepMachineAskOf({ needs });
 ```
 */
export function keepMachineAskOf({
  asNormalUser,
  image,
  memoryGiB,
  needs,
  vcpus,
}: KeepMachineCall,): KeepMachineAsk {
  /**
   Processors the call asks for, the default floor when it wrote none.
   */
  const processors = vcpus ?? DEFAULT_FLOOR_VCPUS;
  /**
   Reasons the command's words and options gave for each kind of need.
   */
  const {
    android,
    androidNdk,
    desktop,
    java,
    npm,
    pinnedTools,
    qml,
    rust,
    windowsTarget,
  } = needs.reasons;
  /**
   Need names the command's reasons asked for.
   */
  const needNames: string[] = [];
  if (android.length > 0)
    needNames.push('android',);
  if (androidNdk.length > 0)
    needNames.push('android-ndk',);
  if (desktop.length > 0)
    needNames.push('desktop',);
  if (java.length > 0)
    needNames.push('java',);
  if (npm.length > 0)
    needNames.push('npm',);
  if (pinnedTools.length > 0)
    needNames.push('pinned-tools',);
  if (qml.length > 0)
    needNames.push('qml',);
  if (rust.length > 0)
    needNames.push('rust',);
  if (windowsTarget.length > 0)
    needNames.push('windows-target',);
  return {
    commandUser: asNormalUser === true ? RUN_COMMIT_NORMAL_ACCOUNT : 'root',
    image: image ?? DEFAULT_IMAGE,
    memoryGiB: memoryGiB ?? memoryGiBForProcessors({ vcpus: processors, },),
    needs: sortedNeedNamesOf(needNames,),
    vcpus: processors,
  };
}

//endregion Building

//region Comparing

/**
 The one plain line naming the first field that differs between two asks.

 @param asked - ask of this call

 @param kept - ask the kept machine was made for

 @param name - task name the kept machine serves

 @returns `the same` when every field matches, else the line naming the first differing field

 @example
 ```ts
 keepMachineAskDifferenceOf({ asked, kept, name: 'one-task' });
 ```
 */
export function keepMachineAskDifferenceOf({
  asked,
  kept,
  name,
}: {
  readonly asked: KeepMachineAsk;
  readonly kept: KeepMachineAsk;
  readonly name: string;
},): string {
  if (kept.vcpus !== asked.vcpus) {
    return `mvm: the machine kept for ${name} has ${String(kept.vcpus,)} processors and this call asks for ${String(asked.vcpus,)}, so this call rents a new one`;
  }
  if (kept.memoryGiB !== asked.memoryGiB) {
    return `mvm: the machine kept for ${name} has ${String(kept.memoryGiB,)} GiB of memory and this call asks for ${String(asked.memoryGiB,)} GiB, so this call rents a new one`;
  }
  if (kept.image !== asked.image) {
    return `mvm: the machine kept for ${name} has image ${kept.image} and this call asks for image ${asked.image}, so this call rents a new one`;
  }
  if (kept.commandUser !== asked.commandUser) {
    return `mvm: the machine kept for ${name} runs the command as ${kept.commandUser} and this call asks for ${asked.commandUser}, so this call rents a new one`;
  }
  /**
   Need names of the kept machine, sorted and without repeats.
   */
  const keptNeeds = sortedNeedNamesOf(kept.needs,);
  /**
   Need names of this call, sorted and without repeats.
   */
  const askedNeeds = sortedNeedNamesOf(asked.needs,);
  if ((keptNeeds.length !== askedNeeds.length)
    || keptNeeds.some(function differs(
      need: string,
      index: number,
    ): boolean {
      return need !== askedNeeds[index];
    },)) {
    /**
     Kept needs as the line lists them.
     */
    const keptWords = (keptNeeds.length === 0) ? 'no needs' : `the needs ${keptNeeds.join(', ',)}`;
    /**
     Asked needs as the line lists them.
     */
    const askedWords = (askedNeeds.length === 0) ? 'none' : askedNeeds.join(', ',);
    return `mvm: the machine kept for ${name} has ${keptWords} and this call asks for ${askedWords}, so this call rents a new one`;
  }
  return 'the same';
}

//endregion Comparing
