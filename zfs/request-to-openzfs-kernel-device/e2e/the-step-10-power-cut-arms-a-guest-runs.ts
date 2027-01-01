// The step 10 arms that cut the guest's power and wait for it to answer again.
//
// What:  clears the pair of files the cutting half leaves, runs the cutting half through a runner that expects the
//        guest to stop answering, probes until the guest answers under another boot identifier, and judges what the
//        half kept on the guest's own disk.

import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import { answerToAGuestCommand, } from './running-a-command-on-the-guest.ts';
import {
  RECORD_TIMEOUT_MS,
  SUITE_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import type {
  GuestCaptureRunner,
  GuestRunner,
} from './the-command-a-guest-is-sent.ts';
import {
  STEP10_BEFORE,
  STEP10_CUT_VARIABLE,
  STEP10_KEPT,
  STEP10_LOG_DRAFT_TEST,
  STEP10_PHASE_VARIABLE,
  STEP10_POWER_TEST,
  step10Environment,
  step10TestRunOf,
} from './the-step-10-arm-paths.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';
import { installZfsAddTestsBuild, } from './what-the-add-tests-build-installs.ts';

//region Waiting for the guest after a power cut

/**
 Milliseconds the guest is given to answer again after its power cut.
 */
const POWER_CUT_ANSWER_TIMEOUT_MS = 180_000;
/**
 Milliseconds one probe of the power-cut guest may take.
 */
const POWER_CUT_PROBE_TIMEOUT_MS = 60_000;
/**
 Milliseconds to wait between two probes of the power-cut guest.
 */
const POWER_CUT_RETRY_DELAY_MS = 10_000;
/**
 The mode the wait log is written with, so another account on this host reads none of it.
 */
const WAIT_LOG_FILE_MODE = 0o600;

//endregion Waiting for the guest after a power cut

//region Cutting the guest's power

/**
 Wait, bounded, until the guest answers again after its power cut and keep the probe's answer in its own log.

 @param options - the run's options, whose guest name the probe checks and whose log directory receives the log

 @param log - the log name under the run's log directory

 @throws Error when the guest does not answer within its bound

 @example
 ```ts
 await step10WaitForTheGuest({ options, log: 'step10-power-wait.log', });
 ```
 */
/**
 Probe the power-cut guest once and probe again after its delay while the deadline stands, keeping each probe's answer
 in the log.

 @param options - the run's options, whose guest name the probe checks and whose log directory receives the log

 @param log - the log name under the run's log directory

 @param deadline - the moment past which a guest that has not answered again is refused

 @throws Error when the guest does not answer within its bound
 */
async function probeThePowerCutGuest({
  options,
  log,
  deadline,
}: {
  readonly options: Options;
  readonly log: string;
  readonly deadline: number;
},): Promise<void> {
  /**
   What one probe of the power-cut guest answered.
   */
  const probe = await answerToAGuestCommand({
    options,
    command: `test "$(hostname)" = ${options.backend
      .hostnameOf(options.name)} && cat /proc/sys/kernel/random/boot_id`,
    timeout: POWER_CUT_PROBE_TIMEOUT_MS,
  },);
  /**
   The status word the log names, which is `null` for a probe a signal ended.
   */
  const statusWord = probe.endedBySignal ? 'null' : String(probe.status,);
  await writeFile(
    join(
      options.logDir,
      log,
    ),
    `probe status ${statusWord} boot-id ${probe.stdout
      .trim()}\n${probe.stderr}`,
    { mode: WAIT_LOG_FILE_MODE, },
  );
  if ((!probe.endedBySignal) && (probe.status === 0)
    && (probe.stdout
      .trim()
      .length
      > 0))
    return;
  if (Date.now() > deadline)
    throw new Error(`guest '${options.name}' did not answer within 180 s of its power cut; see ${log}`,);
  await delay(POWER_CUT_RETRY_DELAY_MS,);
  await probeThePowerCutGuest({
    options,
    log,
    deadline,
  },);
}

/**
 Wait, bounded, until the guest answers again after its power cut and keep the probe's answer in its own log.

 @param options - the run's options, whose guest name the probe checks and whose log directory receives the log

 @param log - the log name under the run's log directory

 @throws Error when the guest does not answer within its bound

 @example
 ```ts
 await step10WaitForTheGuest({ options, log: 'step10-power-wait.log', });
 ```
 */
async function step10WaitForTheGuest({
  options,
  log,
}: {
  readonly options: Options;
  readonly log: string;
},): Promise<void> {
  await probeThePowerCutGuest({
    options,
    log,
    deadline: Date.now() + POWER_CUT_ANSWER_TIMEOUT_MS,
  },);
}

/**
 T28's first half: one whole add, whose record is the last write the route flushed, and then the guest's own power cut
 with no orderly shutdown behind it.

 Why the cut is the arm's own act: a command that cut the power after this run ended would wait for a round trip, and a
 ZFS transaction group commits within seconds of its first change (F12), so the cut must land the instant the work is
 done. The before half writes `b` to `/proc/sysrq-trigger` for that reason, and this step judges the log rather than an
 exit status the reboot destroyed.

 @param options - the run's options

 @param guest - the guest runner the clearing and judging scripts are sent through

 @param guestThroughTheCut - the guest runner that expects the guest to stop answering

 @param guestCapture - the guest capture the archive digest is read with

 @throws Error when the guest does not cut its power or answer again

 @example
 ```ts
 await step10PowerBefore({ options, guest, guestThroughTheCut, guestCapture, });
 ```
 */
export async function step10PowerBefore({
  options,
  guest,
  guestThroughTheCut,
  guestCapture,
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
  readonly guestThroughTheCut: GuestRunner;
  readonly guestCapture: GuestCaptureRunner;
},): Promise<void> {
  if (options.addTestsBuildDir !== undefined) {
    await installZfsAddTestsBuild({
      options,
      guest,
      guestCapture,
    },);
  }
  /**
   The log name the cutting command's output is kept in.
   */
  const log = 'step10-power-before.log';
  /**
   The record the flushed add keeps on the guest's own disk.
   */
  const kept = `${STEP10_KEPT}/power.binding`;
  /**
   The boot identifier the cutting half writes beside the record.
   */
  const bootOfTheCut = `${STEP10_KEPT}/power.boot-id`;
  // The two copies this half leaves are what proves it reached the cut, so any earlier pair is removed first.
  await guest({
    options,
    script: `set -eu\nrm --force ${kept} ${bootOfTheCut}`,
    log: 'step10-power-cleared.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
  /**
   Where this half enters, which environment it reads and which runner starts its one test.
   */
  const run = step10TestRunOf(options,);
  /**
   The script that runs the cutting half of T28.
   */
  const script = [
    'set -eu',
    `cd ${run.directory}`,
    `export ${run.environment}`,
    `export ${step10Environment(options)}`,
    `export ${STEP10_PHASE_VARIABLE}=${STEP10_BEFORE}`,
    `export ${STEP10_CUT_VARIABLE}=1`,
    // The guest reboots under this command, so nothing after it runs and its own output is not judged here: what the
    // half kept on the guest's root disk is judged instead.
    `${run.runner} --filterset "test(zfs_add_guest::${STEP10_POWER_TEST})" || true`,
  ].join('\n');
  await guestThroughTheCut({
    options,
    script,
    log,
    timeout: SUITE_TIMEOUT_MS,
  },);
  await step10WaitForTheGuest({
    options,
    log: 'step10-power-wait.log',
  },);
  /**
   The script that judges what the cut left on the guest's disk.
   */
  const judged = [
    'set -eu',
    // The record was kept, and the guest that answers now is another boot than the one that kept it: both are what the
    // arm's own cut leaves, and either missing means this step proved nothing.
    `test -s ${kept}`,
    `test "$(cat ${bootOfTheCut})" != "$(cat /proc/sys/kernel/random/boot_id)"`,
    `echo "power cut: kept ${kept} under boot $(cat ${bootOfTheCut}), answering under $(cat /proc/sys/kernel/random/boot_id)"`,
  ].join('\n');
  await guest({
    options,
    script: judged,
    log: 'step10-power-cut.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}

/**
 The log-only draft arm's first half: a flushed draft in an interrupted clone, then the power cut.

 @param options - the run's options

 @param guest - the guest runner the clearing and judging scripts are sent through

 @param guestThroughTheCut - the guest runner that expects the guest to stop answering

 @param guestCapture - the guest capture the archive digest is read with

 @throws Error when the guest does not cut its power or answer again

 @example
 ```ts
 await step10LogDraftBefore({ options, guest, guestThroughTheCut, guestCapture, });
 ```
 */
export async function step10LogDraftBefore({
  options,
  guest,
  guestThroughTheCut,
  guestCapture,
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
  readonly guestThroughTheCut: GuestRunner;
  readonly guestCapture: GuestCaptureRunner;
},): Promise<void> {
  if (options.addTestsBuildDir !== undefined) {
    await installZfsAddTestsBuild({
      options,
      guest,
      guestCapture,
    },);
  }
  /**
   The log name the cutting command's output is kept in.
   */
  const log = 'step10-log-draft-before.log';
  /**
   The draft bytes the arm keeps on the guest's own disk.
   */
  const kept = `${STEP10_KEPT}/log-draft.bytes`;
  /**
   The boot identifier the cutting half writes beside the draft.
   */
  const bootOfTheCut = `${STEP10_KEPT}/log-draft.boot-id`;
  await guest({
    options,
    script: `set -eu\nrm --force ${kept} ${bootOfTheCut}`,
    log: 'step10-log-draft-cleared.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
  /**
   Where this half enters, which environment it reads and which runner starts its one test.
   */
  const run = step10TestRunOf(options,);
  /**
   The script that runs the cutting half of the log draft arm.
   */
  const script = [
    'set -eu',
    `cd ${run.directory}`,
    `export ${run.environment}`,
    `export ${step10Environment(options)}`,
    `export ${STEP10_PHASE_VARIABLE}=${STEP10_BEFORE}`,
    `export ${STEP10_CUT_VARIABLE}=1`,
    `${run.runner} --filterset "test(zfs_add_guest::${STEP10_LOG_DRAFT_TEST})" || true`,
  ].join('\n');
  await guestThroughTheCut({
    options,
    script,
    log,
    timeout: SUITE_TIMEOUT_MS,
  },);
  await step10WaitForTheGuest({
    options,
    log: 'step10-log-draft-wait.log',
  },);
  /**
   The script that judges what the cut left on the guest's disk.
   */
  const judged = [
    'set -eu',
    `test -s ${kept}`,
    `test "$(cat ${bootOfTheCut})" != "$(cat /proc/sys/kernel/random/boot_id)"`,
    `echo "log draft power cut: kept ${kept} under boot $(cat ${bootOfTheCut}), answering under $(cat /proc/sys/kernel/random/boot_id)"`,
  ].join('\n');
  await guest({
    options,
    script: judged,
    log: 'step10-log-draft-cut.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}


//endregion Cutting the guest's power
