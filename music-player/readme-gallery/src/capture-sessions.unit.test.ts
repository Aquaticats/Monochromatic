/**
 Tests for the capture table: the sessions it holds, the images it promises, and the arithmetic each promise rests on.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { NO_INDEX, } from '@monochromatic-dev/music-player-desktop-e2e/ts/ui-state.ts';

import {
  COLUMN_PIXELS,
  displayWidthCss,
  isColumnWide,
  README_COLUMN_PX,
  SCHEMES,
  VIEWS,
} from './capture-plan.ts';
import { playingSteps, } from './capture-step-playing.ts';
import { narrowSteps, settingsViewsSteps, twoPaneSteps, } from './capture-step-sessions.ts';
import { expectedImages, imagesNeedingDisplayWidth, SESSIONS, } from './capture-sessions.ts';
import { SHAPES, } from './window-shapes.ts';

/**
 Shapes whose window is narrower than a third of the README column, so no compositor scale can fill it.
 */
const NARROW_SHAPES = ['narrow', 'short', 'smallest',] as const;

await describe({
  name: '',
  children: [
    describe({
      name: 'SESSIONS',
      children: [
        it({
          name: 'captures both colour schemes of the two-pane window first',
          fn: async () => {
            expect(SESSIONS.slice(0, 2,)
              .map(function labelOf(session,) {
                return session.label;
              },),).toEqual(['two-pane-light', 'two-pane-dark',],);
          },
        },),
        it({
          name: 'names every session once',
          fn: async () => {
            const labels = SESSIONS.map(function labelOf(session,) {
              return session.label;
            },);
            expect(new Set(labels,).size,).toBe(labels.length,);
          },
        },),
        it({
          name: 'captures every shape the owner named, in both colour schemes',
          fn: async () => {
            for (const shape of Object.keys(SHAPES,)) {
              const ofShape = SESSIONS.filter(function isShape(session,) {
                return session.shape === shape;
              },);
              expect(ofShape.length,).toBeGreaterThan(0,);
              const schemes = new Set(ofShape.map(function schemeOf(session,) {
                return session.scheme;
              },),);
              expect([...schemes,].toSorted(),).toEqual([...SCHEMES,].toSorted(),);
            }
          },
        },),
        it({
          name: 'shows the player and Search on every shape other than the two-pane window',
          fn: async () => {
            for (const shape of ['narrow', 'ultrawide', 'portrait', 'smallest',] as const) {
              const views = expectedImages()
                .filter(function isShape(image,) {
                  return image.shape === shape;
                },)
                .map(function viewOf(image,) {
                  return image.view;
                },);
              expect(views,).toContain('player',);
              expect(views,).toContain('search',);
            }
          },
        },),
        it({
          name: 'shows the folder picker on the narrow window',
          fn: async () => {
            expect(narrowSteps()
              .some(function isFolders(step,) {
                return (step.does === 'shot') && (step.view === 'folders');
              },),).toBe(true,);
          },
        },),
        it({
          name: 'shows the accent row with three accents, one of them the gallery default',
          fn: async () => {
            const accents = new Set(SESSIONS.map(function accentOf(session,) {
              return session.accent;
            },),);
            expect(accents.size,).toBe(3,);
          },
        },),
        it({
          name: 'searches the loose-only library for the template editor state',
          fn: async () => {
            const template = SESSIONS.filter(function isTemplate(session,) {
              return session.steps.some(function isShot(step,) {
                return (step.does === 'shot') && (step.view === 'template-none');
              },);
            },);
            expect(template.length,).toBe(2,);
            expect(template.every(function isLoose(session,) {
              return session.library === 'loose';
            },),).toBe(true,);
          },
        },),
        it({
          name: 'waits for the analysis to finish before it shoots a library with rows',
          fn: async () => {
            for (const entry of SESSIONS.filter(function hasLibrary(candidate,) {
              return candidate.library !== 'empty';
            },)) {
              expect(
                entry.steps.filter(function isSweep(step,) {
                  return (step.does === 'waitForLog') && (step.marker === 'warming sweep finished');
                },).length,
              ).toBe(1,);
            }
          },
        },),
      ],
    },),
    describe({
      name: expectedImages.name,
      children: [
        it({
          name: 'gives every shot of the table one image, named once',
          fn: async () => {
            const images = expectedImages();
            const names = images.map(function nameOf(image,) {
              return image.name;
            },);
            expect(new Set(names,).size,).toBe(names.length,);
            expect(images.length,).toBeGreaterThan(0,);
          },
        },),
        it({
          name: 'renders a shape at the column\'s pixels exactly when the README can show it at the column',
          fn: async () => {
            for (const image of expectedImages())
              expect(
                isColumnWide({ pixels: image.pixelWidth, },),
              ).toBe(image.displayWidthCss === README_COLUMN_PX,);
          },
        },),
        it({
          name: 'gives a window that can fill the column the column, and a narrow one a third of its pixels',
          fn: async () => {
            for (const image of expectedImages()) {
              if (NARROW_SHAPES.includes(image.shape as typeof NARROW_SHAPES[number],)) {
                expect(image.displayWidthCss,).toBeLessThan(1_012,);
                expect(image.displayWidthCss,).toBe(Math.floor(image.pixelWidth / 3,),);
              }
              else
                expect(image.displayWidthCss,).toBe(1_012,);
            }
          },
        },),
        it({
          name: 'renders every column-wide image at the column\'s pixel count or more',
          fn: async () => {
            for (const image of expectedImages()) {
              if (image.displayWidthCss !== 1_012)
                continue;
              expect(image.pixelWidth,).toBeGreaterThanOrEqual(COLUMN_PIXELS,);
            }
          },
        },),
        it({
          name: 'holds one image per view and scheme of the views the README shows',
          fn: async () => {
            const images = expectedImages();
            for (const view of VIEWS)
              expect(
                images.filter(function isView(image,) {
                  return image.view === view;
                },).length,
              ).toBeGreaterThan(0,);
            for (const scheme of SCHEMES)
              expect(
                images.filter(function isScheme(image,) {
                  return image.scheme === scheme;
                },).length,
              ).toBeGreaterThan(0,);
          },
        },),
      ],
    },),
    describe({
      name: imagesNeedingDisplayWidth.name,
      children: [
        it({
          name: 'names only the shapes whose scale cannot fill the column',
          fn: async () => {
            const needing = imagesNeedingDisplayWidth();
            expect(needing.length,).toBeGreaterThan(0,);
            for (const image of needing)
              expect(NARROW_SHAPES as readonly string[],).toContain(image.shape,);
          },
        },),
        it({
          name: 'gives each of them the width the README must use',
          fn: async () => {
            for (const image of imagesNeedingDisplayWidth())
              expect(image.displayWidthCss,).toBe(displayWidthCss({ pixels: image.pixelWidth, },),);
          },
        },),
      ],
    },),
    describe({
      name: 'the steps a session runs',
      children: [
        it({
          name: 'starts a playing track from the keyboard, waiting for the selection before the second Enter',
          fn: async () => {
            const steps = playingSteps();
            const enters = steps.filter(function isEnter(step,): boolean {
              return (step.does === 'tap') && (step.key === 'enter');
            },);
            expect(enters.length,).toBe(2,);
            const first = steps.findIndex(function isFirstEnter(step,) {
              return (step.does === 'tap') && (step.key === 'enter');
            },);
            expect(steps[first + 1]?.does,).toBe('wait',);
            expect(
              steps.some(function isPlaying(step,) {
                return (step.does === 'waitForState') && (step.condition === 'playing');
              },),
            ).toBe(true,);
          },
        },),
        it({
          name: 'seeks with the one-minute shortcut before the library shot, independently of deck height',
          fn: async () => {
            for (const session of SESSIONS) {
              const shotIndex = session.steps.findIndex(function playingView(step,) {
                return (step.does === 'shot') && ((step.view === 'library') || (step.view === 'player'));
              },);
              if (shotIndex === NO_INDEX)
                continue;
              const actions = session.steps.slice(0, shotIndex,);
              expect(actions.some(function seeks(step,) {
                return (step.does === 'chord') && (step.key === 'right') && step.mods.includes('alt',)
                  && step.mods.includes('shift',);
              },),).toBe(true,);
              expect(actions.some(function clicks(step,) {
                return step.does === 'click';
              },),).toBe(false,);
            }
          },
        },),
        it({
          name: 'waits for the File details shown line, scrolls down for a second picture and dismisses the dialog',
          fn: async () => {
            const steps = twoPaneSteps();
            const logged = steps.findIndex(function isDetailsWait(step,) {
              return (step.does === 'waitForLog')
                && (step.marker === 'file details shown');
            },);
            const firstShot = steps.findIndex(function isDetails(step,) {
              return (step.does === 'shot') && (step.view === 'details');
            },);
            expect(logged,).toBeGreaterThanOrEqual(0,);
            expect(logged,).toBeLessThan(firstShot,);
            const scrolled = steps.findIndex(function isDetailsScrolled(step,) {
              return (step.does === 'shot') && (step.view === 'details-scrolled');
            },);
            expect(scrolled,).toBeGreaterThan(firstShot,);
            expect(steps.slice(firstShot, scrolled,).some(function turnsPage(step,): boolean {
              return (step.does === 'tap') && (step.key === 'pagedown');
            },),).toBe(true,);
            expect(steps[scrolled + 1],).toEqual({ does: 'tap', key: 'escape', },);
          },
        },),
        it({
          name: 'shows the two-pane library, the copy notice, File details and a wrapped heading',
          fn: async () => {
            const shots = twoPaneSteps()
              .filter(function isShot(step,): step is Extract<ReturnType<typeof twoPaneSteps>[number], { does: 'shot' }> {
                return step.does === 'shot';
              },)
              .map(function viewOf(step,) {
                return step.view;
              },);
            expect(shots,).toEqual([
              'library',
              'menu',
              'hints',
              'search',
              'copy',
              'details',
              'details-scrolled',
              'mode-repeat',
              'mode-shuffle-folder',
              'mode-shuffle-all',
              'search-none',
              'paused',
              'wrapped',
            ],);
          },
        },),
        it({
          name: 'shoots the Settings-list views in the taller two-pane window, with the Text size, Memory and Licenses pages',
          fn: async () => {
            const shots = settingsViewsSteps()
              .filter(function isShot(step,): step is Extract<ReturnType<typeof settingsViewsSteps>[number], { does: 'shot' }> {
                return step.does === 'shot';
              },)
              .map(function viewOf(step,) {
                return step.view;
              },);
            expect(shots,).toEqual([
              'settings',
              'text-size',
              'memory',
              'licenses',
            ],);
            expect(SHAPES['two-pane-tall'].heightCss - SHAPES['two-pane'].heightCss,).toBe(116,);
          },
        },),
      ],
    },),
  ],
},);
