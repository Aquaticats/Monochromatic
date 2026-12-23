/**
 Tests for the arithmetic of a gallery image: the compositor scale a window needs to fill the README column at three
 pixels per displayed pixel, the width the README must give an image that cannot, the names of the images, and the
 states of the app the capture table waits for.
 
 @module
 */

import { NO_INDEX, } from '@monochromatic-dev/music-player-desktop-e2e/ts/ui-state.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  COLUMN_PIXELS,
  DEFAULT_ACCENT,
  displayWidthCss,
  IMAGE_PIXELS_PER_DISPLAYED_PIXEL,
  imageName,
  isColumnWide,
  LONG_SEEK_SECONDS,
  MAX_RENDER_SCALE,
  MODE_IN_ORDER,
  MODE_REPEAT,
  MODE_SHUFFLE_ALL,
  MODE_SHUFFLE_FOLDER,
  captureScale,
  pixelWidth,
  README_COLUMN_PX,
  SCHEMES,
  stateConditionHolds,
  VIEWS,
} from './capture-plan.ts';
import { sampleState, } from './fixtures/sample-state.ts';

/**
 A window width that needs the compositor's ceiling scale: anything below a third of the column's pixels.
 */
const NARROW_WIDTH = 443;

/**
 A window width wide enough at scale 1: a third of the column's pixels or more.
 */
const WIDE_WIDTH = 3_440;

await describe({
  name: '',
  children: [
    describe({
      name: captureScale.name,
      children: [
        it({
          name: 'renders a column-wide window at the compositor ceiling',
          fn: async () => {
            expect(captureScale({ widthCss: README_COLUMN_PX, },),).toBe(MAX_RENDER_SCALE,);
            expect(captureScale({ widthCss: 1_440, },),).toBeGreaterThanOrEqual(2,);
            expect(captureScale({ widthCss: 1_440, },),).toBeLessThanOrEqual(MAX_RENDER_SCALE,);
          },
        },),
        it({
          name: 'leaves an ultrawide window at scale 1, which already holds the column\'s pixels',
          fn: async () => {
            expect(captureScale({ widthCss: WIDE_WIDTH, },),).toBe(1,);
          },
        },),
        it({
          name: 'never asks for more than the compositor offers, for a window it cannot widen to the column',
          fn: async () => {
            expect(captureScale({ widthCss: NARROW_WIDTH, },),).toBe(MAX_RENDER_SCALE,);
            expect(captureScale({ widthCss: 360, },),).toBe(MAX_RENDER_SCALE,);
          },
        },),
        it({
          name: 'gives at least the column\'s pixels at the scale it names, whenever any scale can',
          fn: async () => {
            for (const widthCss of [1_012, 1_080, 1_440, 1_920, 3_440]) {
              const scale = captureScale({ widthCss, },);
              expect(pixelWidth({ widthCss, scale, },),).toBeGreaterThanOrEqual(COLUMN_PIXELS,);
            }
          },
        },),
      ],
    },),
    describe({
      name: pixelWidth.name,
      children: [
        it({
          name: 'multiplies the logical width by the scale and rounds it',
          fn: async () => {
            expect(pixelWidth({ widthCss: 1_012, scale: 3, },),).toBe(3_036,);
            expect(pixelWidth({ widthCss: 400, scale: 1.5, },),).toBe(600,);
          },
        },),
      ],
    },),
    describe({
      name: displayWidthCss.name,
      children: [
        it({
          name: 'gives a column-wide image the column, which needs no attribute',
          fn: async () => {
            expect(displayWidthCss({ pixels: COLUMN_PIXELS, },),).toBe(README_COLUMN_PX,);
            expect(displayWidthCss({ pixels: 12_000, },),).toBe(README_COLUMN_PX,);
          },
        },),
        it({
          name: 'gives a narrow image a third of its pixels',
          fn: async () => {
            expect(displayWidthCss({ pixels: NARROW_WIDTH * MAX_RENDER_SCALE, },),).toBe(NARROW_WIDTH,);
            expect(displayWidthCss({ pixels: 360 * MAX_RENDER_SCALE, },),).toBe(360,);
          },
        },),
      ],
    },),
    describe({
      name: isColumnWide.name,
      children: [
        it({
          name: 'is true exactly at the column\'s pixel count',
          fn: async () => {
            expect(isColumnWide({ pixels: COLUMN_PIXELS - 1, },),).toBe(false,);
            expect(isColumnWide({ pixels: COLUMN_PIXELS, },),).toBe(true,);
          },
        },),
        it({
          name: 'is false for every shape whose scale cannot reach the column',
          fn: async () => {
            expect(isColumnWide({ pixels: NARROW_WIDTH * MAX_RENDER_SCALE, },),).toBe(false,);
            expect(isColumnWide({ pixels: 360 * MAX_RENDER_SCALE, },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: imageName.name,
      children: [
        it({
          name: 'names the view, shape and scheme, and leaves the default accent out',
          fn: async () => {
            expect(imageName({ view: 'search', shape: 'ultrawide', scheme: 'dark', accent: DEFAULT_ACCENT, },),)
              .toBe('desktop-search-ultrawide-dark',);
          },
        },),
        it({
          name: 'names the accent when it is one of the accent row',
          fn: async () => {
            expect(imageName({ view: 'library', shape: 'two-pane', scheme: 'light', accent: '2563EB', },),)
              .toBe('desktop-library-two-pane-light-2563EB',);
          },
        },),
      ],
    },),
    describe({
      name: stateConditionHolds.name,
      children: [
        it({
          name: 'holds for the page the condition names',
          fn: async () => {
            expect(stateConditionHolds({ condition: 'player-shown', state: sampleState(), },),).toBe(true,);
            expect(stateConditionHolds({ condition: 'search-open', state: sampleState({ route: 'Search', },), },),)
              .toBe(true,);
            expect(stateConditionHolds({ condition: 'settings-shown', state: sampleState({ route: 'Settings', },), },),)
              .toBe(true,);
          },
        },),
        it({
          name: 'holds for a playing track, an open menu and an open picker',
          fn: async () => {
            expect(stateConditionHolds({ condition: 'playing', state: sampleState({ playing: true, },), },),)
              .toBe(true,);
            expect(stateConditionHolds({ condition: 'menu-open', state: sampleState({ menu_open: true, },), },),)
              .toBe(true,);
            expect(stateConditionHolds({ condition: 'picker-open', state: sampleState({ picker_open: true, },), },),)
              .toBe(true,);
          },
        },),
        it({
          name: 'holds for an empty library only when the first-run pane is shown',
          fn: async () => {
            expect(
              stateConditionHolds({
                condition: 'empty-library',
                state: sampleState({ current_index: -1, first_run_title: 'Nothing here', },),
              },),
            ).toBe(true,);
            expect(
              stateConditionHolds({ condition: 'empty-library', state: sampleState({ first_run_title: '', },), },),
            ).toBe(false,);
          },
        },),
        it({
          name: 'does not hold for a state the condition is not about',
          fn: async () => {
            expect(stateConditionHolds({ condition: 'playing', state: sampleState(), },),).toBe(false,);
            expect(stateConditionHolds({ condition: 'menu-open', state: sampleState(), },),).toBe(false,);
          },
        },),
        it({
          name: 'waits for a minute of progress on a playing deck before the gallery takes its picture',
          fn: async () => {
            const playing = sampleState({ playing: true, position: LONG_SEEK_SECONDS, },);
            const beforeSeek = sampleState({ playing: true, position: 0, },);
            const paused = sampleState({ playing: false, position: LONG_SEEK_SECONDS, },);
            expect(stateConditionHolds({ condition: 'minute-in', state: playing, },),).toBe(true,);
            expect(stateConditionHolds({ condition: 'minute-in', state: beforeSeek, },),).toBe(false,);
            expect(stateConditionHolds({ condition: 'minute-in', state: paused, },),).toBe(false,);
          },
        },),
        it({
          name: 'holds for a paused deck only while a track is selected and no audio plays',
          fn: async () => {
            expect(stateConditionHolds({ condition: 'paused', state: sampleState({ playing: false, },), },),)
              .toBe(true,);
            expect(stateConditionHolds({ condition: 'paused', state: sampleState({ playing: true, },), },),)
              .toBe(false,);
            expect(
              stateConditionHolds({ condition: 'paused', state: sampleState({ current_index: NO_INDEX, },), },),
            ).toBe(false,);
          },
        },),
        it({
          name: 'holds for the Licenses page and the narrow editor page only on their own routes',
          fn: async () => {
            expect(
              stateConditionHolds({ condition: 'licenses-shown', state: sampleState({ route: 'Licenses', },), },),
            ).toBe(true,);
            expect(
              stateConditionHolds({ condition: 'licenses-shown', state: sampleState({ route: 'Settings', },), },),
            ).toBe(false,);
            expect(
              stateConditionHolds({ condition: 'editor-shown', state: sampleState({ route: 'TemplateEditor', },), },),
            ).toBe(true,);
            expect(
              stateConditionHolds({ condition: 'editor-shown', state: sampleState({ route: 'Settings', },), },),
            ).toBe(false,);
          },
        },),
        it({
          name: 'holds for the Text size page and for the Memory page on its number with a chosen limit',
          fn: async () => {
            expect(
              stateConditionHolds({ condition: 'text-size-shown', state: sampleState({ route: 'TextSize', },), },),
            ).toBe(true,);
            expect(
              stateConditionHolds({ condition: 'text-size-shown', state: sampleState({ route: 'Settings', },), },),
            ).toBe(false,);
            expect(
              stateConditionHolds({
                condition: 'memory-number-focused',
                state: sampleState({ focus: 'memory-number', route: 'Memory', },),
              },),
            ).toBe(true,);
            expect(
              stateConditionHolds({ condition: 'memory-number-focused', state: sampleState({ route: 'Memory', },), },),
            ).toBe(false,);
            expect(
              stateConditionHolds({ condition: 'memory-chosen', state: sampleState({ memory_limit_mb: 128, },), },),
            ).toBe(true,);
            expect(
              stateConditionHolds({ condition: 'memory-chosen', state: sampleState(), },),
            ).toBe(false,);
          },
        },),
        it({
          name: 'holds each mode condition for its own mode number and for none of the others',
          fn: async () => {
            const modes = [
              [
                'mode-repeat',
                MODE_REPEAT,
              ],
              [
                'mode-in-order',
                MODE_IN_ORDER,
              ],
              [
                'mode-shuffle-folder',
                MODE_SHUFFLE_FOLDER,
              ],
              [
                'mode-shuffle-all',
                MODE_SHUFFLE_ALL,
              ],
            ] as const;
            expect(new Set(modes.map(function numberOf([, mode,],) {
              return mode;
            },),).size,).toBe(modes.length,);
            for (const [condition, own,] of modes) {
              for (const [, other,] of modes) {
                expect(stateConditionHolds({ condition, state: sampleState({ mode: other, },), },),)
                  .toBe(other === own,);
              }
            }
          },
        },),
      ],
    },),
    describe({
      name: 'the constants the README layout rests on',
      children: [
        it({
          name: 'fixes three image pixels per displayed pixel and the measured column',
          fn: async () => {
            expect(IMAGE_PIXELS_PER_DISPLAYED_PIXEL,).toBe(3,);
            expect(README_COLUMN_PX,).toBe(1_012,);
            expect(COLUMN_PIXELS,).toBe(3_036,);
          },
        },),
        it({
          name: 'lists both colour schemes and every view the gallery shows',
          fn: async () => {
            expect(SCHEMES,).toEqual(['light', 'dark',],);
            expect(VIEWS,).toContain('template-none',);
            expect(VIEWS,).toContain('library',);
          },
        },),
        it({
          name: 'names an image for each pair of scheme and view without a collision',
          fn: async () => {
            const names = SCHEMES.flatMap(function ofScheme(scheme,) {
              return VIEWS.map(function ofView(view,) {
                return imageName({ view, shape: 'two-pane', scheme, accent: DEFAULT_ACCENT, },);
              },);
            },);
            expect(new Set(names,).size,).toBe(names.length,);
          },
        },),
      ],
    },),
  ],
},);
