/**
 One yank on crates.io, made by cargo with the login of whoever runs the wait, and the waits crates.io asks for between
 yanks.

 @module
 */

import {
  cargoProgram,
  cratesIoRegistryName,
  millisecondsPerSecond,
  secondsPerYank,
  yankLimitMarkers,
  yankLimitTimeEnd,
  yankLimitTimeStart,
  yankWaitLimitSeconds,
  yankWaitMarginSeconds,
} from './constants.ts';
import type { WaitRunner, } from './follow-run.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import { describeDuration, } from './publish-results.ts';
import type { WaitOptions, } from './wait-options.ts';

/**
 The settings the yanks read.
 */
export type YankOptions = Pick<
  WaitOptions,
  'root' | 'crateName' | 'version' | 'userAgent' | 'maxTimeSeconds' | 'pollIntervalSeconds' | 'olderVersions'
  >;

/**
 Everything a yank needs besides the version.
 */
export type YankInput = {
  readonly options: YankOptions;
  readonly run: WaitRunner;
  readonly sleep: (milliseconds: number) => Promise<void>;
  readonly print: (line: string) => void;
  /**
   The time in milliseconds, which a refusal that names a time is compared with.
   */
  readonly now: () => number;
};

/**
 The arguments that yank one version. The registry is named, because cargo refuses to choose one in a checkout whose
 configuration replaces crates.io by a mirror.

 @param crateName - crate name

 @param version - version to yank

 @returns the arguments after `cargo`

 @example
 ```ts
 buildYankArguments({ crateName: 'a', version: '0.1.0' });
 ```
 */
export function buildYankArguments({
  crateName,
  version,
}: {
  readonly crateName: string;
  readonly version: string;
}): readonly string[] {
  return [
    'yank',
    '--registry',
    cratesIoRegistryName,
    '--version',
    version,
    crateName,
  ];
}

/**
 Say how long crates.io asks to wait when it refused a yank because the account made too many.

 crates.io names the time in its answer; the cache in front of it can refuse with an empty body, which names none, and
 then the wait is the time after which crates.io gives back one yank.

 @param stderr - what `cargo yank` printed

 @param now - the time in milliseconds

 @returns the seconds, or a miss when the refusal is about something else

 @example
 ```ts
 pauseOfYankRefusal({ stderr: 'got 429', now: Date.now() });
 ```
 */
export function pauseOfYankRefusal({
  stderr,
  now,
}: {
  readonly stderr: string;
  readonly now: number;
}): Lookup<number> {
  if (!yankLimitMarkers.some(function isNamed(marker) {
    return stderr.includes(marker);
  }))
    return missingValue('Not a refusal for too many yanks.');
  /**
   The text after the words that come before the time.
   */
  const after = stderr.split(yankLimitTimeStart)[1] ?? '';
  /**
   Seconds until the time crates.io names; not a number when it names none.
   */
  const named = (Date.parse(after.split(yankLimitTimeEnd)[0] ?? '') - now) / millisecondsPerSecond;
  return foundValue((Number.isNaN(named) ? secondsPerYank : Math.max(
    0,
    Math.ceil(named),
  )) + yankWaitMarginSeconds);
}

/**
 How one yank ended, and how long the yanks of this release have waited for crates.io so far.
 */
type YankEnd = {
  readonly yanked: boolean;
  readonly waitedSeconds: number;
};

/**
 Yank one version, waiting out refusals for too many yanks until the time all yanks of this release may wait is used up.

 @param input - options, program runner, sleeper, printer and clock

 @param version - version to yank

 @param waitedSeconds - seconds the yanks of this release have waited already

 @returns whether crates.io took the yank, and the seconds waited by now

 @example
 ```ts
 await yankVersion({ input, version: '0.1.0', waitedSeconds: 0 });
 ```
 */
export async function yankVersion({
  input,
  version,
  waitedSeconds,
}: {
  readonly input: YankInput;
  readonly version: string;
  readonly waitedSeconds: number;
}): Promise<YankEnd> {
  /**
   Crate whose version is yanked, and where cargo runs.
   */
  const {
    crateName,
    root
  } = input.options;
  /**
   How cargo ended.
   */
  const result = await input.run({
    program: cargoProgram,
    args: buildYankArguments({
      crateName,
      version
    }),
    cwd: root,
  });
  if (result.status === 0) {
    input.print(`yanked ${crateName} ${version}`);
    return {
      yanked: true,
      waitedSeconds
    };
  }
  /**
   How long crates.io asks to wait, when that is why it refused.
   */
  const pause = pauseOfYankRefusal({
    stderr: result.stderr,
    now: input.now(),
  });
  if ((!pause.found) || ((waitedSeconds + pause.value) > yankWaitLimitSeconds)) {
    /**
     What cargo said, or how it ended when it said nothing.
     */
    const said = result.stderr
      .trim();
    input.print(`could not yank ${crateName} ${version}: ${said === '' ? `cargo exited with status ${String(result.status)}` : said}`);
    return {
      yanked: false,
      waitedSeconds
    };
  }
  input.print(`crates.io takes no more yanks from this account for now; asking again in ${describeDuration(pause.value)}`);
  await input.sleep(pause.value * millisecondsPerSecond);
  return await yankVersion({
    input,
    version,
    waitedSeconds: waitedSeconds + pause.value
  });
}
