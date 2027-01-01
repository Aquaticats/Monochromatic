/**
 Counting what a real program did: each kind of work, from every thread and every program it started,
 and the runs that cannot be counted, which must fail rather than count nothing.

 Linux and `strace` only.

 @module
 */

import {
  mkdir,
  realpath,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import { describe, expect, it, } from '@monochromatic-dev/test-harness-core';

import {
  CannotCountDiskWorkError,
  countDiskWork,
} from '../dist/final/node/count-disk-work-of-a-run.mjs';
import {
  allowedToStartAScript,
  expectDiskWorkOfRunWithin,
} from '../dist/final/node/expect-disk-work-of-a-run.mjs';
import { usingTempDirectory, } from '../dist/final/node/scratch-root.mjs';

/**
 Size of the file the programs work on.
 */
const SIZE = 100;

/**
 A name `strace` has to escape.
 */
const ODD_NAME = 'a "quoted" <angle> é name';

/**
 Time the hung program of one case would sleep, many times the time it is given.
 */
const SLEEP_SECONDS = '30';

/**
 Time the hung program of one case is given.
 */
const SHORT_DEADLINE_MS = 1_000;

/**
 Where programs other than the runtime are found.
 */
const PROGRAM_FOLDERS = '/usr/bin:/bin';

/**
 How many timers this process is waiting on.

 @returns the count

 @example
 ```ts
 timers();
 ```
 */
function timers(): number {
  return process.getActiveResourcesInfo().filter(resource => resource === 'Timeout').length;
}

await describe({
  name: countDiskWork.name,
  concurrency: 1,
  children: [
    it({
      name: 'counts each kind of work on the files of a folder, from other threads too, and the programs started',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'count-disk-work-', },);
        const folder = join(scratch.path, 'counted',);
        await mkdir(folder,);
        const file = join(folder, ODD_NAME,);
        const other = join(folder, 'other',);
        const moved = join(folder, 'moved',);
        const absent = join(folder, 'absent',);
        await writeFile(file, 'x'.repeat(SIZE,),);
        await writeFile(other, '',);
        const script = `const fs = require('node:fs');
          const [file, other, moved, absent, folder] = process.argv.slice(1);
          const descriptor = fs.openSync(file, 'r+');
          fs.readSync(descriptor, Buffer.alloc(${String(SIZE,)}), 0, ${String(SIZE,)}, 0);
          fs.fstatSync(descriptor);
          fs.writeSync(descriptor, 'y');
          fs.fsyncSync(descriptor);
          fs.fdatasyncSync(descriptor);
          fs.ftruncateSync(descriptor, ${String(SIZE,)});
          fs.closeSync(descriptor);
          fs.statSync(file);
          try { fs.openSync(absent, 'r'); } catch (error) { if (error.code !== 'ENOENT') throw error; }
          fs.renameSync(other, moved);
          fs.unlinkSync(moved);
          fs.readdirSync(folder);
          require('node:child_process').spawnSync('/usr/bin/true');
          fs.promises.stat(file);`;
        const run = await countDiskWork({
          command: process.execPath,
          args: ['--eval', script, file, other, moved, absent, folder,],
          env: { PATH: PROGRAM_FOLDERS, },
          cwd: scratch.path,
          folders: [folder,],
        },);
        expect(run.paths.get(file,),).toEqual({
          opens: 1,
          failedOpens: 0,
          stats: 3,
          reads: 1,
          bytesRead: SIZE,
          listings: 0,
          maps: 0,
          writes: 1,
          syncs: 2,
          changes: 1,
        },);
        expect(run.paths.get(absent,)?.failedOpens,).toBe(1,);
        expect(run.paths.get(other,)?.changes,).toBe(1,);
        expect(run.paths.get(moved,)?.changes,).toBe(2,);
        expect(run.paths.get(folder,)?.opens,).toBe(1,);
        expect(run.paths.get(folder,)?.listings,).toBeGreaterThan(0,);
        expect(run.programs,).toEqual(['/usr/bin/true',],);
      },
    },),
    it({
      name: 'follows a program the program starts, and hands over both output streams',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'count-disk-work-child-', },);
        const file = join(folder.path, 'file',);
        await writeFile(file, 'kept\n',);
        const run = await countDiskWork({
          command: '/usr/bin/sh',
          args: ['-c', 'cat; /usr/bin/cat "$1"; echo mistake >&2', 'sh', file,],
          input: 'typed\n',
          env: { PATH: PROGRAM_FOLDERS, },
          cwd: folder.path,
          folders: [folder.path,],
        },);
        expect(run.outputText,).toBe('typed\nkept\n',);
        expect(run.errorText,).toBe('mistake\n',);
        expect(run.paths.get(file,)?.opens,).toBe(1,);
        expect(run.programs.length,).toBe(2,);
      },
    },),
    it({
      name: 'fails instead of counting nothing when strace is not there, and leaves no wait behind',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'count-disk-work-blind-', },);
        const timersBefore = timers();
        await expect(countDiskWork({
          command: '/usr/bin/true',
          env: { PATH: folder.path, },
          cwd: folder.path,
          folders: [folder.path,],
        },),)
          .rejects
          .toThrow('strace could not be started',);
        // A wait left armed would keep the test's process until the run's whole deadline has passed.
        expect(timers(),).toBe(timersBefore,);
      },
    },),
    it({
      name: 'fails when the trace does not show the program starting, though the status is the expected one',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'count-disk-work-unstarted-', },);
        await expect(countDiskWork({
          command: join(folder.path, 'no-such-program',),
          env: { PATH: PROGRAM_FOLDERS, },
          cwd: folder.path,
          folders: [folder.path,],
          expectedStatus: 1,
        },),)
          .rejects
          .toThrow('so it saw nothing of the run',);
      },
    },),
    it({
      name: 'fails a run that ends with another status, since it did not do its job',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'count-disk-work-status-', },);
        await expect(countDiskWork({
          command: '/usr/bin/false',
          env: { PATH: PROGRAM_FOLDERS, },
          cwd: folder.path,
          folders: [folder.path,],
        },),)
          .rejects
          .toThrow(CannotCountDiskWorkError,);
      },
    },),
    it({
      name: 'kills a program that hangs and fails',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'count-disk-work-hung-', },);
        await expect(countDiskWork({
          command: '/usr/bin/sleep',
          args: [SLEEP_SECONDS,],
          env: { PATH: PROGRAM_FOLDERS, },
          cwd: folder.path,
          folders: [folder.path,],
          deadlineMs: SHORT_DEADLINE_MS,
        },),)
          .rejects
          .toThrow('ended with status null',);
      },
    },),
  ],
},);

await describe({
  name: expectDiskWorkOfRunWithin.name,
  concurrency: 1,
  children: [
    it({
      name: 'passes a run within its bound and fails the same run when it reads its file once more',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'count-disk-work-judged-', },);
        const file = join(folder.path, 'file',);
        await writeFile(file, 'x'.repeat(SIZE,),);
        const readingTimes = (times: number,) => ({
          what: 'reading',
          command: process.execPath,
          args: [
            '--eval',
            'for (let done = 0; done < Number(process.argv[2]); done += 1) require("node:fs").readFileSync(process.argv[1])',
            file,
            String(times,),
          ],
          env: { PATH: PROGRAM_FOLDERS, },
          cwd: folder.path,
          folders: [folder.path,],
          allowed: () => ({
            opens: 1,
            stats: 1,
            reads: 2,
            bytesRead: SIZE,
          }),
          mustOpen: [file,],
        });
        await expectDiskWorkOfRunWithin(readingTimes(1,),);
        const readingTwice = expectDiskWorkOfRunWithin(readingTimes(2,),);
        await expect(readingTwice,)
          .rejects
          .toThrow(`${file}: opens 2, at most 1 needed`,);
      },
    },),
  ],
},);

await describe({
  name: allowedToStartAScript.name,
  concurrency: 1,
  children: [
    it({
      name: 'allows a script what starting one by the same first line takes of it, and no read of its own',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'count-disk-work-started-', },);
        const root = await realpath(scratch.path,);
        const control = join(root, 'control',);
        await mkdir(control,);
        const script = join(root, 'script.mjs',);
        await writeFile(
          script,
          `#!/usr/bin/env node
import { readFileSync, } from 'node:fs';
if (process.argv.includes('--reads-itself'))
  readFileSync(new URL(import.meta.url,),);
`,
          { mode: 0o700, },
        );
        const env = { PATH: `${dirname(process.execPath,)}:${PROGRAM_FOLDERS}`, };
        const toStart = await allowedToStartAScript({
          script,
          folder: control,
          env,
        },);
        const running = (args: readonly string[],) => ({
          what: 'starting the script',
          command: script,
          args,
          env,
          cwd: root,
          folders: [script,],
          allowed: () => toStart,
          mustOpen: [script,],
          programs: [join(
            dirname(process.execPath,),
            'node',
          ),],
        });
        await expectDiskWorkOfRunWithin(running([],),);
        const readingItself = expectDiskWorkOfRunWithin(running(['--reads-itself',],),);
        await expect(readingItself,)
          .rejects
          .toThrow(`${script}: opens ${String((toStart.opens ?? 0) + 1,)}, at most ${String(toStart.opens,)} needed`,);
      },
    },),
  ],
},);
