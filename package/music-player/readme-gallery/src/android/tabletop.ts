/**
 The check a tabletop session makes of the app it drives: does the installed build draw the hinge band E3 adds?

 E3 keeps every row's text off the hinge band, and its own reading of the fold is what the app logs. A build without E3
 logs no band, and a session that shot it would show a layout the README does not describe, so the check fails the run
 instead of shooting the frame.

 The check reads the app's own log after the session has started it, rather than starting the app itself: a second
 start would need a second posture command, and the emulator's console commits the half-opened state once per boot, so
 a second `emu posture 2` leaves the platform reporting the fully opened state.

 @example
 ```ts
 import { expectTabletopBand, } from './tabletop.ts';

 await expectTabletopBand({ adb, sessionLabel: 'fold-tabletop-light', },);
 ```

 @packageDocumentation
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { expect, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

import {
  type AdbTarget,
  adbShell,
} from './driver.ts';
import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import {
  CREASE_SETTLE_MS,
  LABEL_DUMPED_NODES,
  TABLETOP_MARKER,
} from './paths.ts';

/**
 Proves the app on screen draws the tabletop hinge band, by reading the crease line it logs.

 @param adb - the target that reaches the emulator

 @param sessionLabel - the session's label, which a failure names

 @throws CheckFailureError when the app logs no hinge band, which means the installed build has no E3

 @example
 ```ts
 await expectTabletopBand({ adb, sessionLabel: 'fold-tabletop-light', },);
 ```
 */
export async function expectTabletopBand(
  {
    adb,
    sessionLabel,
  }: {
    readonly adb: AdbTarget;
    readonly sessionLabel: string;
  },
): Promise<void> {
  await wait(CREASE_SETTLE_MS,);
  /**
   What the app logged about the crease since the session cleared its log.
   */
  const log = await adbShell({
    target: adb,
    args: [
      'logcat',
      '-d',
      '-s',
      'PlayerCrease',
    ],
  },);
  /**
   The crease line the app logged, which names the band's own pixels so a reader can judge the frame against it.
   */
  const crease = log
    .split('\n',)
    .filter(function holdsMarker(line,): boolean {
      return line.includes(TABLETOP_MARKER,);
    },)
    .join('\n',);
  tagged({
    tag: expectTabletopBand.name,
    l: logger,
  },)
    .info(`session ${sessionLabel}: the app logged ${crease}`,);
  expect({
    condition: log.includes(TABLETOP_MARKER,),
    message: `session ${sessionLabel}: the app logged no "${TABLETOP_MARKER}", so the installed build draws no hinge `
      + `band; build it from a tree that holds E3. What the crease tag logged: ${
        log.slice(
          0,
          LABEL_DUMPED_NODES,
        )
      }`,
  },);
}
