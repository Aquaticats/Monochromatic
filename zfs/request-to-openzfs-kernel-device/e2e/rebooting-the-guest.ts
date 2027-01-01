// Rebooting the guest and waiting until it answers again.
//
// What:  sends the reboot through the guest agent, keeps what it printed in its own log, and probes the guest until it
//        answers its own hostname again, within a bound.

import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import { answerToAGuestCommand, } from './running-a-command-on-the-guest.ts';
import { rootPrefixOf, } from './the-command-a-guest-is-sent.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';

//region Waiting for a rebooted guest

/**
 Milliseconds the guest is given to answer again after its reboot.
 */
const REBOOT_ANSWER_TIMEOUT_MS = 300_000;
/**
 Milliseconds one probe of the rebooting guest may take.
 */
const REBOOT_PROBE_TIMEOUT_MS = 60_000;
/**
 Milliseconds to wait between two probes of a rebooting guest.
 */
const REBOOT_RETRY_DELAY_MS = 10_000;
/**
 The mode the reboot log is written with, so another account on this host reads none of it.
 */
const LOG_FILE_MODE = 0o600;
/**
 The log name the gate arms' reboot writes its command output to.
 */
const DEFAULT_REBOOT_LOG = 'gate-reboot.log';

//endregion Waiting for a rebooted guest

//region Rebooting the guest

/**
 Probe the rebooting guest once, and probe again after its delay while the deadline stands.

 @param options - the run's options, whose guest name the probe checks

 @param deadline - the moment past which a guest that has not answered again is refused

 @throws Error when the guest does not answer within its bound
 */
async function probeUntilAnswered({
  options,
  deadline,
}: {
  readonly options: Options;
  readonly deadline: number;
},): Promise<void> {
  /**
   What one probe of the guest answered.
   */
  const probe = await answerToAGuestCommand({
    options,
    command: `test "$(hostname)" = ${options.backend
      .hostnameOf(options.name)} && hostname`,
    timeout: REBOOT_PROBE_TIMEOUT_MS,
  },);
  if ((!probe.endedBySignal) && (probe.status === 0))
    return;
  if (Date.now() > deadline)
    throw new Error(`guest '${options.name}' did not answer within 300 s of its reboot`,);
  await delay(REBOOT_RETRY_DELAY_MS,);
  await probeUntilAnswered({
    options,
    deadline,
  },);
}

/**
 Reboot the guest and wait until it answers again.

 @param options - the run's options, whose guest is rebooted

 @param log - the log file the reboot command's output is kept in

 @throws Error when the guest does not answer within its bound

 @example
 ```ts
 await rebootGuest({ options, });
 ```
 */
export async function rebootGuest({
  options,
  log = DEFAULT_REBOOT_LOG,
}: {
  readonly options: Options;
  readonly log?: string;
},): Promise<void> {
  /**
   The reboot command, its hostname checked first and run as root when the backend needs it.
   */
  const command =
    `test "$(hostname)" = ${options.backend
      .hostnameOf(options.name)} && ${rootPrefixOf(options)}(systemctl reboot || true)`;
  /**
   What the reboot command answered before the guest went down.
   */
  const started = await answerToAGuestCommand({
    options,
    command,
    timeout: REBOOT_PROBE_TIMEOUT_MS,
  },);
  await writeFile(
    join(
      options.logDir,
      log,
    ),
    `${started.stdout}${started.stderr}`,
    { mode: LOG_FILE_MODE, },
  );
  await probeUntilAnswered({
    options,
    deadline: Date.now() + REBOOT_ANSWER_TIMEOUT_MS,
  },);
}

//endregion Rebooting the guest
