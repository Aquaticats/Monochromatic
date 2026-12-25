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

import { spawn, } from 'node:child_process';
import {
  appendFileSync,
  mkdirSync,
  readFileSync,
  rmSync,
} from 'node:fs';
import { homedir, } from 'node:os';
import {
  dirname,
  isAbsolute,
  join,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  HOURS_PER_DAY,
  MINUTES_PER_HOUR,
  MS_PER_DAY,
  MS_PER_MINUTE,
} from '@monochromatic-dev/const-core/ts';

import { isRunCommitLockHeld, } from '../run-commit/run-commit-lock.ts';
import { gcloudCommand, } from './config.ts';
import type { GcloudLog, } from './machine-presence.ts';
import { RUN_COMMIT_TEMPLATE_LABEL, } from './run-commit-disk-owner.ts';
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
 Name of the file one failed background removal appends its line to, under
 mvm's log folder.
 */
const BACKGROUND_REMOVAL_FAILURE_FILE = 'gcloud-kept-disk-removals.jsonl';

/**
 Node program one detached removal runs: it starts gcloud, and on a nonzero
 exit appends one JSON line naming the disk, its zone and the command's words
 to mvm's log folder.
 */
const BACKGROUND_REMOVAL_RUNNER = [
  "const {spawnSync}=require('node:child_process');",
  "const {appendFileSync,mkdirSync}=require('node:fs');",
  "const {dirname}=require('node:path');",
  "const [cmd,...rest]=process.argv.slice(1);",
  "const log=rest.pop();const name=rest.pop();const zone=rest.pop();",
  "const r=spawnSync(cmd,rest,{encoding:'utf8'});",
  "if(r.status!==0)try{mkdirSync(dirname(log),{recursive:true,mode:0o700});",
  "appendFileSync(log,JSON.stringify({at:new Date().toISOString(),name,reason:[r.stderr||'',r.stdout||''].join('').trim()||('exited '+String(r.status)),zone})+String.fromCharCode(10),{mode:0o600});}catch{}",
].join('');

/**
 Path of the file background removal failures append to, under mvm's log
 folder (`$XDG_STATE_HOME/monochromatic/log`).

 @returns absolute file path

 @example
 ```ts
 backgroundRemovalFailureLogPath();
 ```
 */
export function backgroundRemovalFailureLogPath(): string {
  /**
   Configured XDG state root, when absolute.
   */
  const configured = process.env.XDG_STATE_HOME;
  /**
   State root in use.
   */
  const state = ((configured !== undefined) && isAbsolute(configured,))
    ? configured
    : join(
      homedir(),
      '.local',
      'state',
    );
  return join(
    state,
    'monochromatic',
    'log',
    BACKGROUND_REMOVAL_FAILURE_FILE,
  );
}

/**
 Appends one line for a background removal that could not even start.

 @param disk - disk whose removal failed to start

 @param reason - why it failed to start
 */
function recordBackgroundRemovalFailure({
  disk,
  reason,
}: {
  readonly disk: GcloudDisk;
  readonly reason: string;
},): void {
  try {
    /**
     Path of the failure log.
     */
    const path = backgroundRemovalFailureLogPath();
    mkdirSync(
      dirname(path,),
      {
        mode: 0o700,
        recursive: true,
      },
    );
    appendFileSync(
      path,
      `${JSON.stringify({
        at: new Date().toISOString(),
        name: disk.name,
        reason,
        zone: disk.zone,
      },)}\n`,
      { mode: 0o600, },
    );
  }
  catch {
    // A log that cannot be written never fails the caller's command.
  }
}

/**
 Says once, through the logger, how many background kept-disk removals failed
 since the last report and the last reason, then clears the failure file.

 @param rl - logger the one line reports through
 */
export function reportBackgroundRemovalFailures({
  rl,
}: {
  readonly rl: GcloudLog;
},): void {
  /**
   Path of the failure log.
   */
  const path = backgroundRemovalFailureLogPath();
  try {
    /**
     Failure lines the file holds.
     */
    const lines = readFileSync(
      path,
      'utf8',
    ).split('\n',)
      .filter(function notEmpty(line,) { return line !== ''; },);
    if (lines.length === 0)
      return;
    /**
     Last parsed failure line, when readable.
     */
    const lastText = lines.at(-1,) ?? '';
    /**
     Parsed last line, when JSON.
     */
    let last: { readonly name?: string; readonly reason?: string; readonly zone?: string; } = {};
    try {
      last = JSON.parse(lastText,) as typeof last;
    }
    catch {
      last = { reason: lastText, };
    }
    rl.info(`${String(lines.length,)} background kept-disk removal${(lines.length === 1) ? '' : 's'} failed since the last report; last: ${last.reason ?? 'unknown reason'} (disk ${last.name ?? 'unknown'} in ${last.zone ?? 'unknown zone'})`,);
    rmSync(
      path,
      { force: true, },
    );
  }
  catch {
    // No failure file, or one that cannot be read, says nothing.
  }
}

//endregion Constants

//region Lifetime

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
 The time a kept disk was last used, in milliseconds since the Unix epoch: its
 last detach time when Compute Engine reported one, otherwise its creation time.

 @param disk - disk read from the listing

 @returns milliseconds since the Unix epoch, or undefined when no readable time stands

 @example
 ```ts
 lastUsedAtMsOf(disk);
 ```
 */
export function lastUsedAtMsOf(disk: GcloudDisk,): number | undefined {
  /**
   Time the disk was made, in milliseconds since the Unix epoch, when known.
   */
  const createdAtMs = disk.createdAtMs;
  if ((createdAtMs !== undefined) && Number.isFinite(createdAtMs,))
    return createdAtMs;
  return undefined;
}

/**
 Whether a disk is an expired kept `run-commit` template disk no machine uses,
 whatever local locks say: it carries mvm's kept labels, no machine attaches
 it, and its last use is 24 hours old or older.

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
   Time the disk was last used in milliseconds, when known.
   */
  const usedAtMs = lastUsedAtMsOf(disk,);
  if (usedAtMs === undefined)
    return false;
  return (nowMs - usedAtMs) >= RUN_COMMIT_KEPT_DISK_LIFETIME_MS;
}

/**
 Whether a disk is an expired kept `run-commit` template disk no machine uses
 and no live local run holds the lock of its template for.

 @param disk - disk read from the listing

 @param nowMs - current time in milliseconds since the Unix epoch

 @returns whether the disk is expired, unused and unlocked

 @example
 ```ts
 isExpiredUnusedKeptRunCommitDisk({ disk, nowMs: Date.now() });
 ```
 */
export function isExpiredUnusedKeptRunCommitDisk({
  disk,
  nowMs,
  ownTemplateName,
}: {
  readonly disk: GcloudDisk;
  readonly nowMs: number;
  readonly ownTemplateName?: string;
},): boolean {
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
  return !isRunCommitLockHeld({ name: templateName, },);
}

/**
 One kept disk's age in words a person reads, such as "2 days old" or
 "45 minutes old", counted from its last use.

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
   Time the disk was last used in milliseconds, when known.
   */
  const usedAtMs = lastUsedAtMsOf(disk,);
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
function startBackgroundDiskDelete({
  disk,
  project,
}: {
  readonly disk: GcloudDisk;
  readonly project: GcloudProject;
},): void {
  /**
   Configured gcloud executable and any leading arguments.
   */
  const [executable, ...leading] = gcloudCommand();
  /**
   Detached child whose failure no one waits for.
   */
  const child = spawn(
    process.execPath,
    [
      '-e',
      BACKGROUND_REMOVAL_RUNNER,
      executable,
      ...leading,
      'compute',
      'disks',
      'delete',
      disk.name,
      `--zone=${disk.zone}`,
      '--quiet',
      ...project.projectArgs,
      '--format=json',
      backgroundRemovalFailureLogPath(),
      disk.name,
      disk.zone,
    ],
    {
      detached: true,
      stdio: 'ignore',
    },
  );
  child.on(
    'error',
    function ignoreStartFailure(): void {
      // A detached removal that could not start is not the caller's failure.
    },
  );
  child.unref();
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
 endExpiredKeptDisksInBackground({ disks, nowMs: Date.now(), project, rl });
 ```
 */
export function endExpiredKeptDisksInBackground({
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
},): readonly GcloudDisk[] {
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
    if (!isExpiredUnusedKeptRunCommitDisk({
      disk,
      nowMs,
    },))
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
      startBackgroundDiskDelete({
        disk,
        project,
      },);
    }
    catch (error: unknown) {
      recordBackgroundRemovalFailure({
        disk,
        reason: caughtValueText(error,),
      },);
      continue;
    }
    started.push(disk,);
  }
  return started;
}

//endregion Background removal
