/**
 The daily update's step that renews the push checks' measured-time lists and commits each changed one with its explicit
 path. A refusal puts every written file back, and a failure goes to the check phase without changing the exit status.

 @module
 */

import { access, } from 'node:fs/promises';
import { join, } from 'node:path';

import { FILE_NOT_THERE, } from './daily-update-file-absence.ts';
import { renewMeasuredTimes, } from './ci-push-checks-renew-measured-times.ts';
import type { CheckEffects, } from './daily-update-package-check-types.ts';
import type { DailyUpdateEffects, } from './daily-update-run-types.ts';

/**
 The commit subject of the renewed measured-time files.
 */
export const RENEW_MEASURED_TIMES_COMMIT_SUBJECT: string = 'chore(*): daily update of the push checks\' measured times';

/**
 Renews the measured-time lists and commits every changed one with its explicit path.

 @param effects - the daily update's file and commit events

 @param checkEffects - the daily update's GitHub runner

 @returns the commit made, or the empty string when no number moved

 @internal
 */
export async function renewMeasuredTimesForUpdate({
  effects,
  checkEffects,
}: {
  readonly effects: Pick<DailyUpdateEffects, 'commit' | 'headCommit' | 'log' | 'readText' | 'repository' | 'writeText'>;
  readonly checkEffects: Pick<CheckEffects, 'gh'>;
},): Promise<{ readonly commit: string; }> {
  /**
   Each list file's text before this step wrote anything.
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
    pathExists: async function listExists(path: string,): Promise<boolean> {
      try {
        await access(join(
          effects.repository,
          path,
        ),);
        return true;
      }
      catch (error) {
        void String(error,);
        return false;
      }
    },
    runGh: checkEffects.gh,
  },);
  for (const line of renewal.lines) effects.log(line,);
  if (renewal.files
    .length
    === 0) return { commit: '', };
  /**
   The explicit paths of the changed list files.
   */
  const paths = renewal.files
    .map(function pathOf(file,) { return file.path; },);
  await Promise.all(renewal.files
    .map(async function writeOne(file,) {
      await effects.writeText({
        absolutePath: join(
          effects.repository,
          file.path,
        ),
        text: file.text,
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
    await Promise.all(renewal.files
      .map(async function restoreOne(file,) {
        await effects.writeText({
          absolutePath: join(
            effects.repository,
            file.path,
          ),
          text: originals.get(file.path,) ?? '',
        },);
      },),);
    throw new Error(
      `the measured-time files could not be committed: ${String(error,)}`,
      { cause: error },
    );
  }
  for (const file of renewal.files) effects.log(`measured times: committed ${file.path}`,);
  return { commit: await effects.headCommit(), };
}
