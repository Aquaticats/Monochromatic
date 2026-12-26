/**
 The day a kept Google Cloud `run-commit` template disk may stand unused, how
 old one is in words, and ending the expired ones a command that lists disks
 finds, in the background of that command's own work.

 The owner's decision of 2026-12-23 is quoted in
 `package/mvm/cli/src/backend/stored-cloud-images/stored-image-lifetime.ts`:
 "We make every such image expire in 24h - this is also to ensure the image
 never gets too stale."
 (`doc/planning/mvm-default-images-carry-the-repositorys-dev-tools.md`, section
 "In a cloud, an image lives for 24 hours").
 A kept template disk is a warm cache for a worktree
 (`doc/planning/mvm-google-cloud-backend-and-the-local-beam-google-provider.md`),
 so its day counts from when the disk was made: a template used every day must
 not live for ever. A disk that is still attached, or whose template name a
 live local run holds the lock for, is a disk of a run still going and is never
 touched by the background sweep; a run holding its own template's lock still
 replaces its own disk older than a day.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  HOURS_PER_DAY,
  MINUTES_PER_HOUR,
  MS_PER_DAY,
  MS_PER_MINUTE,
} from '@monochromatic-dev/const-core/ts';

import {
  scriptOfTheMvmCommand,
  startDetachedProcess,
} from '../background-process.ts';
import { isRunCommitLockHeld, } from '../run-commit/run-commit-lock.ts';
import type { GcloudLog, } from './machine-presence.ts';
import { RUN_COMMIT_TEMPLATE_LABEL, } from './run-commit-disk-owner.ts';
import {
  INTERNAL_GCLOUD_KEPT_DISK_SWEEP_FLAG,
} from './run-commit-kept-disk-sweep-worker.ts';
import type { GcloudProject, } from './runner.ts';
import type { GcloudDisk, } from './types.ts';

//region Constants

/**
 How long a kept `run-commit` template disk may stand unused before it is
 expired: 24 hours, the owner's decision of 2026-12-23 quoted in the module doc.
 */
export const RUN_COMMIT_KEPT_DISK_LIFETIME_MS: number = MS_PER_DAY;

/**
 Disks whose background end this process already started, keyed by zone and
 name, so repeated listings in one command do not start a second removal.
 */
const backgroundEndsStarted = new Set<string>();

/**
 Environment variable a test sets to shorten the kept-disk day in milliseconds.
 */
const RUN_COMMIT_KEPT_DISK_LIFETIME_ENV = 'MVM_GCLOUD_KEPT_DISK_LIFETIME_MS';

//endregion Constants

//region Lifetime

/**
 Lifetime of a kept template disk now: the day, or the test override when its
 environment names a positive number of milliseconds.

 @returns milliseconds after the disk was made when it expires
 */
function keptDiskLifetimeMs(): number {
  /**
   Configured override text, empty when unset.
   */
  const raw = (process.env[RUN_COMMIT_KEPT_DISK_LIFETIME_ENV] ?? '').trim();
  if (raw !== '') {
    /**
     Override value as a number.
     */
    const parsed = Number(raw,);
    if (Number.isFinite(parsed,) && (parsed > 0))
      return parsed;
  }
  return RUN_COMMIT_KEPT_DISK_LIFETIME_MS;
}

/**
 Whether a disk carries mvm's kept `run-commit` template labels.

 @param disk - disk read from the listing

 @returns whether the disk carries `mvm=true` and a non-empty `mvm-template`
 label

 @example
 ```ts
 isKeptRunCommitTemplateDisk({ labels: { 'mvm-template': 'wt-a', mvm: 'true' } });
 ```
 */
export function isKeptRunCommitTemplateDisk(disk: GcloudDisk,): boolean {
  return (disk.labels
    .mvm
    === 'true')
    && ((disk.labels[RUN_COMMIT_TEMPLATE_LABEL] ?? '') !== '');
}

/**
 The time a kept disk was made, in milliseconds since the Unix epoch.

 @param disk - disk read from the listing

 @returns the time, or an empty object when no readable time stands

 @example
 ```ts
 lastUsedAtMsOf({ disk });
 ```
 */
export function lastUsedAtMsOf({ disk, }: { readonly disk: GcloudDisk }): { readonly usedAtMs?: number } {
  /**
   Time the disk was made, in milliseconds since the Unix epoch, when known.
   */
  const {createdAtMs} = disk;
  if ((createdAtMs !== undefined) && Number.isFinite(createdAtMs,))
    return { usedAtMs: createdAtMs, };
  return {};
}

/**
 Whether a disk is an expired kept `run-commit` template disk no machine uses,
 whatever local locks say: it carries mvm's kept labels, no machine attaches
 it, and it was made 24 hours ago or more.

 @param disk - disk read from the listing

 @param nowMs - current time in milliseconds since the Unix epoch

 @returns whether the disk is expired and unused

 @example
 ```ts
 isExpiredKeptTemplateDisk({ disk, nowMs: Date.now() });
 ```
 */
export function isExpiredKeptTemplateDisk({
  disk,
  nowMs,
}: {
  readonly disk: GcloudDisk;
  readonly nowMs: number;
},): boolean {
  if (!isKeptRunCommitTemplateDisk(disk,))
    return false;
  if (disk.usedBy
    .length
    > 0)
    return false;
  /**
   Time the disk was made in milliseconds, when known.
   */
  const { usedAtMs } = lastUsedAtMsOf({ disk });
  if (usedAtMs === undefined)
    return false;
  return (nowMs - usedAtMs) >= keptDiskLifetimeMs();
}

/**
 Whether a disk is an expired kept `run-commit` template disk no machine uses
 and no live local run holds the lock of its template for.

 @param disk - disk read from the listing

 @param nowMs - current time in milliseconds since the Unix epoch

 @returns whether the disk is expired, unused and unlocked

 @example
 ```ts
 await isExpiredUnusedKeptRunCommitDisk({ disk, nowMs: Date.now() });
 ```
 */
export async function isExpiredUnusedKeptRunCommitDisk({
  disk,
  nowMs,
  ownTemplateName,
}: {
  readonly disk: GcloudDisk;
  readonly nowMs: number;
  readonly ownTemplateName?: string;
},): Promise<boolean> {
  if (!isExpiredKeptTemplateDisk({
    disk,
    nowMs,
  },))
    return false;
  /**
   Template name the disk carries, whose local lock is checked.
   */
  const templateName = disk.labels[RUN_COMMIT_TEMPLATE_LABEL] ?? '';
  if (templateName === ownTemplateName)
    return true;
  return !(await isRunCommitLockHeld({ name: templateName, },));
}

/**
 One kept disk's age in words a person reads, such as "2 days old" or
 "45 minutes old", counted from when the disk was made.

 @param disk - disk whose age is asked

 @param nowMs - current time in milliseconds since the Unix epoch

 @returns the age in words, or `age unknown` when no readable time stands

 @example
 ```ts
 keptDiskAgeWords({ disk, nowMs: Date.now() });
 ```
 */
export function keptDiskAgeWords({
  disk,
  nowMs,
}: {
  readonly disk: GcloudDisk;
  readonly nowMs: number;
},): string {
  /**
   Time the disk was made in milliseconds, when known.
   */
  const { usedAtMs } = lastUsedAtMsOf({ disk });
  if (usedAtMs === undefined)
    return 'age unknown';
  /**
   Whole elapsed milliseconds, never negative for a timestamp slightly ahead of
   this clock.
   */
  const elapsedMs = Math.max(
    0,
    nowMs - usedAtMs,
  );
  /**
   Whole minutes elapsed.
   */
  const minutes = Math.floor(elapsedMs / MS_PER_MINUTE,);
  if (minutes < 1)
    return 'less than a minute old';
  if (minutes < MINUTES_PER_HOUR)
    return `${String(minutes,)} minute${(minutes === 1) ? '' : 's'} old`;
  /**
   Whole hours elapsed.
   */
  const hours = Math.floor(
    minutes / MINUTES_PER_HOUR,
  );
  if (hours < HOURS_PER_DAY)
    return `${String(hours,)} hour${(hours === 1) ? '' : 's'} old`;
  /**
   Whole days elapsed.
   */
  const days = Math.floor(
    hours / HOURS_PER_DAY,
  );
  return `${String(days,)} day${(days === 1) ? '' : 's'} old`;
}

//endregion Lifetime

//region Background removal

/**
 Starts one detached `gcloud compute disks delete` without waiting for it. A
 refusal of the command or of starting it is swallowed, so the caller's command
 never fails because of the removal.

 @param disk - disk to delete

 @param project - project the command runs in
 */
async function startBackgroundDiskDelete({
  disk,
  project,
}: {
  readonly disk: GcloudDisk;
  readonly project: GcloudProject;
},): Promise<void> {
  /**
   Script of the mvm command, which the detached worker runs again.
   */
  const entry = await scriptOfTheMvmCommand();
  if (entry === '')
    return;
  startDetachedProcess({
    args: [
      entry,
      INTERNAL_GCLOUD_KEPT_DISK_SWEEP_FLAG,
      JSON.stringify({
        diskName: disk.name,
        projectArgs: project.projectArgs,
        projectId: project.id,
        zone: disk.zone,
      },),
    ],
    executable: process.execPath,
  },);
}

/**
 Ends the expired kept `run-commit` template disks among one listing in the
 background, returning at once without waiting for any removal. A disk of
 another template name, or without mvm's kept labels, or attached to a machine,
 or whose template a live local run holds the lock for is never touched.

 @param disks - disks one listing returned

 @param exceptTemplateNames - template names this command handles itself

 @param nowMs - current time in milliseconds since the Unix epoch, defaulting to now

 @param project - project the commands run in

 @param rl - logger one line per disk reports through

 @returns the disks whose background removal was started

 @example
 ```ts
 await endExpiredKeptDisksInBackground({ disks, nowMs: Date.now(), project, rl });
 ```
 */
export async function endExpiredKeptDisksInBackground({
  disks,
  exceptTemplateNames = [],
  nowMs = Date.now(),
  project,
  rl,
}: {
  readonly disks: readonly GcloudDisk[];
  readonly exceptTemplateNames?: readonly string[];
  readonly nowMs?: number;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
},): Promise<readonly GcloudDisk[]> {
  /**
   Disks whose background removal this call started.
   */
  const started: GcloudDisk[] = [];
  for (const disk of disks) {
    /**
     Template name the disk carries.
     */
    const templateName = disk.labels[RUN_COMMIT_TEMPLATE_LABEL] ?? '';
    if (exceptTemplateNames.includes(templateName,))
      continue;
    // oxlint-disable-next-line no-await-in-loop -- one disk at a time, each lock checked before it is left alone
    if (!(await isExpiredUnusedKeptRunCommitDisk({
      disk,
      nowMs,
    },)))
      continue;
    /**
     Key deduplicating one disk across listings of this process.
     */
    const key = `${disk.zone}\u0000${disk.name}`;
    if (backgroundEndsStarted.has(key,))
      continue;
    backgroundEndsStarted.add(key,);
    rl.info(`ending the expired kept run-commit disk ${disk.name} in ${disk.zone} (template ${templateName}) in the background`,);
    try {
      // oxlint-disable-next-line no-await-in-loop -- one disk at a time, each removal started before the next
      await startBackgroundDiskDelete({
        disk,
        project,
      },);
    }
    catch (error: unknown) {
      rl.info(`could not start the background removal: ${caughtValueText(error,)}`,);
      continue;
    }
    started.push(disk,);
  }
  return started;
}

//endregion Background removal
