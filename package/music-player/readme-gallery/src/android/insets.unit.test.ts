/**
 Tests for the rectangle the Android gallery keeps: the platform's `InsetsState` read from the two real dumps this
 round took, and the crop geometry ImageMagick is given.

 The two fixtures are the `InsetsState` blocks of `adb shell dumpsys window` on the emulator on 2026-12-03, one of the
 Fold's cover display and one of its inner display, copied here unchanged. They are the producer's own output, so the
 assertions below test the reader against what the device prints rather than against a shape written by hand.

 @module
 */

import { readFile, } from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  appContentRect,
  cropGeometry,
  type InsetsState,
  parseInsetsState,
  type PixelRect,
} from './insets.ts';

/**
 The dump taken on the Fold's cover display: 1080 by 2424 pixels, a 152-pixel status bar and cutout, and a navigation
 bar starting at row 2365.
 */
const COVER_DUMP = new URL(
  'fixtures/dumpsys-window-cover-2026-12-03.txt',
  import.meta.url,
);

/**
 The dump taken on the Fold's inner display: 2076 by 2152 pixels, a 136-pixel status bar and cutout, and a navigation
 bar starting at row 2074.
 */
const INNER_DUMP = new URL(
  'fixtures/dumpsys-window-inner-2026-12-03.txt',
  import.meta.url,
);

/**
 A state the tests write by hand, for the cases no device of this round reported: a landscape phone whose navigation
 bar stands down one side.
 */
const LANDSCAPE_STATE: InsetsState = {
  display: {
    bottom: 1_080,
    left: 0,
    right: 1_920,
    top: 0,
  },
  navigationBars: {
    bottom: 1_080,
    left: 1_826,
    right: 1_920,
    top: 0,
  },
  statusBars: {
    bottom: 88,
    left: 0,
    right: 1_920,
    top: 0,
  },
};

/**
 Reads one fixture dump.

 @param url - the fixture's path

 @returns the dump's text

 @example
 ```ts
 await dumpOf(COVER_DUMP,);
 ```
 */
async function dumpOf(url: URL,): Promise<string> {
  return readFile(url, 'utf8',);
}

await describe({
  name: '',
  children: [
    describe({
      name: parseInsetsState.name,
      children: [
        it({
          name: 'reads the display frame and the three bars of the cover display\'s dump',
          fn: async () => {
            /**
             What the cover display reported.
             */
            const state = parseInsetsState(await dumpOf(COVER_DUMP,),);
            expect(state.display,).toEqual({
              bottom: 2_424,
              left: 0,
              right: 1_080,
              top: 0,
            },);
            expect(state.statusBars,).toEqual({
              bottom: 152,
              left: 0,
              right: 1_080,
              top: 0,
            },);
            expect(state.displayCutout,).toEqual({
              bottom: 152,
              left: 0,
              right: 1_080,
              top: 0,
            },);
            expect(state.navigationBars,).toEqual({
              bottom: 2_424,
              left: 0,
              right: 1_080,
              top: 2_365,
            },);
          },
        },),
        it({
          name: 'reads the inner display\'s taller status bar and lower navigation bar',
          fn: async () => {
            /**
             What the inner display reported.
             */
            const state = parseInsetsState(await dumpOf(INNER_DUMP,),);
            expect(state.display.right,).toBe(2_076,);
            expect(state.display.bottom,).toBe(2_152,);
            expect(state.statusBars?.bottom,).toBe(136,);
            expect(state.navigationBars?.top,).toBe(2_074,);
          },
        },),
        it({
          name: 'keeps the bars of the three cropped types and drops every other source',
          fn: async () => {
            /**
             What the cover display reported.
             */
            const state = parseInsetsState(await dumpOf(COVER_DUMP,),);
            expect(Object.keys(state,).toSorted(),).toEqual([
              'display',
              'displayCutout',
              'navigationBars',
              'statusBars',
            ],);
          },
        },),
        it({
          name: 'refuses a dump with no display frame, rather than guessing one',
          fn: async () => {
            /**
             What the reader threw.
             */
            let caught: unknown;
            try {
              parseInsetsState('InsetsState\n  mDisplayFrame is gone\n',);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('mDisplayFrame',);
          },
        },),
      ],
    },),
    describe({
      name: appContentRect.name,
      children: [
        it({
          name: 'keeps the cover display from its 152-pixel bar down to the navigation bar',
          fn: async () => {
            expect(
              appContentRect(
                parseInsetsState(await dumpOf(COVER_DUMP,),),
              ),
            ).toEqual({
              bottom: 2_365,
              left: 0,
              right: 1_080,
              top: 152,
            },);
          },
        },),
        it({
          name: 'keeps the inner display from its 136-pixel bar down to the navigation bar',
          fn: async () => {
            expect(
              appContentRect(
                parseInsetsState(await dumpOf(INNER_DUMP,),),
              ),
            ).toEqual({
              bottom: 2_074,
              left: 0,
              right: 2_076,
              top: 136,
            },);
          },
        },),
        it({
          name: 'crops by the status bar even when the display cutout is taller',
          fn: async () => {
            expect(
              appContentRect({
                display: {
                  bottom: 2_152,
                  left: 0,
                  right: 2_076,
                  top: 0,
                },
                displayCutout: {
                  bottom: 136,
                  left: 0,
                  right: 2_076,
                  top: 0,
                },
                statusBars: {
                  bottom: 88,
                  left: 0,
                  right: 2_076,
                  top: 0,
                },
              },),
            ).toEqual({
              bottom: 2_152,
              left: 0,
              right: 2_076,
              top: 88,
            },);
          },
        },),
        it({
          name: 'takes a navigation bar down the side off, which is where landscape puts it',
          fn: async () => {
            expect(appContentRect(LANDSCAPE_STATE,),).toEqual({
              bottom: 1_080,
              left: 0,
              right: 1_826,
              top: 88,
            },);
          },
        },),
        it({
          name: 'keeps the whole display when the device reports no bar at all',
          fn: async () => {
            /**
             A display with nothing drawn over it.
             */
            const bare: PixelRect = {
              bottom: 800,
              left: 0,
              right: 480,
              top: 0,
            };
            expect(appContentRect({ display: bare, },),).toEqual(bare,);
          },
        },),
        it({
          name: 'refuses bars that leave no rectangle',
          fn: async () => {
            /**
             What the reader threw.
             */
            let caught: unknown;
            try {
              appContentRect({
                display: {
                  bottom: 100,
                  left: 0,
                  right: 100,
                  top: 0,
                },
                statusBars: {
                  bottom: 60,
                  left: 0,
                  right: 100,
                  top: 0,
                },
                navigationBars: {
                  bottom: 100,
                  left: 0,
                  right: 100,
                  top: 40,
                },
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('no rectangle',);
          },
        },),
      ],
    },),
    describe({
      name: cropGeometry.name,
      children: [
        it({
          name: 'writes the width, the height and the corner ImageMagick crops to',
          fn: async () => {
            expect(cropGeometry({
              bottom: 2_365,
              left: 0,
              right: 1_080,
              top: 152,
            },),).toBe('1080x2213+0+152',);
          },
        },),
        it({
          name: 'writes a crop that starts at a column as well as a row',
          fn: async () => {
            expect(cropGeometry({
              bottom: 1_080,
              left: 0,
              right: 1_826,
              top: 88,
            },),).toBe('1826x992+0+88',);
          },
        },),
      ],
    },),
  ],
},);
