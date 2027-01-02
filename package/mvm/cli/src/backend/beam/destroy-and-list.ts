/**
 Destroying and listing on the Beam backend.

 A destroy removes the machine by the name mvm gave it and returns only once two
 reads an interval apart find it gone from Beam's listing; a destroy that cannot
 confirm it says so and names the commands a person acts with. The folder this
 host kept under a machine's name is removed only after the machine is gone, as
 the other cloud backends do.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import type { VmInfo, } from '../../list.ts';
import {
  machineFolderLeftover,
  runCommitTemplateLeftover,
  storedImageLeftover,
} from '../../leftover-removal.ts';
import { machineFolder, } from '../../vm-folder.ts';
import {
  cloudLeftoverNames,
  removeCloudMachineFolder,
  sweepCloudMachineFolders,
} from '../cloud-machine-folder.ts';
import { refuseRunNameReading, } from '../refuse-run-name-reading.ts';
import type {
  DestroyTarget,
  Leftover,
} from '../types.ts';
import { validateBeamName, } from './config.ts';
import {
  beamRmTimeoutMs,
  destroyNotConfirmedMessage,
  listBeamMachines,
  waitUntilBeamGone,
} from './machine-presence.ts';
import {
  beamVmInfoOf,
  type BeamMachine,
} from './records.ts';
import {
  listBeamTemplates,
} from './run-commit-template.ts';
import {
  storedImageAgeWords,
  storedImagesAt,
} from '../stored-cloud-images/index.ts';
import {
  maskBeamText,
  runBeam,
} from './runner.ts';
import {
  isBeamDevToolsTemplateName,
  storedImageOfBeamTemplateRecord,
} from './stored-image-names.ts';
import {
  listBeamTemplateRecords,
} from './stored-image-store.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Helpers

/**
 The unprefixed name of one Beam machine whose full name carries mvm's prefix.

 @param machine - machine read from Beam's listing

 @returns the name without the mvm- prefix

 @example
 ```ts
 unprefixedName({ fullName: 'mvm-dev-01', memoryGiB: 8, status: 'running', vcpus: 4 }); // 'dev-01'
 ```
 */
function unprefixedName(machine: BeamMachine,): string {
  return machine.fullName
    .startsWith(VM_PREFIX,)
    ? machine.fullName
      .slice(VM_PREFIX.length,)
    : machine.fullName;
}

/**
 Every mvm-owned machine the listing holds under one unprefixed name.

 @param machines - machines read from Beam's listing

 @param name - unprefixed name to find

 @returns the matching machines, in the listing's order

 @example
 ```ts
 machinesNamed({ machines, name: 'dev-01' });
 ```
 */
function machinesNamed({
  machines,
  name,
}: {
  readonly machines: readonly BeamMachine[];
  readonly name: string;
},): readonly BeamMachine[] {
  /**
   Full name Beam knows the machine by.
   */
  const fullName = `${VM_PREFIX}${name}`;
  return machines.filter(function sameName(machine,) {
    return machine.fullName === fullName;
  },);
}

//endregion Helpers

//region Destroy and list

/**
 Destroys the Beam machine one word names and returns only once Beam's listing
 has let it go.

 The word is a name and nothing else here: this backend knows its machines by the
 name mvm gave them, so the identifier reading is refused with a sentence saying
 so, as the Hetzner backend refuses it.

 @param by - which reading of the word the caller asked for, absent when it
 named none

 @param word - the machine's name without the mvm- prefix

 @throws Error when the identifier reading was asked for, when Beam's listing
 cannot be read, when `beam vm rm` fails, when two reads an interval apart do not
 find the machine gone, or when no machine and no folder stands under the name

 @example
 ```ts
 await beamDestroy({ word: 'dev-01' });
 ```
 */
export async function beamDestroy({
  allowAbsent = false,
  by,
  word,
}: DestroyTarget & {
  /**
   Whether a name Beam's listing no longer names and this host keeps no folder
   for counts as ended instead of a refusal.
   */
  readonly allowAbsent?: boolean;
},): Promise<void> {
  if (by === 'id') {
    throw new Error(
      `the Beam backend looks no machine up by an identifier: mvm ends a Beam machine by the name this tool gave it, and only the OVHcloud backend reads an identifier, so --by id ends nothing here. Name the machine instead, as mvm --backend beam destroy <name>, and list the names with mvm --backend beam list.`,
    );
  }
  if (by === 'run-name')
    refuseRunNameReading({ kind: 'beam', },);
  validateBeamName(word,);
  /**
   Logger scoped to this destroy so its steps are namespaced.
   */
  const rl = tagged({
    tag: beamDestroy.name,
    l,
  },);
  /**
   Machines Beam's listing holds now.
   */
  const machines = await listBeamMachines();
  /**
   Machines the listing holds under this name.
   */
  const found = machinesNamed({
    machines,
    name: word,
  },);
  /**
   Full name Beam knows the machine by.
   */
  const fullName = `${VM_PREFIX}${word}`;
  if (found.length === 0) {
    /**
     Beam templates the account holds now, so a template name is answered as a
     template instead of as a missing machine.
     */
    const templates = await listBeamTemplates();
    if (templates.includes(word,)) {
      /**
       Command that removes this kind of template.
       */
      const removeCommand = isBeamDevToolsTemplateName(word,)
        ? `mvm --backend beam remove-image ${word}`
        : `mvm --backend beam remove-template ${word}`;
      /**
       Kind of template the name holds.
       */
      const kind = isBeamDevToolsTemplateName(word,)
        ? 'kept Beam dev-tools template'
        : 'kept Beam run-commit template';
      throw new Error(
        `the name ${word} is a ${kind}, not a machine: remove it with \`${removeCommand}\``,
      );
    }
    rl.info(`no Beam machine is named ${fullName} any more`,);
  }
  else {
    rl.info(`destroying ${fullName}`,);
    /**
     What `beam vm rm` answered.
     */
    const answer = await runBeam({
      args: [
        'vm',
        'rm',
        fullName,
      ],
      deadlineMs: beamRmTimeoutMs(),
    },);
    if (answer.timedOut
      || (answer.status !== 0)) {
      /**
       What the command said, masked.
       */
      const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim(),);
      throw new Error(destroyNotConfirmedMessage({
        name: word,
        reason: `beam vm rm ${answer.timedOut ? 'did not finish before its deadline' : `exited ${String(answer.status,)}`}${(said === '') ? '' : `: ${said}`}`,
      },),);
    }
    await waitUntilBeamGone({
      name: word,
      rl,
    },);
    rl.info(`VM ${word} destroyed: Beam's listing no longer names ${fullName}`,);
  }
  /**
   Whether a folder stood under the machine's name on this host and went.
   */
  const hadFolder = await removeCloudMachineFolder({
    kind: 'beam',
    name: word,
    rl,
  },);
  if ((found.length === 0)
    && (!hadFolder)
    && (!allowAbsent)) {
    throw new Error(
      `no mvm-managed Beam machine named ${word}, and this host keeps no folder for it either: ${machineFolder({
        name: word,
      },)} does not exist`,
    );
  }
  if (hadFolder)
    rl.info(`nothing this host kept for ${word} is left`,);
}

/**
 Destroys every mvm-owned Beam machine and sweeps the folders this host kept
 under cloud names no machine carries any more.

 Every machine is removed by its full name, and the listing is read until every
 one is gone. A machine whose removal could not be confirmed does not stop the
 others: its name is recorded and the error at the end names it with the command
 that ends it.

 @throws Error when any machine's removal could not be confirmed, naming each

 @example
 ```ts
 await beamDestroyAll();
 ```
 */
export async function beamDestroyAll(): Promise<void> {
  /**
   Logger scoped to this sweep so its steps are namespaced.
   */
  const rl = tagged({
    tag: beamDestroyAll.name,
    l,
  },);
  /**
   Every mvm-owned Beem machine the listing holds.
   */
  const machines = await listBeamMachines();
  if (machines.length === 0) {
    rl.info('no VMs to destroy',);
  }
  else {
    rl.info(`destroying all ${String(machines.length,)} VMs`,);
  }
  /**
   Unprefixed names this sweep ended.
   */
  const ended: string[] = [];
  /**
   Machines whose removal or confirmation failed, each with what was said.
   */
  const failures: {
    readonly name: string;
    readonly failure: string;
  }[] = [];
  for (const machine of machines) {
    /**
     Unprefixed name of this machine.
     */
    const name = unprefixedName(machine,);
    rl.info(`destroying ${machine.fullName}`,);
    /**
     What `beam vm rm` answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- one machine at a time, so a failure names its own machine
    const answer = await runBeam({
      args: [
        'vm',
        'rm',
        machine.fullName,
      ],
      deadlineMs: beamRmTimeoutMs(),
    },);
    if (answer.timedOut
      || (answer.status !== 0)) {
      /**
       What the command said, masked.
       */
      const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim(),);
      failures.push({
        failure: `beam vm rm ${answer.timedOut ? 'did not finish before its deadline' : `exited ${String(answer.status,)}`}${(said === '') ? '' : `: ${said}`}`,
        name,
      },);
      continue;
    }
    ended.push(name,);
  }
  for (const name of ended) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one name at a time, each wait bounded
      await waitUntilBeamGone({
        name,
        rl,
      },);
    }
    catch (error: unknown) {
      failures.push({
        failure: caughtValueText(error,),
        name,
      },);
    }
  }
  /**
   The machines the listing read before the deletes held, for the folder sweep.
   */
  const names = machines.map(function unmvm(machine,) {
    return unprefixedName(machine,);
  },);
  /**
   Folders this host kept under names no Beam machine carries.
   */
  const leftovers = await cloudLeftoverNames({ machines: names, },);
  await sweepCloudMachineFolders({
    names: [
      ...names,
      ...leftovers,
    ],
    rl,
  },);
  if (failures.length > 0) {
    throw new Error(
      failures.map(function oneFailure(entry,) {
        return `the destroy of ${VM_PREFIX}${entry.name} did not confirm it gone: ${entry.failure}. It may still stand and bill; end it with: mvm --backend beam destroy ${entry.name}`;
      },)
        .join('\n',),
    );
  }
  if (leftovers.length === 0) {
    rl.info('this host keeps no folder for a machine the project no longer holds',);
  }
}

/**
 Lists mvm-owned Beam machines with their state and the size each was made at.

 @returns VM entries with the unprefixed name, Beam's state, and the vCPUs and
 memory the machine's spec carries

 @example
 ```ts
 const vms = await beamList();
 ```
 */
export async function beamList(): Promise<readonly VmInfo[]> {
  return (await listBeamMachines()).map(function toVmInfo(machine,) {
    return beamVmInfoOf(machine,);
  },);
}

/**
 Names the folders under this host's `vms` directory that no Beam machine is
 behind, and removes nothing.

 @returns the folder names, in the order the directory holds them

 @example
 ```ts
 const leftovers = await beamLeftovers();
 ```
 */
export async function beamLeftovers(): Promise<readonly Leftover[]> {
  /**
   Folders this host kept under names no Beam machine carries.
   */
  const folders = await cloudLeftoverNames({
    machines: (await listBeamMachines()).map(function unprefixed(machine,) {
      return unprefixedName(machine,);
    },),
  },);
  /**
   Time this listing ages templates at.
   */
  const nowMs = Date.now();
  /**
   Every kept Beam template this account holds, read without removing any.
   */
  const records = await listBeamTemplateRecords();
  /**
   Stored-image view of every template record.
   */
  const images = records.map(function toImage(record,) {
    return storedImageOfBeamTemplateRecord(record,);
  },);
  /**
   Fresh and expired dev-tools templates at this listing time.
   */
  const at = storedImagesAt({
    images,
    nowMs,
  },);
  return [
    ...folders.map(function folderEntry(name,) {
      return machineFolderLeftover({
        backend: 'beam',
        name,
      },);
    },),
    ...records.map(function templateEntry(record,) {
      /**
       Stored-image view of this template record, carrying its made-at time,
       description digest and whether it is mvm's dev-tools template.
       */
      const image = storedImageOfBeamTemplateRecord(record,);
      if (isBeamDevToolsTemplateName(record.name,)) {
        /**
         Whether the lifetime rules count this template as expired.
         */
        const expired = at.expired
          .some(function sameExpired(candidate,) {
            return candidate.name === record.name;
          },);
        return storedImageLeftover({
          backend: 'beam',
          display: `stored dev-tools template ${record.name} (digest ${image.digest}, ${storedImageAgeWords({
            image,
            nowMs,
          },)}${expired ? '; expired: the next create or `mvm update` removes it' : ''})`,
          name: record.name,
        },);
      }
      return runCommitTemplateLeftover({
        backend: 'beam',
        display: `run-commit template ${record.name} (a Beam template, a warm cache and not a machine, ${storedImageAgeWords({
          image,
          nowMs,
        },)})`,
        name: record.name,
      },);
    },),
  ];
}

//endregion Destroy and list
