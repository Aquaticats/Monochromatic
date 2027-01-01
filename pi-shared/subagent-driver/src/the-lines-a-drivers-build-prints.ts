/**
 The lines a start prints about the driver's own build, one per state the build or the reading around it ends in.

 Every line begins with `the driver's build`, so a reader of a pass's log can find the ones that are about the code its batches run:
 the rebuild it made, the states it would not build in, the other start it waited for, and the build that failed, which is the one line
 that stops a start (`./bringing-the-drivers-built-files-up-to-date.ts`).

 @module
 */

import { join, } from 'node:path';
import {
  BUILD_TASK_OF_A_PLUGIN,
  taskPathOfPlugin,
} from './built-files-of-the-pi-plugins.ts';
import type { ClaimHolder, } from './a-claim-on-a-held-file.ts';
import { DRIVER_PACKAGE_NAME, } from './the-drivers-built-files.ts';

/**
 The command that mends a build of this package by hand, spelled as this repository spells a package's task.
 */
const MENDING_COMMAND = `pants --no-pantsd export-codegen ${taskPathOfPlugin({ name: DRIVER_PACKAGE_NAME, },)}:${BUILD_TASK_OF_A_PLUGIN}`;

/**
 The line naming a record of the last build that cannot be read, which makes every built file be built again.

 @param checkoutFolder - the checkout whose record cannot be read

 @param reason - what the reader answered

 @returns the line

 @example
 ```ts
 const line = lineOfAnUnreadableBuildRecord({ checkoutFolder: '/repo', reason: 'Unexpected token', },);
 ```
 */
export function lineOfAnUnreadableBuildRecord({
  checkoutFolder,
  reason,
}: {
  readonly checkoutFolder: string;
  readonly reason: string;
},): string {
  return `the driver's build: the record of the last build in ${checkoutFolder} cannot be read (${reason}),`
    + ' so every built file it names is built again';
}

/**
 The line naming a commit no reader could read, which leaves the build unable to tell whether any built file is older than the sources
 it was made from.

 @param checkoutFolder - the checkout whose commit could not be read

 @param reason - what git answered

 @returns the line

 @example
 ```ts
 const line = lineOfACommitThatCouldNotBeRead({ checkoutFolder: '/repo', reason: 'fatal: not a git repository', },);
 ```
 */
export function lineOfACommitThatCouldNotBeRead({
  checkoutFolder,
  reason,
}: {
  readonly checkoutFolder: string;
  readonly reason: string;
},): string {
  return `the driver's build: could not read the commit ${checkoutFolder} stands at (${reason}), so nothing was built and a batch`
    + ' started now runs the files that are there';
}

/**
 The line naming a working tree that holds changes no commit covers under this package's own folder, which a build would put into the
 files a batch runs.

 @param checkoutFolder - the checkout whose working tree holds the changes

 @param changedPaths - how many paths it reports as changed under this package's folder

 @returns the line

 @example
 ```ts
 const line = lineOfADriverWorkingTreeWithChanges({ checkoutFolder: '/repo', changedPaths: 2, },);
 ```
 */
export function lineOfADriverWorkingTreeWithChanges({
  checkoutFolder,
  changedPaths,
}: {
  readonly checkoutFolder: string;
  readonly changedPaths: number;
},): string {
  return `the driver's build: the working tree of ${checkoutFolder} holds ${String(changedPaths,)} changed path(s) under`
    + ` ${DRIVER_PACKAGE_NAME}, so nothing was built and a batch started now runs the files built before them;`
    + ' commit or discard those changes and the batch after it builds them in';
}

/**
 The line naming a working tree state no reader could read, which leaves the build unable to tell whether it would put changes no
 commit covers into the files.

 @param checkoutFolder - the checkout whose state could not be read

 @param reason - what git answered

 @returns the line

 @example
 ```ts
 const line = lineOfAWorkingTreeThatCouldNotBeRead({ checkoutFolder: '/repo', reason: 'fatal: index file smaller than expected', },);
 ```
 */
export function lineOfAWorkingTreeThatCouldNotBeRead({
  checkoutFolder,
  reason,
}: {
  readonly checkoutFolder: string;
  readonly reason: string;
},): string {
  return `the driver's build: could not read whether the working tree of ${checkoutFolder} holds changes under`
    + ` ${DRIVER_PACKAGE_NAME} (${reason}), so nothing was built and a batch started now runs the files that are there`;
}

/**
 The line naming a checkout whose installed dependencies were not installed from the lock file it holds, so a build there would put
 versions the commit does not name into the files a batch runs.

 @param checkoutFolder - the checkout whose install and lock disagree

 @returns the line

 @example
 ```ts
 const line = lineOfAnInstallThatDoesNotMatchTheLock({ checkoutFolder: '/repo', },);
 ```
 */
export function lineOfAnInstallThatDoesNotMatchTheLock({ checkoutFolder, }: { readonly checkoutFolder: string },): string {
  return `the driver's build: the dependencies installed in ${join(
    checkoutFolder,
    'node_modules',
  )} were not installed from ${join(
    checkoutFolder,
    'pnpm-lock.yaml',
  )}, so nothing was built and a batch started now runs the files built before them;`
    + ` install them again in ${checkoutFolder} and the batch after it builds them in`;
}

/**
 The line naming a claim no reader could read, which is no claim this start may take.

 @param path - the claim's file

 @param reason - what the reader answered

 @returns the line

 @example
 ```ts
 const line = lineOfAClaimThatCannotBeRead({ path: '/repo/.cache/.pi-shared-subagent-driver-built-files.claim', reason: 'EACCES', },);
 ```
 */
export function lineOfAClaimThatCannotBeRead({
  path,
  reason,
}: {
  readonly path: string;
  readonly reason: string;
},): string {
  return `the driver's build: the claim ${path} cannot be read (${reason}), so nothing was built and a batch started now runs the`
    + ' files that are there';
}

/**
 The line naming a claim whose holder has gone, which this start took and builds under.

 @param path - the claim's file

 @param holder - the process the claim named

 @returns the line

 @example
 ```ts
 const line = lineOfAClaimTakenOver({ path, holder, },);
 ```
 */
export function lineOfAClaimTakenOver({
  path,
  holder,
}: {
  readonly path: string;
  readonly holder: ClaimHolder;
},): string {
  return `the driver's build: the claim ${path} named process ${String(holder.pid,)}, which has gone, so this start took it and`
    + ' builds the driver';
}

/**
 The line naming another start that was still building at the bound, whose files this start goes ahead on.

 @param holder - the process the claim names

 @param why - why this start could not check that process, absent when it could

 @param seconds - how long this start waited, in seconds

 @returns the line

 @example
 ```ts
 const line = lineOfAnotherStartBuildingTheDriver({ holder, seconds: 60, },);
 ```
 */
export function lineOfAnotherStartBuildingTheDriver({
  holder,
  why,
  seconds,
}: {
  readonly holder: ClaimHolder;
  readonly why?: string;
  readonly seconds: number;
},): string {
  return `the driver's build: another start${(why === undefined) ? `, process ${String(holder.pid,)}` : ` (${why})`} was building`
    + ` the driver's files and did not finish in ${String(seconds,)} seconds, so a batch started now runs the files that are there;`
    + ' the batch after it builds them';
}

/**
 The line naming a build of the driver that ran and failed, which stops the start.

 @param checkoutFolder - the checkout the build was asked of

 @param head - the commit the build was for

 @param reason - what the build answered

 @returns the line

 @example
 ```ts
 const line = lineOfADriverBuildThatFailed({ checkoutFolder: '/repo', head: 'cafef00d', reason: '1: error', },);
 ```
 */
export function lineOfADriverBuildThatFailed({
  checkoutFolder,
  head,
  reason,
}: {
  readonly checkoutFolder: string;
  readonly head: string;
  readonly reason: string;
},): string {
  return `the driver's build in ${checkoutFolder} for ${head} failed (${reason}), so this batch is not started on files built before`
    + ` it; mend it by hand with ${MENDING_COMMAND}`;
}

/**
 The line naming a build of the driver that stopped on something it did not expect, which stops the start.

 @param checkoutFolder - the checkout the build was asked of

 @param reason - what stopped it

 @returns the line

 @example
 ```ts
 const line = lineOfADriverBuildThatStopped({ checkoutFolder: '/repo', reason: 'EACCES: permission denied', },);
 ```
 */
export function lineOfADriverBuildThatStopped({
  checkoutFolder,
  reason,
}: {
  readonly checkoutFolder: string;
  readonly reason: string;
},): string {
  return `the driver's build in ${checkoutFolder} stopped (${reason}), so this batch is not started;`
    + ' the batch after it tries the build again';
}

/**
 The line naming the files a build of the driver changed, which is the build a batch started after a merge runs.

 @param checkoutFolder - the checkout that was built

 @param head - the commit it was built for

 @param changed - how many built files the build changed

 @returns the line

 @example
 ```ts
 const line = lineOfTheDriversBuiltFilesRebuilt({ checkoutFolder: '/repo', head: 'cafef00d', changed: 12, },);
 ```
 */
export function lineOfTheDriversBuiltFilesRebuilt({
  checkoutFolder,
  head,
  changed,
}: {
  readonly checkoutFolder: string;
  readonly head: string;
  readonly changed: number;
},): string {
  return `the driver's build: ${String(changed,)} built file(s) in ${checkoutFolder} were older than ${head} and were rebuilt, so the`
    + ' batch this starts runs them';
}
