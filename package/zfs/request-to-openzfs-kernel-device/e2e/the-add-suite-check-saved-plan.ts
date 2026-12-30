// Reading the saved suite plans the GitHub build jobs wrote for the last check.

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  SUITE_PLAN_FILE,
  type SavedSuitePlan,
} from './the-add-suite-on-this-machine.ts';

//region Reading the saved plans

/**
 Whether one parsed JSON value is a saved suite plan.

 @param value - the parsed JSON value

 @returns whether it carries the plan fields this checker reads
 */
function isSavedSuitePlan(value: unknown,): value is SavedSuitePlan {
  if (((typeof value) !== 'object') || (value === null))
    return false;
  return ('shareCount' in value)
    && ((typeof value.shareCount) === 'number')
    && ('accountSelected' in value)
    && ((typeof value.accountSelected) === 'boolean')
    && ('suiteRepeats' in value)
    && ((typeof value.suiteRepeats) === 'number')
    && ('testNames' in value)
    && Array.isArray(value.testNames)
    && ('names' in value)
    && Array.isArray(value.names)
    && ('wholeNames' in value)
    && Array.isArray(value.wholeNames)
    && ('shares' in value)
    && Array.isArray(value.shares);
}

/**
 Parse the saved plan text this run wrote into its build folder.

 @param text - the saved plan's JSON text

 @returns the plan, with the fields the checker reads

 @throws Error when the text is not a saved plan

 @example
 ```ts
 await suitePlanOfJson('{"rust-suites":{}}');
 ```
 */
export function suitePlanOfJson(text: string,): SavedSuitePlan {
  /**
   The parsed JSON value, checked before it is trusted as a plan.
   */
  const parsed: unknown = JSON.parse(text,);
  if (!isSavedSuitePlan(parsed,))
    throw new Error('the build folder holds no saved suite plan this checker can read',);
  return parsed;
}

/**
 Read the saved plan a build job wrote, naming the library build when its plan is absent or unreadable.

 @param buildDirectory - the library build job's downloaded folder

 @returns the saved library plan

 @throws Error when the library build folder holds no readable saved plan

 @example
 ```ts
 await librarySavedPlanOf('/work/library-tests-build');
 ```
 */
export async function librarySavedPlanOf(buildDirectory: string,): Promise<SavedSuitePlan> {
  try {
    return suitePlanOfJson(
      await readFile(
        join(
          buildDirectory,
          SUITE_PLAN_FILE,
        ),
        'utf8',
      ),
    );
  }
  catch (caught: unknown) {
    throw new Error(
      `the library tests build in '${buildDirectory}' holds no readable ${SUITE_PLAN_FILE}: ${String(caught,)}`,
      { cause: caught, },
    );
  }
}

//endregion Reading the saved plans
