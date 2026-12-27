/**
 Reading what a music-folder-cache session reported in its log, on its screen and in an open trace.

 @packageDocumentation
 */

/* oxlint-disable eslint/init-declarations -- The variable is filled inside the step before its check reads it. */
/* oxlint-disable eslint/prefer-named-capture-group -- The capture positions are the fixed fields of one short app-written name or trace line. */
/* oxlint-disable typescript/no-unsafe-type-assertion -- The caught value is checked at run time for its Node error code before use. */


/* oxlint-disable no-restricted-syntax/no-function-root-let -- The step gathers observations from sequential checks into one object across their await scopes, and each let is filled later by a check body rather than read across statements. */


import { readFile, } from 'node:fs/promises';

import {
  chordKeys,
  focusIs,
} from './actions.ts';
import { CheckFailureError, } from './errors.ts';
import { numbersBelow, } from './numbers-below.ts';
import { pollUntilDeadline, } from './poll.ts';
import { press, } from './press.ts';
import type { Session, } from './session.ts';
import { stateJsonOf, } from './ui-state.ts';

/**
 How long one key that may change nothing waits for a state line.
 */
const TOLERANT_STEP_MS = 400;

/**
 Largest track list the session walks when reading row titles.
 */
const MAX_LISTED_TRACKS = 64;

/**
 Pause between two reads of the trace or the log while waiting, in milliseconds.
 */
const PROBE_POLL_MS = 100;

/**
 Counts the distinct track fingerprints a session's log reports as measured, so a sweep logged twice and a second
 sweep that skipped a track count once.
 
 @param session - running session
 
 @returns number of distinct measured fingerprints
 
 @example
 ```ts
 await measuredTrackCount(session);
 ```
 */
export async function measuredTrackCount(session: Session,): Promise<number> {
  /**
   Distinct fingerprints named by measured log lines.
   */
  const keys = new Set<string>();
  for (const line of await session.lines()) {
    if (!line.includes('measured; upsert queued',))
      continue;
    /**
     Fingerprint field of this measured line.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- Short fixed fingerprint pattern over one bounded log line.
    const matched = /\bkey=(\d+)/u.exec(line,);
    if (matched?.[1] !== undefined)
      keys.add(matched[1],);
    else
      keys.add(line,);
  }
  return keys.size;
}

/**
 Reads the titles of the track list on screen by focusing the list and stepping the ring down its rows.
 
 @param session - running session on the player page
 
 @returns the row titles in screen order
 
 @throws CheckFailureError when the track list does not take the keyboard
 
 @example
 ```ts
 const titles = await visibleTrackTitles(session);
 ```
 */
export async function visibleTrackTitles(session: Session,): Promise<readonly string[]> {
  await press({
    session,
    act: chordKeys({
      mods: ['alt',],
      key: '2',
    },),
    until: focusIs('track-list',),
    what: 'the track list',
  },);
  /**
   Sends one key that moves the ring and returns the state after the ring moved to another row, or the latest state
   when the key changed nothing at the list's end.
   
   @param key - compositor key name
   
   @param previousRing - ring row number before the key
   
   @returns the state after the ring moved, or the latest state when it stayed
   */
  async function ringAfterKey(
    key: string,
    previousRing: number,
  ): Promise<Awaited<ReturnType<Session['last']>>> {
    /**
     Sequence number before the key, so an old state cannot count as its effect.
     */
    const after = await session.seq();
    await session.tap(key,);
    try {
      return await session.waitState({
        after,
        predicate: function ringMoved(state,): boolean {
          return (state.ring_track_title !== '') && (state.ring_track !== previousRing);
        },
        what: `the ring moving after ${key}`,
        timeoutMs: TOLERANT_STEP_MS,
      },);
    }
    catch (error: unknown) {
      if (error instanceof CheckFailureError)
        return await session.last();
      throw error;
    }
  }
  /**
   State with the ring on the first row after Home.
   */
  const beforeHome = await session.last();
  const first = await ringAfterKey(
    'home',
    beforeHome.ring_track,
  );
  /**
   Titles collected so far.
   */
  const titles: string[] = [];
  if (first.ring_track_title !== '')
    titles.push(first.ring_track_title,);
  for (const _step of numbersBelow(MAX_LISTED_TRACKS,)) {
    /**
     State before stepping the ring down one row.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- Each Down press depends on the row the previous one reached.
    const before = await session.last();
    /**
     State after stepping the ring down one row.
     */
    const next = await ringAfterKey(
      'down',
      before.ring_track,
    );
    /**
     Title now under the ring.
     */
    const title = next.ring_track_title;
    if ((title === '') || titles.includes(title,))
      break;
    titles.push(title,);
  }
  return titles;
}

/**
 Reads the music files under the library that appeared in an `strace` open trace.
 
 @param tracePath - file `strace --output` wrote
 
 @param library - library folder whose audio files count
 
 @returns sorted distinct audio file paths opened under the library
 
 @throws Error when the trace exists but cannot be read
 
 @example
 ```ts
 await openedMusicFiles({ tracePath, library, });
 ```
 */
export async function openedMusicFiles(
  {
    tracePath,
    library,
  }: {
    readonly library: string;
    readonly tracePath: string;
  },
): Promise<readonly string[]> {
  /**
   Trace text, empty when the file was not created yet.
   */
  let text: string;
  try {
    text = await readFile(
      tracePath,
      'utf8',
    );
  }
  catch (error: unknown) {
    if (((error as NodeJS.ErrnoException).code) === 'ENOENT')
      return [];
    throw error;
  }
  /**
   Library prefix that names a path below this library.
   */
  const prefix = `${library}/`;
  /**
   Audio extensions the app opens for measurement or playback.
   */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- Short fixed pattern over one log or trace line; the input is one bounded line per match.
  const audio = /\.(?:wav|flac|mp3|ogg|opus|m4a|aac)$/iu;
  /**
   Quoted path arguments of open calls.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- Short fixed pattern over one log or trace line; the input is one bounded line per match.
  const quoted = /"((?:[^"\\]|\\.)*)"/gu;
  /**
   Collected paths.
   */
  const found = new Set<string>();
  for (const line of text.split('\n',)) {
    if (!((line.includes('open(',)) || (line.includes('openat('))
      || (line.includes('openat2('))))
      continue;
    for (const match of line.matchAll(quoted,)) {
      /**
       Unquoted path of this argument.
       */
      const candidate = match[1] ?? '';
      if (candidate.startsWith(prefix,) && audio.test(candidate,))
        found.add(candidate,);
    }
  }
  return [...found,].toSorted();
}

/**
 Waits until a trace records at least one music file open, the positive control for the open trace.
 
 @param tracePath - file `strace --output` writes
 
 @param library - library folder whose audio files count
 
 @param timeoutMs - how long to wait, in milliseconds
 
 @returns whether a music open appeared
 
 @example
 ```ts
 await waitForMusicOpen({ tracePath, library, timeoutMs: 5_000, });
 ```
 */
export async function waitForMusicOpen(
  {
    tracePath,
    library,
    timeoutMs,
  }: {
    readonly library: string;
    readonly timeoutMs: number;
    readonly tracePath: string;
  },
): Promise<boolean> {
  return await pollUntilDeadline({
    timeoutMs,
    intervalMs: PROBE_POLL_MS,
    check: async function opened(): Promise<boolean> {
      return (await openedMusicFiles({
        tracePath,
        library,
      },)).length > 0;
    },
  },);
}

/**
 Reads the raw `ui_state` objects whose field names report a folder-write situation.
 
 @param session - running session
 
 @returns the folder-write fields with their values, empty when the app has no such report yet
 
 @example
 ```ts
 const report = await folderWriteReport(session);
 ```
 */
export async function folderWriteReport(session: Session,): Promise<Readonly<Record<string, unknown>>> {
  /**
   Fields whose name names a folder-write report.
   */
  const report: Record<string, unknown> = {};
  for (const line of await session.lines()) {
    /**
     JSON text of this state line, empty for other lines.
     */
    const json = stateJsonOf(line,);
    if (json === '')
      continue;
    /**
     Decoded object of the state line, or undefined when it is not an object.
     */
    let decoded: unknown = undefined;
    try {
      decoded = JSON.parse(json,);
    }
    catch (error: unknown) {
      if (error instanceof SyntaxError)
        continue;
      throw error;
    }
    if (((typeof decoded) !== 'object') || (decoded === null))
      continue;
    for (const [key, value,] of Object.entries(decoded,)) {
      // oxlint-disable-next-line no-restricted-syntax/no-regex -- Short fixed field-name pattern over one bounded state-line key.
      if (/folder[_-]?write/iu.test(key,))
        report[key] = value;
    }
  }
  return report;
}


/**
 The path prefix `strace` traces below, kept for a reader of a failure.
 */
export const OPEN_TRACE_READY: boolean = true;
