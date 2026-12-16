/**
 The idle limit a command of one run may stay silent for before the driver ends it, with the measurements the limit stands on.

 Measured 2026-12-16 over the finished feeds in `~/temp/agent/pi-runs`: the longest finished `bash` call at the 99.9th percentile was
 7.0 min (all tools 6.67 min), and the longest was 334.1 min. Measured over real builds on this machine: the longest stretch in which
 no process under one wrote a byte was 1.02 s for `package/pi-shared/subagent-driver`, 1.77 s for `package/shared/logger-core`, and
 0.92 s for `package/shared/async-time-core`; a silent `sleep 30` wrote no byte for 30.3 s, and a command waiting on a unit of its
 own wrote no byte for 5.0 s while the unit ran. Fifteen minutes stands far beyond every working silent stretch measured and beyond
 the duration of 99.9% of finished calls, and a command still silent that long and running in no unit of its own is ended.

 @module
 */

import { MILLISECONDS_PER_MINUTE, } from './overdue-constants.ts';

//region Constants

/**
 The idle limit in minutes: a command that wrote no byte for this long is ended, unless it runs in a unit of its own.
 */
export const IDLE_COMMAND_MINUTES = 15;

/**
 The idle limit in milliseconds, which every comparison is made with.
 */
export const IDLE_COMMAND_MILLISECONDS: number = IDLE_COMMAND_MINUTES * MILLISECONDS_PER_MINUTE;

/**
 The variable the driver's own environment may set to shorten the idle limit for a test or a demonstration.
 */
export const IDLE_COMMAND_MILLISECONDS_VARIABLE = 'PI_RUNS_IDLE_COMMAND_MILLISECONDS';

//endregion Constants

//region Reading the limit

/**
 Reads the idle limit the driver's own environment names, or the shipped limit when it names none this code can use.

 @param environment - the driver's own environment

 @returns the limit in milliseconds

 @example
 ```ts
 const limit = idleCommandMillisecondsOf({ environment: process.env, });
 ```
 */
export function idleCommandMillisecondsOf({
  environment,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): number {
  /**
   What the environment named, when it named anything.
   */
  const named = environment[IDLE_COMMAND_MILLISECONDS_VARIABLE];
  if ((named === undefined) || (named.trim() === '')) {
    return IDLE_COMMAND_MILLISECONDS;
  }
  /**
   The number the environment named.
   */
  const value = Number(named,);
  return (Number.isFinite(value,) && (value > 0)) ? value : IDLE_COMMAND_MILLISECONDS;
}

//endregion Reading the limit
