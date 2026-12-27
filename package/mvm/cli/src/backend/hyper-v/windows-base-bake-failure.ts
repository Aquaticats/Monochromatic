/**
 The record one failed Windows dev-tools base bake leaves in the host's base
 folder, so the next create can say why the last bake failed and starts it
 again.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  readHostText,
  writeHostText,
} from '../hosts/host-files.ts';
import { hostPath, } from './base-image-facts.ts';
import { removeHostText, } from './base-image-bake-on-host-helpers.ts';

//region Constants

/**
 File name of the failure record kept inside the base folder.
 */
const FAILURE_FILE_NAME = 'windows-base-bake-failure.json';

/**
 Returned when no readable failure record stands for the host.
 */
export const NO_WINDOWS_BASE_BAKE_FAILURE: unique symbol = Symbol('no Windows dev-tools base bake failure is recorded',);

//endregion Constants

//region Shapes

/**
 One failed Windows dev-tools base bake, as the record holds it.
 */
export type WindowsBaseBakeFailure = {
  /**
   Moment the bake failed.
   */
  readonly failedAt: string;
  /**
   Why the bake failed.
   */
  readonly reason: string;
};

//endregion Shapes

//region Reading and writing

/**
 Path of the failure record for one host's base folder.

 @param folder - base folder on the host

 @returns path of the failure record

 @example
 ```ts
 windowsBaseBakeFailurePathOf('C:\\ProgramData\\mvm\\base');
 ```
 */
export function windowsBaseBakeFailurePathOf(folder: string,): string {
  return hostPath({
    parts: [FAILURE_FILE_NAME,],
    root: folder,
  },);
}

/**
 Whether a parsed value has the shape of a failure record.

 @param value - parsed JSON value

 @returns whether every field is present with its expected type
 */
function isWindowsBaseBakeFailure(value: unknown,): value is WindowsBaseBakeFailure {
  if (((typeof value) !== 'object') || (value === null))
    return false;
  return ('failedAt' in value)
    && ((typeof value.failedAt) === 'string')
    && ('reason' in value)
    && ((typeof value.reason) === 'string');
}

/**
 Reads the last Windows dev-tools base bake failure recorded for one host.

 @param alias - SSH alias of the host

 @param folder - base folder on the host

 @param onLine - sink for a line about an unreadable record

 @returns the failure, or {@link NO_WINDOWS_BASE_BAKE_FAILURE}

 @example
 ```ts
 const failure = await readWindowsBaseBakeFailure({ alias: 'win-host', folder: 'C:\\b', onLine });
 ```
 */
export async function readWindowsBaseBakeFailure({
  alias,
  folder,
  onLine,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly onLine: (line: string,) => void;
},): Promise<WindowsBaseBakeFailure | typeof NO_WINDOWS_BASE_BAKE_FAILURE> {
  /**
   Record text on the host, empty when none stands.
   */
  const text = await readHostText({
    alias,
    os: 'windows',
    path: windowsBaseBakeFailurePathOf(folder,),
  },);
  if (text.trim() === '')
    return NO_WINDOWS_BASE_BAKE_FAILURE;
  try {
    /**
     Parsed record value.
     */
    const parsed: unknown = JSON.parse(text,);
    if (isWindowsBaseBakeFailure(parsed,))
      return parsed;
    onLine(`ignoring the Windows dev-tools base bake failure record on host ${alias}: it holds no readable reason`,);
    return NO_WINDOWS_BASE_BAKE_FAILURE;
  }
  catch (error: unknown) {
    onLine(`ignoring the Windows dev-tools base bake failure record on host ${alias}: ${caughtValueText(error,)}`,);
    return NO_WINDOWS_BASE_BAKE_FAILURE;
  }
}

/**
 Writes the reason one Windows dev-tools base bake failed, beside the bases on
 its host.

 @param alias - SSH alias of the host

 @param folder - base folder on the host

 @param onLine - sink for a line when the record cannot be written

 @param reason - failure reason to record

 @example
 ```ts
 await writeWindowsBaseBakeFailure({ alias: 'win-host', folder: 'C:\\b', onLine, reason: 'host unavailable' });
 ```
 */
export async function writeWindowsBaseBakeFailure({
  alias,
  folder,
  onLine,
  reason,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly onLine: (line: string,) => void;
  readonly reason: string;
},): Promise<void> {
  /**
   Record written beside the bases.
   */
  const record: WindowsBaseBakeFailure = {
    failedAt: new Date()
      .toISOString(),
    reason,
  };
  try {
    await writeHostText({
      alias,
      os: 'windows',
      path: windowsBaseBakeFailurePathOf(folder,),
      text: JSON.stringify(record,),
    },);
  }
  catch (error: unknown) {
    onLine(`recording the Windows dev-tools base bake failure on host ${alias} failed: ${caughtValueText(error,)}`,);
  }
}

/**
 Removes the failure record once the next create reported it or a new bake
 started.

 @param alias - SSH alias of the host

 @param folder - base folder on the host

 @param onLine - sink for a line when the record cannot be removed

 @example
 ```ts
 await clearWindowsBaseBakeFailure({ alias: 'win-host', folder: 'C:\\b', onLine });
 ```
 */
export async function clearWindowsBaseBakeFailure({
  alias,
  folder,
  onLine,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly onLine: (line: string,) => void;
},): Promise<void> {
  try {
    await removeHostText({
      alias,
      path: windowsBaseBakeFailurePathOf(folder,),
    },);
  }
  catch (error: unknown) {
    onLine(`removing the Windows dev-tools base bake failure record on host ${alias} failed: ${caughtValueText(error,)}`,);
  }
}

/**
 The one sentence a create logs when the last Windows dev-tools base bake failed.

 @param alias - SSH alias of the host

 @param reason - recorded failure reason

 @returns one sentence with no newline

 @example
 ```ts
 windowsBaseBakeFailedLine({ alias: 'win-host', reason: 'no lock' });
 ```
 */
export function windowsBaseBakeFailedLine({
  alias,
  reason,
}: {
  readonly alias: string;
  readonly reason: string;
}): string {
  return `the last Windows dev-tools base bake on host ${alias} failed: ${reason}`;
}

//endregion Reading and writing
