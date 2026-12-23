#!/usr/bin/env node

import process from 'node:process';

/**
 Stand-in for `systemd-analyze timespan` in the README recordings: answers
 only the timer delay the daily update status entry converts, with the sample
 answer from `systemd-analyze-timespan-0-2026-11-28T17-35-00-05-00.txt`.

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
  'systemd-analyze (stand-in): sample answers for this recording\n';

/**
 Answer to `systemd-analyze timespan 0`, copied from the captured output.
 */
const ZERO_TIMESPAN_ANSWER = [
  'Original: 0',
  '      μs: 0',
  '   Human: 0',
  '',
].join('\n',);

/**
 Arguments after the program name.
 */
const args = process.argv
  .slice(2,);

process.stderr
  .write(STAND_IN_NOTICE,);

if (
  (args.length === 2)
  && (args[0] === 'timespan')
  && (args[1] === '0')
) {
  process.stdout
    .write(ZERO_TIMESPAN_ANSWER,);
}
else {
  process.stderr
    .write(
      `systemd-analyze (stand-in): unexpected command ${args
        .join(' ',)}\n`,
    );
  process.exitCode = UNKNOWN_REQUEST_EXIT_CODE;
}
