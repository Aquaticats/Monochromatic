/**
 Step 7 of the music-folder-cache session: deleting the hidden folder while the app runs.

 @packageDocumentation
 */

/* oxlint-disable typescript/require-await -- The Recorder check contract takes a Promise-returning body; this check throws or reads already-loaded state before any await. */
/* oxlint-disable unicorn/consistent-function-scoping -- The helper reads the enclosing step state and is used only there. */


/* oxlint-disable no-restricted-syntax/no-function-root-let -- The step gathers observations from sequential checks into one object across their await scopes, and each let is filled later by a check body rather than read across statements. */


import { rm, } from 'node:fs/promises';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { tapKey, } from './actions.ts';
import { expect, } from './errors.ts';
import { pathExists, } from './files.ts';
import { expectTrackTitles, } from './music-folder-cache-titles.ts';
import {
  cacheFolderOf,
  type DeviceFolders,
  readCacheFolderContents,
  startCacheSession,
  visibleTrackTitles,
} from './music-folder-cache-probes.ts';
import { press, } from './press.ts';
import { quitAndWaitProcessGone, } from './quit-and-wait-process-gone.ts';

/**
 Pause after the hidden folder is deleted while the app runs, in milliseconds.
 */
const DELETION_SETTLE_MS = 500;

/**
 Step 7: deletes the hidden folder while the app runs, then checks the window still responds, still lists the tracks
 and still plays.
 
 @param context - the run's context
 
 @param library - the small library folder
 
 @param deviceA - first device's scratch folders
 
 @example
 ```ts
 await runDeletedHiddenFolderStep({ context, library, deviceA, });
 ```
 */
export async function runDeletedHiddenFolderStep(
  {
    context,
    library,
    deviceA,
  }: {
    readonly context: Parameters<typeof startCacheSession>[0]['context'];
    readonly deviceA: DeviceFolders;
    readonly library: string;
  },
): Promise<void> {
  /**
   Titles before the hidden folder is deleted.
   */
  let beforeTitles: readonly string[] = [];
  /**
   Titles after the hidden folder is deleted.
   */
  let afterTitles: readonly string[] = [];
  /**
   Duration of the track played after the deletion.
   */
  let playedDuration = 0;
  /**
   Whether the app process was still present to answer keys and play.
   */
  let alive = false;
  /**
   Whether the hidden folder came back before the check ended.
   */
  let cameBack = false;
  /**
   Hidden files before deletion.
   */
  let hiddenBefore = 0;
  /**
   Screenshot after deletion.
   */
  /**
   Screenshot after deletion.
   */
  let shot = '';
  /**
   Launch on the library before its hidden folder is deleted.
   */
  await using session = await startCacheSession({
    context,
    library,
    device: deviceA,
    label: 'cache-a-7',
  },);
  beforeTitles = await visibleTrackTitles(session,);
  hiddenBefore = (await readCacheFolderContents(library,)).files
    .length;
  await rm(
    cacheFolderOf(library,),
    {
      recursive: true,
      force: true,
    },
  );
  await wait(DELETION_SETTLE_MS,);
  /**
   State with a track playing after the hidden folder was deleted.
   */
  const playing = await press({
    session,
    act: tapKey('space',),
    until: function startsPlaying(state,): boolean {
      return state.playing && (state.duration > 0);
    },
    what: 'a track playing after the hidden folder was deleted',
  },);
  playedDuration = playing.duration;
  afterTitles = await visibleTrackTitles(session,);
  shot = await session.shot('music-folder-cache-step-7-deleted-hidden-folder',);
  /**
   App process id still running after deletion and key presses.
   */
  const pid = session.appPid();
  alive = (pid !== '') && (await pathExists(`/proc/${pid}`,));
  cameBack = (await readCacheFolderContents(library,)).files
    .length
    > 0;
  await quitAndWaitProcessGone(session,);
  context.recorder
    .setGroup('music-folder-cache',);
  await context.recorder
    .check({
      id: 'music-folder-cache/step-7-hidden-folder-deleted-while-running',
      title: 'deleting the hidden folder while the app runs leaves the list on screen, playback working and the window responsive',
      body: async function deletionAppGoesOn(): Promise<string> {
        expect({
          condition: hiddenBefore > 0,
          message: `the hidden folder held no cache file before deletion, so deleting it tested nothing`,
        },);
        expectTrackTitles({
          titles: beforeTitles,
          expectedWords: [
            'One',
            'Two',
            'Four',
            'Five',
            'Added',
          ],
          forbiddenWords: ['Three',],
          what: 'step 7 list before deletion',
        },);
        expectTrackTitles({
          titles: afterTitles,
          expectedWords: [
            'One',
            'Two',
            'Four',
            'Five',
            'Added',
          ],
          forbiddenWords: ['Three',],
          what: 'step 7 list after deletion',
        },);
        expect({
          condition: playedDuration > 0,
          message: `nothing played after the hidden folder was deleted (duration ${String(playedDuration,)} s)`,
        },);
        expect({
          condition: alive,
          message: 'the app process was gone after the hidden folder was deleted',
        },);
        return `list ${JSON.stringify(afterTitles,)}; played ${String(playedDuration,)} s; hidden folder ${
        cameBack ? 'came back' : 'stayed absent'
      }; shot ${shot}`;
      },
    },);
}
