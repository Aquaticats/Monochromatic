/**
 What Pi is handed for one run, decided before any Pi of it is started: the environment it inherits with every credential-named
 variable and every variable naming the owner's desktop display taken out, the folder its temporary files live in, the secret
 values every file of the run is written through and the words that load the extension masking them, and the session it resumes.

 A store that is there and cannot be read, and a session whose values cannot be taken out before Pi reads it, both stop the run here:
 a start that cannot mask is worse than no start.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { noteTheSessionThatCannotBeMasked, } from './a-start-that-ended-before-pi.ts';
import type {
  DriverOptions,
  RecordOfPiRun,
} from './driver-types.ts';
import {
  type EnvironmentOfARun,
  environmentOfARun,
} from './environment-of-a-run.ts';
import { maskASessionIntoACopy, } from './session-file-at-rest.ts';
import { SecretEnvironmentUnreadableError, } from './secret-environment-unreadable-error.ts';
import {
  createSecretValueMasking,
  type SecretValue,
  type TextMasking,
} from './secret-value-masking.ts';
import { readSecretValuesOfThisMachine, } from './secret-values-of-this-machine.ts';
import { secretValuesOrNoRun, } from './secret-values-or-no-run.ts';
import { maskingExtensionArguments, } from './secret-values-handed-to-pi.ts';
import { noteSocketProblemOfTheTemporaryFolder, } from './temporary-folder-of-a-run.ts';
import { droppedTextOf, } from './the-tail-of-a-session-a-run-resumes.ts';
import type { TemporaryFolderOfARun, } from './what-a-run-settles-before-it-starts-pi.ts';

/**
 What Pi is handed for one run.

 The masking is the one the run's own files are written through, which the caller's holder carries: this step is what arms it, and
 every line the run writes after it goes through the values.
 */
export type WhatPiIsHanded = {
  /**
   The environment Pi inherits, with every credential-named variable and every variable naming the owner's desktop display
   removed, and the words that load the extension refusing a change of the main checkout.
   */
  readonly started: EnvironmentOfARun;

  /**
   The values as a list, which is what the start and the check that the masking is in place both count.
   */
  readonly values: readonly SecretValue[];

  /**
   The words that load the extension masking them, which sit beside the driver's own entry.
   */
  readonly maskingArguments: readonly string[];

  /**
   The session Pi resumes: the run's masked copy of the session it was told to resume, absent when the run resumes none.
   */
  readonly sessionForPi?: string;

  /**
   The copy this run made of the session it was given, which is the only file of that session this run may rewrite later.
   */
  readonly copyOfResumedSession: { readonly path: string } | { readonly absent: true };

  /**
   The folder the resumed session worked in before this run, absent when that was this run's own folder or the run resumes none.
   */
  readonly sessionWorkedIn?: string;
};

/**
 Masks the session this run was told to resume into a copy, before Pi starts, so that no request Pi builds from it, its compaction
 among them, can carry a value an earlier run left in it. Pi's own hooks cover what this run writes, and never what was already there.

 A session that holds a value this code cannot take out stops the run here, after the feed says so: a start that cannot mask is worse
 than no start.

 @param sessionFile - the session the caller named

 @param runFolder - the run's own folder, which the copy is written into and whose line says what could not be masked

 @param workingFolder - the folder this run works in, which the copy names as the session's own

 @param mask - the masking every file of the run is written through

 @param record - the run's feed, which says which session was copied

 @returns the copy's path with the folder the session worked in before when that was another one, or that there is no such session and
 Pi creates the file it was named

 @throws SecretEnvironmentUnreadableError when the session holds a value this code cannot take out before Pi reads it
 */
async function maskTheSessionThisRunWasGiven(
  {
    sessionFile,
    runFolder,
    workingFolder,
    mask,
    record,
  }: {
    readonly sessionFile: string;
    readonly runFolder: string;
    readonly workingFolder: string;
    readonly mask: TextMasking;
    readonly record: RecordOfPiRun;
  },
): Promise<{
  readonly path: string;
  readonly movedFrom?: string
} | { readonly absent: true }> {
  /**
   What masking the resumed session into a copy found.
   */
  const resumed = await maskASessionIntoACopy({
    sessionFile,
    copyFile: join(
      runFolder,
      'resumed-session.jsonl',
    ),
    mask,
    workingFolder,
  },);
  if ('problem' in resumed) {
    await noteTheSessionThatCannotBeMasked({
      runFolder,
      session: sessionFile,
      problem: resumed.problem,
    },);
    // A value an earlier session holds, which this code cannot take out before Pi reads it: the run does not start.
    throw new SecretEnvironmentUnreadableError({
      source: `the session ${sessionFile}`,
      cause: resumed.problem,
    },);
  }
  /**
   What the cut left behind, when the file ended mid-turn.
   */
  const dropped = ('path' in resumed) ? resumed.dropped : undefined;
  record.note({
    kind: 'session_resumed',
    copy: ('path' in resumed) ? resumed.path : null,
    masked: ('path' in resumed) ? 'into-a-copy' : 'no-session-file',
    // The run's own log says what the continuation leaves behind, so a reader of a run that started without the turn the killed
    // run never finished can see that it did, and which shape the file ended with.
    ...((dropped === undefined) ? {} : { dropped: droppedTextOf({ dropped, },) }),
    // The folder the session worked in before says why the paths of its history are not this run's.
    ...((('path' in resumed) && (resumed.movedFrom !== undefined)) ? { movedFrom: resumed.movedFrom, } : {}),
  },);
  return ('path' in resumed) ? resumed : { absent: true, };
}

/**
 Decides what Pi is handed for one run, and arms the masking every file of the run is written through.

 The masking is armed on the caller's holder, because the run's feed is written through it before this step and every write after it
 goes through the values: a store read here is what replaces the pass-through the feed was started with.

 @param options - options of this run

 @param environment - the driver's own environment, which the run's own is built from and whose store of secret values is read

 @param record - the run's feed and counts, which say what was taken away, what the store held, and which session was copied

 @param temporary - the folder this run's Pi writes its temporary files in, whose socket problem the feed says before anything else

 @param writeMasking - the holder the run's masking is armed on

 @returns what Pi is started with, the values and the words that mask them, and the session it resumes with the copy this run made

 @throws SecretEnvironmentUnreadableError when the store of secret values is there and cannot be read, or when a session this run
 resumes holds a value this code cannot take out before Pi reads it

 @example
 ```ts
 const handed = await whatPiIsHandedForARun({ options, environment: process.env, record, temporary, writeMasking },);
 ```
 */
export async function whatPiIsHandedForARun(
  {
    options,
    environment,
    record,
    temporary,
    writeMasking,
  }: {
    readonly options: DriverOptions;
    readonly environment: Readonly<NodeJS.ProcessEnv>;
    readonly record: RecordOfPiRun;
    readonly temporary: TemporaryFolderOfARun;
    readonly writeMasking: { masking: TextMasking };
  },
): Promise<WhatPiIsHanded> {
  // A path this run's programs are handed that a socket cannot be bound under still starts the run, because everything but a
  // program keeping a socket under its temporary folder works there: the feed says so, so a browser that fails is read against a
  // reason already on it rather than hunted for.
  noteSocketProblemOfTheTemporaryFolder({
    note: record.note,
    temporary,
  },);
  /**
   What Pi is started with, and the words that load the extension refusing a change of the main checkout: the run's own
   environment with every credential-named variable and every variable naming the owner's desktop display removed, its temporary
   folder, and the folders its guard holds. The feed says
   what was taken away and which folders the guard holds, so a reader of a run that left an edit where it should not have can see
   whether the guard was armed at all.
   */
  const started = await environmentOfARun({
    environment,
    temporaryFolder: temporary.shortFolder,
    workingFolder: options.workingFolder,
    runFolder: options.runFolder,
    folder: import.meta.dirname,
    note: record.note,
  },);
  /**
   What this machine holds for its secret environment, read once here so every value of it can be masked before it reaches a
   model. Pi's extension gets them over the descriptor this driver opens for it, and nothing of them is written, logged or
   summarised.

   A store that is there and cannot be read stops the run here, before Pi is started: a run whose values this code does not know
   is a run that would show them to a model, and a start that cannot mask is worse than no start.
   */
  const {
    values: secretValues,
  } = await secretValuesOrNoRun({
    record,
    runFolder: options.runFolder,
    read: function readThem() {
      return readSecretValuesOfThisMachine({
        environment,
        home: environment.HOME ?? homedir(),
        checkoutFolder: options.workingFolder,
      },);
    },
  },);
  /**
   Every file this run writes from here on goes through the values: the feed, the summary, Pi's standard error, and the session at
   rest.
   */
  writeMasking.masking = createSecretValueMasking({ values: secretValues.values, },);
  record.note({
    kind: 'secret_values',
    sources: secretValues.sources,
    unread: secretValues.unread,
  },);
  /**
   The values as a list, which is what the start and the check that the masking is in place both count.
   */
  const values: readonly SecretValue[] = secretValues.values;
  /**
   The words that load the extension masking them, which sit beside the driver's own entry.
   */
  const maskingArguments = await maskingExtensionArguments({ folder: import.meta.dirname, },);

  /**
   The copy this run made of the session it was given, which is the only file of that session this run may rewrite later; absent when
   there is no such session, or when the run resumes none.
   */
  const resumedSession = (options.session === undefined)
    ? { absent: true as const, }
    : await maskTheSessionThisRunWasGiven({
      sessionFile: options.session,
      runFolder: options.runFolder,
      workingFolder: options.workingFolder,
      mask: writeMasking.masking,
      record,
    },);
  /**
   The session Pi resumes: the run's masked copy of the session it was told to resume, and nothing else.
   */
  const sessionForPi = ('path' in resumedSession) ? resumedSession.path : options.session;
  /**
   The copy this run made of the session it was given, which is the only file of that session this run may rewrite later.
   */
  const copyOfResumedSession: { readonly path: string } | { readonly absent: true } = ('path' in resumedSession)
    ? { path: resumedSession.path, }
    : { absent: true, };
  return {
    started,
    values,
    maskingArguments,
    ...(sessionForPi === undefined ? {} : { sessionForPi, }),
    copyOfResumedSession,
    ...((('path' in resumedSession) && (resumedSession.movedFrom !== undefined))
      ? { sessionWorkedIn: resumedSession.movedFrom, }
      : {}),
  };
}
