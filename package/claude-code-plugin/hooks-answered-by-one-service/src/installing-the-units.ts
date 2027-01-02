/**
 The install step of the hooks service's three units: writing them where they differ, verifying them, making the manager let go of an
 older copy, and enabling and starting the socket without a reload of the manager.

 @module
 */

import {
  type HeldUnits,
  complaintOf,
  heldUnits,
  resetTheLastRun,
  runOrExplain,
  stopTheUnit,
  theLingeringAnswerOf,
  theOlderWordsSentence,
  waitForTheManagerToLetGo,
  type RunCommand,
  writeFileOnlyWhenItDiffers,
} from '@monochromatic-dev/installing-a-user-unit-core-ts/ts';
import {
  mkdir,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  ALERT_UNIT_NAME,
  CLAUDE_CODE_SETTINGS_LINES,
  SERVICE_BASE_URL,
  SERVICE_UNIT_NAME,
  SOCKET_UNIT_NAME,
  serviceBundleOf,
} from './service-units.ts';
import type {
  InstallStep,
} from './what-a-step-of-the-hooks-service-is-given.ts';

/**
 Makes the manager let go of any copy of the two main units it holds, so the files just written are the ones it reads when it
 next loads them.

 @param held - what the manager held before any of these steps

 @param run - how a command is run

 @returns what the manager still holds when the wait ran out

 @example
 ```ts
 const stillHeld = await letGoOfAnyCopyTheManagerHolds({ held, run, },);
 ```
 */
async function letGoOfAnyCopyTheManagerHolds({
  held,
  run,
}: {
  readonly held: HeldUnits;
  readonly run: RunCommand;
},): Promise<HeldUnits> {
  /**
   The lines the manager listed for the units it held.
   */
  const { lines, } = held;
  if (lines.length === 0) {
    return held;
  }
  await resetTheLastRun({
    run,
    unitName: SERVICE_UNIT_NAME,
  },);
  await resetTheLastRun({
    run,
    unitName: SOCKET_UNIT_NAME,
  },);
  await stopTheUnit({
    run,
    unitName: SERVICE_UNIT_NAME,
  },);
  await stopTheUnit({
    run,
    unitName: SOCKET_UNIT_NAME,
  },);
  return await waitForTheManagerToLetGo({
    unitNames: [
      SOCKET_UNIT_NAME,
      SERVICE_UNIT_NAME,
    ],
    run,
  },);
}

/**
 Writes the three units where they differ, verifies them, makes the manager let go of an older copy, and enables and starts the
 socket.

 Nothing here reloads the manager: a manager that holds nothing of these units reads the files as they were written, and one that
 holds an older copy is asked to let go of it. A manager that will not let go is one where another loaded unit references the
 copy it holds; the socket is then started again on the words the manager holds, and the report says what runs and when the
 written files are read.

 @param unitDirectory - the folder the account's units are written into

 @param repository - the checkout the units name

 @param units - the text of each unit, by its file name

 @param run - how a command is run

 @param report - where the step's lines go

 @returns zero when the socket was enabled and started on the files this command wrote, and one when a step failed or the
 manager still runs an older copy, after the report said what runs and when the files are read

 @throws Error when a unit file cannot be written

 @example
 ```ts
 process.exitCode = await installTheUnits({ unitDirectory, repository, units, run, report, },);
 ```
 */
export async function installTheUnits({
  unitDirectory,
  repository,
  units,
  run,
  report,
}: InstallStep,): Promise<number> {
  await mkdir(
    unitDirectory,
    { recursive: true, },
  );
  /**
   The files' paths, in the order the units are verified.
   */
  const files = [...units.keys(),].map(function pathOf(unitName,) {
    return join(
      unitDirectory,
      unitName,
    );
  },);
  for (const [unitName, text,] of units) {
    // Each file is compared with what it should hold, so an install that changes nothing leaves its times and watchers alone.
    // oxlint-disable-next-line eslint/no-await-in-loop -- three files are written one after another and each compare needs its read before its write
    await writeFileOnlyWhenItDiffers({
      path: join(
        unitDirectory,
        unitName,
      ),
      text,
    },);
  }
  /**
   What a failure before the manager is asked to change anything leaves standing: the files are written, and no unit of the account
   was started or stopped.
   */
  const state = `the units are written in ${unitDirectory} and no unit was started or stopped`;
  /**
   Whether the manager found the three units usable.
   */
  const verified = await runOrExplain({
    program: 'systemd-analyze',
    words: [
      '--user',
      'verify',
      ...files,
    ],
    step: 'the unit verification',
    state,
    run,
    report,
  },);
  if (verified.status !== 0) {
    return 1;
  }
  /**
   The units the manager holds before this install, which are the copies it read before the files were written.
   */
  const held = await heldUnits({
    unitNames: [
      SOCKET_UNIT_NAME,
      SERVICE_UNIT_NAME,
    ],
    run,
  },);
  /**
   What the manager's answer about the units it holds was.
   */
  const { answered: heldAnswer, } = held;
  if (heldAnswer.status !== 0) {
    report(`the question which units the manager holds failed, so ${state}: ${complaintOf({ answered: heldAnswer, },)}`,);
    return 1;
  }
  /**
   What the manager still holds once it was asked to let go of it.
   */
  const stillHeld = await letGoOfAnyCopyTheManagerHolds({
    held,
    run,
  },);
  /**
   The lines the manager still listed for the units it holds.
   */
  const stillHeldLines = stillHeld.lines;
  if (stillHeldLines.length > 0) {
    /**
     Whether the account lingers, which decides whether a login reads the files again or only a boot does.
     */
    const lingering = await theLingeringAnswerOf({ run, },);
    /**
     What starting the socket again answered.
     */
    const restarted = await runOrExplain({
      program: 'systemctl',
      words: [
        '--user',
        '--no-ask-password',
        'start',
        SOCKET_UNIT_NAME,
      ],
      step: `the start of ${SOCKET_UNIT_NAME} with the words the manager holds`,
      state: 'the socket is stopped and the manager runs the words it read before this install wrote the files, so no question'
        + ' of Claude Code reaches the service until you start it',
      run,
      report,
    },);
    if (restarted.status !== 0) {
      return 1;
    }
    report(
      theOlderWordsSentence({
        runs: {
          now: 'the socket runs again, with the OLDER words the manager holds as it read them',
          consequence: 'questions of Claude Code reach the hooks service as the manager read its units',
          written: 'the files this install wrote are read',
        },
        heldLines: stillHeldLines,
        lingering,
      },),
    );
    return 1;
  }
  /**
   What enabling and starting the socket answered.
   */
  const enabled = await runOrExplain({
    program: 'systemctl',
    words: [
      '--user',
      '--no-ask-password',
      'enable',
      '--no-reload',
      '--now',
      SOCKET_UNIT_NAME,
    ],
    step: `the enable of ${SOCKET_UNIT_NAME}`,
    state: `the units are written in ${unitDirectory} and ${SOCKET_UNIT_NAME} is stopped, so no question of Claude Code`
      + ` reaches the service until you start it with \`systemctl --user start ${SOCKET_UNIT_NAME}\``,
    run,
    report,
  },);
  if (enabled.status !== 0) {
    return 1;
  }
  /**
   The bundle the service runs.
   */
  const bundle = serviceBundleOf({ repository, },);
  report(
    `installed ${SOCKET_UNIT_NAME}, ${SERVICE_UNIT_NAME} and ${ALERT_UNIT_NAME} in ${unitDirectory}, and enabled and started`
      + ` ${SOCKET_UNIT_NAME}: systemd starts ${bundle} on the first question of Claude Code after login, and a failed start`
      + ' shows a desktop notification whose journal line the notification names',
  );
  report(`Claude Code reaches the service at ${SERVICE_BASE_URL}/guardrail and ${SERVICE_BASE_URL}/bash-output-filter.`
    + ' Put these lines in the handler of each of its three hooks under bash-output-filter in ~/.claude/settings.json:',);
  for (const line of CLAUDE_CODE_SETTINGS_LINES.split('\n',)) {
    report(line,);
  }
  return 0;
}
