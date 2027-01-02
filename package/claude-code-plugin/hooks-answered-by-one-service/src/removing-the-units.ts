/**
 The removal step of the hooks service's three units: disabling the socket, stopping the service and the socket, removing the files,
 and reporting what the manager still holds.

 @module
 */

import {
  COMMAND_MILLISECONDS,
  absentUnit,
  complaintOf,
  resetTheLastRun,
  runOrExplain,
  stopTheUnit,
  theManagerStillHoldsThese,
  waitForTheManagerToLetGo,
} from '@monochromatic-dev/installing-a-user-unit-core-ts/ts';
import {
  rm,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  ALERT_UNIT_NAME,
  SERVICE_BASE_URL,
  SERVICE_UNIT_NAME,
  SOCKET_UNIT_NAME,
} from './service-units.ts';
import type {
  RemovalStep,
} from './what-a-step-of-the-hooks-service-is-given.ts';

/**
 Stops the socket and the service and removes the three unit files, and says what stands when it is done.

 A service run that is going is stopped too, because the socket alone does not end the service it started. The files are removed
 even when the manager refuses to stop or disable a unit, because a unit that refused to stop is no reason to leave its file
 behind.

 @param unitDirectory - the folder the account's units are removed from

 @param unitNames - the names of the units to remove

 @param run - how a command is run

 @param report - where the step's lines go

 @returns zero when the files are gone and the manager let go of the units, and one when a step failed or it still holds one of
 them, after the report said so

 @example
 ```ts
 process.exitCode = await uninstallTheUnits({ unitDirectory, unitNames, run, report, },);
 ```
 */
export async function uninstallTheUnits({
  unitDirectory,
  unitNames,
  run,
  report,
}: RemovalStep,): Promise<number> {
  /**
   What the manager says the socket's enablement is, which a unit that was never installed answers with `not-found`.
   */
  const enabled = await run({
    command: 'systemctl',
    words: [
      '--user',
      '--no-ask-password',
      'is-enabled',
      SOCKET_UNIT_NAME,
    ],
    timeoutMilliseconds: COMMAND_MILLISECONDS,
  },);
  /**
   The one word of that answer.
   */
  const enabledWord = enabled.stdout
    .trim();
  /**
   Whether the manager answered about a unit file that is there, which is the only case a disable has anything to undo.
   */
  const enabledSomewhere = (enabled.status === 0) || (enabledWord === 'disabled');
  await resetTheLastRun({
    run,
    unitName: SERVICE_UNIT_NAME,
  },);
  await resetTheLastRun({
    run,
    unitName: SOCKET_UNIT_NAME,
  },);
  /**
   Whether the disable of the socket was refused.
   */
  const disableRefused = enabledSomewhere
    ? (await runOrExplain({
      program: 'systemctl',
      words: [
        '--user',
        '--no-ask-password',
        'disable',
        '--no-reload',
        '--now',
        SOCKET_UNIT_NAME,
      ],
      step: `the disable of ${SOCKET_UNIT_NAME}`,
      state: 'the units are still in place',
      run,
      report,
    },)).status !== 0
    : false;
  /**
   What the explicit stop of the service answered, which a manager that never loaded the service refuses as not loaded.
   */
  const stoppedService = await stopTheUnit({
    run,
    unitName: SERVICE_UNIT_NAME,
  },);
  /**
   Whether the service stop failed for a reason other than the service not being loaded.
   */
  const stopRefused = (stoppedService.status !== 0)
    && (!absentUnit(complaintOf({ answered: stoppedService, },),));
  if (stopRefused) {
    report(
      `the stop of ${SERVICE_UNIT_NAME} failed, so the service may still answer on ${SERVICE_BASE_URL} until the manager ends it:`
        + ` ${complaintOf({ answered: stoppedService, },)}`,
    );
  }
  await Promise.all(unitNames.map(async function removeOne(unitName,) {
    // A file that is not there is the state a removal wants, so the refusal of a missing path is the one this ignores.
    await rm(
      join(
        unitDirectory,
        unitName,
      ),
      { force: true, },
    );
  },),);
  /**
   What the manager holds after the files are gone, which is what a person meets until it lets go of that copy.
   */
  const stillHeld = await waitForTheManagerToLetGo({
    unitNames: [
      SOCKET_UNIT_NAME,
      SERVICE_UNIT_NAME,
    ],
    run,
  },);
  /**
   The lines the manager still listed for the units whose files are gone.
   */
  const stillHeldLines = stillHeld.lines;
  if (stillHeldLines.length > 0) {
    report(theManagerStillHoldsThese({ heldLines: stillHeldLines, },),);
    return 1;
  }
  report(
    `removed ${SOCKET_UNIT_NAME}, ${SERVICE_UNIT_NAME} and ${ALERT_UNIT_NAME} from ${unitDirectory}:`
      + ' no question of Claude Code starts the hooks service there until --install is run again',
  );
  return (disableRefused || stopRefused) ? 1 : 0;
}
