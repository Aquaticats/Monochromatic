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
import { MS_PER_HOUR, } from '@monochromatic-dev/const-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  hasErrorCode,
  isRecord,
} from '@monochromatic-dev/type-guard-core/ts';

import { DATA_DIR, } from '../../config.ts';
import {
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  type RunCommitMachineGoneReason,
} from '../run-commit/machine-gone.ts';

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
export const SPOT_MACHINE_LOG_MAX_BYTES: number = 33_554_432;

/**
 How recently a provider took a spot machine away for it to count as naughty.

 On 2026-12-31 Beam took machines back at 18:05:51, 18:08:32, 18:09:53,
 18:10:21 and 18:13:19 (-05:00), each within minutes of the one before, and the
 loss before those was more than five hours earlier; an hour lies between.
 */
export const SPOT_PROVIDER_NAUGHTY_WINDOW_MS: number = MS_PER_HOUR;

/**
 Sentinel saying no line named the asked provider.
 */
export const NO_END: unique symbol = Symbol('NO_END: no spot machine end names the asked provider',);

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
    readonly machineName?: string;
  }
    | {
      readonly provider: string;
      readonly readyAt: string;
      readonly endedAt: string;
      readonly end: 'taken-away';
      readonly reason: string;
      readonly machineName?: string;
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
   Newest end of this provider the verdict rests on, absent when no line names the provider.
   */
  readonly lastEnd?: SpotMachineEndLine;
};

/**
 One parsed log line: its JSON value, or that it was torn.
 */
type ParsedLine =
  | {
    readonly torn: false;
    readonly value: unknown;
  }
    | {
      readonly torn: true;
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
  if (!isRecord(value,))
    return false;
  if ((!('provider' in value))
    || (!('readyAt' in value))
    || (!('endedAt' in value))
    || (!('end' in value)))
    return false;
  if (((typeof value.provider) !== 'string') || (value.provider === ''))
    return false;
  if ((!isMoment(value.readyAt,)) || (!isMoment(value.endedAt,)))
    return false;
  if (value.end === 'kept')
    return true;
  if (value.end === 'taken-away')
    return ((typeof value.reason) === 'string') && (value.reason !== '');
  return false;
}

/**
 Parses one log line, naming a torn one in the debug log.

 @param line - line text

 @param path - log file path

 @returns the parsed value, or that the line was torn
 */
function parseLine({
  line,
  path,
}: {
  readonly line: string;
  readonly path: string;
},): ParsedLine {
  try {
    /**
     Parsed JSON value.
     */
    const value: unknown = JSON.parse(line,);
    return {
      torn: false,
      value,
    };
  }
  catch (error: unknown) {
    tagged({
      tag: parseLine.name,
      l,
    },)
      .debug(`skipped a torn line in ${path}: ${caughtValueText(error,)}`,);
    return { torn: true, };
  }
}

/**
 Reads the whole log file, answering empty text and one debug line when it
 cannot be read.

 @param path - log file path

 @returns the text, or the empty string
 */
async function readLogText(path: string,): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error: unknown) {
    tagged({
      tag: readLogText.name,
      l,
    },)
      .debug(`could not read the spot-machine log ${path}: ${caughtValueText(error,)}`,);
    return '';
  }
}

/**
 Reads the valid end lines of one file, skipping torn or unknown lines with one
 debug line each.

 @param path - log file path

 @returns the valid lines in file order

 @example
 ```ts
 const ends = await readEndsFrom('/path/spot-machine-log.jsonl');
 ```
 */
export async function readEndsFrom(path: string,): Promise<readonly SpotMachineEndLine[]> {
  /**
   Whole log file text.
   */
  const text = await readLogText(path,);
  /**
   Valid lines read so far.
   */
  const ends: SpotMachineEndLine[] = [];
  for (const line of text.split('\n',)) {
    if (line === '')
      continue;
    /**
     Parsed value of this line, or that it was torn.
     */
    const parsed = parseLine({
      line,
      path,
    },);
    if (parsed.torn)
      continue;
    if (!isSpotMachineEndLine(parsed.value,)) {
      tagged({
        tag: readEndsFrom.name,
        l,
      },)
        .debug(`skipped an unknown spot-machine log line in ${path}`,);
      continue;
    }
    ends.push(parsed.value,);
  }
  return ends;
}

/**
 Picks the newest end of one provider across both log files.

 @param ends - valid lines of both files

 @param provider - provider word the lines name

 @returns the newest end, or {@link NO_END}

 @example
 ```ts
 const newest = newestEndOf({ ends, provider: 'beam' });
 ```
 */
export function newestEndOf({
  ends,
  provider,
}: {
  readonly ends: readonly SpotMachineEndLine[];
  readonly provider: string;
},): SpotMachineEndLine | typeof NO_END {
  return ends.reduce<SpotMachineEndLine | typeof NO_END>(
    function keepNewest(
      best,
      end,
    ) {
      if (end.provider !== provider)
        return best;
      if ((best === NO_END) || (Date.parse(end.endedAt,) >= Date.parse(best.endedAt,)))
        return end;
      return best;
    },
    NO_END,
  );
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
  const newest = newestEndOf({
    ends: [
      ...older,
      ...current,
    ],
    provider,
  },);
  if (newest === NO_END)
    return { naughty: false, };
  /**
   Milliseconds since the newest end, negative for a future moment.
   */
  const ageMs = at.getTime() - Date.parse(newest.endedAt,);
  return {
    lastEnd: newest,
    naughty: (newest.end === 'taken-away')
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

 @example
 ```ts
 const dir = spotMachineLogDir();
 ```
 */
export function spotMachineLogDir(): string {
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
    if (!hasErrorCode({
      code: 'ENOENT',
      error,
    },)) {
      tagged({
        tag: appendSpotMachineEnd.name,
        l,
      },)
        .warn(`could not rotate the spot-machine log ${current}: ${caughtValueText(error,)}`,);
    }
  }
}

/**
 Writes this run's spot-machine end line when the machine was a rented spot
 machine, and does nothing for every other machine.

 @param exitCode - command exit status the run carried

 @param goneReason - provider's reason when the machine was gone

 @param machineName - full machine name the provider knows it by

 @param machineTakenAway - whether the provider took the machine away, defaulting to the gone-machine status

 @param provider - provider word the line names

 @param readyAt - moment the machine was ready

 @param spot - whether the provider rented the machine as a spot machine

 @example
 ```ts
 await recordSpotMachineEnd({ exitCode: 0, machineName: 'mvm-wt-1', provider: 'beam', readyAt, spot: true });
 ```
 */
export async function recordSpotMachineEnd({
  exitCode,
  goneReason,
  machineName,
  machineTakenAway,
  provider,
  readyAt,
  spot,
}: {
  readonly exitCode?: number;
  readonly goneReason?: RunCommitMachineGoneReason;
  readonly machineName: string;
  readonly machineTakenAway?: boolean;
  readonly provider: string;
  readonly readyAt: string;
  readonly spot: boolean;
},): Promise<void> {
  if (!spot)
    return;
  /**
   Moment the run ended the machine.
   */
  const endedAt = new Date()
    .toISOString();
  /**
   Whether the provider took the machine away before the run's end.
   */
  const takenAway = machineTakenAway
    ?? (exitCode === RUN_COMMIT_MACHINE_GONE_EXIT_STATUS);
  /**
   Reason the provider gave, or unknown.
   */
  const reason = goneReason ?? { kind: 'unknown', };
  await appendSpotMachineEnd({
    line: takenAway
      ? {
        provider,
        readyAt,
        endedAt,
        machineName,
        end: 'taken-away',
        reason: (reason.kind === 'because') ? reason.words : reason.kind,
      }
      : {
        provider,
        readyAt,
        endedAt,
        machineName,
        end: 'kept',
      },
  },);
}

//endregion Writing
