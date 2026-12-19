/**
 The daily update's state, and the sentence a session meets: what the service manager says about the timer and about the
 service's last run, when a daily update last moved the toolchain lock, and the one command that restores each broken
 state or shows why the last run failed.

 Every program output here is a real capture, saved byte for byte in `daily-update-state-captures/`, whose file name holds
 the command that printed it and the moment it ran on this machine. Two kinds of fixture stand beside them, and each one
 says which it is where it is defined: the history record of a fresh daily update, built the way `git log --format=%H %cI`
 prints one, because no capture of one exists yet, and the service answers no unit of this machine held at capture time,
 assembled from property lines the captures hold.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  dailyUpdateNotice,
  humanDuration,
  mainCheckoutOf,
  type ProgramAnswer,
  type ProgramRunner,
  READ_TIMEOUT_MS,
  readDailyUpdateState,
  SERVICE_UNIT,
  TIMER_UNIT,
  TOOLCHAIN_LOCK_FILE,
  TOOLCHAIN_UPDATE_SUBJECT,
} from '../dist/final/node/testing.mjs';

//region Captures: the real answers these controls script

/**
 Directory holding the captures, beside this file in both the source tree and a test run.
 */
const CAPTURES = join(import.meta.dirname, 'daily-update-state-captures',);

/**
 The timer as this machine's service manager answered while the timer ran enabled and active, 2026-11-28T17:35-00:05:00.
 */
const CAPTURE_TIMER_ENABLED = 'systemctl-show-timer-enabled-2026-11-28T17-35-00-05-00.txt';

/**
 A disabled timer's properties, from `kopia-snapshot-all.timer`, which this machine keeps installed and disabled.
 */
const CAPTURE_TIMER_DISABLED = 'systemctl-show-timer-disabled-2026-11-28T17-35-00-05-00.txt';

/**
 A timer whose unit file cannot be enabled at all, from `psd-resync.timer` (its unit file state is `static`).
 */
const CAPTURE_TIMER_STATIC = 'systemctl-show-timer-static-2026-11-28T17-35-00-05-00.txt';

/**
 The answer for a unit the account never installed, read for a name that does not exist.
 */
const CAPTURE_TIMER_NOT_INSTALLED = 'systemctl-show-timer-not-installed-2026-11-28T17-35-00-05-00.txt';

/**
 No user service manager answered: `systemctl --user show` run with an empty `XDG_RUNTIME_DIR`.
 */
const CAPTURE_MANAGER_UNREACHABLE = 'systemctl-show-manager-unreachable-2026-11-28T17-36-00-05-00.txt';

/**
 `systemd-analyze timespan 2h`, the conversion the timer install's own randomized delay goes through.
 */
const CAPTURE_TIMESPAN_TWO_HOURS = 'systemd-analyze-timespan-2h-2026-11-28T17-35-00-05-00.txt';

/**
 `systemd-analyze timespan 0`, for a timer that adds no random delay.
 */
const CAPTURE_TIMESPAN_NONE = 'systemd-analyze-timespan-0-2026-11-28T17-35-00-05-00.txt';

/**
 The last daily update of the toolchain lock this repository's history holds: `git log --max-count=1 --fixed-strings
 --grep='chore(toolchain): daily update of the repository toolchain lock' --format='%H %cI' -- chromapm.lock.json`.
 */
const CAPTURE_LAST_TOOLCHAIN_UPDATE = 'git-log-last-toolchain-update-2026-11-28T17-36-00-05-00.txt';

/**
 The daily update service's own answer while its last run had failed at 2026-11-28T18:02:22-05:00: `systemctl --user show
 toolchain-daily-update.service --property=LoadState --property=ActiveState --property=Result
 --property=ExecMainStatus --property=ExecMainExitTimestamp --property=InvocationID --no-ask-password`.
 */
const CAPTURE_SERVICE_FAILED = 'systemctl-show-service-last-run-failed-2026-11-28T18-46-00-05-00.txt';

/**
 A service whose last run had succeeded and ended at 2026-11-28T18:21:31-05:00, captured from `arch-update.service`, a
 oneshot service of this account that had run and exited cleanly when the capture was taken.
 */
const CAPTURE_SERVICE_SUCCEEDED = 'systemctl-show-service-last-run-succeeded-2026-11-28T18-46-00-05-00.txt';

/**
 A service whose run was still going at capture time, captured from `at-spi-dbus-bus.service`, a service of this account
 that was running when the capture was taken: the manager records no main process exit time for a run that has not ended.
 */
const CAPTURE_SERVICE_RUNNING = 'systemctl-show-service-running-2026-11-28T18-46-00-05-00.txt';

/**
 A service that has never run, captured from `app-ivpn-ui@autostart.service`, a unit of this account that was loaded and
 inactive and that the manager had never started when the capture was taken.
 */
const CAPTURE_SERVICE_NEVER_RAN = 'systemctl-show-service-never-ran-2026-11-28T18-46-00-05-00.txt';

/**
 The answer for a service the account never installed, read for a name that does not exist.
 */
const CAPTURE_SERVICE_NOT_INSTALLED = 'systemctl-show-service-not-installed-2026-11-28T18-46-00-05-00.txt';

//endregion

//region Fixtures: the answers no capture holds yet

/**
 The clock every control measures the age against, the minute of the captures.
 */
const NOW = new Date('2026-11-28T17:36:00-05:00',);

/**
 A history record one hour old, built the way `git log --format=%H %cI` prints one.
 */
const FRESH_HISTORY = '0123456789abcdef0123456789abcdef01234567 2026-11-28T16:36:00-05:00';

/**
 An enabled but inactive timer, assembled from the enabled capture's own lines because no capture of the daily update
 timer in that state exists: the two properties the sentence names are the two the capture holds.
 */
const ENABLED_BUT_INACTIVE = [
  'LoadState=loaded',
  'ActiveState=inactive',
  'UnitFileState=enabled',
].join('\n',);

/**
 An enabled timer whose schedule repeats only on weekdays, which is not a single period this check reads.
 */
const WEEKDAYS_ONLY = [
  'LoadState=loaded',
  'ActiveState=active',
  'UnitFileState=enabled',
  'TimersCalendar={ OnCalendar=Mon..Fri 09:00:00 ; next_elapse=(null) }',
  'RandomizedDelayUSec=0',
].join('\n',);

/**
 A oneshot service whose start was still running: assembled from the running capture's lines with the state the manager
 documents for a unit whose start is under way (`ActiveState=activating`), because the daily update service was not
 running when the captures were taken.
 */
const SERVICE_STARTING = [
  'LoadState=loaded',
  'ActiveState=activating',
  'Result=success',
  'ExecMainStatus=0',
  'ExecMainExitTimestamp=',
  'InvocationID=0f1e2d3c4b5a69788796a5b4c3d2e1f0',
].join('\n',);

/**
 A failed run the manager recorded no main process exit time for: the failed capture's own lines with the empty exit time
 the captures of a service that never started its main process hold, because no unit of this machine held that state.
 */
const SERVICE_FAILED_WITHOUT_EXIT_TIME = [
  'LoadState=loaded',
  'ActiveState=failed',
  'Result=resources',
  'ExecMainStatus=0',
  'ExecMainExitTimestamp=',
  'InvocationID=50ebf7304ee743409a4f43d9a56cd821',
].join('\n',);

/**
 A failed run the manager printed no main process status for: the failed capture's own lines with the property printed
 empty, a boundary answer no unit of this machine held at capture time.
 */
const SERVICE_FAILED_WITHOUT_STATUS = [
  'LoadState=loaded',
  'ActiveState=failed',
  'Result=exit-code',
  'ExecMainStatus=',
  'ExecMainExitTimestamp=Sat 2026-11-28 18:02:22 EST',
  'InvocationID=50ebf7304ee743409a4f43d9a56cd821',
].join('\n',);

/**
 A failed run the manager printed no result for: the failed capture's own lines with the property printed empty, a
 boundary answer no unit of this machine held at capture time.
 */
const SERVICE_FAILED_WITHOUT_RESULT = [
  'LoadState=loaded',
  'ActiveState=failed',
  'Result=',
  'ExecMainStatus=1',
  'ExecMainExitTimestamp=Sat 2026-11-28 18:02:22 EST',
  'InvocationID=50ebf7304ee743409a4f43d9a56cd821',
].join('\n',);

/**
 A failed run the manager printed no invocation for: the failed capture's own lines with the property printed empty, a
 boundary answer no unit of this machine held at capture time.
 */
const SERVICE_FAILED_WITHOUT_INVOCATION = [
  'LoadState=loaded',
  'ActiveState=failed',
  'Result=exit-code',
  'ExecMainStatus=1',
  'ExecMainExitTimestamp=Sat 2026-11-28 18:02:22 EST',
  'InvocationID=',
].join('\n',);

//endregion

//region The scripts: one scripted program per read

/**
 What one scripted program answers.
 */
type ScriptedAnswer =
  | {
    readonly stdout: string;
  }
    | {
      readonly failure: string;
    };

/**
 A script for the four reads the check makes of three programs.
 */
type Script = {
  /** What `systemctl` answers about the timer. */
  readonly timerShow: ScriptedAnswer;
  /** What `systemctl` answers about the service. */
  readonly serviceShow: ScriptedAnswer;
  /** What `systemd-analyze` answers, when it is asked. */
  readonly timespan?: ScriptedAnswer;
  /** What `git` answers, when it is asked. */
  readonly history?: ScriptedAnswer;
};

/**
 Programs a scripted read was asked for, in the order the check asked, so a control also proves which commands ran.
 */
type Asked = {
  /** Each invocation, as the program name and its arguments. */
  readonly asked: string[];
};

/**
 An answer for a scripted program that succeeds.

 @param stdout - the text the program prints

 @returns the answer
 */
function answered(stdout: string,): ScriptedAnswer {
  return { stdout, };
}

/**
 An answer for a scripted program that fails with this text on standard error.

 @param text - the failure text

 @returns the answer
 */
function failed(text: string,): ScriptedAnswer {
  return { failure: text, };
}

/**
 Builds the runner a control scripts.

 @param script - what each program answers

 @param asked - collects each program invocation

 @returns a runner over the script
 */
function scriptedRun(script: Script, asked: Asked,): ProgramRunner {
  return async function runProgram({ program, args, },): Promise<ProgramAnswer> {
    asked.asked.push(`${program} ${args.join(' ',)}`,);
    /**
     Whether this is the manager's answer about the service rather than about the timer.
     */
    const aboutService = args.includes(SERVICE_UNIT,);
    /**
     What this program answers.
     */
    const answer = (program === 'systemctl')
      ? (aboutService ? script.serviceShow : script.timerShow)
      : ((program === 'systemd-analyze')
        ? (script.timespan ?? failed('no timespan answer was scripted',))
        : (script.history ?? failed('no history answer was scripted',)));
    if ('failure' in answer) {
      return {
        succeeded: false,
        stdout: '',
        stderr: answer.failure,
      };
    }
    return {
      succeeded: true,
      stdout: answer.stdout,
      stderr: '',
    };
  };
}

/**
 Reads one capture, so a control compares against the bytes a program really printed.

 @param name - file name inside the capture folder

 @returns the capture's text
 */
async function capture(name: string,): Promise<string> {
  return await readFile(
    join(
      CAPTURES,
      name,
    ),
    'utf8',
  );
}

/**
 Reads the whole state from a scripted script.

 @param script - what each program answers

 @param asked - collects each program invocation

 @returns the state the sentence is built from
 */
async function stateFrom(script: Script, asked: Asked,): Promise<{
  readonly notice: string;
  readonly asked: readonly string[];
}> {
  /**
   Everything the scripted reads gave.
   */
  const state = await readDailyUpdateState({
    run: scriptedRun(
      script,
      asked,
    ),
    repository: '/r',
    now: NOW,
  },);
  return {
    notice: dailyUpdateNotice(state,),
    asked: asked.asked,
  };
}

//endregion

//region A scratch folder that removes itself

/**
 A scratch folder handle that removes itself at the end of an `await using` scope.
 */
type TempFolder = {
  /** Absolute path to the folder. */
  readonly path: string;
  /** Removes the folder and everything under it. */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Creates a disposable folder for one control.

 @param prefix - what the folder holds, so a leak names itself

 @returns the folder handle
 */
async function makeScratchFolder(prefix: string,): Promise<TempFolder> {
  /**
   The folder's own path under the harness scratch root.
   */
  const path = await mkdtemp(join(scratchRoot(), prefix,),);
  return {
    path,
    [Symbol.asyncDispose]: async function removeFolder() {
      await rm(
        path,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

//endregion

await describe({
  name: '',
  children: [
    //region The sentence a session meets

    describe({
      name: dailyUpdateNotice.name,
      children: [
        it({
          name: 'says the timer is off, how old the lock is, and the command that enables it',
          fn: async () => {
            /**
             The invocations this control scripted.
             */
            const asked: Asked = { asked: [], };
            /**
             What a disabled timer and the stale history give.
             */
            const answer = await stateFrom(
              {
                timerShow: answered(await capture(CAPTURE_TIMER_DISABLED,),),
                serviceShow: answered(await capture(CAPTURE_SERVICE_SUCCEEDED,),),
                history: answered(await capture(CAPTURE_LAST_TOOLCHAIN_UPDATE,),),
              },
              asked,
            );
            expect(answer.notice,)
              .toContain('The daily update timer is off',);
            expect(answer.notice,)
              .toContain('the timer unit disabled',);
            expect(answer.notice,)
              .toContain('The toolchain lock last moved 12 days 5 hours ago',);
            expect(answer.notice,)
              .toContain('8b6e9c6a33',);
            expect(answer.notice,)
              .toContain('systemctl --user enable --now toolchain-daily-update.timer',);
          },
        },),
        it({
          name: 'says the timer is armed but idle, and names the command that starts it',
          fn: async () => {
            /**
             The invocations this control scripted.
             */
            const asked: Asked = { asked: [], };
            /**
             What an enabled but idle timer gives.
             */
            const answer = await stateFrom(
              {
                timerShow: answered(ENABLED_BUT_INACTIVE,),
                serviceShow: answered(await capture(CAPTURE_SERVICE_SUCCEEDED,),),
                history: answered(await capture(CAPTURE_LAST_TOOLCHAIN_UPDATE,),),
              },
              asked,
            );
            expect(answer.notice,)
              .toContain('armed but idle',);
            expect(answer.notice,)
              .toContain('its state inactive',);
            expect(answer.notice,)
              .toContain('systemctl --user start toolchain-daily-update.timer',);
          },
        },),
        it({
          name: 'says the lock is staler than the timer allows when the timer itself runs',
          fn: async () => {
            /**
             The invocations this control scripted.
             */
            const asked: Asked = { asked: [], };
            /**
             What a running timer and the stale history give.
             */
            const answer = await stateFrom(
              {
                timerShow: answered(await capture(CAPTURE_TIMER_ENABLED,),),
                serviceShow: answered(await capture(CAPTURE_SERVICE_SUCCEEDED,),),
                timespan: answered(await capture(CAPTURE_TIMESPAN_TWO_HOURS,),),
                history: answered(await capture(CAPTURE_LAST_TOOLCHAIN_UPDATE,),),
              },
              asked,
            );
            expect(answer.notice,)
              .toContain('The daily update is not landing',);
            expect(answer.notice,)
              .toContain('12 days 5 hours ago',);
            expect(answer.notice,)
              .toContain("longer than the timer's own 1 day 2 hours allows",);
            expect(answer.notice,)
              .toContain('systemctl --user start toolchain-daily-update.service',);
            // The period is read, never typed: the unit's 2 hour delay is the conversion of its own property.
            expect(answer.asked,)
              .toContain('systemd-analyze timespan 2h',);
          },
        },),
        it({
          name: 'says nothing when the timer runs and the lock moved inside its period',
          fn: async () => {
            /**
             What a running timer and a fresh history give.
             */
            const answer = await stateFrom(
              {
                timerShow: answered(await capture(CAPTURE_TIMER_ENABLED,),),
                serviceShow: answered(await capture(CAPTURE_SERVICE_SUCCEEDED,),),
                timespan: answered(await capture(CAPTURE_TIMESPAN_TWO_HOURS,),),
                history: answered(FRESH_HISTORY,),
              },
              { asked: [], },
            );
            expect(answer.notice,)
              .toBe('',);
          },
        },),
        it({
          name: 'says the last run failed, when it ended, and the journal of that run, when the lock is fresh',
          fn: async () => {
            /**
             What a running timer, a fresh history and a failed last run give.
             */
            const answer = await stateFrom(
              {
                timerShow: answered(await capture(CAPTURE_TIMER_ENABLED,),),
                serviceShow: answered(await capture(CAPTURE_SERVICE_FAILED,),),
                timespan: answered(await capture(CAPTURE_TIMESPAN_TWO_HOURS,),),
                history: answered(FRESH_HISTORY,),
              },
              { asked: [], },
            );
            expect(answer.notice,)
              .toBe(
              [
                "The daily update's last run failed: the service manager reports result exit-code with main process status 1, and that run ended Sat 2026-11-28 18:02:22 EST.",
                'Read why with: `journalctl --user --unit toolchain-daily-update.service --invocation=50ebf7304ee743409a4f43d9a56cd821`',
              ].join('\n',),
              );
          },
        },),
        it({
          name: 'says the lock is staler than the timer allows and the last run failed, so neither hides the other',
          fn: async () => {
            /**
             What a running timer, the stale history and a failed last run give.
             */
            const answer = await stateFrom(
              {
                timerShow: answered(await capture(CAPTURE_TIMER_ENABLED,),),
                serviceShow: answered(await capture(CAPTURE_SERVICE_FAILED,),),
                timespan: answered(await capture(CAPTURE_TIMESPAN_TWO_HOURS,),),
                history: answered(await capture(CAPTURE_LAST_TOOLCHAIN_UPDATE,),),
              },
              { asked: [], },
            );
            expect(answer.notice,)
              .toContain('The daily update is not landing',);
            expect(answer.notice,)
              .toContain("The daily update's last run failed",);
            expect(answer.notice,)
              .toContain('Restore it with: `systemctl --user start toolchain-daily-update.service`',);
            expect(answer.notice,)
              .toContain('journalctl --user --unit toolchain-daily-update.service',);
            // The failure is why nothing lands, so it stands before the command that starts another run.
            expect(answer.notice.indexOf("The daily update's last run failed",),)
              .toBeLessThan(answer.notice.indexOf('Restore it with',),);
          },
        },),
        it({
          name: 'says the timer is off and the last run failed, so neither hides the other',
          fn: async () => {
            /**
             What a disabled timer and a failed last run give.
             */
            const answer = await stateFrom(
              {
                timerShow: answered(await capture(CAPTURE_TIMER_DISABLED,),),
                serviceShow: answered(await capture(CAPTURE_SERVICE_FAILED,),),
                history: answered(await capture(CAPTURE_LAST_TOOLCHAIN_UPDATE,),),
              },
              { asked: [], },
            );
            expect(answer.notice,)
              .toContain('The daily update timer is off',);
            expect(answer.notice,)
              .toContain("The daily update's last run failed",);
            expect(answer.notice,)
              .toContain('systemctl --user enable --now toolchain-daily-update.timer',);
          },
        },),
        it({
          name: 'treats a run that is still going as no fault',
          fn: async () => {
            /**
             What a running timer, a fresh history and a run in progress give.
             */
            const answer = await stateFrom(
              {
                timerShow: answered(await capture(CAPTURE_TIMER_ENABLED,),),
                serviceShow: answered(await capture(CAPTURE_SERVICE_RUNNING,),),
                timespan: answered(await capture(CAPTURE_TIMESPAN_TWO_HOURS,),),
                history: answered(FRESH_HISTORY,),
              },
              { asked: [], },
            );
            expect(answer.notice,)
              .toBe('',);
          },
        },),
        it({
          name: 'treats a oneshot start that is still running as no fault',
          fn: async () => {
            /**
             What a running timer, a fresh history and a start under way give.
             */
            const answer = await stateFrom(
              {
                timerShow: answered(await capture(CAPTURE_TIMER_ENABLED,),),
                serviceShow: answered(SERVICE_STARTING,),
                timespan: answered(await capture(CAPTURE_TIMESPAN_TWO_HOURS,),),
                history: answered(FRESH_HISTORY,),
              },
              { asked: [], },
            );
            expect(answer.notice,)
              .toBe('',);
          },
        },),
        it({
          name: 'says the service has not run yet, and calls no fault',
          fn: async () => {
            /**
             What a running timer, a fresh history and a service that never ran give.
             */
            const answer = await stateFrom(
              {
                timerShow: answered(await capture(CAPTURE_TIMER_ENABLED,),),
                serviceShow: answered(await capture(CAPTURE_SERVICE_NEVER_RAN,),),
                timespan: answered(await capture(CAPTURE_TIMESPAN_TWO_HOURS,),),
                history: answered(FRESH_HISTORY,),
              },
              { asked: [], },
            );
            expect(answer.notice,)
              .toBe('The daily update service has not run yet, so no run of it is known here.',);
          },
        },),
        it({
          name: 'names the install command when the service unit itself is not installed',
          fn: async () => {
            /**
             What a machine holding the timer and no service unit gives.
             */
            const answer = await stateFrom(
              {
                timerShow: answered(await capture(CAPTURE_TIMER_ENABLED,),),
                serviceShow: answered(await capture(CAPTURE_SERVICE_NOT_INSTALLED,),),
                timespan: answered(await capture(CAPTURE_TIMESPAN_TWO_HOURS,),),
                history: answered(FRESH_HISTORY,),
              },
              { asked: [], },
            );
            expect(answer.notice,)
              .toBe(
              [
                "The daily update's service unit is not installed on this account, so the timer has nothing to start.",
                'Install it from the main checkout with: `pants --no-pantsd export-codegen //:chromapm.timer.install`',
              ].join('\n',),
              );
          },
        },),
        it({
          name: 'names what it could not read when the manager answers for the timer but not for the service',
          fn: async () => {
            /**
             What a timer the manager answered and a service it did not give.
             */
            const answer = await stateFrom(
              {
                timerShow: answered(await capture(CAPTURE_TIMER_ENABLED,),),
                serviceShow: failed(await capture(CAPTURE_MANAGER_UNREACHABLE,),),
                timespan: answered(await capture(CAPTURE_TIMESPAN_TWO_HOURS,),),
                history: answered(FRESH_HISTORY,),
              },
              { asked: [], },
            );
            expect(answer.notice,)
              .toBe(
              "The daily update's last run could not be read: Failed to connect to user scope bus via local transport: Argument list too long.",
              );
          },
        },),
        it({
          name: 'says the failed run with no exit time when the manager recorded none',
          fn: async () => {
            /**
             What a failed run the manager recorded no main process exit time for gives.
             */
            const answer = await stateFrom(
              {
                timerShow: answered(await capture(CAPTURE_TIMER_ENABLED,),),
                serviceShow: answered(SERVICE_FAILED_WITHOUT_EXIT_TIME,),
                timespan: answered(await capture(CAPTURE_TIMESPAN_TWO_HOURS,),),
                history: answered(FRESH_HISTORY,),
              },
              { asked: [], },
            );
            expect(answer.notice,)
              .toContain(
              'reports result resources with main process status 0, and no main process exit time was recorded for it.',
              );
          },
        },),
        it({
          name: 'says the failed run without a main process status when the manager printed none',
          fn: async () => {
            /**
             What a failed run the manager printed no status for gives.
             */
            const answer = await stateFrom(
              {
                timerShow: answered(await capture(CAPTURE_TIMER_ENABLED,),),
                serviceShow: answered(SERVICE_FAILED_WITHOUT_STATUS,),
                timespan: answered(await capture(CAPTURE_TIMESPAN_TWO_HOURS,),),
                history: answered(FRESH_HISTORY,),
              },
              { asked: [], },
            );
            expect(answer.notice,)
              .toContain('reports result exit-code, and that run ended Sat 2026-11-28 18:02:22 EST.',);
          },
        },),
        it({
          name: 'names the result it could not read for a failed run',
          fn: async () => {
            /**
             What a failed run the manager printed no result for gives.
             */
            const answer = await stateFrom(
              {
                timerShow: answered(await capture(CAPTURE_TIMER_ENABLED,),),
                serviceShow: answered(SERVICE_FAILED_WITHOUT_RESULT,),
                timespan: answered(await capture(CAPTURE_TIMESPAN_TWO_HOURS,),),
                history: answered(FRESH_HISTORY,),
              },
              { asked: [], },
            );
            expect(answer.notice,)
              .toContain('the service manager printed no result for the last run',);
          },
        },),
        it({
          name: 'names the journal it cannot read a failed run through when the manager printed no invocation',
          fn: async () => {
            /**
             What a failed run the manager printed no invocation for gives.
             */
            const answer = await stateFrom(
              {
                timerShow: answered(await capture(CAPTURE_TIMER_ENABLED,),),
                serviceShow: answered(SERVICE_FAILED_WITHOUT_INVOCATION,),
                timespan: answered(await capture(CAPTURE_TIMESPAN_TWO_HOURS,),),
                history: answered(FRESH_HISTORY,),
              },
              { asked: [], },
            );
            expect(answer.notice,)
              .toContain('the service manager printed no invocation for the last run',);
          },
        },),
        it({
          name: 'names what it could not read, and calls no fault, when no manager answers',
          fn: async () => {
            /**
             What an unreachable manager and the stale history give.
             */
            const answer = await stateFrom(
              {
                timerShow: failed(await capture(CAPTURE_MANAGER_UNREACHABLE,),),
                serviceShow: failed(await capture(CAPTURE_MANAGER_UNREACHABLE,),),
                history: answered(await capture(CAPTURE_LAST_TOOLCHAIN_UPDATE,),),
              },
              { asked: [], },
            );
            expect(answer.notice,)
              .toContain('could not be read',);
            expect(answer.notice,)
              .toContain('Failed to connect to user scope bus',);
            expect(answer.notice,)
              .toContain('not counted as a fault',);
            expect(answer.notice,)
              .not.toContain('Restore it with',);
          },
        },),
        it({
          name: 'names the install command, and calls no fault, when the units were never installed',
          fn: async () => {
            /**
             What a machine without the units gives.
             */
            const answer = await stateFrom(
              {
                timerShow: answered(await capture(CAPTURE_TIMER_NOT_INSTALLED,),),
                serviceShow: answered(await capture(CAPTURE_SERVICE_NOT_INSTALLED,),),
                history: answered(await capture(CAPTURE_LAST_TOOLCHAIN_UPDATE,),),
              },
              { asked: [], },
            );
            expect(answer.notice,)
              .toContain('not installed on this account',);
            expect(answer.notice,)
              .toContain('not counted as a fault',);
            expect(answer.notice,)
              .toContain('pants --no-pantsd export-codegen //:chromapm.timer.install',);
          },
        },),
        it({
          name: 'names the install command for a unit file that cannot be enabled',
          fn: async () => {
            /**
             What a static timer gives.
             */
            const answer = await stateFrom(
              {
                timerShow: answered(await capture(CAPTURE_TIMER_STATIC,),),
                serviceShow: answered(await capture(CAPTURE_SERVICE_SUCCEEDED,),),
                timespan: answered(await capture(CAPTURE_TIMESPAN_NONE,),),
                history: answered(await capture(CAPTURE_LAST_TOOLCHAIN_UPDATE,),),
              },
              { asked: [], },
            );
            expect(answer.notice,)
              .toContain('the timer unit static',);
            expect(answer.notice,)
              .toContain('pants --no-pantsd export-codegen //:chromapm.timer.install',);
          },
        },),
        it({
          name: 'says the lock could not be read when the history holds no daily update',
          fn: async () => {
            /**
             What a running timer and a history without a daily update give.
             */
            const answer = await stateFrom(
              {
                timerShow: answered(await capture(CAPTURE_TIMER_ENABLED,),),
                serviceShow: answered(await capture(CAPTURE_SERVICE_SUCCEEDED,),),
                timespan: answered(await capture(CAPTURE_TIMESPAN_TWO_HOURS,),),
                history: answered('',),
              },
              { asked: [], },
            );
            expect(answer.notice,)
              .toContain("toolchain lock's last daily update could not be read",);
          },
        },),
        it({
          name: 'says the period could not be read instead of calling a healthy timer stale',
          fn: async () => {
            /**
             What a weekday-only schedule gives even though the lock moved an hour ago.
             */
            const answer = await stateFrom(
              {
                timerShow: answered(WEEKDAYS_ONLY,),
                serviceShow: answered(await capture(CAPTURE_SERVICE_SUCCEEDED,),),
                timespan: answered(await capture(CAPTURE_TIMESPAN_NONE,),),
                history: answered(FRESH_HISTORY,),
              },
              { asked: [], },
            );
            expect(answer.notice,)
              .toContain('the period it allows could not be read',);
            expect(answer.notice,)
              .not.toContain('Restore it with',);
          },
        },),
      ],
    },),

    //endregion

    //region The reads behind the sentence

    describe({
      name: readDailyUpdateState.name,
      children: [
        it({
          name: 'asks the manager for the timer, then for the service, converts the unit delay with systemd, then reads the history',
          fn: async () => {
            /**
             The invocations this control scripted.
             */
            const asked: Asked = { asked: [], };
            await stateFrom(
              {
                timerShow: answered(await capture(CAPTURE_TIMER_ENABLED,),),
                serviceShow: answered(await capture(CAPTURE_SERVICE_SUCCEEDED,),),
                timespan: answered(await capture(CAPTURE_TIMESPAN_TWO_HOURS,),),
                history: answered(FRESH_HISTORY,),
              },
              asked,
            );
            expect(asked.asked,)
              .toEqual([
                `systemctl --user show ${TIMER_UNIT} --property=LoadState --property=UnitFileState --property=ActiveState --property=TimersCalendar --property=RandomizedDelayUSec --no-ask-password`,
                `systemctl --user show ${SERVICE_UNIT} --property=LoadState --property=ActiveState --property=Result --property=ExecMainStatus --property=ExecMainExitTimestamp --property=InvocationID --no-ask-password`,
                'systemd-analyze timespan 2h',
                `git -C /r log --max-count=1 --fixed-strings --grep=${TOOLCHAIN_UPDATE_SUBJECT} --format=%H %cI -- ${TOOLCHAIN_LOCK_FILE}`,
              ],);
          },
        },),
        it({
          name: 'reads the last run the manager reports failed as the failed run it is',
          fn: async () => {
            /**
             Everything the scripted reads gave.
             */
            const state = await readDailyUpdateState({
              run: scriptedRun(
                {
                  timerShow: answered(await capture(CAPTURE_TIMER_ENABLED,),),
                  serviceShow: answered(await capture(CAPTURE_SERVICE_FAILED,),),
                  timespan: answered(await capture(CAPTURE_TIMESPAN_TWO_HOURS,),),
                  history: answered(FRESH_HISTORY,),
                },
                { asked: [], },
              ),
              repository: '/r',
              now: NOW,
            },);
            expect(state.service,)
              .toEqual({
                kind: 'failed',
                result: 'exit-code',
                status: '1',
                endedAt: 'Sat 2026-11-28 18:02:22 EST',
                invocation: '50ebf7304ee743409a4f43d9a56cd821',
              },);
          },
        },),
        it({
          name: 'reads a timer that is enabled and active as one state',
          fn: async () => {
            /**
             Everything the scripted reads gave.
             */
            const state = await readDailyUpdateState({
              run: scriptedRun(
                {
                  timerShow: answered(await capture(CAPTURE_TIMER_ENABLED,),),
                  serviceShow: answered(await capture(CAPTURE_SERVICE_SUCCEEDED,),),
                  timespan: answered(await capture(CAPTURE_TIMESPAN_TWO_HOURS,),),
                  history: answered(FRESH_HISTORY,),
                },
                { asked: [], },
              ),
              repository: '/r',
              now: NOW,
            },);
            expect(state.timer,)
              .toEqual({
                kind: 'state',
                state: 'enabled',
                activeState: 'active',
                unitFileState: 'enabled',
              },);
          },
        },),
      ],
    },),

    //endregion

    //region The period, and the durations a person reads

    describe({
      name: humanDuration.name,
      children: [
        it({
          name: 'reads whole days and hours',
          fn: async () => {
            expect(humanDuration(93_600_000_000,),)
              .toBe('1 day 2 hours',);
          },
        },),
        it({
          name: 'reads hours and minutes under a day',
          fn: async () => {
            expect(humanDuration(5_400_000_000,),)
              .toBe('1 hour 30 minutes',);
          },
        },),
        it({
          name: 'reads minutes alone',
          fn: async () => {
            expect(humanDuration(300_000_000,),)
              .toBe('5 minutes',);
          },
        },),
        it({
          name: 'reads one whole day without a second unit',
          fn: async () => {
            expect(humanDuration(86_400_000_000,),)
              .toBe('1 day',);
          },
        },),
        it({
          name: 'reads less than a minute as less than a minute',
          fn: async () => {
            expect(humanDuration(30_000_000,),)
              .toBe('less than a minute',);
          },
        },),
      ],
    },),

    //endregion

    //region Reading the checkout the timer updates

    describe({
      name: mainCheckoutOf.name,
      children: [
        it({
          name: 'answers the main checkout for a linked worktree',
          fn: async () => {
            await using scratch = await makeScratchFolder('main-checkout-worktree-',);
            /**
             The main checkout the worktree belongs to.
             */
            const main = join(scratch.path, 'main',);
            /**
             The linked worktree, which carries a pointer file instead of a git directory.
             */
            const worktree = join(scratch.path, 'worktree',);
            await mkdir(join(main, '.git', 'worktrees', 'wt',), { recursive: true, },);
            await mkdir(worktree, { recursive: true, },);
            await writeFile(
              join(worktree, '.git',),
              `gitdir: ${join(main, '.git', 'worktrees', 'wt',)}\n`,
            );
            expect(await mainCheckoutOf({ start: worktree, },),)
              .toBe(main,);
          },
        },),
        it({
          name: 'answers the main checkout itself for a folder inside it',
          fn: async () => {
            await using scratch = await makeScratchFolder('main-checkout-inside-',);
            /**
             The main checkout.
             */
            const main = join(scratch.path, 'main',);
            await mkdir(join(main, '.git',), { recursive: true, },);
            expect(await mainCheckoutOf({ start: join(main, 'package',), },),)
              .toBe(main,);
          },
        },),
        it({
          name: 'answers the start itself when no git entry is met',
          fn: async () => {
            await using scratch = await makeScratchFolder('main-checkout-none-',);
            /**
             A folder with no checkout above it inside the scratch root.
             */
            const plain = join(scratch.path, 'plain',);
            await mkdir(plain, { recursive: true, },);
            expect(await mainCheckoutOf({ start: plain, },),)
              .toBe(plain,);
          },
        },),
      ],
    },),

    //endregion

    //region The bound

    describe({
      name: 'READ_TIMEOUT_MS',
      children: [
        it({
          name: 'bounds every read, so a session start cannot wait forever',
          fn: async () => {
            expect(READ_TIMEOUT_MS,)
              .toBeLessThanOrEqual(30_000,);
          },
        },),
      ],
    },),

    //endregion
  ],
},);
