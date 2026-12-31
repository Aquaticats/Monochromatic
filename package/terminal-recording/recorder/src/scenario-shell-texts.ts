/**
 Validating the texts a `type` step has for single shells.
 */

import { ScenarioError, } from './errors.ts';
import {
  isRecordedShellName,
  RECORDED_SHELL_NAMES,
  type RecordedShellName,
} from './recorded-shell.ts';
import { ABSENT, } from './scenario-fields.ts';
import { isUnknownRecord, } from './unknown-record.ts';

/**
 Checks the `inShell` field of a `type` step.

 @param value - raw field value

 @param where - step description used in errors

 @returns text for each named shell, or the absence sentinel

 @throws ScenarioError when a shell is unknown or a text is no text

 @example
 ```ts
 const inShell = validateShellTexts({ value: { fish: 'echo $status' }, where: 'step 2' });
 ```
 */
export function validateShellTexts({
  value,
  where,
}: {
  readonly value: unknown;
  readonly where: string;
},): Readonly<Partial<Record<RecordedShellName, string>>> | typeof ABSENT {
  if (value === undefined)
    return ABSENT;
  if (!isUnknownRecord(value,))
    throw new ScenarioError(`${where}: "inShell" must be an object with a text for each shell it names`,);
  /**
   Checked text of each named shell.
   */
  const texts: Partial<Record<RecordedShellName, string>> = {};
  for (const [shell, text,] of Object.entries(value,)) {
    if (!isRecordedShellName(shell,)) {
      throw new ScenarioError(
        `${where}: "inShell" names "${shell}", which is none of ${RECORDED_SHELL_NAMES.join(', ',)}`,
      );
    }
    if (((typeof text) !== 'string') || (text === ''))
      throw new ScenarioError(`${where}: "inShell.${shell}" must be a text that is not empty`,);
    texts[shell] = text;
  }
  return texts;
}
