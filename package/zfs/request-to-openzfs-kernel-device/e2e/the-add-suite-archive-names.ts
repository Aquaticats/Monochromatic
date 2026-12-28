// Reading the rented archive's test list and narrowing it for one suite run.

//region Archive and names

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import type {
  ArchiveOutcome,
} from './one-add-suite-guest-share.ts';
import {
  addSuiteTestNamesFromListJson,
} from './reading-the-add-suite-test-names-from-a-list.ts';
import {
  narrowAddSuiteTests,
} from './the-add-suite-narrowing.ts';

/**
 Build the archive outcome and the test names a suite run selects.

 @param archivePromise - the shared archive build

 @param buildDirectory - folder the archive list JSON was written into

 @param fallbackNames - names to report when the archive build failed

 @param suiteOnly - the word `--suite-only` named, absent for every test

 @returns the archive outcome, the selected names and every listed name

 @example
 ```ts
 await archiveAndNamesOf({ archivePromise, buildDirectory, fallbackNames });
 ```
 */
export async function archiveAndNamesOf({
  archivePromise,
  buildDirectory,
  fallbackNames,
  suiteOnly,
}: {
  readonly archivePromise: Promise<ArchiveOutcome>;
  readonly buildDirectory: string;
  readonly fallbackNames: readonly string[];
  readonly suiteOnly?: string;
},): Promise<{
  readonly outcome: ArchiveOutcome;
  readonly names: readonly string[];
  readonly wholeNames: readonly string[];
}> {
  /**
   What the archive build answered.
   */
  const outcome = await archivePromise;
  if (!outcome.ok)
    return {
      outcome,
      names: narrowAddSuiteTests({
        allNames: fallbackNames,
        ...((suiteOnly === undefined) ? {} : { only: suiteOnly, }),
      },),
      wholeNames: fallbackNames,
    };
  /**
   The rented machine's own test list.
   */
  const listJson = await readFile(
    join(
      buildDirectory,
      'add-tests-list.json',
    ),
    'utf8',
  );
  /**
   Every test name the archive listed.
   */
  const allNames: readonly string[] = addSuiteTestNamesFromListJson(listJson,);
  return {
    outcome,
    names: narrowAddSuiteTests({
      allNames,
      ...((suiteOnly === undefined) ? {} : { only: suiteOnly, }),
    },),
    wholeNames: allNames,
  };
}

/**
 Read just the test names out of the archive and names pair.

 @param archiveAndNames - the shared archive outcome and names

 @returns every listed test name

 @example
 ```ts
 await namesOf(archiveAndNames);
 ```
 */
export async function namesOf(archiveAndNames: Promise<{
  readonly outcome: ArchiveOutcome;
  readonly names: readonly string[];
  readonly wholeNames: readonly string[];
}>): Promise<readonly string[]> {
  /**
   The awaited archive outcome and names.
   */
  const answer = await archiveAndNames;
  return answer.names;
}

//endregion Archive and names
