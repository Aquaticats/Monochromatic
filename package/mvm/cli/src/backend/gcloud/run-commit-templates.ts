/**
 The kept worktree templates of Google Cloud `run-commit`: one Compute Engine
 boot disk per worktree template, labelled `mvm=true` and
 `mvm-template=<template name>`, created from the Ubuntu image on the first run
 and attached to a fresh ephemeral instance on later runs.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { LIST_TIMEOUT_MS, } from './config.ts';
import { listGcloudDisks, } from './machine-presence.ts';
import { maskGcloudText, } from './masking.ts';
import { sendGcloudWriteUntilItAnswers, } from './gcloud-write-until-it-answers.ts';
import {
  endExpiredKeptDisksInBackground,
  isExpiredKeptTemplateDisk,
} from './run-commit-kept-disk-expiry.ts';
import { RUN_COMMIT_TEMPLATE_LABEL, } from './run-commit-disk-owner.ts';
import type { GcloudProject, } from './runner.ts';
import type { GcloudDisk, } from './types.ts';

//region Constants

/**
 Sentinel returned when no disk holds a named worktree template.
 */
export const NO_RUN_COMMIT_TEMPLATE_DISK: unique symbol = Symbol('NO_RUN_COMMIT_TEMPLATE_DISK: no disk holds the named worktree template',);

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Constants

//region Names

/**
 Full Compute Engine disk name of one worktree template.

 @param templateName - template name derived from the worktree hash

 @returns full disk name under mvm's prefix

 @example
 ```ts
 templateDiskNameOf('wt-0123456789ab'); // 'mvm-wt-0123456789ab'
 ```
 */
export function templateDiskNameOf(templateName: string,): string {
  return `${VM_PREFIX}${templateName}`;
}

//endregion Names

//region Listing

/**
 Every disk labelled as a kept `run-commit` worktree template, in the selected
 zones.

 @param project - project the commands run in

 @param zones - zones searched

 @returns the template disks, in the listing's order

 @throws Error when the disk listing cannot be read

 @example
 ```ts
 const disks = await listRunCommitTemplateDisks({ project, zones });
 ```
 */
export async function listRunCommitTemplateDisks({
  project,
  zones,
}: {
  readonly project: GcloudProject;
  readonly zones: readonly string[];
},): Promise<readonly GcloudDisk[]> {
  return (await listGcloudDisks({
    project,
    zones,
  },)).filter(function isTemplate(disk,) {
    return (disk.status
      .toUpperCase()
      !== 'DELETING')
      && (disk.labels
        .mvm
        === 'true')
      && ((disk.labels[RUN_COMMIT_TEMPLATE_LABEL] ?? '') !== '');
  },);
}

/**
 Every worktree template name Google Cloud holds, read from its labelled template
 disks.

 @param project - project the commands run in

 @param zones - zones searched

 @returns unique template names in listing order

 @throws Error when the disk listing cannot be read

 @example
 ```ts
 const names = await listGcloudRunCommitTemplates({ project, zones });
 ```
 */
export async function listGcloudRunCommitTemplates({
  project,
  zones,
}: {
  readonly project: GcloudProject;
  readonly zones: readonly string[];
},): Promise<readonly string[]> {
  /**
   Template names collected so far.
   */
  const names: string[] = [];
  /**
   Time this listing ages kept disks at.
   */
  const nowMs = Date.now();
  for (const disk of await listRunCommitTemplateDisks({
    project,
    zones,
  },)) {
    if (isExpiredKeptTemplateDisk({
      disk,
      nowMs,
    },))
      continue;
    /**
     Label value naming the template.
     */
    const name = disk.labels[RUN_COMMIT_TEMPLATE_LABEL] ?? '';
    if (!names.includes(name,))
      names.push(name,);
  }
  return names;
}

/**
 Finds one named worktree template disk among disks a listing already gave.

 @param disks - disks a listing returned

 @param templateName - template name to find

 @param zones - ordered zones searched

 @returns the disk, or {@link NO_RUN_COMMIT_TEMPLATE_DISK} when none holds the name

 @example
 ```ts
 const disk = findRunCommitTemplateDiskAmong({ disks, templateName: 'wt-0123456789ab', zones });
 ```
 */
export function findRunCommitTemplateDiskAmong({
  disks,
  templateName,
  zones,
}: {
  readonly disks: readonly GcloudDisk[];
  readonly templateName: string;
  readonly zones: readonly string[];
},): GcloudDisk | typeof NO_RUN_COMMIT_TEMPLATE_DISK {
  /**
   Time this find ages kept disks at.
   */
  const nowMs = Date.now();
  /**
   Matching disks, in the zone order the caller gave.
   */
  const matches = disks.filter(function sameName(disk,) {
    return (disk.status
      .toUpperCase()
      !== 'DELETING')
      && (disk.labels
        .mvm
        === 'true')
      && (disk.labels[RUN_COMMIT_TEMPLATE_LABEL] === templateName)
      && (!isExpiredKeptTemplateDisk({
        disk,
        nowMs,
      },));
  },);
  for (const zone of zones) {
    for (const disk of matches) {
      if (disk.zone === zone)
        return disk;
    }
  }
  return matches[0] ?? NO_RUN_COMMIT_TEMPLATE_DISK;
}

/**
 Finds one named worktree template disk among the selected zones.

 @param templateName - template name to find

 @param project - project the commands run in

 @param zones - ordered zones searched

 @returns the disk, or {@link NO_RUN_COMMIT_TEMPLATE_DISK} when none holds the name

 @example
 ```ts
 const disk = await findGcloudRunCommitTemplateDisk({ project, templateName: 'wt-0123456789ab', zones });
 ```
 */
export async function findGcloudRunCommitTemplateDisk({
  project,
  templateName,
  zones,
}: {
  readonly project: GcloudProject;
  readonly templateName: string;
  readonly zones: readonly string[];
},): Promise<GcloudDisk | typeof NO_RUN_COMMIT_TEMPLATE_DISK> {
  /**
   Matching disks, in the zone order the caller gave.
   */
  const disks = await listRunCommitTemplateDisks({
    project,
    zones,
  },);
  return findRunCommitTemplateDiskAmong({
    disks,
    templateName,
    zones,
  },);
}

/**
 Names the orphan and kept template disks so a person sees what still bills.

 @param project - project the commands run in

 @param zones - zones searched

 @returns one line per template disk, naming its name, zone and label

 @throws Error when the disk listing cannot be read

 @example
 ```ts
 const lines = await gcloudRunCommitTemplateLines({ project, zones });
 ```
 */
export async function gcloudRunCommitTemplateLines({
  project,
  zones,
}: {
  readonly project: GcloudProject;
  readonly zones: readonly string[];
},): Promise<readonly string[]> {
  /**
   Kept template disks the listing holds now.
   */
  const disks = await listRunCommitTemplateDisks({
    project,
    zones,
  },);
  /**
   Time this listing ages kept disks at.
   */
  const nowMs = Date.now();
  await endExpiredKeptDisksInBackground({
    disks,
    nowMs,
    project,
    rl: l,
  },);
  return disks
    .filter(function isKept(disk,) {
      return !isExpiredKeptTemplateDisk({
        disk,
        nowMs,
      },);
    },)
    .map(function lineOf(disk,) {
      return `run-commit template disk ${disk.name} in ${disk.zone} (${RUN_COMMIT_TEMPLATE_LABEL}=${disk.labels[RUN_COMMIT_TEMPLATE_LABEL] ?? ''})`;
    },);
}

/**
 Refuses a destroy whose word names a kept run-commit template disk, naming the
 command that removes it instead.

 @param project - project the commands run in

 @param zones - zones searched

 @param word - word the destroy was given

 @throws Error when a kept template disk carries the word or its full disk name

 @example
 ```ts
 await refuseGcloudTemplateNameAsMachine({ project, word: 'wt-a', zones });
 ```
 */
export async function refuseGcloudTemplateNameAsMachine({
  project,
  word,
  zones,
}: {
  readonly project: GcloudProject;
  readonly word: string;
  readonly zones: readonly string[];
},): Promise<void> {
  /**
   Candidate template label values the typed word may mean.
   */
  const candidates = [word,];
  if (word.startsWith(VM_PREFIX,))
    candidates.push(word.slice(VM_PREFIX.length,),);
  /**
   Kept template disks the listing holds now.
   */
  const disks = await listRunCommitTemplateDisks({
    project,
    zones,
  },);
  /**
   Time this refusal ages kept disks at.
   */
  const nowMs = Date.now();
  await endExpiredKeptDisksInBackground({
    disks,
    exceptTemplateNames: candidates,
    nowMs,
    project,
    rl: l,
  },);
  /**
   Template disk carrying the typed name, when one does.
   */
  const templateDisk = disks.find(function sameTemplate(disk,) {
    return candidates.includes(disk.labels[RUN_COMMIT_TEMPLATE_LABEL] ?? '',);
  },);
  if (templateDisk === undefined)
    return;
  /**
   Template label name the remove-template command takes.
   */
  const templateName = templateDisk.labels[RUN_COMMIT_TEMPLATE_LABEL] ?? word;
  throw new Error(
    `the name ${word} is a kept Google Cloud run-commit template disk (${templateDisk.name} in ${templateDisk.zone}), not a machine: remove it with \`mvm --backend gcloud remove-template ${templateName}\``,
  );
}

//endregion Listing

//region Writing

/**
 Marks one boot disk as the kept template of a worktree.

 @param disk - disk to label

 @param project - project the commands run in

 @param templateName - worktree template name

 @throws Error when `gcloud compute disks update` fails

 @example
 ```ts
 await markGcloudRunCommitTemplateDisk({ disk, project, templateName: 'wt-0123456789ab' });
 ```
 */
export async function markGcloudRunCommitTemplateDisk({
  disk,
  project,
  templateName,
}: {
  readonly disk: {
    readonly name: string;
    readonly zone: string;
  };
  readonly project: GcloudProject;
  readonly templateName: string;
},): Promise<void> {
  /**
   What `gcloud compute disks update` answered.
   */
  const answer = await sendGcloudWriteUntilItAnswers({
    args: [
      'compute',
      'disks',
      'update',
      disk.name,
      `--zone=${disk.zone}`,
      `--update-labels=${RUN_COMMIT_TEMPLATE_LABEL}=${templateName}`,
      ...project.projectArgs,
    ],
    deadlineMs: LIST_TIMEOUT_MS,
    project,
    what: `labeling Google Cloud disk ${disk.name} in ${disk.zone}`,
    zone: disk.zone,
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    /**
     Masked command words.
     */
    const said = maskGcloudText({
      project: project.id,
      text: `${answer.stderr}${answer.stdout}`.trim(),
    },);
    throw new Error(
      `labeling the run-commit template disk ${disk.name} in ${disk.zone} failed: ${
        answer.timedOut
          ? 'the gcloud command did not finish before its deadline'
          : ((answer.apiUnanswered === true)
            ? 'the request got no answer'
            : ((answer.status === undefined) ? 'the command ended by a signal' : `exited ${String(answer.status,)}`))
      }${(said === '') ? '' : `: ${said}`}`,
    );
  }
}

/**
 Deletes one disk by name and zone, naming the command that failed when it does.

 @param diskName - disk name to delete

 @param zone - zone the disk stands in

 @param project - project the commands run in

 @throws Error when the delete command fails

 @example
 ```ts
 await deleteGcloudRunCommitDisk({ diskName: 'mvm-wt-0123456789ab', project, zone });
 ```
 */
export async function deleteGcloudRunCommitDisk({
  diskName,
  project,
  zone,
}: {
  readonly diskName: string;
  readonly project: GcloudProject;
  readonly zone: string;
},): Promise<void> {
  /**
   What `gcloud compute disks delete` answered.
   */
  const answer = await sendGcloudWriteUntilItAnswers({
    args: [
      'compute',
      'disks',
      'delete',
      diskName,
      `--zone=${zone}`,
      '--quiet',
      ...project.projectArgs,
    ],
    confirmGone: {
      kind: 'disks',
      name: diskName,
    },
    deadlineMs: LIST_TIMEOUT_MS,
    project,
    what: `deleting Google Cloud disk ${diskName} in ${zone}`,
    zone,
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    /**
     Masked command words.
     */
    const said = maskGcloudText({
      project: project.id,
      text: `${answer.stderr}${answer.stdout}`.trim(),
    },);
    throw new Error(
      `deleting the Google Cloud disk ${diskName} in ${zone} failed: ${
        answer.timedOut
          ? 'the gcloud command did not finish before its deadline'
          : ((answer.apiUnanswered === true)
            ? 'the request got no answer'
            : ((answer.status === undefined) ? 'the command ended by a signal' : `exited ${String(answer.status,)}`))
      }${(said === '') ? '' : `: ${said}`}`,
    );
  }
}

/**
 Removes template disks of one name in every zone other than the one kept, so a
 worktree has one kept disk and no abandoned one keeps billing.

 @param keepZone - zone whose disk stays

 @param project - project the commands run in

 @param templateName - worktree template name

 @param zones - zones searched

 @param rl - logger the removal reports through

 @throws Error when a listing fails; a disk delete that fails is logged

 @example
 ```ts
 await removeOtherGcloudRunCommitTemplateDisks({ keepZone, project, rl, templateName, zones });
 ```
 */
export async function removeOtherGcloudRunCommitTemplateDisks({
  keepZone,
  project,
  rl,
  templateName,
  zones,
}: {
  readonly keepZone: string;
  readonly project: GcloudProject;
  readonly rl: { readonly info: (message: string,) => void; };
  readonly templateName: string;
  readonly zones: readonly string[];
},): Promise<void> {
  for (const disk of await listRunCommitTemplateDisks({
    project,
    zones,
  },)) {
    if (disk.labels[RUN_COMMIT_TEMPLATE_LABEL] !== templateName)
      continue;
    if (disk.zone === keepZone)
      continue;
    rl.info(`removing the older run-commit template disk ${disk.name} in ${disk.zone}`,);
    try {
      // oxlint-disable-next-line no-await-in-loop -- one older template disk at a time
      await deleteGcloudRunCommitDisk({
        diskName: disk.name,
        project,
        zone: disk.zone,
      },);
    }
    catch (error: unknown) {
      rl.info(`could not remove the older template disk in ${disk.zone}: ${caughtValueText(error,)}`,);
    }
  }
}

//endregion Writing
