/**
 Helpers the Hyper-V dev-tools base bake uses on its host: resolving the host,
 removing text files and old bases no child disk names, and waiting for the
 temporary bake machine to power off.
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  MS_PER_DAY,
  MS_PER_HOUR,
} from '@monochromatic-dev/const-core/ts';

import { hostsForBackend, } from '../hosts/config.ts';
import {
  childParentPaths,
  removeBase,
  runPowerShell,
} from './base-image-host.ts';
import { bakeMachineStateScript, } from './base-image-dev-tools-scripts.ts';
import { powerShellSingleQuoted, } from './maker-identity.ts';
import type { FoundBase, } from './base-image-facts.ts';

/**
 Hours a base bake may run.
 */
export const BASE_BAKE_TIMEOUT_HOURS = 1;

/**
 Milliseconds between two looks at a bake machine state.
 */
const STATE_POLL_MILLISECONDS = 5_000;

//region Helpers

/**
 Progress sink ignoring lines.

 @param _line - line ignored

 @example
 ```ts
 ignoreLine('x');
 ```
 */
export function ignoreLine(_line: string,): void {
  // A caller without a sink needs no progress text.
}

/**
 Resolves the one host offering hyper-v.

 @returns host alias

 @throws Error when no host offers hyper-v

 @example
 ```ts
 await oneHyperVHost();
 ```
 */
export async function oneHyperVHost(): Promise<string> {
  /**
   Hosts offering hyper-v.
   */
  const entries = await hostsForBackend({ backend: 'hyper-v', },);
  /**
   First host.
   */
  const [entry,] = entries;
  if (entry === undefined)
    throw new Error('no host offers the hyper-v backend',);
  return entry.alias;
}

/**
 Removes textual host files when they stand.

 @param alias - SSH alias of the host

 @param path - file path

 @example
 ```ts
 await removeHostText({ alias: 'x13-win', path: 'C:\\a' });
 ```
 */
export async function removeHostText({
  alias,
  path,
}: {
  readonly alias: string;
  readonly path: string;
},): Promise<void> {
  await runPowerShell({
    alias,
    script: `if (Test-Path -LiteralPath ${powerShellSingleQuoted(path,)}) { Remove-Item -LiteralPath ${powerShellSingleQuoted(path,)} -Force }`,
  },);
}

/**
 Removes older bases once no child disk names them.

 @param alias - SSH alias of the host

 @param fresh - file name of the new base

 @param older - older bases that stood

 @param onLine - progress sink

 @param root - mvm's folder on the host

 @example
 ```ts
 await removeOldBasesForBake({ alias: 'x13-win', fresh: 'b.vhdx', older: [], onLine: ignoreLine, root: 'C:\\mvm' });
 ```
 */
export async function removeOldBasesForBake({
  alias,
  fresh,
  older,
  keepingDigest,
  onLine,
  root,
}: {
  readonly alias: string;
  readonly fresh: string;
  readonly keepingDigest?: string;
  readonly older: readonly FoundBase[];
  readonly onLine: (line: string,) => void;
  readonly root: string;
},): Promise<void> {
  if (older.length === 0)
    return;
  /**
   Newest plain base among the older bases, spared for the next bake.
   */
  const newestPlain = older
    .filter(function plainOnly(old,) {
      return old.record
        ?.digest
        === undefined;
    },)
    .toSorted(function newestFirst(
      left,
      right,
    ) {
      /**
       Record of the right base, when one stands.
       */
      const rightRecord = right.record;
      /**
       Moment the right base was made, as text.
       */
      const rightSaved = (rightRecord === undefined) ? '' : rightRecord.madeAt;
      /**
       Record of the left base, when one stands.
       */
      const leftRecord = left.record;
      /**
       Moment the left base was made, as text.
       */
      const leftSaved = (leftRecord === undefined) ? '' : leftRecord.madeAt;
      return Date.parse(rightSaved,) - Date.parse(leftSaved,);
    },)
    .at(0,);
  /**
   Parent paths child disks name.
   */
  const parents = await childParentPaths({
    alias,
    root,
  },);
  for (const old of older) {
    if (old.fileName === fresh)
      continue;
    if (old.fileName === newestPlain?.fileName) {
      onLine(`kept the newest plain Hyper-V base ${old.fileName} on host ${alias}`,);
      continue;
    }
    /**
     Record of the old base, when it has one.
     */
    const oldRecord = old.record;
    /**
     Whether the old base is a tool base of another recipe younger than a day.
     */
    const otherRecipeYoung = (oldRecord?.digest !== undefined)
      && (keepingDigest !== undefined)
      && (oldRecord.digest !== keepingDigest)
      && ((Date.now() - Date.parse(oldRecord.madeAt,)) < MS_PER_DAY);
    if (otherRecipeYoung) {
      onLine(`kept the young Hyper-V base ${old.fileName} of another recipe on host ${alias}`,);
      continue;
    }
    if (parents.includes(old.path,)) {
      onLine(`kept the old Hyper-V base ${old.fileName} on host ${alias}: a child disk still stands on it`,);
      continue;
    }
    // oxlint-disable-next-line no-await-in-loop -- one old base removed at a time
    await removeBase({
      alias,
      found: old,
    },);
    onLine(`removed the old Hyper-V base ${old.fileName} on host ${alias}`,);
  }
}

/**
 Waits until a bake machine powered off.

 @param alias - SSH alias of the host

 @param machineId - machine identifier

 @returns whether it powered off; false when it vanished

 @throws Error when the wait passes its deadline

 @example
 ```ts
 await waitBakeMachineOff({ alias: 'x13-win', machineId: 'id' });
 ```
 */
export async function waitBakeMachineOff({
  alias,
  machineId,
}: {
  readonly alias: string;
  readonly machineId: string;
},): Promise<boolean> {
  /**
   Moment the wait began.
   */
  const began = Date.now();
  /**
   State of the machine after one look.

   @returns state word the host printed
   */
  async function look(): Promise<string> {
    /**
     What the state script answered.
     */
    const answer = await runPowerShell({
      alias,
      script: bakeMachineStateScript({ machineId, },),
    },);
    return answer.stdout
      .trim();
  }
  /**
   Last state read, for the failure sentence.
   */
  const states = { last: 'not asked yet', };
  while ((Date.now() - began) < (BASE_BAKE_TIMEOUT_HOURS * MS_PER_HOUR)) {
    // oxlint-disable-next-line no-await-in-loop -- serial poll of the bake machine state
    states.last = await look();
    if (states.last === 'OFF')
      return true;
    if (states.last === 'GONE')
      return false;
    // oxlint-disable-next-line no-await-in-loop -- bounded wait between state polls
    await wait(STATE_POLL_MILLISECONDS,);
  }
  throw new Error(`the Hyper-V base bake machine on host ${alias} did not power off within ${String(BASE_BAKE_TIMEOUT_HOURS,)} hours; its last state was ${states.last}`,);
}

//endregion Helpers
