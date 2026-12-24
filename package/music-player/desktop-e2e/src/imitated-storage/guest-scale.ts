#!/usr/bin/env node
/**
 The counts at a start with a million tracks: empty files in 100,000 folders on the guest's own disk, started twice.
 Empty files make no sound and measure as unreadable; what is counted is the walk, the list and the facts file.
 Times are not of any imitated storage.

 Run as `node guest-scale.ts`.

 @packageDocumentation
 */

import {
  mkdir,
  open,
  readdir,
  readFile,
  stat,
  writeFile,
} from 'node:fs/promises';

import {
  pathExists,
  storageCalls,
  totalsByThread,
} from '@monochromatic-dev/imitated-storage-core/ts';

import { showsListWithRows, } from './app-log-lines.ts';
import { startApp, } from './app-session.ts';
import { sayResult, } from './say-result.ts';
import { setTimeout as pause, } from 'node:timers/promises';

/**
 Folders and empty tracks in each.
 */
const SHAPE = {
  folders: 100_000,
  tracksPerFolder: 10,
} as const;

/**
 Where the files are.
 */
const ROOT = '/var/tmp/million';

/**
 How long each start is watched after its list shows or fails to.
 */
const BOUND_MS = 240_000;

/**
 Digits of a folder's number.
 */
const NAME_DIGITS = 6;

/**
 How long the walk and the writes are given after the list stands.
 */
const SETTLE_MS = 30_000;

/**
 The numbers below a count.

 @param count - how many

 @returns zero up to one less than the count
 */
function below(count: number,): number[] {
  return Array.from(
    { length: count, },
    function index(
      _unused,
      at,
    ): number {
      return at;
    },
  );
}

// Every folder and file is made one after another: the order in which the entries are made stays the same.
if (!(await pathExists(ROOT,))) {
  await mkdir(ROOT,);
  for (const folder of below(SHAPE.folders,)) {
    /**
     This folder.
     */
    const path = `${ROOT}/set ${String(folder,)
      .padStart(NAME_DIGITS,
        '0',
      )}`;
    // oxlint-disable-next-line eslint/no-await-in-loop -- entries are made in order
    await mkdir(path,);
    for (const track of below(SHAPE.tracksPerFolder,)) {
      /**
       An empty track, closed as soon as it stands.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- entries are made in order
      const file = await open(
        `${path}/${String(track,)}.wav`,
        'w',
      );
      // oxlint-disable-next-line eslint/no-await-in-loop -- entries are made in order
      await file.close();
    }
  }
}
await mkdir(
  '/var/tmp/million-home',
  { recursive: true, },
);
for (const name of [
  'first',
  'second',
]) {
  // oxlint-disable-next-line eslint/no-await-in-loop -- emptied before each start
  await writeFile(
    '/proc/sys/vm/drop_caches',
    '3',
  );
  /**
   Where this start's trace goes.
   */
  const trace = `/var/tmp/trace-million-${name}`;
  /**
   The running app.
   */
  // oxlint-disable-next-line eslint/no-await-in-loop -- the second start follows the first
  const app = await startApp({
    music: ROOT,
    home: '/var/tmp/million-home',
    tracePath: trace,
  },);
  /**
   Wait until rows stood in the window, or -1.
   */
  // oxlint-disable-next-line eslint/no-await-in-loop -- one wait per start
  const waited = await app.waitFor(
    showsListWithRows,
    0,
    BOUND_MS,
  );
  /**
   Time until the list stood, or -1.
   */
  const listMs = waited === (-1) ? -1 : Date.now() - app.startedAt;
  // oxlint-disable-next-line eslint/no-await-in-loop -- let the walk and the writes go on
  await pause(SETTLE_MS,);
  /**
   How the quit went.
   */
  // oxlint-disable-next-line eslint/no-await-in-loop -- quit ends this start
  const quit = await app.quit();
  /**
   Calls on the storage, the facts folder included.
   */
  const calls = storageCalls({
    // oxlint-disable-next-line eslint/no-await-in-loop -- read after this start ended
    trace: await readFile(
      trace,
      'utf8',
    ),
    roots: [ROOT,],
  },);
  /**
   The facts folder.
   */
  const hidden = `${ROOT}/.monochromatic-music-player`;
  /**
   What the facts folder holds.
   */
  // oxlint-disable-next-line eslint/no-await-in-loop -- looked at before the next start changes it
  const facts = await pathExists(hidden,)
    // oxlint-disable-next-line eslint/no-await-in-loop -- looked at before the next start changes it
    ? await Promise.all((await readdir(hidden,)).map(async function size(entry,): Promise<string> {
      return `${entry} ${String((await stat(`${hidden}/${entry}`,)).size,)} bytes`;
    },),)
    : [];
  // oxlint-disable-next-line eslint/no-await-in-loop -- printed before the next start begins
  await sayResult(`${JSON.stringify({
    start: name,
    listMs,
    quit,
    calls: totalsByThread(calls,),
    facts,
  },)}\n`,);
}
process.exit(0,);
