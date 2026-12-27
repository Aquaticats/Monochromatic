/**
 Bringing the built files Pi loads up to date before a start, so a change that merged into `main` is what the next Pi run loads.

 Pi loads each plugin from a file a build writes, and nothing rebuilds that file when a merge changes the sources it was made from
 (`./built-files-of-the-pi-plugins.ts`; `../README.md`, "The built files Pi loads"). So this reads the commit the main checkout stands
 at, and when it is not the commit the last refresh recorded, it builds every plugin package whose inputs a commit changed or whose
 built file differs from the record.

 Four things make that safe to do at a start:

 - Thirteen of the eighteen plugin packages reach their emitted file by a rename
   (`package/config/rolldown/src/atomic-output-dir.ts`), so a Pi that starts while a build runs loads one whole file, the previous
   build's or this one's, and never half of either. The five that build per entry write into the output folder instead, so a Pi that
   imports one of those five during a build can read a short file and drop the plugin; `../README.md`, "The unit that rebuilds them
   when main moves", names them.
 - One refresh at a time is claimed through a file under the checkout's `.cache`
   (`./the-record-and-the-claim-of-a-pi-plugins-refresh.ts`), so twenty starts that meet after one merge build once. The claim is an
   ordering, not a safety property: two refreshes of the same sources write the same bytes, so a claim taken over from a holder that
   died costs the work twice and never a wrong file.
 - A build that fails changes nothing: the file that was there stays, the start goes ahead, and one line says which plugin and the
   command that mends it by hand. A start is never refused by this work: a checkout with no folder of packages owes no built file, and
   every failure this work did not expect ends in one line naming it.
 - Every state this work cannot bring a file up to date in ends in one line naming the plugin, why, and what the run will load: a commit
   no reader could read, a working tree that holds changes no commit covers, an install that was not made from the checkout's lock file,
   a manifest no reader could read, a build that failed, and a refresh another start was still doing at the bound
   (`README.md`, "Every state the refresh cannot mend ends in one line").

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import type { RunCommand, } from './run-command.ts';
import {
  lineOfAClaimThatCouldNotBeMade,
  lineOfACommitThatCouldNotBeRead,
  lineOfARefreshThatStopped,
} from './built-files-of-the-pi-plugins.ts';
import { decideWhatTheRefreshBuilds, } from './deciding-what-a-refresh-builds.ts';
import { headOf, } from './reading-the-main-checkout-before-a-refresh.ts';
import { headOfCheckoutFromItsGitFiles, } from './head-of-a-checkout-from-its-git-files.ts';
import { pluginPackagesOfACheckout, } from './reading-the-plugin-packages-of-a-checkout.ts';
import {
  CLAIM_WAIT_SECONDS,
  claimTheRefresh,
  removeAClaimNobodyHolds,
  stampIn,
} from './the-record-and-the-claim-of-a-pi-plugins-refresh.ts';
import { builtFilesMatchStamps, } from './the-record-of-the-last-refresh-of-the-pi-plugins.ts';
import {
  refreshWithTheClaimHeld,
  waitForAnotherStartsRefresh,
} from './building-every-pi-plugin-that-owes-a-build.ts';

//region What the refresh answers

/**
 What one refresh did, in the words a start prints and the lists a test reads.
 */
export type PiPluginsRefresh = {
  /**
   The lines to print, in the order a reader needs them: the records and manifests that cannot be read, the files rebuilt, the
   rebuilds that failed, the working tree or install this start would not build, and the claim this start stopped waiting for.
   */
  readonly lines: readonly string[];

  /**
   The plugins whose built file this refresh changed, in the order their folders were read.
   */
  readonly rebuilt: readonly string[];

  /**
   The plugins whose build failed, in the order their folders were read.
   */
  readonly failed: readonly string[];

  /**
   Whether every built file this checkout owes is the one its commit would produce, as far as this refresh could tell: false when a
   build failed, when a working tree or install would have put another state into the files, or when the refresh stopped on something
   it did not expect. A caller that stops on a file older than `main` reads this, and a start never does, because a start goes ahead
   whatever this says.
   */
  readonly current: boolean;

  /**
   The commit the main checkout stood at, or no commit when git did not answer one, which is what a person running this by hand needs
   to be told.
   */
  readonly head?: string;
};

//endregion What the refresh answers

//region Bringing them up to date

/**
 Brings the built files of this repository's plugins up to the commit the main checkout stands at, and says what it did.

 A start calls this before it asks Pi whether it loads what its settings name, so the question is asked of the files this start would
 load. Nothing here refuses a start: a checkout whose commit cannot be read, a checkout with no folder of plugin packages, a build that
 fails, a refresh another start holds and every failure this work did not expect all end in a line or in silence, and the run goes on.

 @param mainCheckout - the checkout whose built files Pi loads

 @param run - how a command is run

 @param waitBetweenLooks - how the wait between two looks at another start's refresh is made, which a test shortens

 @param claimWaitMilliseconds - how long a start waits for another start's refresh, which a test shortens

 @returns the lines to print, the plugins whose file changed or could not be rebuilt, and whether every file is the one this commit
 would produce

 @example
 ```ts
 const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({ mainCheckout: '/repo', run, },);
 ```
 */
export async function bringTheBuiltFilesOfThePiPluginsUpToDate({
  mainCheckout,
  run,
  waitBetweenLooks,
  claimWaitMilliseconds = CLAIM_WAIT_SECONDS * MILLISECONDS_PER_SECOND,
}: {
  readonly mainCheckout: string;
  readonly run: RunCommand;
  readonly waitBetweenLooks?: () => Promise<void>;
  readonly claimWaitMilliseconds?: number;
},): Promise<PiPluginsRefresh> {
  try {
    return await refreshTheBuiltFiles({
      mainCheckout,
      run,
      claimWaitMilliseconds,
      ...(waitBetweenLooks === undefined ? {} : { waitBetweenLooks, }),
    },);
  }
  catch (error) {
    // A start must never be refused by this work, so a folder, a record, a claim or a build that answers with something this module
    // did not expect ends in one line naming it, and in a refresh no caller may read as current.
    return {
      lines: [lineOfARefreshThatStopped({
        mainCheckout,
        reason: caughtValueText(error,),
      },),],
      rebuilt: [],
      failed: [],
      current: false,
    };
  }
}

/**
 Says whether the checkout's record already proves every built file current for a commit.

 @param mainCheckout - the checkout whose record and built files are asked about

 @param head - the commit the checkout stands at

 @returns whether the record names that commit and every built file still has the metadata stamp the record wrote

 @example
 ```ts
 const current = await recordProvesBuiltFilesCurrent({ mainCheckout: '/repo', head: 'deadbeef', });
 ```
 */
async function recordProvesBuiltFilesCurrent({
  mainCheckout,
  head,
}: {
  readonly mainCheckout: string;
  readonly head: string;
},): Promise<boolean> {
  /**
   What the checkout's record says.
   */
  const record = await stampIn({ mainCheckout, },);
  /**
   The record's stamp.
   */
  const { stamp } = record;
  if (stamp === undefined) {
    return false;
  }
  /**
   The record's commit, built-file stamps, and built-file fingerprints.
   */
  const {
    head: recordedHead,
    stamps,
    files,
  } = stamp;
  if (recordedHead !== head) {
    return false;
  }
  /**
   The plugins the record's fingerprints name.
   */
  const names = Object.keys(files,);
  return await builtFilesMatchStamps({
    mainCheckout,
    ...(stamps === undefined ? {} : { stamps, }),
    names,
  },);
}

/**
 One refresh as it runs when nothing goes wrong: the reading, the recording, the claiming and the building, in the order a start needs
 them.

 @param mainCheckout - the checkout whose built files Pi loads

 @param run - how a command is run

 @param waitBetweenLooks - how the wait between two looks at another start's refresh is made, when a test shortens it

 @param claimWaitMilliseconds - how long a start waits for another start's refresh

 @returns what the refresh did

 @throws whatever a folder, a record, a claim or a build throws, which `bringTheBuiltFilesOfThePiPluginsUpToDate` answers as one line

 @example
 ```ts
 const refresh = await refreshTheBuiltFiles({ mainCheckout: '/repo', run, claimWaitMilliseconds: 0, },);
 ```
 */
async function refreshTheBuiltFiles({
  mainCheckout,
  run,
  waitBetweenLooks,
  claimWaitMilliseconds,
}: {
  readonly mainCheckout: string;
  readonly run: RunCommand;
  readonly waitBetweenLooks?: () => Promise<void>;
  readonly claimWaitMilliseconds: number;
},): Promise<PiPluginsRefresh> {
  /**
   The checkout's commit read from its Git files, which costs no Git process.
   */
  const cheapHead = await headOfCheckoutFromItsGitFiles({ mainCheckout, },);
  if ((cheapHead.head !== undefined)
    && (await recordProvesBuiltFilesCurrent({
      mainCheckout,
      head: cheapHead.head,
    },))) {
    return {
      lines: [],
      rebuilt: [],
      failed: [],
      current: true,
      head: cheapHead.head,
    };
  }
  /**
   The commit the checkout stands at, without which no refresh knows what it would bring the files to.
   */
  const {
    head,
    problem: headProblem,
  } = await headOf({
    run,
    mainCheckout,
  },);
  if ((head !== undefined)
    && (await recordProvesBuiltFilesCurrent({
      mainCheckout,
      head,
    },))) {
    return {
      lines: [],
      rebuilt: [],
      failed: [],
      current: true,
      head,
    };
  }
  /**
   Every plugin that owes a build, the lines naming the manifests no reader could read, and whether the folder of packages was there at
   all.
   */
  const {
    plugins,
    lines: unreadable,
    folderIsThere,
    workspacePackages,
  } = await pluginPackagesOfACheckout({ mainCheckout, },);
  if (!folderIsThere) {
    // A checkout of another shape owes no built file, so there is nothing to claim, build or record, and a start says nothing: a line
    // per start about plugins a checkout never had is one a reader learns to skip. The commit is still read, so the command a person
    // runs by hand can say that nothing was owed at it.
    return {
      lines: [],
      rebuilt: [],
      failed: [],
      current: true,
      ...(head === undefined ? {} : { head }),
    };
  }
  if (head === undefined) {
    // A commit no reader could read leaves nothing to compare, so a start says so rather than loading whatever is there in silence:
    // the state used to end in an empty answer, and the test asserted the silence.
    return {
      lines: [
        ...unreadable,
        lineOfACommitThatCouldNotBeRead({
          mainCheckout,
          reason: headProblem ?? 'git named no commit and gave no reason',
        },),
      ],
      rebuilt: [],
      failed: [],
      current: false,
    };
  }
  /**
   What this start must build, the lines it already owes a reader, and whether every file is the one this commit would produce.
   */
  const decision = await decideWhatTheRefreshBuilds({
    mainCheckout,
    run,
    plugins,
    unreadable,
    head,
    workspacePackages,
  },);
  if (decision.build
    .length
    === 0) {
    return {
      lines: decision.lines,
      rebuilt: [],
      failed: [],
      current: decision.current,
      head,
    };
  }
  /**
   Whether this start is the one that refreshes, and the claim to give back when it is.
   */
  const claimed = await claimTheRefresh({ mainCheckout, },);
  if (claimed.claim === undefined) {
    if (claimed.problem !== undefined) {
      return {
        lines: [
          ...decision.lines,
          lineOfAClaimThatCouldNotBeMade({
            mainCheckout,
            reason: claimed.problem,
          },),
        ],
        rebuilt: [],
        failed: [],
        current: false,
        head,
      };
    }
    await removeAClaimNobodyHolds({ mainCheckout, },);
    return await waitForAnotherStartsRefresh({
      mainCheckout,
      head,
      ...(waitBetweenLooks === undefined ? {} : { waitBetweenLooks, }),
      claimWaitMilliseconds,
      lines: decision.lines,
    },);
  }
  /**
   The claim this start refreshes under, which disposes when this function ends.
   */
  await using claim = claimed.claim;
  return await refreshWithTheClaimHeld({
    mainCheckout,
    run,
    head,
    plugins,
    build: decision.build,
    unreadable: decision.lines,
  },);
}

//endregion Bringing them up to date
