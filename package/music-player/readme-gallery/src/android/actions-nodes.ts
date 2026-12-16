/**
 Gestures on one control of the Android app.

 @module
 */

import { logger, } from '@monochromatic-dev/logger-core/ts';

import {
  type AdbTarget,
  adbShell,
  type UiNode,
} from './driver.ts';
import { LONG_PRESS_MS, } from './paths.ts';

/**
 Presses and holds one control, which is how a person opens a row's menu.

 @param adb - the target that reaches the emulator

 @param node - the control to hold

 @param sessionLabel - the session's label, which a failure names

 @example
 ```ts
 await longPressNode({ adb, node, sessionLabel: 'fold-cover-light', },);
 ```
 */
export async function longPressNode(
  {
    adb,
    node,
    sessionLabel,
  }: {
    readonly adb: AdbTarget;
    readonly node: UiNode;
    readonly sessionLabel: string;
  },
): Promise<void> {
  logger.debug(`session ${sessionLabel}: holding "${node.text === '' ? node.description : node.text}"`,);
  /**
   The point the press holds, at the control's centre.
   */
  const centre = {
    x: String(
      Math.round(
        (node.rect
          .left
          + node.rect
            .right) / 2,
      ),
    ),
    y: String(
      Math.round(
        (node.rect
          .top
          + node.rect
            .bottom) / 2,
      ),
    ),
  };
  await adbShell({
    target: adb,
    args: [
      'input',
      'swipe',
      centre.x,
      centre.y,
      centre.x,
      centre.y,
      String(LONG_PRESS_MS,),
    ],
  },);
}

/**
 Taps the middle of one control.

 @param adb - the target that reaches the emulator

 @param node - the control to tap

 @example
 ```ts
 await tapNode({ adb, node, },);
 ```
 */
export async function tapNode(
  {
    adb,
    node,
  }: {
    readonly adb: AdbTarget;
    readonly node: UiNode;
  },
): Promise<void> {
  await adbShell({
    target: adb,
    args: [
      'input',
      'tap',
      String(Math.round((node.rect
        .left
        + node.rect
          .right) / 2,),),
      String(Math.round((node.rect
        .top
        + node.rect
          .bottom) / 2,),),
    ],
  },);
}
