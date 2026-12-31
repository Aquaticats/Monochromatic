/**
 The isolated File details library and keyboard selection.
 Start every selection at the nearer edge so any one check also works alone.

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
  const library = join(
    context.base,
    'file-details-library',
  );
  /**
   Valid files are shared with the Rust File details tests.
   */
  const fixtures = join(
    context.config
      .appDir,
    'fixture',
  );
  /**
   Bind destinations in the same order as the keyboard walk.
   */
  const [damaged, ordinary, archived, enhanced,] = TRACKS;
  await mkdir(
    library,
    { recursive: true, },
  );
  await Promise.all([
    writeFile(
      join(
        library,
        damaged,
      ),
      'This file contains no audio header.',
    ),
    copyFile(
      join(
        fixtures,
        'tone.wav',
      ),
      join(
        library,
        ordinary,
      ),
    ),
    copyFile(
      join(
        fixtures,
        'invented-matroska.mka',
      ),
      join(
        library,
        archived,
      ),
    ),
    copyFile(
      join(
        fixtures,
        'tone.he-aac.m4a',
      ),
      join(
        library,
        enhanced,
      ),
    ),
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
 Drops the extension to match how the list draws the title.

 @param track - fixture filename

 @returns name under the keyboard ring
 */
function titleOf(track: DetailsTrack,): string {
  return track.slice(
    0,
    track.lastIndexOf('.',),
  );
}

/**
 Walks from Home or End to the adjacent pair of rows.
 A key that leaves the ring in place need not cause a new state line.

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
  /**
   The first and last rows are directly reachable.
   Each inner row is one key away from its nearest edge.
   */
  const [first, second, , last,] = TRACKS;
  /**
   Which side of the list to start from.
   */
  const fromHome = (track === first) || (track === second);
  /**
   The anchor row of this keyboard walk.
   */
  const edge = fromHome ? first : last;
  if (!(await session.last()).ring_track_title
    .includes(titleOf(edge,),)) {
    await press({
      session,
      act: tapKey(fromHome ? 'home' : 'end',),
      until: function ringOnEdge(state,): boolean {
        return state.ring_track_title
          .includes(titleOf(edge,),);
      },
      what: `the ring on ${edge}`,
    },);
  }
  if (track === edge)
    return;
  await press({
    session,
    act: tapKey(fromHome ? 'down' : 'up',),
    until: function ringOnTrack(state,): boolean {
      return state.ring_track_title
        .includes(titleOf(track,),);
    },
    what: `the ring on ${track}`,
  },);
}
