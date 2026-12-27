/**
 The reload-free enable of the daily update timer: asks what the manager holds, clears the service's last run and stops only the timer
 when it holds a copy, waits for the manager to let go, and enables with `--no-reload --now`. A manager that keeps its copy has the timer
 started again when it ran before, and the sentence says which copy runs and when the written files count. A running pass's service is
 never stopped or cut.

 @module
 */

import {
  absentUnit,
  COMMAND_MILLISECONDS,
  complaintOf,
  heldUnits,
  resetTheLastRun,
  runOrExplain,
  type RunCommand,
  stopTheUnit,
  theLingeringAnswerOf,
  theOlderWordsSentence,
  waitForTheManagerToLetGo,
} from '@monochromatic-dev/installing-a-user-unit-core-ts/ts';

import {
  type InstallReport,
  startTimer,
  timerWasActive,
} from './daily-update-timer-install-commands.ts';
import {
  SERVICE_UNIT_NAME,
  TIMER_ENABLE_COMMAND,
  TIMER_UNIT_NAME,
} from './daily-update-timer-install-units.ts';

/**
 What enabling the timer leaves, which is the process exit code of the install.

 @param unitDirectory - folder the rendered units were written to

 @param run - how every manager command is run, which a control scripts

 @param report - where every line goes, which a control collects

 @returns zero when the manager reads the files this install wrote and the timer runs, and one when a step failed or the manager kept
 an older copy after the report said what stands

 @example
 ```ts
 const code = await enableTimerWithManager({ unitDirectory: '/u', run, report, },);
 ```
 */
export async function enableTimerWithManager({
  unitDirectory,
  run,
  report,
}: {
  readonly unitDirectory: string;
  readonly run: RunCommand;
  readonly report: InstallReport;
},): Promise<number> {
  /**
   What a failure before any manager command leaves standing, which is the files written and no unit started or stopped.
   */
  const untouchedState = `the units are written in ${unitDirectory} and no unit was started or stopped, so the timer is as it was found`;
  /**
   The two units this install writes and asks the manager about.
   */
  const unitNames: readonly string[] = [
    SERVICE_UNIT_NAME,
    TIMER_UNIT_NAME,
  ];
  /**
   The units the manager holds before this install, which are the copies it read before the files were written: a unit it holds at all
   is one it will run as it read it, and a unit it holds nothing of is read from the file when it is next needed.
   */
  const held = await heldUnits({
    unitNames,
    run,
  },);
  /**
   What the manager answered and the lines of units it listed.
   */
  const {
    answered: heldAnswer,
    lines: heldLines,
  } = held;
  if (heldAnswer.status !== 0) {
    report(`${untouchedState}: the question which units the manager holds failed with ${
      complaintOf({ answered: heldAnswer, },)
    }`,);
    return 1;
  }
  /**
   Whether the timer was active before this install touched it, which it has to be again afterwards, also after a failure in the middle.
   */
  const timerRanBefore = timerWasActive({ heldLines, },);
  if (heldLines.length > 0) {
    /**
     What clearing the service's last run answered.
     */
    const reset = await resetTheLastRun({
      run,
      unitName: SERVICE_UNIT_NAME,
    },);
    if ((reset.status !== 0) && (!absentUnit(complaintOf({ answered: reset, },),))) {
      report(`${untouchedState}: clearing the last run of ${SERVICE_UNIT_NAME} failed with ${
        complaintOf({ answered: reset, },)
      }`,);
      return 1;
    }
    // Only the timer is stopped: a pass of the daily update that is running is never stopped or cut, and stopping the timer leaves the
    // service it started running.
    /**
     What stopping the timer answered.
     */
    const stopped = await stopTheUnit({
      run,
      unitName: TIMER_UNIT_NAME,
    },);
    if ((stopped.status !== 0) && (!absentUnit(complaintOf({ answered: stopped, },),))) {
      /**
       What starting the timer again answered, when it ran before.
       */
      const restarted = timerRanBefore ? await startTimer({ run, },) : undefined;
      /**
       Whether the timer runs again after the failed stop, which is nothing to do when it did not run before.
       */
      const runsAgain = (!timerRanBefore) || ((restarted !== undefined) && (restarted.status === 0));
      /**
       Why starting the timer again failed, which stands between the stop refusal and the state.
       */
      const restartProblem = ((restarted !== undefined) && (restarted.status !== 0))
        ? `, and starting it again failed too (${complaintOf({ answered: restarted, },)})`
        : '';
      report(
        runsAgain
          ? `${timerRanBefore ? `stopping ${TIMER_UNIT_NAME} failed, so it was started again and keeps running` : `stopping ${TIMER_UNIT_NAME} failed`}: ${
            complaintOf({ answered: stopped, },)
          }`
          : `stopping ${TIMER_UNIT_NAME} failed${restartProblem}, so the units are written in ${unitDirectory} and no pass runs by timer until you start it with \`systemctl --user start ${TIMER_UNIT_NAME}\`: ${
            complaintOf({ answered: stopped, },)
          }`,
      );
      return 1;
    }
    /**
     What the manager still holds once it was asked to let go, which is empty when it let go of both units.
     */
    const stillHeld = await waitForTheManagerToLetGo({
      unitNames,
      run,
    },);
    /**
     What that question answered and what the manager still listed.
     */
    const {
      answered: stillHeldAnswer,
      lines: stillHeldLines,
    } = stillHeld;
    if (stillHeldAnswer.status !== 0) {
      /**
       What starting the timer again answered, when it ran before.
       */
      const restarted = timerRanBefore ? await startTimer({ run, },) : undefined;
      /**
       Whether the timer runs again, which is nothing to do when it did not run before.
       */
      const runsAgain = (!timerRanBefore) || ((restarted !== undefined) && (restarted.status === 0));
      if ((restarted !== undefined) && (restarted.status !== 0)) {
        report(
          `starting ${TIMER_UNIT_NAME} again failed, so no pass runs by timer until you start it with \`systemctl --user start ${TIMER_UNIT_NAME}\`: ${
            complaintOf({ answered: restarted, },)
          }`,
        );
      }
      report(
        `the question which units the manager holds failed while waiting for it to let go, so the units are written in ${unitDirectory}${
          timerRanBefore ? (runsAgain ? ` and ${TIMER_UNIT_NAME} was started again` : '') : ''
        }: ${complaintOf({ answered: stillHeldAnswer, },)}`,
      );
      return 1;
    }
    if (stillHeldLines.length > 0) {
      // The manager keeps the copies it read: no step of this command makes it read a file it already holds. When the timer ran
      // before, start it again so the machine is never worse than this install found it; the start runs the words the manager holds.
      /**
       Whether the account lingers, which decides whether a login reads the files again or only a boot does.
       */
      const lingering = await theLingeringAnswerOf({ run, },);
      if (timerRanBefore) {
        if ((await runOrExplain({
          program: 'systemctl',
          words: [
            '--user',
            '--no-ask-password',
            'start',
            TIMER_UNIT_NAME,
          ],
          step: `the start of ${TIMER_UNIT_NAME} with the words the manager holds`,
          state: `the timer is stopped and the manager runs the words it read before this install wrote the files, so no pass runs`
            + ' by timer until you start it',
          run,
          report,
        },)).status !== 0) {
          return 1;
        }
        report(
          theOlderWordsSentence({
            runs: {
              now: 'the timer runs again, with the OLDER words the manager holds as it read them',
              consequence: 'the old timer goes on working and a pass still runs each day under those words until then',
              written: 'the files this install wrote are read',
            },
            heldLines: stillHeldLines,
            lingering,
          },),
        );
        return 1;
      }
      report(
        theOlderWordsSentence({
          runs: {
            now: 'the timer was not running before, so this command did not enable it, because the manager holds OLDER words as it'
              + ' read them',
            consequence: 'no pass runs by timer until you run this command again',
            written: 'the files this install wrote are read',
          },
          heldLines: stillHeldLines,
          lingering,
        },),
      );
      return 1;
    }
  }
  // The enable writes the symlink a new manager reads with every other unit file, and starts the timer for this session; `--no-reload`
  // is what keeps it from reloading the manager to hear about the symlink it just wrote.
  /**
   What enabling the timer answered.
   */
  const enabled = await run({
    command: 'systemctl',
    words: [
      '--user',
      '--no-ask-password',
      'enable',
      '--no-reload',
      '--now',
      TIMER_UNIT_NAME,
    ],
    timeoutMilliseconds: COMMAND_MILLISECONDS,
  },);
  if (enabled.status !== 0) {
    if (timerRanBefore) {
      /**
       What starting the timer again after the failed enable answered.
       */
      const restarted = await startTimer({ run, },);
      report(
        restarted.status === 0
          ? `the enable of ${TIMER_UNIT_NAME} failed, so ${TIMER_UNIT_NAME} was started again and keeps running: ${
            complaintOf({ answered: enabled, },)
          }`
          : `the enable of ${TIMER_UNIT_NAME} failed and starting ${TIMER_UNIT_NAME} again failed too, so the units are written in ${unitDirectory} and no pass runs by timer until you start it with \`systemctl --user start ${TIMER_UNIT_NAME}\`: ${
            complaintOf({ answered: enabled, },)
          }; then ${complaintOf({ answered: restarted, },)}`,
      );
      return 1;
    }
    report(
      `the enable of ${TIMER_UNIT_NAME} failed, so the units are written in ${unitDirectory} and the timer is not enabled, so no pass`
        + ` runs by timer until you run ${TIMER_ENABLE_COMMAND}: ${complaintOf({ answered: enabled, },)}`,
    );
    return 1;
  }
  report(
    `installed ${SERVICE_UNIT_NAME} and ${TIMER_UNIT_NAME} in ${unitDirectory}, and enabled and started ${TIMER_UNIT_NAME} without a`
      + ' reload: the manager holds the files this install wrote, and the timer starts a pass each day',
  );
  return 0;
}
