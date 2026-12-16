/**
 The driver's own built files, brought up to the commit the checkout stands at before a batch starts from them.

 A merge changes this package's sources and rebuilds nothing: `dist/final/node` is a build product Git ignores, so the launcher a pass
 hands its batches to, and every command a batch's rounds run, are files a build writes and a merge leaves behind. A real batch met that
 on 2026-12-06: the change `cc97bf8de6` merged at 13:23:34, the launcher had been built at 05:30:29, and the first batch the session
 started after the merge still ran in `app.slice`, until the session rebuilt `dist` by hand at 13:31:34.

 So every start of a batch asks this module first, and this module builds the driver when what is on disk is not what the checkout's
 commit produces. It reads the state the plugin refresh reads (`./deciding-what-a-refresh-builds.ts`), for one package instead of
 eighteen:

 - The issue is the checkout's commit, `git rev-parse HEAD`, against the commit recorded in
   `.cache/pi-shared-subagent-driver-built-files.json` of that checkout, and against the hash the record keeps of every built file, so a
   file replaced, deleted or built by hand since is built again whatever the commit says (`./the-drivers-built-files.ts`).
 - A record naming another commit builds nothing unless `git diff --name-only <recorded> <head> -- package pnpm-lock.yaml
   pnpm-workspace.yaml` names something, which is the plugin refresh's own reading of what a commit moved that a bundle is made from.
 - The build is the package's own bundler run, the same call and the same declared steps the plugin refresh makes
   (`./building-every-pi-plugin-that-owes-a-build.ts`), bounded at two minutes by that module.

 Three things keep a rebuild and a start of the same build apart (`AGENTS.md`, rule `NLK`):

 - One build at a time is claimed through `.cache/.pi-shared-subagent-driver-built-files.claim` of the checkout
   (`./a-claim-on-a-held-file.ts`), and the claim names the process that holds it and the tick the kernel started it at, so a start that
   meets it can tell a holder that is building from one that ended without finishing. A claim whose holder has gone is taken again in one
   line that says so.
 - A start holds the claim from before its build until the launcher it starts has returned, so no rebuild of these files can land while a
   launcher of the same build is starting. A start that meets a live holder waits for the holder's record, bounded by
   `CLAIM_WAIT_SECONDS`, and if the record does not become the files on disk it goes ahead on the files that are there and says so: the
   queue is not held up by another start's build, and the batch after it builds what that one could not.
 - The bundler writes each file into a staging folder and renames it into place (`package/config/rolldown/src/atomic-output-dir.ts`), so a
   reader opens one whole file of one build; what a rebuild still removes is the previous build's files, which is why a launcher of that
   build is not started while a rebuild runs.

 A build that ran and failed stops the start: one line names the build, what it answered, and the command that mends it by hand. The batch
 is not started on files built before the change, and the queue keeps its held file for the pass after this one. Every state this work
 cannot build in ends in one line and the start goes ahead on the files that are there, because a checkout as found usually holds another
 session's changes somewhere under `package/` and a queue that waited for a clean checkout would never start a batch
 (`AGENTS.md`, rule `NQH`): a commit no reader could read, a working tree holding this package's own changes, an install that was not made
 from the checkout's lock file, and a claim no reader could read.

 @module
 */

import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { bringTheDriverUpToDateUnderAClaim, } from './bringing-the-driver-up-to-date-under-a-claim.ts';
import { MANIFEST_FILE_NAME, } from './built-files-of-the-pi-plugins.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import {
  bundleSourcesChanged,
  headOf,
  installDiffersFromTheLock,
  textIfThere,
  workingTreeChangesIn,
} from './reading-the-main-checkout-before-a-refresh.ts';
import type { RunCommand, } from './run-command.ts';
import {
  DRIVER_PACKAGE_NAME,
  type DriversBuiltFilesRecord,
  DRIVERS_BUILT_FILES_STAMP_FILE_NAME,
  builtFolderIn,
  filesOfTheBuild,
  isCurrent,
  printsIn,
  sameAsTheRecord,
} from './the-drivers-built-files.ts';
import {
  CLAIM_WAIT_SECONDS,
  keepTheStamp,
  stampIn,
} from './the-record-and-the-claim-of-a-pi-plugins-refresh.ts';
import {
  lineOfADriverBuildThatStopped,
  lineOfADriverWorkingTreeWithChanges,
  lineOfACommitThatCouldNotBeRead,
  lineOfAnInstallThatDoesNotMatchTheLock,
  lineOfAnUnreadableBuildRecord,
  lineOfAWorkingTreeThatCouldNotBeRead,
} from './the-lines-a-drivers-build-prints.ts';
import { waitBetweenTheLooks, } from './waiting-for-another-starts-build-of-the-driver.ts';
import {
  type DriverBuildRequest,
  type DriversBuiltFiles,
  noClaimToGiveBack,
} from './what-a-drivers-build-answers.ts';

//region Bringing the driver's files up to date

/**
 Brings this package's built files up to the commit the checkout stands at, before a batch starts from them.

 The claim this answers with is held until the caller disposes it, which a caller does after the launcher it built for has returned: that
 is what keeps a rebuild of these files from landing while a launcher of the same build is starting.

 @param checkoutFolder - the checkout this package lies in

 @param run - how a command is run

 @param waitBetweenLooks - how the wait between two looks at another start's record is made, which a test shortens

 @param claimWaitMilliseconds - how long a start waits for another start's build, which a test shortens

 @returns the lines to print, the line that stops the start, and the claim to give back

 @example
 ```ts
 await using built = await bringTheDriversBuiltFilesUpToDate({ checkoutFolder: '/repo', run, },);
 ```
 */
export async function bringTheDriversBuiltFilesUpToDate({
  checkoutFolder,
  run,
  waitBetweenLooks = waitBetweenTheLooks,
  claimWaitMilliseconds = CLAIM_WAIT_SECONDS * MILLISECONDS_PER_SECOND,
}: DriverBuildRequest & {
  readonly waitBetweenLooks?: () => Promise<void>;
  readonly claimWaitMilliseconds?: number;
},): Promise<DriversBuiltFiles> {
  try {
    return await bringTheFilesUpToDate({
      checkoutFolder,
      run,
      waitBetweenLooks,
      claimWaitMilliseconds,
    },);
  }
  catch (error) {
    // A folder, a record, a claim or a build that answers with something this module did not expect stops the start in one line that
    // names it: a batch must not run files this start cannot say are the commit's, and the held file waits for the pass after it.
    return {
      lines: [],
      stop: lineOfADriverBuildThatStopped({
        checkoutFolder,
        reason: caughtValueText(error,),
      },),
      current: false,
      [Symbol.asyncDispose]: noClaimToGiveBack,
    };
  }
}

/**
 One build as it runs when nothing goes wrong: the reading, the claiming, the building and the recording, in the order a start needs
 them.

 @param checkoutFolder - the checkout this package lies in

 @param run - how a command is run

 @param waitBetweenLooks - how the wait between two looks at another start's record is made

 @param claimWaitMilliseconds - how long a start waits for another start's build

 @returns what this start answered

 @throws whatever a reader, a claim or a build throws, which `bringTheDriversBuiltFilesUpToDate` answers as a stopped build

 @example
 ```ts
 const built = await bringTheFilesUpToDate({ checkoutFolder: '/repo', run, waitBetweenLooks, claimWaitMilliseconds: 0, },);
 ```
 */
async function bringTheFilesUpToDate({
  checkoutFolder,
  run,
  waitBetweenLooks,
  claimWaitMilliseconds,
}: {
  readonly checkoutFolder: string;
  readonly run: RunCommand;
  readonly waitBetweenLooks: () => Promise<void>;
  readonly claimWaitMilliseconds: number;
},): Promise<DriversBuiltFiles> {
  /**
   The folder this package lies in, which a checkout of another shape does not hold.
   */
  const driverFolder = join(
    checkoutFolder,
    DRIVER_PACKAGE_NAME,
  );
  /**
   The folder this package's build writes its files into.
   */
  const builtFolder = builtFolderIn({ driverFolder, },);
  /**
   The manifest that says a package is here at all.
   */
  const manifest = await textIfThere({
    path: join(
      driverFolder,
      MANIFEST_FILE_NAME,
    ),
  },);
  if (manifest.text === undefined) {
    // A checkout that holds no such package owes no built file: there is nothing to claim, build or record, and no reader is told a
    // file is out of date when the package is not there.
    return {
      lines: [],
      current: false,
      [Symbol.asyncDispose]: noClaimToGiveBack,
    };
  }
  /**
   The commit the checkout stands at, without which no build knows what it would bring the files to.
   */
  const {
    head,
    problem: headProblem,
  } = await headOf({
    run,
    mainCheckout: checkoutFolder,
  },);
  if (head === undefined) {
    return {
      lines: [lineOfACommitThatCouldNotBeRead({
        checkoutFolder,
        reason: headProblem ?? 'git named no commit and gave no reason',
      },),],
      current: false,
      [Symbol.asyncDispose]: noClaimToGiveBack,
    };
  }
  /**
   What the checkout's record of the last build says.
   */
  const record: DriversBuiltFilesRecord = await stampIn({
    mainCheckout: checkoutFolder,
    file: DRIVERS_BUILT_FILES_STAMP_FILE_NAME,
  },);
  /**
   The lines this start already owes a reader, which is the record it cannot read when it cannot.
   */
  const said: string[] = (record.unreadable === undefined)
    ? []
    : [lineOfAnUnreadableBuildRecord({
      checkoutFolder,
      reason: record.unreadable,
    },),];
  /**
   What every built file holds before this start builds anything.
   */
  const before = await printsIn({ builtFolder, },);
  if (isCurrent({
    record,
    head,
    prints: before,
  },)) {
    return {
      lines: said,
      current: true,
      head,
      [Symbol.asyncDispose]: noClaimToGiveBack,
    };
  }
  /**
   Whether anything a bundle is made from moved since that record, which a record naming this commit answers no to.
   */
  const moved = await bundleSourcesChanged({
    run,
    mainCheckout: checkoutFolder,
    recorded: record,
    to: head,
  },);
  if ((!moved) && sameAsTheRecord({
    record,
    prints: before,
  },)) {
    // A commit that touched no bundle is recorded and nothing is built, so the next start asks nothing about it.
    await keepTheStamp({
      mainCheckout: checkoutFolder,
      file: DRIVERS_BUILT_FILES_STAMP_FILE_NAME,
      stamp: {
        head,
        refreshedAt: new Date().toISOString(),
        files: filesOfTheBuild({ prints: before, },),
      },
    },);
    return {
      lines: said,
      current: true,
      head,
      [Symbol.asyncDispose]: noClaimToGiveBack,
    };
  }
  /**
   How many paths this package's own folder holds changes for, which a build would put into the files a batch runs. The question is
   asked about this package's folder and not about `package/`, which the plugin refresh's reading names: the main checkout of this
   repository usually holds another session's changes somewhere under `package/`, and a queue that waited for a clean checkout would
   start no batch at all.
   */
  const workingTree = await workingTreeChangesIn({
    run,
    mainCheckout: checkoutFolder,
    paths: [DRIVER_PACKAGE_NAME,],
  },);
  if (workingTree.problem !== undefined) {
    return {
      lines: [
        ...said,
        lineOfAWorkingTreeThatCouldNotBeRead({
          checkoutFolder,
          reason: workingTree.problem,
        },),
      ],
      current: false,
      head,
      [Symbol.asyncDispose]: noClaimToGiveBack,
    };
  }
  /**
   How many paths of this package the working tree holds changes for.
   */
  const changedPaths = workingTree.changedPaths ?? 0;
  if (changedPaths > 0) {
    return {
      lines: [
        ...said,
        lineOfADriverWorkingTreeWithChanges({
          checkoutFolder,
          changedPaths,
        },),
      ],
      current: false,
      head,
      [Symbol.asyncDispose]: noClaimToGiveBack,
    };
  }
  if (await installDiffersFromTheLock({ mainCheckout: checkoutFolder, },)) {
    return {
      lines: [
        ...said,
        lineOfAnInstallThatDoesNotMatchTheLock({ checkoutFolder, },),
      ],
      current: false,
      head,
      [Symbol.asyncDispose]: noClaimToGiveBack,
    };
  }
  return await bringTheDriverUpToDateUnderAClaim({
    checkoutFolder,
    driverFolder,
    builtFolder,
    head,
    before,
    said,
    run,
    waitBetweenLooks,
    claimWaitMilliseconds,
  },);
}

//endregion Bringing the driver's files up to date

export type {
  DriverBuildRequest,
  DriversBuiltFiles,
} from './what-a-drivers-build-answers.ts';
