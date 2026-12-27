/**
 Step 5 of the music-folder-cache session: a read-only music folder.

 @packageDocumentation
 */

/* oxlint-disable typescript/require-await -- The Recorder check contract takes a Promise-returning body; this check throws or reads already-loaded state before any await. */
/* oxlint-disable unicorn/consistent-function-scoping -- The helper reads the enclosing step state and is used only there. */




import {
  chmod,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  chordKeys,
  tapKey,
} from './actions.ts';
import {
  CheckFailureError,
  expect,
} from './errors.ts';
import { buildSmallLibrary, } from './music-folder-cache-library.ts';
import {
  changeTreeModes,
  READ_ONLY_FILE_MODE,
  READ_ONLY_FOLDER_MODE,
  WRITABLE_FILE_MODE,
  WRITABLE_FOLDER_MODE,
} from './music-folder-cache-steps-second-device-and-read-only.ts';
import {
  type DeviceFolders,
  folderWriteReport,
  SWEEP_TIMEOUT_MS,
  startCacheSession,
  visibleTrackTitles,
} from './music-folder-cache-probes.ts';
import { waitForLogLines, } from './music-folder-cache-waits-on-the-app-log.ts';
import { expectTrackTitles, } from './music-folder-cache-titles.ts';
import { press, } from './press.ts';

/**
 The check id and title of the list, playback and responsiveness check of the read-only folder.
 */
const READ_ONLY_LIST_CHECK = {
  id: 'music-folder-cache/step-5-readonly-list-play-and-responsive',
  title: 'on a read-only music folder the list shows, playing works, the window keeps answering keys and the failed facts write is logged',
} as const;

/**
 The check id and title of the Settings line check of the read-only folder.
 */
const READ_ONLY_SETTINGS_LINE_CHECK = {
  id: 'music-folder-cache/step-5-readonly-settings-line',
  title: 'Settings states the read-only folder in one line once the app reports the situation, and says not connected yet while no such report exists',
} as const;

/**
 Why the read-only folder checks cannot run as root: root can write into a folder whose bits forbid writes.
 */
const ROOT_SKIP_REASON = 'the run is root, and root can write into a read-only folder, so the app never sees a failed facts write; run the package as an ordinary user';

/**
 Step 5: opens a read-only music folder, checks the list shows, playing works and the window does not block, then checks
 that Settings states the situation once the app exposes such a report.
 
 @param context - the run's context
 
 @param deviceC - third device's scratch folders
 
 @example
 ```ts
 await runReadOnlyFolderStep({ context, deviceC });
 ```
 */
export async function runReadOnlyFolderStep(
  {
    context,
    deviceC,
  }: {
    readonly context: Parameters<typeof startCacheSession>[0]['context'];
    readonly deviceC: DeviceFolders;
  },
): Promise<void> {
  /**
   Effective user id of the process, or undefined where the runtime has none.
   */
  const effectiveUid = process.geteuid?.() ?? process.getuid?.();
  context.recorder
    .setGroup('music-folder-cache',);
  if (effectiveUid === 0) {
    context.recorder
      .skip({
        ...READ_ONLY_LIST_CHECK,
        reason: ROOT_SKIP_REASON,
      },);
    context.recorder
      .skip({
        ...READ_ONLY_SETTINGS_LINE_CHECK,
        reason: ROOT_SKIP_REASON,
      },);
    return;
  }
  /**
   Read-only library folder built for this step.
   */
  const library = join(
    context.base,
    'music-folder-cache-readonly-library',
  );
  await buildSmallLibrary(library,);
  await changeTreeModes({
    folder: library,
    folderMode: READ_ONLY_FOLDER_MODE,
    fileMode: READ_ONLY_FILE_MODE,
  },);
  /**
   Restores writable modes when the step ends.
   */
  await using _restoredModes = {
    async [Symbol.asyncDispose](): Promise<void> {
      await changeTreeModes({
        folder: library,
        folderMode: WRITABLE_FOLDER_MODE,
        fileMode: WRITABLE_FILE_MODE,
      },);
    },
  };
  {
    /**
     Titles read on the read-only library.
     */
    let titles: readonly string[] = [];
    /**
     Whether the app logged the failed facts flush.
     */
    let flushFailed = false;
    /**
     State when the first track plays.
     */
    let playedDuration = 0;
    /**
     State after Settings opens, proving the window still answers keys.
     */
    let settingsRoute = '';
    /**
     Folder-write fields seen in raw state lines.
     */
    let report: Readonly<Record<string, unknown>> = {};
    /**
     New log line that reports a folder-write notice, if the app writes one.
     */
    let logReport = '';
    /**
     Screenshots of the list and Settings.
     */
    /**
     Screenshot of the list.
     */
    let shot = '';
    /**
     Screenshot of Settings.
     */
    let settingsShot = '';
    /**
     Launch on the read-only library.
     */
    await using session = await startCacheSession({
      context,
      library,
      device: deviceC,
      label: 'cache-c-1',
    },);
    flushFailed = await waitForLogLines({
      session,
      text: 'music-folder facts flush failed',
      atLeast: 1,
      timeoutMs: SWEEP_TIMEOUT_MS,
    },);
    titles = await visibleTrackTitles(session,);
    shot = await session.shot('music-folder-cache-step-5-readonly-list',);
    /**
     State while the first track plays on the read-only folder.
     */
    const playing = await press({
      session,
      act: tapKey('space',),
      until: function plays(state,): boolean {
        return state.playing && (state.duration > 0);
      },
      what: 'the first track playing on the read-only folder',
    },);
    playedDuration = playing.duration;
    /**
     State with Settings open, which also proves keys are not blocked.
     */
    const settings = await press({
      session,
      act: chordKeys({
        mods: [
          'ctrl',
          'alt',
        ],
        key: 's',
      },),
      until: function settingsShows(state,): boolean {
        return state.route === 'Settings';
      },
      what: 'Settings opening on the read-only folder',
    },);
    settingsRoute = settings.route;
    settingsShot = await session.shot('music-folder-cache-step-5-readonly-settings',);
    report = await folderWriteReport(session,);
    logReport = (await session.lines())
      .find(function noticeReport(line,): boolean {
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- Short fixed pattern over one log line naming a folder-write notice.
        return (/folder[- ]write.*(?:notice|Settings line|posted)/iu).test(line,)
          && (!line.includes('music-folder facts flush failed',));
      },) ?? '';
    await press({
      session,
      act: tapKey('escape',),
      until: function playerShows(state,): boolean {
        return state.route === 'Player';
      },
      what: 'the player after Escape closes Settings',
    },);
    context.recorder
      .setGroup('music-folder-cache',);
    await context.recorder
      .check({
        ...READ_ONLY_LIST_CHECK,
        body: async function readOnlyWorks(): Promise<string> {
          expectTrackTitles({
            titles,
            expectedWords: [
              'One',
              'Two',
              'Three',
              'Four',
              'Five',
            ],
            forbiddenWords: [],
            what: 'step 5 read-only list',
          },);
          expect({
            condition: flushFailed,
            message: 'the app never logged the failed facts write on the read-only folder',
          },);
          expect({
            condition: playedDuration > 0,
            message: `playing on the read-only folder reported duration ${String(playedDuration,)}`,
          },);
          expect({
            condition: settingsRoute === 'Settings',
            message: `the window did not open Settings while the read-only folder was open (route ${settingsRoute || 'none'})`,
          },);
          return `titles ${JSON.stringify(titles,)}; playing ${String(playedDuration,)} s; Settings opened; shot ${shot}`;
        },
      });
    await context.recorder
      .check({
        ...READ_ONLY_SETTINGS_LINE_CHECK,
        body: async function settingsLine(): Promise<string> {
        /**
         Report field names the app exposed.
         */
          const keys = Object.keys(report,);
        /**
         Non-empty text values among those fields.
         */
          const lines = Object.values(report,)
            .filter(function isText(value,): value is string {
              return ((typeof value) === 'string') && (value.trim() !== '');
            },);
          if (lines.length > 0) {
          /**
           First non-empty Settings line text the app reported.
           */
            const text = lines[0] ?? '';
            expect({
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- Short fixed pattern over one log line naming a folder-write notice.
              condition: (/can(?:'t| no longer) add files/iu).test(text,),
              message: `the app's folder-write report "${text}" is not the design's Settings line on a read-only folder`,
            },);
            return `Settings line stands: ${text}`;
          }
          if (keys.length > 0)
            throw new CheckFailureError(
              `the app has folder-write fields ${JSON.stringify(keys,)} but no Settings line text on the read-only folder`,
            );
          if (logReport !== '')
            throw new CheckFailureError(
              `the app logged a folder-write report "${logReport.trim()}" but its ui_state has no folder-write Settings line field`,
            );
          return `not connected yet: the app logged the failed facts write but has no folder-write report in ui_state; Settings screenshot ${settingsShot}`;
        },
      },);
  }
}
