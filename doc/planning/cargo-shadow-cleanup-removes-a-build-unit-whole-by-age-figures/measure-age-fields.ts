// Measures what three ordinary file operations do to the two times an age can be read from:
// the modification time and the status-change time.
// It is the fixture the proposal's decision 6 stands on, written again so that the reading can be repeated.
//
// It writes only inside the folder it is given, which must be a disposable folder of the caller's own.
// Read-only towards everything else: no build folder, no repository, no home directory is touched.
//
// Run: node measure-age-fields.ts <disposable-folder>
// What it printed on 2026-11-29 is in `measure-age-fields-2026-11-29.txt` beside this file.

import {
  chmodSync,
  cpSync,
  linkSync,
  mkdirSync,
  rmSync,
  statSync,
  utimesSync,
  writeFileSync,
} from 'node:fs';
import { join } from 'node:path';

const DAY_SECONDS = 86_400;
const root = process.argv[2];
if (root === undefined) {
  throw new Error('usage: node measure-age-fields.ts <disposable-folder>');
}

/** A readable form of one file's two times, in days before now, and a note of whether they agree. */
function times(path) {
  const stats = statSync(path);
  const now = Date.now() / 1000;
  const mtime = (now - stats.mtimeMs / 1000) / DAY_SECONDS;
  const ctime = (now - stats.ctimeMs / 1000) / DAY_SECONDS;
  return {
    mtime: mtime.toFixed(2),
    ctime: ctime.toFixed(2),
    agree: Math.abs(mtime - ctime) < 0.01,
  };
}

function report(label, path) {
  const read = times(path);
  const agree = read.agree ? 'equal' : 'different';
  console.log(`${label}\tmtime ${read.mtime} days\tctime ${read.ctime} days\t${agree}`);
}

const folder = join(root, 'age-fields');
rmSync(folder, { recursive: true, force: true });
mkdirSync(folder, { recursive: true });

const fresh = join(folder, 'written-a-moment-ago');
writeFileSync(fresh, 'a\n');
report('a file written a moment ago', fresh);

const old = join(folder, 'mtime-put-nine-days-back');
writeFileSync(old, 'b\n');
const nineDaysAgo = new Date(Date.now() - 9 * DAY_SECONDS * 1000);
utimesSync(old, nineDaysAgo, nineDaysAgo);
report('a file whose mtime was put nine days back with utimes', old);

const copies = [
  ['copied with cpSync preserveTimestamps', join(folder, 'copied-preserving-times')],
  ['copied without preserving times, then utimes', join(folder, 'copied-then-utimes')],
];
cpSync(old, copies[0][1], { preserveTimestamps: true });
report(copies[0][0], copies[0][1]);
cpSync(old, copies[1][1], { preserveTimestamps: false });
utimesSync(copies[1][1], nineDaysAgo, nineDaysAgo);
report(copies[1][0], copies[1][1]);

const modified = join(folder, 'chmod-on-a-nine-day-old-file');
cpSync(old, modified, { preserveTimestamps: true });
report('the same file before a chmod', modified);
const beforeChmod = statSync(modified, { bigint: true });
// A chmod inside the same millisecond as the copy leaves a status-change time the file system cannot tell apart from
// the one it had, so the two operations are separated by a short wait. Atomics.wait blocks; it does not spin.
Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 50);
chmodSync(modified, 0o600);
const afterChmod = statSync(modified, { bigint: true });
report('after a chmod', modified);
// A day is far too coarse to see a chmod move a status-change time that is already now, so the step is printed
// in nanoseconds, which is the resolution this file system keeps:
// what a chmod does is the direction, forward to now, and no tool can put that time back.
const ctimeMoved = (afterChmod.ctimeNs - beforeChmod.ctimeNs) / 1_000n;
const mtimeMoved = (afterChmod.mtimeNs - beforeChmod.mtimeNs) / 1_000n;
console.log(
  `the chmod moved the status-change time forward by ${ctimeMoved} microseconds ` +
    `and the modification time by ${mtimeMoved} microseconds`,
);

const first = join(folder, 'a-second-name');
const second = join(folder, 'the-second-name-itself');
cpSync(old, first, { preserveTimestamps: true });
linkSync(first, second);
const firstStats = statSync(first);
const secondStats = statSync(second);
console.log(
  `two names, one inode\t${firstStats.ino === secondStats.ino ? 'same inode' : 'different inodes'}\t` +
    `ctime ${firstStats.ctimeMs === secondStats.ctimeMs ? 'the same' : 'different'}`,
);
chmodSync(second, 0o640);
report('the first name after a chmod through the second', first);
report('the second name after that chmod', second);
