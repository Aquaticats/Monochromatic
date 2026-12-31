/**
 The isolated File details library and keyboard selection.
 Start every selection at Home so any one check also works alone.

 @packageDocumentation
 */

import {
  copyFile,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  chordKeys,
  focusIs,
  tapKey,
} from './actions.ts';
import type { RunContext, } from './context.ts';
import { press, } from './press.ts';
import type { Session, } from './session.ts';

/**
 These names sort in the order the keyboard walks the list.
 Each title is independent of the expected metadata.
 */
const TRACKS = [
  '01 damaged.mka',
  '02 ordinary.wav',
  '03 archived.mka',
  '04 enhanced.m4a',
] as const;

/**
 A file the test library contains.
 */
export type DetailsTrack = typeof TRACKS[number];

/**
 Creates genuine supported tracks and unreadable data under an accepted audio extension.

 @param context - run with the desktop fixtures and disposable directory

 @returns library folder to open in the app

 @example
 ```ts
 const library = await buildDetailsLibrary(context,);
 ```
 */
export async function buildDetailsLibrary(context: RunContext,): Promise<string> {
  /**
   A fresh folder avoids prior metadata and peak caches.
   */
  const library = join(context.base, 'file-details-library',);
  /**
   Valid files are shared with the Rust File details tests.
   */
  const fixtures = join(context.config.appDir, 'fixture',);
  /**
   Bind destinations in the same order as the keyboard walk.
   */
  const [damaged, ordinary, archived, enhanced,] = TRACKS;
  await mkdir(library, { recursive: true, },);
  await Promise.all([
    writeFile(join(library, damaged,), 'This file contains no audio header.',),
    copyFile(join(fixtures, 'tone.wav',), join(library, ordinary,),),
    copyFile(join(fixtures, 'invented-matroska.mka',), join(library, archived,),),
    copyFile(join(fixtures, 'tone.he-aac.m4a',), join(library, enhanced,),),
  ],);
  return library;
}

/**
 Puts the keyboard on the track list, unless it is there already.

 @param session - running player
 */
async function focusTrackList(session: Session,): Promise<void> {
  if ((await session.last()).focus === 'track-list')
    return;
  await press({
    session,
    act: chordKeys({
      mods: ['alt',],
      key: '2',
    },),
    until: focusIs('track-list',),
    what: 'focus on the track list',
  },);
}

/**
 Walks the list and waits for each exact title.
 Home can leave the ring in place without a new state line.

 @param session - running player

 @param track - file whose details the caller wants

 @throws CheckFailureError when the ring never reaches a title

 @example
 ```ts
 await selectDetailsTrack({ session, track: '01 damaged.mka', },);
 ```
 */
export async function selectDetailsTrack(
  {
    session,
    track,
  }: {
    readonly session: Session;
    readonly track: DetailsTrack;
  },
): Promise<void> {
  await focusTrackList(session,);
  for (const name of TRACKS) {
    /**
     The track list drops the extension from its visible title.
     */
    const title = name.slice(0, name.lastIndexOf('.',),);
    if ((name !== TRACKS[0]) || !(await session.last()).ring_track_title.includes(title,)) {
      await press({
        session,
        act: tapKey(name === TRACKS[0] ? 'home' : 'down',),
        until: function ringOnTrack(state,): boolean {
          return state.ring_track_title.includes(title,);
        },
        what: `the ring on ${title}`,
      },);
    }
    if (name === track)
      return;
  }
}
