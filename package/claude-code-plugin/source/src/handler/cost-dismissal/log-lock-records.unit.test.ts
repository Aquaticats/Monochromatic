import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  mkdir,
  mkdtempDisposable,
  rm,
  stat,
  utimes,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { removeJudgedEntry, } from './log-lock-removal.ts';
import { LOCK_STALE_MS, } from './log-lock.ts';

await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'log-lock-records-',),);

/** Fixture root this suite shares; `scratchDirectory` owns its removal. */
const SCRATCH = scratchDirectory.path;

/**
 Age of an ownerless lock that is judged abandoned, past the staleness bound.
 */
const ABANDONED_AGE_MS = LOCK_STALE_MS * 2;

await describe({
  name: '',
  children: [
    describe({
      name: removeJudgedEntry.name,
      children: [
        it({
          name: 'puts back a peer lock that replaced the judged entry before removal',
          fn: async () => {
            const lockPath = join(SCRATCH, 'replaced.jsonl.lock',);
            await mkdir(lockPath,);
            // Old as an ownerless lock must be before it is judged gone, so the peer's new one is
            // another entry even where the file system gives it the same inode number.
            const abandonedAt = new Date(Date.now() - ABANDONED_AGE_MS,);
            await utimes(lockPath, abandonedAt, abandonedAt,);
            const judgedStat = await stat(lockPath,);
            await rm(lockPath, { recursive: true, force: true, },);
            await mkdir(lockPath,);
            const removed = await removeJudgedEntry({
              path: lockPath,
              kind: 'lock',
              expected: {
                ino: judgedStat.ino,
                dev: judgedStat.dev,
                mtimeMs: judgedStat.mtimeMs,
              },
            },);
            expect(removed,)
              .toBe(false,);
            expect((await stat(lockPath,)).isDirectory(),)
              .toBe(true,);
            await rm(lockPath, { recursive: true, force: true, },);
          },
        },),
        it({
          name: 'puts back a peer lock that was given the inode number of the judged one',
          fn: async () => {
            const lockPath = join(SCRATCH, 'same-number.jsonl.lock',);
            await mkdir(lockPath,);
            const peerStat = await stat(lockPath,);
            // What ext4 leaves a remover holding: the judged entry's number is now the peer's,
            // and only the time tells the abandoned lock from the new one. Stated here, because
            // not every file system hands a number out again.
            const removed = await removeJudgedEntry({
              path: lockPath,
              kind: 'lock',
              expected: {
                ino: peerStat.ino,
                dev: peerStat.dev,
                mtimeMs: peerStat.mtimeMs - ABANDONED_AGE_MS,
              },
            },);
            expect(removed,)
              .toBe(false,);
            expect((await stat(lockPath,)).isDirectory(),)
              .toBe(true,);
            await rm(lockPath, { recursive: true, force: true, },);
          },
        },),
        it({
          name: 'removes the entry that is still the judged one',
          fn: async () => {
            const lockPath = join(SCRATCH, 'still-judged.jsonl.lock',);
            await mkdir(lockPath,);
            const judgedStat = await stat(lockPath,);
            const removed = await removeJudgedEntry({
              path: lockPath,
              kind: 'lock',
              expected: {
                ino: judgedStat.ino,
                dev: judgedStat.dev,
                mtimeMs: judgedStat.mtimeMs,
              },
            },);
            expect(removed,)
              .toBe(true,);
            await expect(stat(lockPath,),)
              .rejects
              .toThrow('ENOENT',);
          },
        },),
      ],
    },),
  ],
},);
