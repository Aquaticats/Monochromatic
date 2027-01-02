/**
 Removing one kept Google Cloud `run-commit` template disk, after proving the
 name is a labelled template this tool made and that no machine has its disk
 attached.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { validateGcloudName, } from './config.ts';
import {
  listGcloudDisks,
  listGcloudMachines,
} from './machine-presence.ts';
import { resolveGcloudProject, } from './runner.ts';
import {
  RUN_COMMIT_RUN_LABEL,
  RUN_COMMIT_TEMPLATE_LABEL,
} from './run-commit-disk-owner.ts';
import { endExpiredKeptDisksInBackground, } from './run-commit-kept-disk-expiry.ts';
import { acquireRunCommitLock, } from '../run-commit/run-commit-lock.ts';
import {
  deleteGcloudRunCommitDisk,
} from './run-commit-templates.ts';
import { waitUntilGcloudDiskGone, } from './run-commit-machine-state.ts';
import { resolveGcloudZones, } from './zones.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 The candidate template label names a caller may mean, the typed name first and
 its `mvm-`-stripped disk name second.

 @param name - caller's template name or full disk name

 @returns candidate label values
 */
function candidateTemplateNames(name: string,): readonly string[] {
  if (!name.startsWith(VM_PREFIX,))
    return [name,];
  return [
    name,
    name.slice(VM_PREFIX.length,),
  ];
}

/**
 The unprefixed machine name a destroy command takes.

 @param fullName - machine name Google Cloud lists

 @returns the name without mvm's prefix, or the full name when it carries none
 */
function unprefixedMachineName(fullName: string,): string {
  return fullName
    .startsWith(VM_PREFIX,)
    ? fullName
      .slice(VM_PREFIX.length,)
    : fullName;
}

/**
 Removes one kept Google Cloud `run-commit` template disk that no machine uses.

 @param name - template label name, or the full disk name `mvm-<template>`

 @throws Error when the name is not a labelled template this tool made, when a
 machine has its disk attached, or when deleting or confirming the disk gone
 fails

 @example
 ```ts
 await gcloudRemoveCommitTemplate({ name: 'wt-0123456789ab' });
 ```
 */
export async function gcloudRemoveCommitTemplate({
  name,
}: {
  readonly name: string;
},): Promise<void> {
  validateGcloudName(name,);
  /**
   Logger scoped to this removal.
   */
  const rl = tagged({
    tag: gcloudRemoveCommitTemplate.name,
    l,
  },);
  /**
   Project the commands run in.
   */
  const project = await resolveGcloudProject();
  /**
   Ordered zones searched.
   */
  const zones = await resolveGcloudZones({ project, },);
  /**
   Candidate label values the caller may mean.
   */
  const candidates = candidateTemplateNames(name,);
  /**
   The machines listing, asked for beside the disks listing below and read only
   where the checks under it were read before: a disks failure, the background
   expiry sweep and the leftover disk's lock keep the order they had.
   */
  const machinesRead = listGcloudMachines({
    project,
    zones,
  },)
    .then(
      function machinesRead(machines,) {
        return { machines, };
      },
      function machinesFailed(error: unknown,) {
        return { error, };
      },
    );
  /**
   Every disk in the selected zones, read once for the kept disks, the disks
   a run left and a disk standing under the name: one listing cannot split a
   disk a saving run labels between two listings, so this disk is read whole
   here or not at all.
   */
  const allDisks = await listGcloudDisks({
    project,
    zones,
  },);
  /**
   Every disk labelled as a run-commit template, in the selected zones.
   */
  const templateDisks = allDisks.filter(function isTemplate(disk,) {
    return (disk.status
      .toUpperCase()
      !== 'DELETING')
      && (disk.labels
        .mvm
        === 'true')
      && ((disk.labels[RUN_COMMIT_TEMPLATE_LABEL] ?? '') !== '');
  },);
  await endExpiredKeptDisksInBackground({
    disks: templateDisks,
    exceptTemplateNames: candidates,
    project,
    rl,
  },);
  /**
   Disks a run of the name left before it saved them as its template.
   */
  const leftDisks = allDisks.filter(function isLeftByThatName(disk,) {
    return (disk.labels
      .mvm
      === 'true')
      && ((disk.labels[RUN_COMMIT_TEMPLATE_LABEL] ?? '') === '')
      && candidates.includes(disk.labels[RUN_COMMIT_RUN_LABEL] ?? '',);
  },);
  /**
   First disk a run of the name left, when any.
   */
  const [leftDisk,] = leftDisks;
  /**
   Lock of the run that left such a disk, held while it goes: a run of the name
   that still works on this computer refuses the removal here.
   */
  await using _lock = (leftDisk === undefined)
    ? undefined
    : await acquireRunCommitLock({ name: leftDisk.labels[RUN_COMMIT_RUN_LABEL] ?? name, },);
  /**
   Disks holding the named template, then those its runs left.
   */
  const disks = [
    ...templateDisks.filter(function sameTemplate(disk,) {
      return candidates.includes(disk.labels[RUN_COMMIT_TEMPLATE_LABEL] ?? '',);
    },),
    ...leftDisks,
  ];
  if (disks.length === 0) {
    /**
     The machines listing asked for above, answered now as it was read here.
     */
    const read = await machinesRead;
    if ('error' in read)
      throw read.error;
    const { machines, } = read;
    /**
     Machine the typed name names, if any.
     */
    const machine = machines.find(function sameMachine(candidate,) {
      return (candidate.fullName === `${VM_PREFIX}${name}`)
        || (candidate.fullName === name);
    },);
    if (machine !== undefined) {
      throw new Error(
        `no kept run-commit template named ${name} exists in Google Cloud: a machine named ${machine.fullName} stands instead, not a run-commit template, so nothing was removed; end that machine with \`mvm --backend gcloud destroy ${unprefixedMachineName(machine.fullName,)}\``,
      );
    }
    /**
     Disk standing under the name in the one listing, if any.
     */
    const plainDisk = allDisks.find(function sameDisk(candidate,) {
      return (candidate.name === `${VM_PREFIX}${name}`)
        || (candidate.name === name);
    },);
    if (plainDisk !== undefined) {
      throw new Error(
        `no kept run-commit template named ${name} exists in Google Cloud: a disk named ${plainDisk.name} in ${plainDisk.zone} is not labelled both mvm=true and ${RUN_COMMIT_TEMPLATE_LABEL}=${name}, so it is not a run-commit template mvm made; nothing was removed`,
      );
    }
    throw new Error(
      `no kept run-commit template named ${name} exists in Google Cloud; nothing was removed`,
    );
  }
  /**
   First matched template disk.
   */
  const [firstDisk,] = disks;
  /**
   Label value shared by the matched template disks.
   */
  const templateName = (firstDisk === undefined)
    ? name
    : (firstDisk.labels[RUN_COMMIT_TEMPLATE_LABEL]
      ?? firstDisk.labels[RUN_COMMIT_RUN_LABEL]
      ?? name);
  /**
   Names of the template disks a machine could attach.
   */
  const diskNames = new Set(disks.map(function nameOf(disk,) {
    return disk.name;
  },),);
  /**
   The machines listing asked for above, answered now as it was read here.
   */
  const read = await machinesRead;
  if ('error' in read)
    throw read.error;
  const { machines, } = read;
  for (const machine of machines) {
    /**
     Attached disks of this machine that are the template's own disks.
     */
    const attached: string[] = [];
    for (const diskName of machine.attachedDiskNames) {
      if (diskNames.has(diskName,))
        attached.push(diskName,);
    }
    if (attached.length === 0)
      continue;
    throw new Error(
      `the run-commit template ${templateName} is still used by Google Cloud machine ${machine.fullName}: disk ${attached.join(', ')} is attached to it, so nothing was removed; end that machine with \`mvm --backend gcloud destroy ${unprefixedMachineName(machine.fullName,)}\` first`,
    );
  }
  for (const disk of disks) {
    // oxlint-disable-next-line no-await-in-loop -- one template disk at a time, each confirmed gone before the next
    await deleteGcloudRunCommitDisk({
      diskName: disk.name,
      project,
      zone: disk.zone,
    },);
    // oxlint-disable-next-line no-await-in-loop -- confirm this disk gone before the next
    await waitUntilGcloudDiskGone({
      diskName: disk.name,
      project,
      zone: disk.zone,
      zones,
    },);
    rl.info(
      leftDisks.includes(disk,)
        ? `removed the Google Cloud disk ${disk.name} in ${disk.zone}, which a run-commit left before saving it (${RUN_COMMIT_RUN_LABEL}=${templateName})`
        : `removed the Google Cloud run-commit template disk ${disk.name} in ${disk.zone} (${RUN_COMMIT_TEMPLATE_LABEL}=${templateName})`,
    );
  }
}
