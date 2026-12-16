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
} from 'node:fs/promises';
import { join, } from 'node:path';

import { removeJudgedEntry, } from './log-lock-removal.ts';

await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'log-lock-records-',),);

/** Fixture root this suite shares; `scratchDirectory` owns its removal. */
const SCRATCH = scratchDirectory.path;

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
            const judgedStat = await stat(lockPath,);
            await rm(lockPath, { recursive: true, force: true, },);
            await mkdir(lockPath,);
            const removed = await removeJudgedEntry({
              path: lockPath,
              kind: 'lock',
              expected: {
                ino: judgedStat.ino,
                dev: judgedStat.dev,
              },
            },);
            expect(removed,)
              .toBe(false,);
            expect((await stat(lockPath,)).isDirectory(),)
              .toBe(true,);
            await rm(lockPath, { recursive: true, force: true, },);
          },
        },),
      ],
    },),
  ],
},);
