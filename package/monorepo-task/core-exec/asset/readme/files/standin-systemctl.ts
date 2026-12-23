#!/usr/bin/env node

import process from 'node:process';

/**
 Stand-in for `systemctl --user show` in the README recordings: answers only
 the timer and service requests the daily update status entry makes, with
 sample answers taken from the captures in
 `package/monorepo-task/core-exec/src/daily-update-state-captures/`.

 @module
 */

/**
 Exit status for a request the stand-in does not answer.
 */
const UNKNOWN_REQUEST_EXIT_CODE = 2;

/**
 Notice the stand-in writes on every run so its answer is labelled.
 */
const STAND_IN_NOTICE =
  'systemctl (stand-in): sample answers for this recording\n';

/**
 Property query for the daily update timer, in the order
 `src/daily-update-state.ts` asks for them.
 */
const TIMER_ARGUMENTS = [
  '--user',
  'show',
  'toolchain-daily-update.timer',
  '--property=LoadState',
  '--property=UnitFileState',
  '--property=ActiveState',
  '--property=TimersCalendar',
  '--property=RandomizedDelayUSec',
  '--no-ask-password',
] as const;

/**
 Property query for the daily update service, in the order
 `src/daily-update-state.ts` asks for them.
 */
const SERVICE_ARGUMENTS = [
  '--user',
  'show',
  'toolchain-daily-update.service',
  '--property=LoadState',
  '--property=ActiveState',
  '--property=Result',
  '--property=ExecMainStatus',
  '--property=ExecMainExitTimestamp',
  '--property=InvocationID',
  '--no-ask-password',
] as const;

/**
 Timer answer copied from
 `systemctl-show-timer-disabled-2026-11-28T17-35-00-05-00.txt`.
 */
const TIMER_ANSWER = [
  'LoadState=loaded',
  'ActiveState=inactive',
  'UnitFileState=disabled',
  'RandomizedDelayUSec=0',
  '',
].join('\n',);

/**
 Service answer copied from
 `systemctl-show-service-last-run-succeeded-2026-11-28T18-46-00-05-00.txt`.
 */
const SERVICE_ANSWER = [
  'LoadState=loaded',
  'ActiveState=inactive',
  'InvocationID=87be236a67664db5bd662f031c8cf627',
  'Result=success',
  'ExecMainExitTimestamp=Sat 2026-11-28 18:21:31 EST',
  'ExecMainStatus=0',
  '',
].join('\n',);

/**
 Whether two argument lists match in order.

 @param actual - arguments the status entry passed

 @param expected - arguments this stand-in answers

 @returns whether every argument matches
 */
function sameArguments({
  actual,
  expected,
}: {
  readonly actual: readonly string[];
  readonly expected: readonly string[];
},): boolean {
  return (actual.length === expected.length)
    && actual.every(function equalArgument(
      argument,
      index,
    ) {
      return argument === expected[index];
    },);
}

/**
 Arguments after the program name.
 */
const args = process.argv
  .slice(2,);

process.stderr
  .write(STAND_IN_NOTICE,);

if (sameArguments({
  actual: args,
  expected: TIMER_ARGUMENTS,
},)) {
  process.stdout
    .write(TIMER_ANSWER,);
}
else if (sameArguments({
  actual: args,
  expected: SERVICE_ARGUMENTS,
},)) {
  process.stdout
    .write(SERVICE_ANSWER,);
}
else {
  process.stderr
    .write(
      `systemctl (stand-in): unexpected command ${args
        .join(' ',)}\n`,
    );
  process.exitCode = UNKNOWN_REQUEST_EXIT_CODE;
}
