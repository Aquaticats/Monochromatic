/**
 The counts at a start with a million tracks: empty files in 100,000 folders on the guest's own disk, started twice.
 Empty files make no sound and measure as unreadable; what is counted is the walk, the list and the facts file.
 Times are not of any imitated storage.

 Run as `node guest-scale.ts`.

 @packageDocumentation
 */

import {
  closeSync,
  existsSync,
  mkdirSync,
  openSync,
  readdirSync,
  readFileSync,
  statSync,
  writeFileSync,
} from 'node:fs';

import { startApp, } from './app-session.ts';
import { pause, } from './storages.ts';
import {
  storageCalls,
  totalsByThread,
} from './trace.ts';

/**
 Folders and empty tracks in each.
 */
const SHAPE = { folders: 100_000, tracksPerFolder: 10, } as const;

/**
 Where the files are.
 */
const ROOT = '/var/tmp/million';

/**
 How long each start is watched after its list shows or fails to.
 */
const BOUND_MS = 240_000;

/**
 The numbers below a count.
 */
function below(count: number,): number[] {
  return Array.from({ length: count, }, function index(_unused, at,): number {
    return at;
  },);
}

if (!existsSync(ROOT,)) {
  mkdirSync(ROOT,);
  for (const folder of below(SHAPE.folders,)) {
    /**
     This folder.
     */
    const path = `${ROOT}/set ${String(folder,).padStart(6, '0',)}`;
    mkdirSync(path,);
    for (const track of below(SHAPE.tracksPerFolder,))
      closeSync(openSync(`${path}/${String(track,)}.wav`, 'w',),);
  }
}
mkdirSync('/var/tmp/million-home', { recursive: true, },);
for (const name of ['first', 'second',]) {
  writeFileSync('/proc/sys/vm/drop_caches', '3',);
  /**
   Where this start's trace goes.
   */
  const trace = `/var/tmp/trace-million-${name}`;
  // oxlint-disable-next-line eslint/no-await-in-loop -- the second start follows the first
  const app = await startApp({ music: ROOT, home: '/var/tmp/million-home', tracePath: trace, },);
  // oxlint-disable-next-line eslint/no-await-in-loop -- one wait per start
  const waited = await app.waitFor(/the library screen was projected.*rows=[1-9]/, 0, BOUND_MS,);
  /**
   Time until the list stood, or -1.
   */
  const listMs = waited === -1 ? -1 : Date.now() - app.startedAt;
  // oxlint-disable-next-line eslint/no-await-in-loop -- let the walk and the writes go on
  await pause(30_000,);
  // oxlint-disable-next-line eslint/no-await-in-loop -- quit ends this start
  const quit = await app.quit();
  /**
   Calls on the storage, the facts folder included.
   */
  const calls = storageCalls({ trace: readFileSync(trace, 'utf8',), roots: [ROOT,], },);
  /**
   The facts folder.
   */
  const hidden = `${ROOT}/.monochromatic-music-player`;
  process.stdout.write(`${JSON.stringify({
    start: name,
    listMs,
    quit,
    calls: totalsByThread(calls,),
    facts: existsSync(hidden,)
      ? readdirSync(hidden,).map(function size(entry,): string {
        return `${entry} ${String(statSync(`${hidden}/${entry}`,).size,)} bytes`;
      },)
      : [],
  },)}\n`,);
}
process.exit(0,);
