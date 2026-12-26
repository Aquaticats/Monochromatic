/**
 The daily update's step that renews the measured-time lists of the push checks from GitHub's newest finished whole runs
 of `main`.

 It reads the data files through the update's effects, asks GitHub through the report's `gh`, writes only files whose
 text changed, and commits those files with their explicit paths. A failure is thrown to the check phase, which logs
 and reports it without changing the update's exit status and leaves the update's other work alone. A refused commit
 puts every written file back as it was.

 @module
 */

import { join, } from 'node:path';

import {
  FILE_NOT_THERE,
} from './daily-update-file-absence.ts';
import { renewMeasuredTimes, } from './ci-push-checks-measured-times-renewal.ts';
import type { CheckEffects, } from './daily-update-package-check-types.ts';
import type { DailyUpdateEffects, } from './daily-update-run-types.ts';

/**
 The update effects this step needs.
 */
type MeasuredTimesUpdateEffects = Pick<
  DailyUpdateEffects,
  'commit' | 'headCommit' | 'log' | 'readText' | 'repository' | 'writeText'
>;

/**
 The commit subject of the renewed measured-time files.
 */
export const RENEW_MEASURED_TIMES_COMMIT_SUBJECT = 'chore(*): daily update of the push checks\' measured times';

/**
 Renews the measured-time lists for the daily update and commits every changed one with its explicit path.

 @param effects - the outside world of the update

 @param checkEffects - the outside world of the GitHub report

 @returns the commit made, or an empty string when no number moved

 @throws Error when GitHub cannot be read, a data file is missing or malformed, or the commit is refused

 @example
 ```ts
 await renewMeasuredTimesForUpdate({ effects, checkEffects });
 ```
 */
export async function renewMeasuredTimesForUpdate({
  effects,
  checkEffects,
}: {
  readonly effects: MeasuredTimesUpdateEffects;
  readonly checkEffects: Pick<CheckEffects, 'gh'>;
},): Promise<{ readonly commit: string }> {
  /**
   Each data file's text before this step wrote anything.
   */
  const originals = new Map<string, string>();
  /**
   What the runs say and which files changed.
   */
  const renewal = await renewMeasuredTimes({
    readText: async function readDataFile(path: string,): Promise<string> {
      /**
       What the file holds.
       */
      const text = await effects.readText(join(
        effects.repository,
        path,
      ),);
      if (text === FILE_NOT_THERE) throw new Error(`measured-time data file is missing: ${path}`,);
      originals.set(
        path,
        text,
      );
      return text;
    },
    runGh: checkEffects.gh,
  },);
  for (const line of renewal.logLines) effects.log(line,);
  if (renewal.files.length === 0) return { commit: '', };
  /**
   The paths the commit holds, each explicitly named.
   */
  const paths = renewal.files.map(function pathOf(file,) {
    return file.path;
  },);
  await Promise.all(renewal.files.map(async function writeOne(file,) {
    await effects.writeText({
      absolutePath: join(
        effects.repository,
        file.path,
      ),
      text: file.newText,
    },);
  },),);
  try {
    await effects.commit({
      message: RENEW_MEASURED_TIMES_COMMIT_SUBJECT,
      paths,
    },);
  }
  catch (error) {
    // Files left written here would stand in the checkout as somebody's uncommitted change.
    await Promise.all(renewal.files.map(async function restoreOne(file,) {
      /**
       The file's text before this step wrote it.
       */
      const original = originals.get(file.path,);
      if (original === undefined) return;
      await effects.writeText({
        absolutePath: join(
          effects.repository,
          file.path,
        ),
        text: original,
      },);
    },),);
    throw new Error(
      `the measured-time files could not be committed: ${String(error,)}`,
      { cause: error, },
    );
  }
  for (const path of paths) effects.log(`measured times: committed ${path}`,);
  return { commit: await effects.headCommit(), };
}
