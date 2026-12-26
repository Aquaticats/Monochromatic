/**
 Controls for the lock of one stand-in's shared state file: a lock left empty
 or naming a dead holder by a stand-in a test ended does not hold the next
 change, and a lock naming a living process is waited for until the wait gives
 up.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { changeJsonStateFile, } from './fixture.json-state-file.ts';
import { it, } from './fixture.test-limits.ts';
import { LAST_RESORT_MS, } from './fixture.test-limits-values.ts';

/**
 Name of the state file each case changes.
 */
const STATE_FILE_NAME = 'state.json';

/**
 Suffix the lock file adds to a state file's name.
 */
const LOCK_SUFFIX = '.lock';

/**
 Longest a case waits for a lock before its control says it was held too long.
 */
const SHORT_GIVE_UP_MS = LAST_RESORT_MS / 100;

/**
 Count the state file holds before any change.
 */
const STARTING_COUNT = 0;

/**
 Count one change adds.
 */
const COUNT_STEP = 1;

/**
 Count the state file holds after one change.
 */
const NEXT_COUNT = STARTING_COUNT + COUNT_STEP;

/**
 Whether a path stands.

 @param path - path to look at

 @returns whether a file stands there
 */
async function fileStands(path: string,): Promise<boolean> {
  try {
    await readFile(path,);
    return true;
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Runs one change that adds one to a state file's number.

 @param path - state file to change

 @param giveUpMs - longest to wait for its lock

 @returns the new count
 */
async function addOne({
  giveUpMs,
  path,
}: {
  readonly giveUpMs?: number;
  readonly path: string;
},): Promise<number> {
  return await changeJsonStateFile({
    ...(giveUpMs === undefined ? {} : { giveUpMs, }),
    path,
    read: async function countNow(): Promise<number> {
      try {
        return Number(await readFile(
          path,
          'utf8',
        ),);
      }
      catch (error: unknown) {
        if (Error.isError(error,) && ('code' in error)
          && (error.code === 'ENOENT'))
          return STARTING_COUNT;
        throw error;
      }
    },
    change(current: number,): readonly [number, number] {
      const next = current + COUNT_STEP;
      return [
        next,
        next,
      ];
    },
  },);
}

await describe({
  name: 'the stand-in state file lock',
  children: [
    it({
      name: 'passes a lock file left empty by a holder killed as it made it',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-json-state-empty-lock-', },);
        /**
         State file the change writes.
         */
        const path = join(
          folder.path,
          STATE_FILE_NAME,
        );
        /**
         Empty lock the killed holder left.
         */
        const lockPath = `${path}${LOCK_SUFFIX}`;
        await writeFile(
          lockPath,
          '',
          { mode: 0o600, },
        );
        expect(await addOne({
          giveUpMs: SHORT_GIVE_UP_MS,
          path,
        },),).toBe(NEXT_COUNT,);
        expect(await fileStands(lockPath,),).toBe(false,);
      },
    },),
    it({
      name: 'passes a lock file naming a process that has ended',
      fn: async () => {
        /**
         Child that ends before its process number goes into the lock.
         */
        const ended = spawn(
          process.execPath,
          ['--eval', '',],
        );
        await once(
          ended,
          'exit',
        );
        expect(ended.pid,).toBeDefined();
        await using folder = await usingTempDirectory({ prefix: 'mvm-json-state-dead-lock-', },);
        /**
         State file the change writes.
         */
        const path = join(
          folder.path,
          STATE_FILE_NAME,
        );
        /**
         Lock the dead process number fills.
         */
        const lockPath = `${path}${LOCK_SUFFIX}`;
        await writeFile(
          lockPath,
          String(ended.pid,),
          { mode: 0o600, },
        );
        expect(await addOne({
          giveUpMs: SHORT_GIVE_UP_MS,
          path,
        },),).toBe(NEXT_COUNT,);
        expect(await fileStands(lockPath,),).toBe(false,);
      },
    },),
    it({
      name: 'waits while a living process holds the lock and says so when the wait passes',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-json-state-live-lock-', },);
        /**
         State file the change would write.
         */
        const path = join(
          folder.path,
          STATE_FILE_NAME,
        );
        /**
         Lock this living process holds.
         */
        const lockPath = `${path}${LOCK_SUFFIX}`;
        await writeFile(
          lockPath,
          String(process.pid,),
          { mode: 0o600, },
        );
        /**
         What the bounded change threw.
         */
        let caught: unknown;
        try {
          await addOne({
            giveUpMs: SHORT_GIVE_UP_MS,
            path,
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('the state file lock stayed held to its deadline',);
        expect(await fileStands(lockPath,),).toBe(true,);
      },
    },),
  ],
},);
