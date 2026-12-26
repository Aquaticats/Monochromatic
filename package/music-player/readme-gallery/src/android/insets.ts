/**
 The rectangle a phone or foldable app really draws in: the display's own frame minus the status bar and the
 navigation bar the app pads for, read from the platform rather than typed as a number.

 The Android gallery crops those bars away because they can carry a carrier name, a clock and a battery state, and
 because the README shows what the app draws, not what the system draws over it. A display cutout taller than the
 status bar is not cropped on top, because the app draws behind it and begins at the status bar inset. Every device
 and every rotation reports its own bar sizes, so the numbers come from `dumpsys window` at capture time:
 `parseInsetsState` reads the `InsetsState` block of that dump, and `appContentRect` takes the status and
 navigation bar sources off the display frame.

 @example
 ```ts
 import { appContentRect, cropGeometry, parseInsetsState, } from './insets.ts';

 const state = parseInsetsState(dumpsysText,);
 cropGeometry(appContentRect(state,),); // '1080x2213+0+152'
 ```

 @packageDocumentation
 */

/**
 A rectangle in display pixels, with the edges the platform reports: `[left,top][right,bottom]`.
 */
export type PixelRect = {
  readonly bottom: number;
  readonly left: number;
  readonly right: number;
  readonly top: number;
};

/**
 The bars one display reports, and the display's own frame.

 A bar the display does not report, or one that is hidden, is absent: only a visible source takes space from the app.
 */
export type InsetsState = {
  readonly display: PixelRect;
  readonly displayCutout?: PixelRect;
  readonly navigationBars?: PixelRect;
  readonly statusBars?: PixelRect;
};

/**
 The `mDisplayFrame=Rect(x1, y1 - x2, y2)` line's four numbers.

 Regex rather than an index scan because the line carries a whole `Rect(...)` whose spacing the platform chose, and
 the pattern is anchored to that field name, runs over a 5 KB dump, and has no nested quantifier.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- a `Rect(...)` whose spacing the platform chose, read in one pass
const DISPLAY_FRAME_PATTERN = /mDisplayFrame=Rect\(\s*(?<left>-?\d+),\s*(?<top>-?\d+)\s*-\s*(?<right>-?\d+),\s*(?<bottom>-?\d+)\)/u;

/**
 One `InsetsSource` row of the dump: its type and the frame it occupies, in display pixels.

 `mSource=InsetsSource ...` rows are the per-window providers and carry the same text, so the pattern is anchored to
 the start of a line and skips a leading `mSource=`; it runs over one dump and has no nested quantifier.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed-format `dumpsys window` text, one source per line
const INSET_SOURCE_PATTERN = /^\s*(?:mSource=)?InsetsSource id=\S+ type=(?<type>\w+) frame=\[(?<x1>-?\d+),(?<y1>-?\d+)\]\[(?<x2>-?\d+),(?<y2>-?\d+)\] visible=(?<visible>true|false)/gmu;

/**
 The bar types that own screen space and can carry a system name, which the gallery crops away.
 */
const CROPPED_BAR_TYPES = [
  'statusBars',
  'displayCutout',
  'navigationBars',
] as const;

/**
 One bar type the crop removes.
 */
type CroppedBarType = typeof CROPPED_BAR_TYPES[number];

/**
 Tells whether a bar type is one the crop removes.

 @param type - the type name the platform printed

 @returns whether the crop removes that bar

 @example
 ```ts
 isCroppedBarType('statusBars',); // true
 ```
 */
function isCroppedBarType(type: string,): type is CroppedBarType {
  return (CROPPED_BAR_TYPES as readonly string[]).includes(type,);
}

/**
 Turns four edges into a rectangle.

 @param bottom - the rectangle's bottom edge

 @param left - the rectangle's left edge

 @param right - the rectangle's right edge

 @param top - the rectangle's top edge

 @returns the rectangle

 @example
 ```ts
 rectOf({ bottom: 152, left: 0, right: 1080, top: 0, },);
 ```
 */
function rectOf(
  {
    left,
    top,
    right,
    bottom,
  }: {
    readonly bottom: number;
    readonly left: number;
    readonly right: number;
    readonly top: number;
  },
): PixelRect {
  return {
    bottom,
    left,
    right,
    top,
  };
}

/**
 Reads the display frame and the three cropped bar frames out of a `dumpsys window` dump.

 The block read is the window manager's own `InsetsState`, which describes the display the shell is driving; every
 other part of the dump repeats the same sources per window and is ignored.

 @param dumpsys - the whole `dumpsys window` output, as the device printed it

 @returns the display frame and every bar of the three types that is visible

 @throws Error when the dump holds no `mDisplayFrame` line, which means the shape of the dump changed

 @example
 ```ts
 const state = parseInsetsState(await readFile('dumpsys-window-cover-2026-12-03.txt', 'utf8',),);
 state.display.right; // 1080
 ```
 */
export function parseInsetsState(dumpsys: string,): InsetsState {
  /**
   The display's own frame, from the first `mDisplayFrame` line the dump holds.
   */
  const frame = DISPLAY_FRAME_PATTERN.exec(dumpsys,);
  if ((frame === null) || (frame.groups === undefined))
    throw new Error('the dump holds no mDisplayFrame line, so the display frame cannot be read',);
  /**
   The display frame, as the platform printed it.
   */
  const display = rectOf({
    bottom: Number(frame.groups
      .bottom,),
    left: Number(frame.groups
      .left,),
    right: Number(frame.groups
      .right,),
    top: Number(frame.groups
      .top,),
  },);

  /**
   The first visible frame reported for each cropped bar type.
   */
  const bars: {
    displayCutout?: PixelRect;
    navigationBars?: PixelRect;
    statusBars?: PixelRect;
  } = {};
  for (const source of dumpsys.matchAll(INSET_SOURCE_PATTERN,)) {
    /**
     The source's own type, which says whether the gallery crops it, or the empty string when the row held none.
     */
    const type = source.groups
      ?.type
      ?? '';
    /**
     Whether this row is one of the three bar types the crop removes, read as a guard so no assertion is needed.
     */
    if (!isCroppedBarType(type,))
      continue;
    if (source.groups
      ?.visible
      !== 'true')
      continue;
    if (bars[type] !== undefined)
      continue;
    bars[type] = rectOf({
      bottom: Number(source.groups
        .y2,),
      left: Number(source.groups
        .x1,),
      right: Number(source.groups
        .x2,),
      top: Number(source.groups
        .y1,),
    },);
  }
  return {
    display,
    ...bars.displayCutout === undefined ? {} : { displayCutout: bars.displayCutout, },
    ...bars.navigationBars === undefined ? {} : { navigationBars: bars.navigationBars, },
    ...bars.statusBars === undefined ? {} : { statusBars: bars.statusBars, },
  };
}

/**
 Tells whether a bar lies along one edge of the display, which is how a bar takes space from the app.

 @param bar - the bar's frame

 @param display - the display's frame

 @param edge - the edge to test against

 @returns whether the bar touches that edge

 @example
 ```ts
 touchesEdge({ bottom: 152, left: 0, right: 1080, top: 0, }, display, 'top',); // true
 ```
 */
function touchesEdge(
  {
    bar,
    display,
    edge,
  }: {
    readonly bar: PixelRect;
    readonly display: PixelRect;
    readonly edge: 'bottom' | 'left' | 'right' | 'top';
  },
): boolean {
  if (edge === 'top')
    return bar.top <= display.top;
  if (edge === 'bottom')
    return bar.bottom >= display.bottom;
  if (edge === 'left')
    return bar.left <= display.left;
  return bar.right >= display.right;
}

/**
 The rectangle the app draws in: the display frame with every visible status bar, cutout and navigation bar removed.

 A bar along the top edge raises the crop's top, one along the bottom raises its bottom, and one down a side (which is
 where Android puts the navigation bar in landscape) takes that side off; a bar that spans the top or the bottom is
 read as a top or bottom bar and never as a side one. The bars are read from the platform, so a
 device that reports 152 pixels on its cover display and 136 on its inner display crops each by its own number.

 @param state - what the platform reported

 @returns the app's own rectangle, in display pixels

 @throws Error when the bars leave no rectangle, which means the dump has more bars than the display has pixels

 @example
 ```ts
 appContentRect(parseInsetsState(coverDump,),); // { bottom: 2365, left: 0, right: 1080, top: 152 }
 ```
 */
export function appContentRect(state: InsetsState,): PixelRect {
  /**
   The bars the crop removes, each with whether its own shape says it runs across the display.
   */
  const bars = [
    state.statusBars,
    state.navigationBars,
  ].filter(function isReported(bar,): bar is PixelRect {
    return bar !== undefined;
  },);

  /**
   The widest horizontal bar's bottom edge above the app, and the highest one's top edge below it.
   */
  const top = bars
    .filter(function isAcross(bar,): boolean {
      return isHorizontal({
        bar,
        display: state.display,
      },) && touchesEdge({
        bar,
        display: state.display,
        edge: 'top',
      },);
    },)
    .reduce(
    function highest(
      edge,
      bar,
    ) {
      return Math.max(
        edge,
        bar.bottom,
      );
    },
    state.display
      .top,
    );
  /**
   The crop's bottom edge, which a bar across the bottom raises.
   */
  const bottom = bars
    .filter(function isAcrossBottom(bar,): boolean {
      return isHorizontal({
        bar,
        display: state.display,
      },) && touchesEdge({
        bar,
        display: state.display,
        edge: 'bottom',
      },);
    },)
    .reduce(
    function lowest(
      edge,
      bar,
    ) {
      return Math.min(
        edge,
        bar.top,
      );
    },
    state.display
      .bottom,
    );
  /**
   The crop's left and right edges, which a bar down a side takes off.
   */
  const left = bars
    .filter(function isDownOneSide(bar,): boolean {
      return (!isHorizontal({
        bar,
        display: state.display,
      },)) && touchesEdge({
        bar,
        display: state.display,
        edge: 'left',
      },);
    },)
    .reduce(
    function rightmost(
      edge,
      bar,
    ) {
      return Math.max(
        edge,
        bar.right,
      );
    },
    state.display
      .left,
    );
  /**
   The crop's right edge, which a bar down the right side takes off.
   */
  const right = bars
    .filter(function isDownTheRight(bar,): boolean {
      return (!isHorizontal({
        bar,
        display: state.display,
      },)) && touchesEdge({
        bar,
        display: state.display,
        edge: 'right',
      },);
    },)
    .reduce(
    function leftmost(
      edge,
      bar,
    ) {
      return Math.min(
        edge,
        bar.left,
      );
    },
    state.display
      .right,
    );

  if ((right <= left) || (bottom <= top))
    throw new Error(`the bars leave no rectangle: ${JSON.stringify({
      bottom,
      left,
      right,
      top,
    },)}`,);
  return {
    bottom,
    left,
    right,
    top,
  };
}

/**
 Tells whether a bar's own shape says it runs across the display rather than down one side.

 A status bar, a cutout and an upright navigation bar are wider than they are tall; a landscape navigation bar is the
 other way round. The shape decides because both kinds touch two edges: a navigation bar across the bottom is flush with
 the left and right edges as well, and reading it as a side bar would take the whole width away.

 @param bar - the bar's frame

 @param display - the display's frame, which bounds the comparison

 @returns whether the bar runs across the display

 @example
 ```ts
 isHorizontal({ bar, display, },); // true for a status bar
 ```
 */
function isHorizontal(
  {
    bar,
    display,
  }: {
    readonly bar: PixelRect;
    readonly display: PixelRect;
  },
): boolean {
  return ((bar.right - bar.left) > (bar.bottom - bar.top)) || ((bar.right === display.right) && (bar.left === display.left));
}

/**
 ImageMagick's crop geometry for a rectangle: `<width>x<height>+<x>+<y>`.

 @param rect - the rectangle to keep

 @returns the geometry string `magick -crop` takes

 @example
 ```ts
 cropGeometry({ bottom: 2365, left: 0, right: 1080, top: 152, },); // '1080x2213+0+152'
 ```
 */
export function cropGeometry(rect: PixelRect,): string {
  return `${String(rect.right - rect.left,)}x${String(rect.bottom - rect.top,)}+${String(rect.left,)}+${
    String(rect.top,)
  }`;
}
