/**
 The claim one start takes to build this package's own built files, the wait for another start that holds it, the build itself, and the
 record of what the build left.

 The claim is what keeps two starts from building one checkout at once, and a start holds it until the launcher it built for has returned,
 so no rebuild of these files lands while a launcher of the same build is starting
 (`./bringing-the-drivers-built-files-up-to-date.ts`, "Three things keep a rebuild and a start of the same build apart"). A claim whose
 holder has gone is taken again in one line that says so, and a holder that is still building at the bound is one this start goes ahead
 without, on the files that are there.

 A build that ran and failed stops the start, and its claim is given back first, so the pass after this one builds rather than waiting for
 a holder that has stopped.

 @module
 */

import { mkdir, } from 'node:fs/promises';
import {
  type HeldFileClaim,
  aProcessIsThere,
  claimAHeldFile,
  holderOfThisProcess,
} from './a-claim-on-a-held-file.ts';
import type { RunCommand, } from './run-command.ts';
import { buildTheDriversFiles, } from './building-the-drivers-built-files.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import {
  type BuiltFilePrint,
  DRIVERS_BUILT_FILES_CLAIM_NAME,
  DRIVERS_BUILT_FILES_STAMP_FILE_NAME,
  changedCount,
  filesOfTheBuild,
  printsIn,
  recordsFolderIn,
} from './the-drivers-built-files.ts';
import { keepTheStamp, } from './the-record-and-the-claim-of-a-pi-plugins-refresh.ts';
import {
  lineOfAClaimTakenOver,
  lineOfAClaimThatCannotBeRead,
  lineOfADriverBuildThatFailed,
  lineOfAnotherStartBuildingTheDriver,
  lineOfTheDriversBuiltFilesRebuilt,
} from './the-lines-a-drivers-build-prints.ts';
import {
  type DriversBuiltFiles,
  noClaimToGiveBack,
} from './what-a-drivers-build-answers.ts';
import { waitForAnotherStartsBuild, } from './waiting-for-another-starts-build-of-the-driver.ts';

/**
 What this start needs to build the files: the checkout, the commit, the folders, what the files hold now, and the waits it is given.
 */
export type BuildUnderAClaimRequest = {
  /**
   The checkout this package lies in.
   */
  readonly checkoutFolder: string;

  /**
   The folder this package lies in.
   */
  readonly driverFolder: string;

  /**
   The folder this package's build writes its files into.
   */
  readonly builtFolder: string;

  /**
   The commit the built files are brought to.
   */
  readonly head: string;

  /**
   What the built files hold before this start builds anything.
   */
  readonly before: readonly BuiltFilePrint[];

  /**
   The lines this start already owes a reader.
   */
  readonly said: readonly string[];

  /**
   How a command is run.
   */
  readonly run: RunCommand;

  /**
   How the wait between two looks at another start's record is made.
   */
  readonly waitBetweenLooks: () => Promise<void>;

  /**
   How long this start waits for another start's build.
   */
  readonly claimWaitMilliseconds: number;
};

/**
 Builds this package's built files under a claim, or goes ahead on the files that are there and says why.

 @param checkoutFolder - the checkout this package lies in

 @param driverFolder - the folder this package lies in

 @param builtFolder - the folder this package's build writes its files into

 @param head - the commit the built files are brought to

 @param before - what the built files hold before this start builds anything

 @param said - the lines this start already owes a reader

 @param run - how a command is run

 @param waitBetweenLooks - how the wait between two looks at another start's record is made

 @param claimWaitMilliseconds - how long this start waits for another start's build

 @returns the lines to print, the line that stops the start, and the claim to give back

 @example
 ```ts
 const built = await bringTheDriverUpToDateUnderAClaim({ checkoutFolder: '/repo', driverFolder, builtFolder, head, before, said: [], run, waitBetweenLooks, claimWaitMilliseconds: 60_000, },);
 ```
 */
export async function bringTheDriverUpToDateUnderAClaim({
  checkoutFolder,
  driverFolder,
  builtFolder,
  head,
  before,
  said,
  run,
  waitBetweenLooks,
  claimWaitMilliseconds,
}: BuildUnderAClaimRequest,): Promise<DriversBuiltFiles> {
  /**
   This start as a claim's holder, which the claim names so a start that meets it can tell a working holder from one that ended.
   */
  const holder = await holderOfThisProcess();
  /**
   The folder the record and the claim live in, which a checkout that has never built anything does not hold.
   */
  const recordsFolder = recordsFolderIn({ checkoutFolder, },);
  await mkdir(
    recordsFolder,
    { recursive: true, },
  );
  /**
   This start's attempt to claim the right to build, which is what keeps two starts from building one checkout at once.
   */
  const attempt = await claimAHeldFile({
    folder: recordsFolder,
    file: DRIVERS_BUILT_FILES_CLAIM_NAME,
    holder,
    theProcessIsThere: aProcessIsThere,
  },);
  if (attempt.kind === 'unreadable') {
    return {
      lines: [
        ...said,
        lineOfAClaimThatCannotBeRead({
          path: attempt.path,
          reason: attempt.why,
        },),
      ],
      current: false,
      head,
      [Symbol.asyncDispose]: noClaimToGiveBack,
    };
  }
  if (attempt.kind === 'held') {
    /**
     Whether the holder left the files the commit produces before this start's bound ran out.
     */
    const built = await waitForAnotherStartsBuild({
      checkoutFolder,
      head,
      builtFolder,
      waitBetweenLooks,
      claimWaitMilliseconds,
    },);
    if (built) {
      return {
        lines: said,
        current: true,
        head,
        [Symbol.asyncDispose]: noClaimToGiveBack,
      };
    }
    return {
      lines: [
        ...said,
        lineOfAnotherStartBuildingTheDriver({
          holder: attempt.holder,
          ...(attempt.why === undefined ? {} : { why: attempt.why, }),
          seconds: claimWaitMilliseconds / MILLISECONDS_PER_SECOND,
        },),
      ],
      current: false,
      head,
      [Symbol.asyncDispose]: noClaimToGiveBack,
    };
  }
  /**
   The lines this start owes a reader, which a claim taken from a holder that has gone adds its own line to.
   */
  const lines: string[] = [...said,];
  if (attempt.tookOverFrom !== undefined) {
    /**
     The claim's file, which the line names.
     */
    const { path, } = attempt.claim;
    lines.push(lineOfAClaimTakenOver({
      path,
      holder: attempt.tookOverFrom,
    },),);
  }
  /**
   The claim this start builds under, which it holds until the caller's launcher has returned.
   */
  const claim: HeldFileClaim = attempt.claim;
  try {
    /**
     What this build of the driver answered.
     */
    const answer = await buildTheDriversFiles({
      checkoutFolder,
      driverFolder,
      run,
    },);
    /**
     Why the build failed, which is empty when it did not.
     */
    const failed = answer.reason;
    if (failed.length > 0) {
      await claim[Symbol.asyncDispose]();
      return {
        lines,
        stop: lineOfADriverBuildThatFailed({
          checkoutFolder,
          head,
          reason: failed,
        },),
        current: false,
        head,
        [Symbol.asyncDispose]: noClaimToGiveBack,
      };
    }
    /**
     What the built files hold after the build.
     */
    const after = await printsIn({ builtFolder, },);
    /**
     How many built files this build changed.
     */
    const changed = changedCount({
      before,
      after,
    },);
    await keepTheStamp({
      mainCheckout: checkoutFolder,
      file: DRIVERS_BUILT_FILES_STAMP_FILE_NAME,
      stamp: {
        head,
        refreshedAt: new Date().toISOString(),
        files: filesOfTheBuild({ prints: after, },),
      },
    },);
    return {
      lines: [
        ...lines,
        ...((changed === 0)
          ? []
          : [lineOfTheDriversBuiltFilesRebuilt({
            checkoutFolder,
            head,
            changed,
          },),]),
      ],
      current: true,
      head,
      [Symbol.asyncDispose]: claim[Symbol.asyncDispose],
    };
  }
  catch (error) {
    // The claim is given back however this build ended, so the next start builds rather than waiting for a holder that has stopped.
    await claim[Symbol.asyncDispose]();
    throw error;
  }
}
