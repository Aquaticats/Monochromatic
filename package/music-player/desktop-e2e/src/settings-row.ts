/**
 Moves the keyboard to a row of the Settings list by the row's name, which the app reports in its state lines, so a row
 added to the list moves no check onto its neighbour.

 @example
 ```ts
 import { moveToSettingsRow, } from './settings-row.ts';

 await moveToSettingsRow({ session, row: 'memory', },);
 ```

 @packageDocumentation
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { tapKey, } from './actions.ts';
import { expect, } from './errors.ts';
import { numbersBelow, } from './numbers-below.ts';
import { pollUntil, } from './poll.ts';
import { press, } from './press.ts';
import type { Session, } from './session.ts';
import type { UiState, } from './ui-state.ts';

/**
 How long the list is given to move its keyboard position after End, in milliseconds: End on the last row moves nothing
 and writes no state line, so it is waited out instead of waited for.
 */
const END_SETTLE_MS = 250;

/**
 Most rows a walk up the list passes before it gives up, far above what the list holds.
 */
const MOST_ROWS = 40;

/**
 How many times the state is looked at for the list to report its row after it got the keyboard.
 */
const REPORT_LOOKS = 100;

/**
 Pause between two of those looks.
 */
const REPORT_LOOK_PAUSE_MS = 40;

/**
 The names the app gives the Settings rows that are not templates.
 */
export type SettingsRow = 'auto-play' | 'invert-theme' | 'licenses' | 'memory' | 'permissions' | 'text-size';

/**
 Moves the keyboard of the Settings list, which must hold it, to the row of a name: End, then up one row at a time until
 the app reports that name. Coming from the end passes no template row, so the walk selects no template and the page beside
 a wide list stays.

 @param row - name of the wanted row

 @param session - the running launch, with the Settings list holding the keyboard

 @returns the state that reports the keyboard on the row

 @throws CheckFailureError when the list reports no row, or an Up moves nothing before the name is reached

 @example
 ```ts
 await moveToSettingsRow({ session, row: 'auto-play', },);
 ```
 */
export async function moveToSettingsRow(
  {
    row,
    session,
  }: {
    readonly row: SettingsRow;
    readonly session: Session;
  },
): Promise<UiState> {
  /**
   Whether the list reports the row its keyboard is on.
   */
  const reported = await pollUntil({
    attempts: REPORT_LOOKS,
    intervalMs: REPORT_LOOK_PAUSE_MS,
    order: 'check-then-wait',
    check: async function listReportsItsRow(): Promise<boolean> {
      return (await session.last()).settings_row !== '';
    },
  },);
  expect({
    condition: reported,
    message: `the Settings list reported no row to move from toward ${row}`,
  },);

  await session.tap('end',);
  await wait(END_SETTLE_MS,);

  /**
   The latest state, moved on by each press.
   */
  let state = await session.last();
  for (const _step of numbersBelow(MOST_ROWS,)) {
    if (state.settings_row === row)
      return state;
    /**
     The row before this Up.
     */
    const from = state.settings_row;
    // oxlint-disable-next-line eslint/no-await-in-loop -- each row's name decides whether another Up is sent
    state = await press({
      session,
      act: tapKey('up',),
      until: function movedUp(next: UiState,): boolean {
        return (next.settings_row !== '') && (next.settings_row !== from);
      },
      what: `Up from the Settings row ${from} on the way to ${row}`,
    },);
  }
  expect({
    condition: false,
    message: `no Settings row named ${row} within ${MOST_ROWS} rows`,
  },);
  return state;
}
