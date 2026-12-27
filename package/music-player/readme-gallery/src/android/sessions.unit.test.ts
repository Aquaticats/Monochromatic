/**
 Tests for the Android session table: which setups it captures, the views each setup shows, the width the README must
 give each image, and the tabletop views that wait for another round's change to the app.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { displayWidthCss, SCHEMES, } from '../capture-plan.ts';
import { sessionsToRun, } from './capture.ts';
import {
  ANDROID_SESSIONS,
  androidImageName,
  expectedAndroidImages,
  MAIN_DEVICE_SETUP,
  sessionsOfAvd,
  sessionsOfDevice,
} from './sessions.ts';
import {
  ANDROID_AVDS,
  ANDROID_SETUPS,
  deviceOf,
  SETUPS,
  usesCoverLayout,
} from './setups.ts';
import {
  mainDeviceSteps,
  playerAndSearchSteps,
  playerSearchAndDeckOpenedSteps,
  settingsSteps,
} from './steps-views.ts';
import { shuffleFolderModeSteps, } from './steps-views-states.ts';
import { ANDROID_VIEWS, PLAY_TRACK_QUERY, text, } from './steps.ts';

/**
 The setups the table shoots, which is every setup the gallery declares.
 */
const CAPTURED_SETUPS = ANDROID_SETUPS;

await describe({
  name: '',
  children: [
    describe({
      name: 'ANDROID_SESSIONS',
      children: [
        it({
          name: 'retries the selected Android views in device order with one launch per device',
          fn: async () => {
            const sessions = sessionsOfDevice('fold',);
            const only = 'fold-tabletop-light,fold-inner-dark,phone-landscape-light,fold-inner-dark';
            const chosen = sessionsToRun({ only, sessions, },);
            expect(chosen.map(function label(entry,) {
              return entry.label;
            },),).toEqual(['fold-inner-dark', 'fold-tabletop-light',],);
            expect(sessionsToRun({ only: '', sessions, },),).toBe(sessions,);
            expect(sessionsToRun({ only: 'phone-landscape-light', sessions, },),).toEqual([],);
            expect(function unknown() {
              sessionsToRun({ only: 'fold-inner-dark,missing', sessions, },);
            },).toThrow('missing',);
          },
        },),
        it({
          name: 'names every session once',
          fn: async () => {
            /**
             Every session's label.
             */
            const labels = ANDROID_SESSIONS.map(function labelOf(entry,) {
              return entry.label;
            },);
            expect(new Set(labels,).size,).toBe(labels.length,);
          },
        },),
        it({
          name: 'captures the other setups before the main device, in both colour schemes',
          fn: async () => {
            expect(ANDROID_SESSIONS.slice(0, 2,)
              .map(function setupOf(entry,) {
                return `${entry.setup}-${entry.scheme}`;
              },),).toEqual([
                'fold-inner-light',
                'fold-inner-dark',
              ],);
          },
        },),
        it({
          name: 'runs every setup in both colour schemes',
          fn: async () => {
            for (const setup of ANDROID_SETUPS) {
              /**
               The sessions of this setup.
               */
              const ofSetup = ANDROID_SESSIONS.filter(function isSetup(entry,): boolean {
                return entry.setup === setup;
              },);
              expect(ofSetup.length,).toBeGreaterThan(1,);
              expect(
                [...new Set(ofSetup.map(function schemeOf(entry,) {
                  return entry.scheme;
                },),),].toSorted(),
              ).toEqual([...SCHEMES,].toSorted(),);
            }
          },
        },),
        it({
          name: 'shows the player and Search on every setup other than the main device',
          fn: async () => {
            for (const setup of CAPTURED_SETUPS.filter(function isOther(candidate,): boolean {
              return candidate !== MAIN_DEVICE_SETUP;
            },)) {
              /**
               The views this setup's images show.
               */
              const views = expectedAndroidImages()
                .filter(function isSetup(image,): boolean {
                  return image.setup === setup;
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
          name: 'shows every view of the app once on the main device, in both schemes',
          fn: async () => {
            /**
             The views the main device shows, each once per scheme.
             */
            const views = expectedAndroidImages()
              .filter(function isMain(image,): boolean {
                return image.setup === MAIN_DEVICE_SETUP;
              },)
              .map(function viewOf(image,) {
                return image.view;
              },);
            for (const view of ANDROID_VIEWS) {
              if ((view === 'player') || (view === 'deck-opened') || (view === 'notification')
                || (view === 'lock-screen'))
                continue;
              expect(
                views.filter(function isView(candidate,): boolean {
                  return candidate === view;
                },).length,
              ).toBe(SCHEMES.length,);
            }
          },
        },),
        it({
          name: 'shows the deck opened from the round button only on the short phone in landscape and Permissions on the main device',
          fn: async () => {
            const images = expectedAndroidImages();
            expect(
              images.filter(function isDeckOpened(image,) {
                return image.view === 'deck-opened';
              },).map(function setupOf(image,) {
                return image.setup;
              },),).toEqual([
                'phone-landscape',
                'phone-landscape',
              ],);
            expect(images.some(function isPermissions(image,) {
              return (image.view === 'permissions') && (image.setup === MAIN_DEVICE_SETUP);
            },),).toBe(true,);
          },
        },),
        it({
          name: 'takes the two media card views once, in the light scheme only',
          fn: async () => {
            const cards = expectedAndroidImages()
              .filter(function isCard(image,): boolean {
                return (image.view === 'notification') || (image.view === 'lock-screen');
              },);
            expect(cards.map(function schemeOf(image,) {
              return image.scheme;
            },),).toEqual([
              'light',
              'light',
            ],);
          },
        },),
        it({
          name: 'keeps the wide Licenses pane in both themes on the inner display',
          fn: async () => {
            const schemes = expectedAndroidImages()
              .filter(function showsNotices(image,) {
                return (image.setup === 'fold-inner') && (image.view === 'licenses');
              },)
              .map(function scheme(image,) {
                return image.scheme;
              },);
            expect(schemes.toSorted(),).toEqual([...SCHEMES,].toSorted(),);
          },
        },),
        it({
          name: 'opens the gallery library for every view but the two library states',
          fn: async () => {
            /**
             The sessions that do not open the pushed gallery library.
             */
            const others = ANDROID_SESSIONS.filter(function isNotGallery(entry,): boolean {
              return entry.library !== 'gallery';
            },);
            expect(others.length,).toBe(SCHEMES.length,);
            for (const entry of others)
              expect(['loose',],).toContain(entry.library,);
          },
        },),
        it({
          name: 'keeps the sessions that swap the library in one block per device, so the guest is pushed to once',
          fn: async () => {
            for (const device of ['fold', 'phone',] as const) {
              /**
               This device's sessions, in the order it runs them.
               */
              const ofDevice = sessionsOfDevice(device,);
              /**
               Whether each session opens the pushed gallery library, in order.
               */
              const gallery = ofDevice.map(function isGallery(entry,): boolean {
                return entry.library === 'gallery';
              },);
              /**
               How many times the guest's library changes, counted as the runs of equal flags.
               */
              const runs = gallery.filter(function startsRun(flag, index,): boolean {
                return (index === 0) || (flag !== gallery[index - 1]);
              },);
              expect(runs.length,).toBeLessThanOrEqual(3,);
            }
          },
        },),
      ],
    },),
    describe({
      name: expectedAndroidImages.name,
      children: [
        it({
          name: 'gives every shot of the table one image, named once',
          fn: async () => {
            /**
             Every promised image.
             */
            const images = expectedAndroidImages();
            expect(images.length,).toBeGreaterThan(0,);
            /**
             Their names.
             */
            const names = images.map(function nameOf(image,) {
              return image.name;
            },);
            expect(new Set(names,).size,).toBe(names.length,);
          },
        },),
        it({
          name: 'gives each image the width the README must show it at, from its own pixels',
          fn: async () => {
            for (const image of expectedAndroidImages()) {
              expect(displayWidthCss({ pixels: image.displayWidthPx, },),)
                .toBe(Math.floor(image.displayWidthPx / 3,),);
              expect(image.displayWidthPx,).toBeLessThan(3_036,);
            }
          },
        },),
        it({
          name: 'names every image after its platform, view, setup and colour scheme',
          fn: async () => {
            for (const image of expectedAndroidImages()) {
              expect(image.name,).toBe(androidImageName({
                view: image.view,
                setup: image.setup,
                scheme: image.scheme,
              },),);
              expect(image.name.startsWith('android-',),).toBe(true,);
            }
          },
        },),
        it({
          name: 'gives each setup the display size the setup table reports',
          fn: async () => {
            for (const image of expectedAndroidImages()) {
              expect(image.displayWidthPx,).toBe(SETUPS[image.setup].widthPx,);
              expect(image.displayHeightPx,).toBe(SETUPS[image.setup].heightPx,);
              expect(image.device,).toBe(deviceOf(image.setup,),);
            }
          },
        },),
      ],
    },),
    describe({
      name: sessionsOfAvd.name,
      children: [
        it({
          name: 'gives each private AVD its own sessions, and every AVD together the whole table',
          fn: async () => {
            const sessions = ANDROID_AVDS.flatMap(function ofAvd(avd,) {
              return sessionsOfAvd(avd,);
            },);
            expect(sessions.length,).toBe(ANDROID_SESSIONS.length,);
            expect(sessionsOfAvd('phone-360',).map(function setupOf(entry,) {
              return entry.setup;
            },),).toEqual(['phone-360', 'phone-360',],);
            expect(sessionsOfAvd('phone-landscape',).map(function setupOf(entry,) {
              return entry.setup;
            },),).toEqual(['phone-landscape', 'phone-landscape',],);
          },
        },),
      ],
    },),
    describe({
      name: sessionsOfDevice.name,
      children: [
        it({
          name: 'gives each device its own sessions, and the two devices together the whole table',
          fn: async () => {
            /**
             Every device's sessions, in the table's order.
             */
            const ofFold = sessionsOfDevice('fold',);
            /**
             The phone's sessions.
             */
            const ofPhone = sessionsOfDevice('phone',);
            expect(ofFold.length + ofPhone.length,).toBe(ANDROID_SESSIONS.length,);
            for (const entry of ofPhone)
              expect(['phone-360', 'phone-landscape',],).toContain(entry.setup,);
            for (const entry of ofFold)
              expect(['fold-cover', 'fold-inner', 'fold-tabletop',],).toContain(entry.setup,);
          },
        },),
      ],
    },),
    describe({
      name: usesCoverLayout.name,
      children: [
        it({
          name: 'draws the cover layout on the cover display and on the phone upright',
          fn: async () => {
            expect(usesCoverLayout('fold-cover',),).toBe(true,);
            expect(usesCoverLayout('phone-360',),).toBe(true,);
          },
        },),
        it({
          name: 'draws the two-pane layout on the inner display and on the phone in landscape',
          fn: async () => {
            expect(usesCoverLayout('fold-inner',),).toBe(false,);
            expect(usesCoverLayout('phone-landscape',),).toBe(false,);
            expect(SETUPS['phone-landscape'],).toMatchObject({
              avd: 'phone-landscape',
              densityDpi: 420,
              heightPx: 1_080,
              widthPx: 2_400,
            },);
            expect(SETUPS['phone-360'].avd,).toBe('phone-360',);
          },
        },),
      ],
    },),
    describe({
      name: 'the steps each setup runs',
      children: [
        it({
          name: 'starts the playing track from Search, which every layout offers',
          fn: async () => {
            /**
             Any setup's steps; Search is the one route that does not depend on the layout.
             */
            const steps = playerAndSearchSteps();
            expect(steps.some(function isSearch(step,): boolean {
              return (step.does === 'tap')
                && (step.label.kind === 'description')
                && (step.label.value === 'Search music');
            },),).toBe(true,);
            expect(steps.some(function isQuery(step,): boolean {
              return (step.does === 'typeIntoSearch') && (step.text === PLAY_TRACK_QUERY);
            },),).toBe(true,);
          },
        },),
        it({
          name: 'opens the folder picker only in the main device\'s own steps',
          fn: async () => {
            /**
             The main device's steps, which shot the picker.
             */
            const cover = mainDeviceSteps();
            expect(cover.some(function isPicker(step,): boolean {
              return (step.does === 'tap')
                && (step.label.kind === 'description')
                && step.label.value.startsWith('Folder: ',);
            },),).toBe(true,);
          },
        },),
        it({
          name: 'waits for a measured level before opening Settings',
          fn: async () => {
            const steps = settingsSteps();
            const open = steps.findIndex(function isSettings(step,) {
              return (step.does === 'tap') && (step.label.kind === 'description')
                && (step.label.value === 'Settings');
            },);
            const level = steps.findIndex(function isLevel(step,) {
              return (step.does === 'waitFor') && (step.label.kind === 'text')
                && (step.label.match === 'contains') && (step.label.value === 'dBTP');
            },);
            expect(level,).toBeGreaterThanOrEqual(0,);
            expect(level,).toBeLessThan(open,);
          },
        },),
        it({
          name: 'scrolls the track list to the top before the shuffle mode shot',
          fn: async () => {
            const steps = shuffleFolderModeSteps();
            const shot = steps.findIndex(function isMode(step,) {
              return (step.does === 'shot') && (step.view === 'mode-shuffle-folder');
            },);
            const top = steps.findIndex(function isTop(step,) {
              return step.does === 'scrollListToTop';
            },);
            expect(top,).toBeGreaterThanOrEqual(0,);
            expect(top,).toBeLessThan(shot,);
          },
        },),
        it({
          name: 'opens the deck from the round button and shoots it for the deck-opened view',
          fn: async () => {
            const steps = playerSearchAndDeckOpenedSteps();
            const playerShot = steps.findIndex(function isPlayer(step,) {
              return (step.does === 'shot') && (step.view === 'player');
            },);
            const tap = steps.findIndex(function isRoundButton(step,) {
              return (step.does === 'tap') && (step.label.kind === 'description')
                && (step.label.match === 'contains') && (step.label.value === 'Opens the playback controls');
            },);
            const paused = steps.findIndex(function isPause(step,) {
              return (step.does === 'waitFor') && (step.label.kind === 'description')
                && (step.label.value === 'Pause');
            },);
            const deckShot = steps.findIndex(function isDeck(step,) {
              return (step.does === 'shot') && (step.view === 'deck-opened');
            },);
            expect(tap,).toBeGreaterThan(playerShot,);
            expect(paused,).toBeGreaterThan(tap,);
            expect(deckShot,).toBeGreaterThan(paused,);
            expect(steps.slice(
              tap,
              deckShot,
            ).some(function isKey(step,): boolean { return step.does === 'key'; },),).toBe(false,);
          },
        },),
        it({
          name: 'waits for either File details log line, scrolls down for a second picture and dismisses the dialog',
          fn: async () => {
            const steps = mainDeviceSteps();
            const logged = steps.findIndex(function isDetailsWait(step,) {
              return (step.does === 'waitForAnyLog')
                && step.markers.includes('file details shown',)
                && step.markers.includes('file details reading',);
            },);
            const shot = steps.findIndex(function isDetails(step,) {
              return (step.does === 'shot') && (step.view === 'details');
            },);
            expect(logged,).toBeGreaterThanOrEqual(0,);
            expect(logged,).toBeLessThan(shot,);
            const scrolled = steps.findIndex(function isDetailsScrolled(step,) {
              return (step.does === 'shot') && (step.view === 'details-scrolled');
            },);
            expect(scrolled,).toBeGreaterThan(shot,);
            expect(steps.slice(shot, scrolled,).some(function scrolls(step,): boolean {
              return step.does === 'swipeUp';
            },),).toBe(true,);
            expect(steps[scrolled + 1],).toEqual({ does: 'tap', label: text('Close',), },);
          },
        },),
        it({
          name: 'shoots the views it waits for, in the order the README shows them',
          fn: async () => {
            /**
             The main device's shots, in order.
             */
            const shots = mainDeviceSteps()
              .filter(function isShot(step,): boolean {
                return step.does === 'shot';
              },)
              .map(function viewOf(step,) {
                return step.does === 'shot' ? step.view : '';
              },);
            expect(shots,).toEqual([
              'library',
              'menu',
              'folders',
              'search',
              'settings',
              'licenses',
              'permissions',
              'details',
              'details-scrolled',
              'paused',
              'search-none',
              'wrapped',
            ],);
          },
        },),
      ],
    },),
  ],
},);
