// Stopping a detached guest step the moment this runner itself is ended on purpose or passes its bound.
//
// What:  builds the guest command that signals the detached step's own process group, and sends it through `mvm exec`
//        under a short bound, reporting a stop that could not be delivered.

import { answerToAGuestCommand, } from './running-a-command-on-the-guest.ts';
import {
  shellQuote,
} from './the-command-a-guest-is-sent.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';
import { HOST_COMMAND_TIMEOUT_MS, } from './host-commands.ts';

//region Bounds

/**
 Divisor of the host command bound that stops a detached step: a quarter of a push or pull's bound, because this one
 only signals one process group and a person ended the run is waiting for it.
 */
const CANCEL_GUEST_TIMEOUT_DIVISOR = 4;

/**
 Bound on the guest command that stops a detached step.
 */
const CANCEL_GUEST_TIMEOUT_MS = HOST_COMMAND_TIMEOUT_MS / CANCEL_GUEST_TIMEOUT_DIVISOR;

//endregion Bounds

//region Stopping the guest's step

/**
 The guest shell command that stops the detached step's process group when this runner ends.

 @param runId - run folder id of the step to stop

 @returns a shell command line for the guest

 @example
 ```ts
 cancelCommandOf('abc');
 ```
 */
function cancelCommandOf(runId: string,): string {
  /**
   Guest shell script that reads the step's process number and signals its whole group, then kills it if it stays.
   */
  const script = [
    'set -u',
    // oxlint-disable-next-line no-template-curly-in-string -- the guest shell's variable, not a Node template.
    'dir="${TMPDIR:-/tmp}/mvm-run-$1"',
    'if [ -f "$dir/pid" ]; then',
    String.raw`  p=$(cat "$dir/pid" 2>/dev/null | tr -d " \r\n")`,
    '  if [ -n "$p" ]; then',
    '    kill -TERM -- "-$p" 2>/dev/null || kill -TERM "$p" 2>/dev/null || true',
    String.raw`    for pid in $(ps -eo pid=,sid= | awk -v s="$p" '$2 == s { print $1 }'); do`,
    '      kill -TERM "$pid" 2>/dev/null || true',
    '    done',
    '    looks=0',
    String.raw`    while [ -n "$(ps -eo sid= | awk -v s="$p" '$1 == s { print $1 }')" ] && [ "$looks" -lt 20 ]; do`,
    '      sleep 0.1',
    '      looks=$((looks + 1))',
    '    done',
    String.raw`    for pid in $(ps -eo pid=,sid= | awk -v s="$p" '$2 == s { print $1 }'); do`,
    '      kill -KILL "$pid" 2>/dev/null || true',
    '    done',
    '    kill -KILL -- "-$p" 2>/dev/null || kill -KILL "$p" 2>/dev/null || true',
    '  fi',
    'fi',
  ].join('\n',);
  return `sh -c ${shellQuote(script,)} mvm-cancel ${shellQuote(runId,)}`;
}

/**
 Stops a detached step's process group in the guest, reporting a stop that could not be delivered rather than failing
 the caller's own ending.

 @param options - the run's options, whose guest the cancel command reaches

 @param runId - run folder id of the step to stop

 @example
 ```ts
 await cancelGuestStep({ options, runId });
 ```
 */
export async function cancelGuestStep({
  options,
  runId,
}: {
  readonly options: Options;
  readonly runId: string;
},): Promise<void> {
  try {
    /**
     What the cancel command answered.
     */
    const answer = await answerToAGuestCommand({
      options,
      command: cancelCommandOf(runId,),
      timeout: CANCEL_GUEST_TIMEOUT_MS,
    },);
    if ((!answer.endedBySignal) && (answer.status === 0))
      return;
    process.stderr
      .write(
      `could not stop the detached step on ${options.name}: the cancel command answered ${String(answer.status,)}: ${`${answer.stderr}${answer.stdout}`.trim()}\n`,
      );
  }
  catch (error: unknown) {
    process.stderr
      .write(`could not stop the detached step on ${options.name}: ${String(error,)}\n`,);
  }
}

//endregion Stopping the guest's step
