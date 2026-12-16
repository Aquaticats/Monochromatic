/**
 What a run settles before it starts Pi: whether it may start at all, where its temporary files and its messages live, and when it
 must be over. Every refusal of a run is here, and each of them comes before anything of the run is made, so a folder that holds
 another attempt's record is never written into.

 @module
 */

import { mkdir, } from 'node:fs/promises';
import { join, } from 'node:path';
import {
  MILLISECONDS_PER_SECOND,
  NESTED_RUN_VARIABLE,
} from './driver-constants.ts';
import type { DriverOptions, } from './driver-types.ts';
import { refusedFreeFormWords, } from './free-form-arguments-of-pi.ts';
import {
  DRIVER_USAGE,
  DriverOptionsError,
} from './parse-driver-options.ts';
import {
  scratchRootOf,
  temporaryFolderOfTheRun,
} from './temporary-folder-of-a-run.ts';
import { refuseWhenTheFolderHoldsAnEarlierAttempt, } from './write-summary.ts';

/**
 A driver started by a Pi that a driver runs.
 */
export class NestedDriverError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'NestedDriverError';
}

/**
 The folder this run's Pi writes its temporary files in, with the short path the programs it starts are handed for it, and what a
 socket bound under that path answered when it was refused.
 */
export type TemporaryFolderOfARun = Awaited<ReturnType<typeof temporaryFolderOfTheRun>>;

/**
 What a run settled before it started Pi.

 Each of these is decided once, and every step after them reads them: the folder Pi's temporary files and its short path live in, the
 moment the run must be over, the moment it began, and where its messages arrive.
 */
export type WhatARunSettles = {
  /**
   The folder Pi writes its temporary files in, with the short path its programs are handed for it.
   */
  readonly temporary: TemporaryFolderOfARun;

  /**
   When the run must be over, counted from before Pi starts so that Pi's start-up is inside the limit.
   */
  readonly deadline: number;

  /**
   The moment this run began, before which no session file of it can have been made: a file that existed then belongs to someone
   else.
   */
  readonly runStartedAt: Date;

  /**
   Where messages for Pi arrive.
   */
  readonly inbox: string;
};

/**
 Settles what a run decides before it starts Pi, and refuses a run that may not start at all.

 The order of the refusals is the order of their cost: a free-form argument that resumes a session this package cannot mask is read
 off the command line before anything is made, the run folder is refused before the temporary folder is made inside it, and the wall
 limit is checked before any deadline is computed from it.

 @param options - options of this run

 @param environment - the driver's own environment, which names the folder every run's scratch lives in and says whether a driver
 already runs

 @returns the folder Pi writes its temporary files in with the short path its programs are handed, the moment the run must be over,
 the moment it began, and the folder its messages arrive in

 @throws DriverOptionsError when a free-form Pi argument resumes a session this package cannot mask before Pi reads it, or when the
 wall limit is not a number of seconds whose milliseconds stay finite

 @throws NestedDriverError when a Pi that a driver runs started this driver

 @throws RunFolderHoldsAnEarlierAttemptError when the folder this run was given holds what an earlier attempt left there, which is
 kept

 @throws TemporaryFolderNotMadeError when the folder this run's Pi writes its temporary files in cannot be made

 @throws ShortPathNotMadeError when no short path can be made for that folder

 @example
 ```ts
 const settled = await whatARunSettlesBeforeItStartsPi({ options, environment: process.env, },);
 ```
 */
export async function whatARunSettlesBeforeItStartsPi(
  {
    options,
    environment,
  }: {
    readonly options: DriverOptions;
    readonly environment: Readonly<NodeJS.ProcessEnv>
  },
): Promise<WhatARunSettles> {
  /**
   A free-form word that resumes a session this package cannot mask before Pi reads it stops the run here, with its reason.
   */
  const refused = refusedFreeFormWords({ words: options.piArguments, },);
  if (refused.length > 0) {
    throw new DriverOptionsError(
      `this run's free-form Pi arguments cannot start it:\n${
        refused.map(function lineOf(refusal,) {
          return `  ${refusal.word}: ${refusal.reason}`;
        },)
          .join('\n',)
      }\nUsage: ${DRIVER_USAGE}`,
    );
  }
  if (environment[NESTED_RUN_VARIABLE] !== undefined) {
    throw new NestedDriverError(
      'This driver was started by a Pi that a driver is already running, and it stops here so agents cannot start agents without end. Do this work in the current session, or finish and let the lead start another run.',
    );
  }
  // A run given a folder that holds anything stops before it makes anything: what is there is another attempt's record, whether that
  // attempt finished or was killed, and a run that worked for an hour only to answer that it may not write would have spent the work
  // for nothing.
  await refuseWhenTheFolderHoldsAnEarlierAttempt({ runFolder: options.runFolder, },);
  /**
   The folder this run's Pi writes its temporary files in, and the short path the programs it starts are handed for it, made after
   the check above: that check refuses a run folder holding any entry at all, so a folder made before it would refuse every run of
   its own. The short path is made inside the folder every run's scratch lives in, because a unix socket a program binds under that
   path has to have room for the program's own folders and name.
   */
  const temporary = await temporaryFolderOfTheRun({
    runFolder: options.runFolder,
    scratchRoot: scratchRootOf({ environment, },),
  },);
  /**
   The wall limit in milliseconds, which is what every deadline and timer is computed from.
   */
  const wallMilliseconds = options.wallSeconds * MILLISECONDS_PER_SECOND;
  if ((!Number.isFinite(wallMilliseconds,)) || (!Number.isFinite(Date.now() + wallMilliseconds,))) {
    throw new DriverOptionsError(`--wall-seconds must be a number of seconds whose milliseconds stay finite; it was "${String(options.wallSeconds,)}".\nUsage: ${DRIVER_USAGE}`,);
  }
  // The git a session would run is asked by the launcher that builds the session's environment, and only there: the owner's
  // decision on issue 1768 is "Launcher preflight only", taken over also closing a hole in the shell-command analyzer's PATH
  // prefixes (doc/handover/cli-git-rust-implementation.md, the answers of 2026-11-11T16:35-05:00). A driver started by hand
  // therefore relies on the `PATH` it was given, and nothing in this package checks it.
  /**
   When the run must be over, counted from before Pi starts so that Pi's start-up is inside the limit.
   */
  const deadline = Date.now() + wallMilliseconds;
  /**
   The moment this run began, before which no session file of it can have been made: a file that existed then belongs to someone else.
   */
  const runStartedAt = new Date(deadline - wallMilliseconds,);
  /**
   Where messages for Pi arrive.
   */
  const inbox = join(
    options.runFolder,
    'inbox',
  );
  await mkdir(
    inbox,
    { recursive: true, },
  );
  return {
    temporary,
    deadline,
    runStartedAt,
    inbox,
  };
}
