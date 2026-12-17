/**
 Reading the warning and error counts one package's Oxlint run reports.

 @module
 */

import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region Reading one package's Oxlint answer

/**
 The two counts Oxlint prints on its closing summary line.
 */
export type OxlintFindings = {
  /**
   Warnings the summary line reported.
   */
  readonly warnings: number;
  /**
   Errors the summary line reported.
   */
  readonly errors: number;
};

/**
 Reads the last `Found <warnings> warnings and <errors> errors.` line of Oxlint's output.

 @param output - standard output from a `lint:oxlint` task

 @returns the counts, or nothing when no summary line is present

 @example
 ```ts
 parseOxlintFindings({ output: 'Found 2 warnings and 1 errors.\n' }); // { present: true, value: { warnings: 2, errors: 1 } }
 ```
 */
export function parseOxlintFindings({ output, }: { readonly output: string; },): Absence<OxlintFindings> {
  /**
   The summary found last, since a task that wraps another may print more than one.
   */
  let found: Absence<OxlintFindings> = NOTHING_FOUND;
  for (const rawLine of output.split('\n',)) {
    /**
     The line without surrounding whitespace or a carriage return.
     */
    const line = rawLine.trim();
    if ((!line.startsWith('Found ',)) || (!line.endsWith('.'))) continue;
    /**
     Where the warning count ends and the error count begins.
     */
    const separatorAt = line.indexOf(' and ',);
    if (separatorAt === (-1)) continue;
    /**
     The warning count text, with its singular or plural noun.
     */
    const warningsText = line.slice(
      'Found '.length,
      separatorAt,
    );
    /**
     The error count text, with its singular or plural noun.
     */
    const errorsText = line.slice(
      separatorAt + ' and '.length,
      -'.'.length,
    );
    if ((!warningsText.endsWith(' warnings',)) && (!warningsText.endsWith(' warning',))) continue;
    if ((!errorsText.endsWith(' errors',)) && (!errorsText.endsWith(' error',))) continue;
    /**
     The parsed warning count.
     */
    const warnings = Number(warningsText.slice(
      0,
      warningsText.lastIndexOf(' ',),
    ),);
    /**
     The parsed error count.
     */
    const errors = Number(errorsText.slice(
      0,
      errorsText.lastIndexOf(' ',),
    ),);
    if ((!Number.isInteger(warnings,))
      || (!Number.isInteger(errors,))
      || (warnings < 0)
      || (errors < 0)) continue;
    found = present({
      warnings,
      errors,
    },);
  }
  return found;
}

//endregion Reading one package's Oxlint answer
