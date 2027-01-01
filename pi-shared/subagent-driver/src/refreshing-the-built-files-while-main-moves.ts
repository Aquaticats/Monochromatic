/**
 Rebuilding the built files Pi loads for the commit `main` of a checkout stands at, and going again while `main` keeps moving: the work
 `pi-plugins-refresh.service` does at each move.

 systemd starts no second run of a service for a change of the watched path that lands while it runs. Measured on 2026-11-30 inside a
 container with a user manager of its own: a commit landed two seconds into a six second run of a stand-in, and the manager started
 nothing more for it (`../README.md`, "The unit that rebuilds them when main moves"). A pass that read `main` only at its start would
 leave that commit's sources unbuilt until the branch moved again, so this reads the commit again after each pass, takes another pass
 while it differs, and names the bound of its own when that bound is what stopped it.

 @module
 */

import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import type { PiPluginsRefresh, } from './bringing-the-built-files-of-the-pi-plugins-up-to-date.ts';
import type { CommitOfTheCheckout, } from './reading-the-main-checkout-before-a-refresh.ts';

//region The bounds of one run of the service

/**
 How many passes one run of the service may take, so a branch that keeps moving under it cannot keep it running.

 Five is what a move that lands during a pass costs (one) plus four more: the rebuild of every plugin of this repository measured 8.1 s
 on 2026-11-30, so five passes are about 41 s of the work this repository does, where a branch that moves five times inside one pass is
 a branch no rebuild of this length keeps up with.
 */
export const PASSES_PER_RUN = 5;

/**
 How long one run of the service may take before it stops starting passes, which is under the service's own `TimeoutStartSec` by a
 minute so the program names the bound in the journal rather than being killed at it.

 A pass cannot outlast the plugin build bound by much: the builds of a pass run at once and each is stopped at 120 s
 (`BUILD_SECONDS` in `./building-every-pi-plugin-that-owes-a-build.ts`), so two such passes and the reading between them fit here, and
 the measured 8.1 s pass fits many times over.
 */
export const RUN_SECONDS = 300;

//endregion

//region What a run answers

/**
 Where the program's lines go, which is the journal of the service and the terminal of a person.
 */
export type Say = (line: string) => void;

/**
 One pass: bringing every built file up to the commit the checkout stands at, as a start does.
 */
export type RefreshOnePass = (input: { readonly mainCheckout: string },) => Promise<PiPluginsRefresh>;

/**
 Reading the commit the checkout stands at, which is how a move that landed during a pass is seen.
 */
export type ReadTheCommit = (input: { readonly mainCheckout: string },) => Promise<CommitOfTheCheckout>;

/**
 Why a run of the service stopped taking passes.
 */
export type RebuildEnding =
  | 'main-stood-still'
    | 'the-commit-could-not-be-read'
    | 'the-passes-ran-out'
    | 'the-deadline-passed';

/**
 What one run of the service did.
 */
export type RebuildWhileMainMoves = {
  /**
   How many passes it took, which is one more than the number of moves it saw land during a pass.
   */
  readonly passes: number;

  /**
   The commit each pass was asked for, in the order the passes were taken.
   */
  readonly heads: readonly string[];

  /**
   Whether the last pass left every built file the ones its commit would produce, which is false whenever a move was left unbuilt.
   */
  readonly current: boolean;

  /**
   Why it stopped taking passes.
   */
  readonly endedBecause: RebuildEnding;
};

//endregion

//region The run

/**
 Rebuilds the built files, again while `main` moves, and says each pass's own lines as it goes.

 @param mainCheckout - the checkout whose built files Pi loads

 @param refresh - one pass, which a test answers with its own record of what a pass does

 @param readTheCommit - the commit the checkout stands at, which a test answers with its own

 @param say - where the lines of each pass, and of a move seen mid-pass, go

 @param passes - how many passes the run may take

 @param deadlineMilliseconds - how long the run may take before it stops starting passes

 @param now - the clock, which a test moves

 @returns how many passes ran, the commit each was asked for, whether the last one left the files current, and why it stopped

 @example
 ```ts
 const run = await rebuildWhileMainMoves({ mainCheckout: '/repo', refresh, readTheCommit, say: console.warn, },);
 ```
 */
export async function rebuildWhileMainMoves({
  mainCheckout,
  refresh,
  readTheCommit,
  say,
  passes = PASSES_PER_RUN,
  deadlineMilliseconds = RUN_SECONDS * MILLISECONDS_PER_SECOND,
  now = Date.now,
}: {
  readonly mainCheckout: string;
  readonly refresh: RefreshOnePass;
  readonly readTheCommit: ReadTheCommit;
  readonly say: Say;
  readonly passes?: number;
  readonly deadlineMilliseconds?: number;
  readonly now?: () => number;
},): Promise<RebuildWhileMainMoves> {
  /**
   When the run began, which every bound below is counted from.
   */
  const began = now();
  /**
   The commits behind it, one per pass taken.
   */
  const heads: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- a pass has to finish before the commit is read again, and the next pass is taken only
     for a move seen after it, so two passes at once would aim at the same commit twice. See doc/lint/sequential-awaits.md. */
  for (let pass = 1; pass <= passes; pass += 1) {
    // A pass after the first is taken only for a move this run has already seen, so the deadline is asked before it starts, and a
    // move that is left unbuilt is named rather than dropped.
    if ((pass > 1) && ((now() - began) >= deadlineMilliseconds)) {
      say(lineOfARunThatStoppedOnItsDeadline({
        mainCheckout,
        passesTaken: heads.length,
        seconds: Math.round(deadlineMilliseconds / MILLISECONDS_PER_SECOND,),
        builtFor: heads.at(-1,) ?? 'no commit',
        standingAt: (await readTheCommit({ mainCheckout, },)).head ?? 'a commit no reader could name',
      },),);
      return {
        passes: heads.length,
        heads,
        current: false,
        endedBecause: 'the-deadline-passed',
      };
    }
    /**
     What this pass did.
     */
    const done: PiPluginsRefresh = await refresh({ mainCheckout, },);
    for (const line of done.lines) {
      say(line,);
    }
    if (done.head === undefined) {
      // The pass said why it could not read the commit, in a line of its own, and no pass can be aimed at a commit nobody read.
      return {
        passes: heads.length + 1,
        heads,
        current: false,
        endedBecause: 'the-commit-could-not-be-read',
      };
    }
    heads.push(done.head,);
    /**
     The commit the checkout stands at now, which differs from the one this pass was aimed at when a move landed during it.
     */
    const { head: after, } = await readTheCommit({ mainCheckout, },);
    if (after === undefined) {
      return {
        passes: heads.length,
        heads,
        current: false,
        endedBecause: 'the-commit-could-not-be-read',
      };
    }
    if (after === done.head) {
      return {
        passes: heads.length,
        heads,
        current: done.current,
        endedBecause: 'main-stood-still',
      };
    }
    say(lineOfAMoveThatLandedDuringAPass({
      mainCheckout,
      builtFor: done.head,
      standingAt: after,
    },),);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  say(lineOfARunThatStoppedOnItsPasses({
    mainCheckout,
    passes: heads.length,
    builtFor: heads.at(-1,) ?? 'no commit',
  },),);
  return {
    passes: heads.length,
    heads,
    current: false,
    endedBecause: 'the-passes-ran-out',
  };
}

//endregion

//region The lines a person reads in the journal

/**
 The line naming a move of `main` that landed while a pass ran, which is what makes the run take another pass.

 @param mainCheckout - the checkout whose built files were being brought up to date

 @param builtFor - the commit the pass that just ended was asked for

 @param standingAt - the commit the branch stands at now

 @returns the line

 @example
 ```ts
 const line = lineOfAMoveThatLandedDuringAPass({ mainCheckout: '/repo', builtFor: 'aaa', standingAt: 'bbb', },);
 ```
 */
export function lineOfAMoveThatLandedDuringAPass({
  mainCheckout,
  builtFor,
  standingAt,
}: {
  readonly mainCheckout: string;
  readonly builtFor: string;
  readonly standingAt: string;
},): string {
  return `pi plugins: main of ${mainCheckout} moved from ${builtFor} to ${standingAt} while the rebuild ran, so the rebuild runs again`
    + ` for ${standingAt}`;
}

/**
 The line naming a run that stopped taking passes because the branch kept moving under it.

 @param mainCheckout - the checkout whose built files were being brought up to date

 @param passes - how many passes ran

 @param builtFor - the commit the last pass was asked for

 @returns the line, which names what a person can do now

 @example
 ```ts
 const line = lineOfARunThatStoppedOnItsPasses({ mainCheckout: '/repo', passes: 5, builtFor: 'aaa', },);
 ```
 */
export function lineOfARunThatStoppedOnItsPasses({
  mainCheckout,
  passes,
  builtFor,
}: {
  readonly mainCheckout: string;
  readonly passes: number;
  readonly builtFor: string;
},): string {
  return `pi plugins: main of ${mainCheckout} moved during every one of the ${String(passes,)} rebuild passes this run may take,`
    + ` so the built files are current for ${builtFor} and not for the commit main stands at now:`
    + ` the next move of main rebuilds them, and pants --no-pantsd export-codegen`
    + ' //package/pi-shared/subagent-driver:refresh-pi-plugins rebuilds them now';
}

/**
 The line naming a run whose own time bound passed while a move was waiting to be rebuilt.

 @param mainCheckout - the checkout whose built files were being brought up to date

 @param passesTaken - how many passes ran inside the bound

 @param seconds - the bound, in seconds

 @param builtFor - the commit the last pass was asked for

 @param standingAt - the commit the branch stands at now

 @returns the line, which names what a person can do now

 @example
 ```ts
 const line = lineOfARunThatStoppedOnItsDeadline({ mainCheckout: '/repo', passesTaken: 2, seconds: 300, builtFor: 'aaa', standingAt: 'bbb', },);
 ```
 */
export function lineOfARunThatStoppedOnItsDeadline({
  mainCheckout,
  passesTaken,
  seconds,
  builtFor,
  standingAt,
}: {
  readonly mainCheckout: string;
  readonly passesTaken: number;
  readonly seconds: number;
  readonly builtFor: string;
  readonly standingAt: string;
},): string {
  return `pi plugins: the rebuild of ${mainCheckout} stopped after ${String(passesTaken,)} pass(es), because its bound of`
    + ` ${String(seconds,)} s passed while main stood at ${standingAt}: the built files are current for ${builtFor};`
    + ' the next move of main rebuilds them, and pants --no-pantsd export-codegen'
    + ' //package/pi-shared/subagent-driver:refresh-pi-plugins rebuilds them now';
}

//endregion

//region What a person can do about a rebuild that could not run

/**
 What a run of the service found about the checkout when a pass could not bring the built files up to date.
 */
export type WhatStoppedTheRebuild = {
  /**
   How many paths under the folders a bundle is made from hold changes no commit covers, absent when the run did not ask.
   */
  readonly changedPaths?: number;

  /**
   Whether the dependencies installed in the checkout were installed from the checkout's own lock file.
   */
  readonly installDiffers: boolean;
};

/**
 The lines naming what a person can do about a rebuild that could not run, in the words that name the state and the step, for the two
 states a rebuild cannot start from: a working tree holding changes no commit covers, and an install that does not match the lock.

 A start says the same state in the words of a start ("this start loads the files that are there"), which is right in a session and
 wrong in a journal, where there is no start to load anything: hence a line of its own here, and only for these two states, whose
 remedies are a person's to take.

 @param mainCheckout - the checkout the rebuild could not build in

 @param stopping - what the run found

 @returns the lines, none when neither state holds

 @example
 ```ts
 const lines = linesOfWhatAPersonCanDo({ mainCheckout: '/repo', stopping: { changedPaths: 2, installDiffers: false, }, },);
 ```
 */
export function linesOfWhatAPersonCanDo({
  mainCheckout,
  stopping,
}: {
  readonly mainCheckout: string;
  readonly stopping: WhatStoppedTheRebuild;
},): readonly string[] {
  /**
   The command that rebuilds the files once the state is mended, which both remedies name.
   */
  const rebuildNow = 'pants --no-pantsd export-codegen //package/pi-shared/subagent-driver:refresh-pi-plugins';
  /**
   The lines, one per state that holds.
   */
  const lines: string[] = [];
  if ((stopping.changedPaths ?? 0) > 0) {
    lines.push(
      `pi plugins: the working tree of ${mainCheckout} holds ${String(stopping.changedPaths,)} changed path(s) under package,`
        + ' pnpm-lock.yaml or pnpm-workspace.yaml that no commit covers, so the rebuild built nothing: commit or discard them,'
        + ` and the next move of main rebuilds; to rebuild now, run ${rebuildNow} in that checkout`,
    );
  }
  if (stopping.installDiffers) {
    lines.push(
      `pi plugins: the dependencies installed in ${mainCheckout} were not installed from that checkout's own pnpm-lock.yaml,`
        + ' so the rebuild built nothing: install them again with pnpm install --frozen-lockfile in that checkout,'
        + ` and the next move of main rebuilds; to rebuild now, run ${rebuildNow} in that checkout`,
    );
  }
  return lines;
}

//endregion
