/**
 The built package exports the agent watch's keys and turn cap and the send-back's brief and launch command: the functions the two
 commands share, read from the copy the exports map hands a user of this package.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  SEND_BACK_HEAD,
  SEND_BACK_TAIL,
  SEND_BACK_TURN_CAP_FALLBACK,
  TURN_CAP_MARGIN,
  endedKeysOf,
  keyOfRunName,
  runNumberInFolder,
  sendBackLaunchCommandOf,
  turnCapOfASendBack,
  wholeBriefOf,
} from '../dist/final/node/index.mjs';

/**
 The number of characters of a run's name that a key is.
 */
const KEY_LENGTH = 40;

await describe({
  name: 'the agent watch names read from the built package',
  children: [
    it({
      name: 'reads the first forty characters of a run name as its key, and the attempt number of a run folder',
      fn: async () => {
        /**
         A run name longer than a key.
         */
        const name = 'this-run-name-is-longer-than-forty-characters-for-sure';
        expect(keyOfRunName({ name, },),).toBe(name.slice(0, KEY_LENGTH,),);
        expect(runNumberInFolder({ entry: `${name}-12`, name, },),).toEqual({ number: 12, },);
        expect(runNumberInFolder({ entry: `${name}-x`, name, },),).toEqual({},);
        expect(runNumberInFolder({ entry: 'another-12', name, },),).toEqual({},);
      },
    },),
    it({
      name: 'names every ended key once and leaves out the handled keys and the keys a running unit holds',
      fn: async () => {
        expect(endedKeysOf({
          keys: [
            'ended-key',
            'handled-key',
            'running-key',
            'ended-key',
          ],
          leave: new Set(['handled-key',],),
          unitsText: 'pi-running-key.service loaded active running',
        },),).toEqual(['ended-key',],);
      },
    },),
    it({
      name: 'wraps a brief in the head and tail every brief carries and refuses one with no body',
      fn: async () => {
        /**
         The whole brief one title and task make.
         */
        const whole = wholeBriefOf({
          brief: '# A title\n\nDo the task.\n',
          head: SEND_BACK_HEAD,
          tail: SEND_BACK_TAIL,
        },);
        expect(whole,).toContain('# A title\n\nRead these first, whole:');
        expect(whole,).toContain('## The task\n\nDo the task.');
        expect(whole,).toContain('stress-ng');
        expect(function buildFromATitleOnly() {
          wholeBriefOf({
            brief: '# Only a title',
            head: SEND_BACK_HEAD,
            tail: SEND_BACK_TAIL,
          },);
        },).toThrow();
      },
    },),
    it({
      name: 'builds the launch unit command with the run, branch and turn cap it was given',
      fn: async () => {
        /**
         The command the send-back asks the manager for.
         */
        const command = sendBackLaunchCommandOf({
          run: {
            checkoutFolder: '/repo',
            runsFolder: '/runs',
            name: 'copy-route',
            newRunNumber: 2,
            branch: 'feat/copy-route',
            promptFile: '/state/copy-route.whole.md',
            sessionFile: '/sessions/a.jsonl',
            turnCap: 583,
            cpuPercent: 400,
            memory: '6G',
            taskCount: 2_048,
            wallSeconds: 3_600,
            provider: 'rate-limit-fallback',
            model: 'writer',
          },
          unit: {
            name: 'launch-copy-route-2',
            cpuPercent: 100,
            memory: '1G',
            taskCount: 256,
            ioWeight: 1,
          },
          sessionPath: '/bin',
          home: '/fixture/homedir',
          node: '/bin/node',
          launcherEntry: '/pkg/src/start-pi-run-in-a-worktree.ts',
        },);
        expect(command.command,).toBe('systemd-run',);
        expect(command.words,).toContain('--unit=launch-copy-route-2',);
        expect(command.words,).toContain('--name=copy-route',);
        expect(command.words,).toContain('--branch=feat/copy-route',);
        expect(command.words,).toContain('--session=/sessions/a.jsonl',);
        expect(command.words,).toContain('--turn-cap=583',);
        expect(command.words,).toContain('--runs-folder=/runs',);
      },
    },),
    it({
      name: 'sizes the turn cap a quarter above the longest finished run of the last seven days, leaving out a plain file beside the run folders, and from the fallback when the window holds none',
      fn: async () => {
        /**
         A runs folder of the test's own.
         */
        const path = await mkdtemp(join(scratchRoot(), 'pi-send-back-cap-',),);
        await using folder = {
          path,
          async [Symbol.asyncDispose]() {
            await rm(path, { recursive: true, force: true, },);
          },
        };
        /**
         The finished run whose turns the cap is measured from.
         */
        const runFolder = join(
          folder.path,
          'a-1',
        );
        await mkdir(runFolder, { recursive: true, },);
        await writeFile(
          join(runFolder, 'summary.json',),
          JSON.stringify({ endReason: 'idle', turns: 466, },),
        );
        // A plain file beside the run folders, as another command's record stood in the real runs folder on 2026-12-18:
        // reading a summary beneath it fails with ENOTDIR, and that once ended every send-back.
        await writeFile(
          join(folder.path, 'pi-start-check.json',),
          '{}',
        );
        expect(await turnCapOfASendBack({ runsFolder: folder.path, now: Date.now(), },),).toBe(Math.ceil(466 * TURN_CAP_MARGIN,),);
        expect(await turnCapOfASendBack({ runsFolder: join(folder.path, 'empty',), now: Date.now(), },),).toBe(Math.ceil(SEND_BACK_TURN_CAP_FALLBACK * TURN_CAP_MARGIN,),);
      },
    },),
  ],
},);
