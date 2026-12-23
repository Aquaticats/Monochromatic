/**
 Moving the guest's mouse where a viewer can follow it, and clicking.
 */

import {
  type PointerEvent,
  LIMITS,
} from './host.ts';

/**
 Point of the guest's screen in pixels from its top left corner.
 */
export type ScreenPoint = {
  readonly x: number;
  readonly y: number;
};

/**
 Mouse events that put the pointer on one point of the screen.

 @param x - pixels from the left edge

 @param y - pixels from the top edge

 @returns both axis events, scaled to the range of QEMU's absolute pointer

 @internal
 */
export function pointerEventsAt({
  x,
  y,
}: ScreenPoint,): readonly PointerEvent[] {
  return [
    {
      type: 'abs',
      data: {
        axis: 'x',
        value: Math.round((x / LIMITS.screenWidth) * LIMITS.pointerAxisMaximum,),
      },
    },
    {
      type: 'abs',
      data: {
        axis: 'y',
        value: Math.round((y / LIMITS.screenHeight) * LIMITS.pointerAxisMaximum,),
      },
    },
  ];
}

/**
 Points the pointer passes on its straight way, the last one being the target.

 @param from - point where the pointer stands

 @param to - point where the pointer ends

 @returns evenly spaced points after the start

 @internal
 */
export function pointerPath({
  from,
  to,
}: {
  readonly from: ScreenPoint;
  readonly to: ScreenPoint;
},): readonly ScreenPoint[] {
  return Array.from(
    { length: LIMITS.pointerMoves, },
    function pointAfter(
      _,
      index,
    ): ScreenPoint {
      /**
       Steps behind the pointer at this point.
       */
      const steps = index + 1;
      return {
        x: from.x + (((to.x - from.x) * steps) / LIMITS.pointerMoves),
        y: from.y + (((to.y - from.y) * steps) / LIMITS.pointerMoves),
      };
    },
  );
}
