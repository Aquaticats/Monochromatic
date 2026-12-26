/**
 How fast the proper-lockfile shim takes and releases a lock, against one plain exclusive file creation, and how long
 its async entry waits when another holder has the lock.

 The shim does work of its own: it writes a record of the holding process to a temporary sibling, links it onto the
 lock path, and removes the lock only while its record names the releasing process. Its control is one exclusive file
 creation of the same record bytes and their removal, the plain way. Each turn takes one lock and releases it, or
 creates and removes the control file, as many times as a turn needs to stand well above the millisecond step of this
 thread's processor time.

 The async entry waits on purpose when the lock is held, so a second case times that wait against one plain timer of
 the total its retry options declare, and fails when it waits longer than it says or skips a wait.

 @module
 */

import {
  existsSync,
  readFileSync,
  unlinkSync,
  writeFileSync,
} from 'node:fs';
import { join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';

import {
  describe,
  expect,
  expectWithinTimesOfControl,
  it,
  type TimeAgainstControl,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectorySync, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import lockfile from './index.cjs';

//region Bound

/**
 Most the shim's fastest turn may take of one plain exclusive file creation's fastest turn. The bound is one and a
 half times the highest ratio measured on unchanged code, rounded up to a half: five Google Cloud runs on 2026-12-25 on
 an n4-standard-2 (2 vCPUs, 8 GiB) measured 2.36 to 2.63, the shim's fastest turn 18.6 to 20.8 ms against the plain
 creation's 7.9 to 8.0 ms.
 */
const MOST_TIMES_CONTROL = 4;

/**
 Most the waiting call's fastest turn may take of the plain timer's fastest turn. The bound is one and a half times the
 highest ratio measured on unchanged code, rounded up to a half: the same five Google Cloud runs measured 1.01 each,
 the waiting call 151.0 to 151.1 ms against the plain timer's 150.2 ms.
 */
const MOST_TIMES_DECLARED_WAIT = 2;

/**
 Lock and release pairs one timed turn takes, chosen so a turn takes many milliseconds of processor time, well above
 the millisecond step in which this thread's processor time is accounted.
 */
const LOCKS_PER_TURN = 1_000;

/**
 Retries the waiting call asks for, so one extra wait is a visible share of the declared total.
 */
const RETRY_COUNT = 3;

/**
 Milliseconds the waiting call and the control timer each wait per retry.
 */
const RETRY_DELAY_MILLISECONDS = 50;

/**
 Milliseconds the retry options declare the waiting call waits over all attempts.
 */
const DECLARED_WAIT_MILLISECONDS = RETRY_COUNT * RETRY_DELAY_MILLISECONDS;

/**
 Share of the declared total the waiting call must wait at least, so a call that skipped its waits cannot pass by
 finishing at once.
 */
const MIN_SHARE_OF_DECLARED_WAIT = 0.9;

/**
 Lock conflict code the upstream contract defines, which the waiting call ends with.
 */
const HELD_CODE = 'ELOCKED';

/**
 Microseconds in one millisecond, the unit the thread's processor time is read in.
 */
const MICROSECONDS_PER_MILLISECOND = 1_000;

/**
 Longest a case may run, leaving room for the retry comparison's extra turns.
 */
const TEST_TIMEOUT_MS = 120_000;

//endregion Bound

/**
 Milliseconds of processor time this thread has used.

 @returns user and system time together
 */
function threadMilliseconds(): number {
  /**
   This thread's use in microseconds.
   */
  const usage = process.threadCpuUsage();
  return (usage.user + usage.system) / MICROSECONDS_PER_MILLISECOND;
}

await describe({
  name: 'how fast a lock is taken',
  concurrency: 1,
  children: [
    it({
      name: `takes and releases a lock within ${String(MOST_TIMES_CONTROL,)} times one plain exclusive file creation`,
      fn: async () => {
        using fixture = usingTempDirectorySync({ prefix: 'lock-speed-', },);
        /**
         File the shim locks.
         */
        const target = join(fixture.path, 'auth.json',);
        writeFileSync(target, '{}', 'utf8',);
        /**
         Lock path the shim creates beside that file, by the README's naming convention.
         */
        const lockPath = `${target}.lock`;
        /**
         File the control creates its exclusive file beside.
         */
        const controlTarget = join(fixture.path, 'control.json',);
        /**
         File the control creates on every turn.
         */
        const controlPath = `${controlTarget}.lock`;
        // A real record the shim wrote, captured from this fixture's target, so the control writes the same bytes and no
        // hand-written stand-in stands for the shim's record.
        /**
         Release of the lock whose record is captured.
         */
        const captureRelease = lockfile.lockSync(target,);
        /**
         Record bytes the shim writes into a lock file.
         */
        const recordText = readFileSync(lockPath, 'utf8',);
        captureRelease();
        /**
         Lock and release pairs one turn of the shim takes.

         @returns milliseconds of processor time the turn took
         */
        async function lockTurnMilliseconds(): Promise<number> {
          /**
           When the turn started.
           */
          const startedAt = threadMilliseconds();
          for (let lock = 0; lock < LOCKS_PER_TURN; lock += 1) {
            /**
             Release callback of the lock just taken.
             */
            const release = lockfile.lockSync(target,);
            release();
          }
          /**
           What the turn took, read before its own checks run.
           */
          const elapsed = threadMilliseconds() - startedAt;
          // A turn that left its last lock behind would time the next turn's refusal instead of a lock.
          if (existsSync(lockPath,))
            throw new Error(`the shim left its lock at ${lockPath} after ${String(LOCKS_PER_TURN,)} releases`);
          return elapsed;
        }
        /**
         Exclusive creations and removals one turn of the control takes.

         @returns milliseconds of processor time the turn took
         */
        async function exclusiveCreationMilliseconds(): Promise<number> {
          /**
           When the turn started.
           */
          const startedAt = threadMilliseconds();
          for (let creation = 0; creation < LOCKS_PER_TURN; creation += 1) {
            writeFileSync(controlPath, recordText, {
              encoding: 'utf8',
              flag: 'wx',
            },);
            unlinkSync(controlPath,);
          }
          /**
           What the turn took, read before its own checks run.
           */
          const elapsed = threadMilliseconds() - startedAt;
          if (existsSync(controlPath,))
            throw new Error(`the control left its file at ${controlPath}`);
          return elapsed;
        }
        // The shim creates the lock path, holds the record, and removes it again, which the turns would miss if they
        // only created an empty file.
        /**
         Release of one lock the shim took before the turns.
         */
        const probeRelease = lockfile.lockSync(target,);
        expect(existsSync(lockPath),).toBe(true,);
        /**
         Record the shim wrote into the lock file, read as it wrote it.
         */
        const probeRecord = JSON.parse(readFileSync(lockPath, 'utf8',),) as {
          readonly pid?: unknown;
        };
        expect(probeRecord.pid,).toBe(process.pid,);
        probeRelease();
        expect(existsSync(lockPath),).toBe(false,);
        /**
         Timings of the shim and the plain exclusive creation.
         */
        const measurement: TimeAgainstControl = await expectWithinTimesOfControl({
          what: 'the processor time of taking and releasing a lock',
          mostTimes: MOST_TIMES_CONTROL,
          subject: lockTurnMilliseconds,
          control: exclusiveCreationMilliseconds,
        },);
        console.log(
          `lockSync and release: subject ${measurement.subjectMs.toFixed(1,)} ms, control ${
            measurement.controlMs.toFixed(1,)
          } ms, ratio ${measurement.ratio.toFixed(2,)}`,
        );
      },
      timeout: TEST_TIMEOUT_MS,
    },),
    it({
      name: 'waits no longer than the retry count and delay it was given while another holder holds the lock',
      fn: async () => {
        using fixture = usingTempDirectorySync({ prefix: 'lock-wait-', },);
        /**
         File the shim locks.
         */
        const target = join(fixture.path, 'settings.json',);
        writeFileSync(target, '{}', 'utf8',);
        /**
         Lock path the shim creates beside that file.
         */
        const lockPath = `${target}.lock`;
        /**
         Release of the live holding every retry of the waiting call meets.
         */
        const held = lockfile.lockSync(target,);
        /**
         One turn: the waiting call refuses every attempt until its retry budget is spent.

         @returns wall-clock milliseconds the refused call took
         */
        async function refusedCallMilliseconds(): Promise<number> {
          /**
           Time the call starts.
           */
          const startedAt = performance.now();
          /**
           What the call ended with.
           */
          let caught: unknown;
          try {
            await lockfile.lock(target, {
              retries: {
                factor: 1,
                maxTimeout: RETRY_DELAY_MILLISECONDS,
                minTimeout: RETRY_DELAY_MILLISECONDS,
                retries: RETRY_COUNT,
              },
            },);
          }
          catch (error) {
            caught = error;
          }
          /**
           What the call took, read before its own checks run.
           */
          const elapsed = performance.now() - startedAt;
          expect(caught,).toHaveProperty('code', HELD_CODE,);
          return elapsed;
        }
        /**
         One control turn: wait the declared total in one plain timer.

         @returns wall-clock milliseconds the plain wait took
         */
        async function declaredWaitMilliseconds(): Promise<number> {
          /**
           Time the wait starts.
           */
          const startedAt = performance.now();
          await wait(DECLARED_WAIT_MILLISECONDS,);
          return performance.now() - startedAt;
        }
        /**
         Timings of the refused call and the declared wait.
         */
        const measurement: TimeAgainstControl = await expectWithinTimesOfControl({
          what: 'the async lock waiting out its retries while another holder holds the lock',
          mostTimes: MOST_TIMES_DECLARED_WAIT,
          subject: refusedCallMilliseconds,
          control: declaredWaitMilliseconds,
        },);
        // A call that skipped its waits would finish at once and prove nothing about the wait.
        expect(
          measurement.subjectMs,
        ).toBeGreaterThanOrEqual(DECLARED_WAIT_MILLISECONDS * MIN_SHARE_OF_DECLARED_WAIT,);
        // The live holder's lock is untouched by every refused attempt.
        expect(existsSync(lockPath),).toBe(true,);
        console.log(
          `lock retry wait: subject ${measurement.subjectMs.toFixed(1,)} ms, control ${
            measurement.controlMs.toFixed(1,)
          } ms, ratio ${measurement.ratio.toFixed(2,)}`,
        );
        held();
      },
      timeout: TEST_TIMEOUT_MS,
    },),
  ],
},);
