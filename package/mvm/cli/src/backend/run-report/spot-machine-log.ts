/**
 One JSON line for each rented spot machine's end, appended without a lock,
 rotated at its bound, and read to tell whether a provider has recently taken a
 spot machine away.

 @module
 */

import {
  appendFile,
  mkdir,
  readFile,
  rename,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import { DATA_DIR, } from '../../config.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Environment variable moving the spot-machine log folder, for tests and
 throwaway homes.
 */
export const SPOT_MACHINE_LOG_DIR_ENV = 'MVM_SPOT_MACHINE_LOG_DIR';

/**
 File holding the spot-machine end lines.
 */
export const SPOT_MACHINE_LOG_FILE_NAME = 'spot-machine-log.jsonl';

/**
 Older file the current log is renamed to at its bound.
 */
export const SPOT_MACHINE_LOG_OLDER_FILE_NAME = 'spot-machine-log.1.jsonl';

/**
 Largest current log before it is renamed to the older file: 32 MiB, the bound
 the project keeps for a log.
 */
export const SPOT_MACHINE_LOG_MAX_BYTES: number = 32 * 1024 * 1024;

/**
 How recently a provider took a spot machine away for it to count as naughty.

 On 2026-12-31 Beam took machines back at 18:05:51, 18:08:32, 18:09:53,
 18:10:21 and 18:13:19 (-05:00), each within minutes of the one before, and the
 loss before those was more than five hours earlier; an hour lies between.
 */
export const SPOT_PROVIDER_NAUGHTY_WINDOW_MS: number = 60 * 60 * 1000;

//endregion Constants

//region Shapes

/**
 One rented spot machine's end, as one log line holds it.
 */
export type SpotMachineEndLine =
  | {
    readonly provider: string;
    readonly readyAt: string;
    readonly endedAt: string;
    readonly end: 'kept';
  }
    | {
      readonly provider: string;
      readonly readyAt: string;
      readonly endedAt: string;
      readonly end: 'taken-away';
      readonly reason: string;
    };

/**
 What one provider's newest end means at one moment.
 */
export type SpotProviderVerdict = {
  /**
   Whether the newest end was a taken-away one inside the naughty window.
   */
  readonly naughty: boolean;
  /**
   Newest end of this provider the verdict rests on, or undefined when no line names the provider.
   */
  readonly lastEnd: SpotMachineEndLine | undefined;
};

//endregion Shapes

//region Reading

/**
 Whether a value is a whole ISO moment.

 @param value - value under test

 @returns whether it is parseable moment text
 */
function isMoment(value: unknown,): value is string {
  return ((typeof value) === 'string') && Number.isFinite(Date.parse(value,),);
}

/**
 Whether a parsed JSON value is one written spot-machine end line.

 @param value - parsed JSON value

 @returns whether it is a known line
 */
function isSpotMachineEndLine(value: unknown,): value is SpotMachineEndLine {
  if (((typeof value) !== 'object') || (value === null))
    return false;
  /**
   Fields the object exposes.
   */
  const fields = value as Record<string, unknown>;
  if ((('provider' in fields) === false)
    || (('readyAt' in fields) === false)
    || (('endedAt' in fields) === false)
    || (('end' in fields) === false))
    return false;
  if ((typeof fields.provider !== 'string') || (fields.provider === ''))
    return false;
  if ((!isMoment(fields.readyAt,)) || (!isMoment(fields.endedAt,)))
    return false;
  if (fields.end === 'kept')
    return true;
  if (fields.end === 'taken-away')
    return ((typeof fields.reason) === 'string') && (fields.reason !== '');
  return false;
}

/**
 Reads the valid end lines of one file, skipping torn or unknown lines with one
 debug line each.

 @param path - log file path

 @returns the valid lines in file order
 */
async function readEndsFrom(path: string,): Promise<readonly SpotMachineEndLine[]> {
  /**
   Whole log file text.
   */
  let text: string;
  try {
    text = await readFile(
      path,
      'utf8',
    );
  }
  catch (error: unknown) {
    tagged({
      tag: readEndsFrom.name,
      l,
    },)
      .debug(`could not read the spot-machine log ${path}: ${caughtValueText(error,)}`,);
    return [];
  }
  /**
   Valid lines read so far.
   */
  const ends: SpotMachineEndLine[] = [];
  for (const line of text.split('\n',)) {
    if (line === '')
      continue;
    /**
     Parsed JSON value of this line.
     */
    let value: unknown;
    try {
      value = JSON.parse(line,);
    }
    catch (error: unknown) {
      tagged({
        tag: readEndsFrom.name,
        l,
      },)
        .debug(`skipped a torn line in ${path}: ${caughtValueText(error,)}`,);
      continue;
    }
    if (!isSpotMachineEndLine(value,)) {
      tagged({
        tag: readEndsFrom.name,
        l,
      },)
        .debug(`skipped an unknown spot-machine log line in ${path}`,);
      continue;
    }
    ends.push(value,);
  }
  return ends;
}

/**
 Answers for a provider and a moment whether it is naughty, and the last end
 that verdict rests on.

 A provider is naughty when its newest machine end is a taken-away one less
 than an hour before the moment.

 @param at - moment to judge from, defaulting to now

 @param dir - folder the log lives in, defaulting to mvm's data folder

 @param provider - provider word the lines name

 @returns whether the provider is naughty and its newest end

 @example
 ```ts
 const verdict = await spotProviderVerdictAt({ provider: 'beam' });
 ```
 */
export async function spotProviderVerdictAt({
  at = new Date(),
  dir = spotMachineLogDir(),
  provider,
}: {
  readonly at?: Date;
  readonly dir?: string;
  readonly provider: string;
},): Promise<SpotProviderVerdict> {
  /**
   Lines of the current log.
   */
  const current = await readEndsFrom(join(
    dir,
    SPOT_MACHINE_LOG_FILE_NAME,
  ),);
  /**
   Lines of the older log, if one stands.
   */
  const older = await readEndsFrom(join(
    dir,
    SPOT_MACHINE_LOG_OLDER_FILE_NAME,
  ),);
  /**
   Newest end of the asked provider across both files.
   */
  let lastEnd: SpotMachineEndLine | undefined;
  for (const end of [
    ...older,
    ...current,
  ]) {
    if (end.provider !== provider)
      continue;
    if ((lastEnd === undefined)
      || (Date.parse(end.endedAt,) >= Date.parse(lastEnd.endedAt,)))
      lastEnd = end;
  }
  if (lastEnd === undefined) {
    return {
      lastEnd: undefined,
      naughty: false,
    };
  }
  /**
   Milliseconds since the newest end, negative for a future moment.
   */
  const ageMs = at.getTime() - Date.parse(lastEnd.endedAt,);
  return {
    lastEnd,
    naughty: (lastEnd.end === 'taken-away')
      && (ageMs >= 0)
      && (ageMs < SPOT_PROVIDER_NAUGHTY_WINDOW_MS),
  };
}

//endregion Reading

//region Writing

/**
 Folder the spot-machine log lives in: the environment override when set, else
 mvm's data folder beside `run-records`.

 @returns absolute folder path
 */
function spotMachineLogDir(): string {
  /**
   Value of the override variable, when it names a folder.
   */
  const override = process.env[SPOT_MACHINE_LOG_DIR_ENV];
  return ((override === undefined) || (override === ''))
    ? DATA_DIR
    : override;
}

/**
 Appends one spot-machine end line with one write, rotating the current log to
 the older file once it passes its bound. A failure is one warning and never
 throws, so it never changes a run's result.

 @param dir - folder the log lives in, defaulting to mvm's data folder

 @param line - end line to append

 @example
 ```ts
 await appendSpotMachineEnd({ line: { provider: 'beam', readyAt, endedAt, end: 'kept' } });
 ```
 */
export async function appendSpotMachineEnd({
  dir = spotMachineLogDir(),
  line,
}: {
  readonly dir?: string;
  readonly line: SpotMachineEndLine;
},): Promise<void> {
  /**
   Current log path.
   */
  const current = join(
    dir,
    SPOT_MACHINE_LOG_FILE_NAME,
  );
  try {
    await mkdir(
      dir,
      { recursive: true, },
    );
    await appendFile(
      current,
      `${JSON.stringify(line,)}\n`,
      'utf8',
    );
  }
  catch (error: unknown) {
    tagged({
      tag: appendSpotMachineEnd.name,
      l,
    },)
      .warn(`could not append the spot-machine end of ${line.provider} to ${current}: ${caughtValueText(error,)}`,);
    return;
  }
  try {
    if ((await stat(current,)).size > SPOT_MACHINE_LOG_MAX_BYTES) {
      await rename(
        current,
        join(
          dir,
          SPOT_MACHINE_LOG_OLDER_FILE_NAME,
        ),
      );
    }
  }
  catch (error: unknown) {
    // Another run's rotation may have just renamed the current log; a failed append already warned above.
    if (!hasErrorCode(error, 'ENOENT',)) {
      tagged({
        tag: appendSpotMachineEnd.name,
        l,
      },)
        .warn(`could not rotate the spot-machine log ${current}: ${caughtValueText(error,)}`,);
    }
  }
}

//endregion Writing
