/**
 The installed program beside a process that stands for sudo, read back on a private bus.
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  NO_BUS,
  startRecordingService,
} from '@monochromatic-dev/desktop-notification-core/ts/recording-service-fixture.ts';
import { buildRecordingService, } from '@monochromatic-dev/desktop-notification-core/ts/rust-programs-fixture.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { showSudoRequest, } from '../dist/final/node/index.mjs';
import {
  environmentOfTheNotice,
  installedNotice,
  waitingStandIn,
} from './an-installed-notice-fixture.ts';

/**
 Why these tests are passed over elsewhere.
 */
const LINUX_ONLY = process.platform === 'linux' ? false : 'sudo is watched through /proc, which is Linux';

/**
 The program that records notifications.
 */
const recordingService = process.platform === 'linux' ? await buildRecordingService() : '';

/**
 Pause between two looks at what was recorded.
 */
const LOOK_AGAIN_MILLISECONDS = 10;

/**
 Looks at the service until it was asked for something.

 @param look - question to the service

 @returns the first answer that holds something
 */
async function untilSomething<const Entry,>(look: () => Promise<readonly Entry[]>,): Promise<readonly Entry[]> {
  /**
   What was recorded up to now.
   */
  const found = { entries: await look(), };
  while (found.entries.length === 0) {
    // oxlint-disable-next-line no-await-in-loop -- the pause between two looks
    await wait(LOOK_AGAIN_MILLISECONDS,);
    // oxlint-disable-next-line no-await-in-loop -- each look comes after the one before it
    found.entries = await look();
  }
  return found.entries;
}

/**
 Runs the installed program for a process that stands for sudo.

 @param folder - folder of the test

 @param address - bus to post on

 @param sudo - number of the process

 @param starter - number of the child of sudo that starts the program; this process stands for it when left out

 @returns the end of the program, as its exit code
 */
async function notice({
  folder,
  address,
  sudo,
  starter = process.pid,
}: {
  readonly folder: string;
  readonly address: string;
  readonly sudo: number;
  readonly starter?: number;
},): Promise<{ readonly ended: Promise<unknown>; }> {
  /**
   The running program.
   */
  const child = spawn(
    process.execPath,
    [
      await installedNotice(folder,),
      String(sudo,),
      String(starter,),
    ],
    {
      env: await environmentOfTheNotice({
        folder,
        address,
      },),
      stdio: 'ignore',
    },
  );
  /**
   The end of the program.
   */
  const exited = once(
    child,
    'exit',
  );

  /**
   Waits for the end.

   @returns the exit code
   */
  async function exitCode(): Promise<unknown> {
    /**
     Code and signal.
     */
    const ending: readonly unknown[] = await exited;
    /**
     The code alone.
     */
    const [code,] = ending;
    return code;
  }
  return {
    ended: exitCode(),
  };
}

await describe({
  name: showSudoRequest.name,
  children: [
    it({
      name: 'shows the request until sudo starts the command, and takes it away then',
      skip: LINUX_ONLY,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'sudo-notice-', },);
        await using service = await startRecordingService({ program: recordingService, },);
        await using sudo = await waitingStandIn();
        /**
         The running notice.
         */
        const { ended, } = await notice({
          folder: folder.path,
          address: service.address,
          sudo: sudo.process,
        },);
        /**
         What it posted.
         */
        const [call,] = await untilSomething(service.calls,);
        expect(call,).toMatchObject({
          appName: 'sudo',
          channel: 'monochromatic-sudo-request',
          // The bytes of critical urgency and of staying.
          urgency: 2,
          expireTimeout: 0,
        },);
        expect(call?.body,).toContain("sudo -c 'echo ready;",);
        expect(call?.body,).toContain(`Folder: ${process.cwd()}`,);
        // sudo still waits, so nothing was taken away.
        expect(await service.closed(),).toEqual([],);
        sudo.answer();
        expect(await untilSomething(service.closed,),).toEqual([1,],);
        expect(await ended,).toBe(0,);
        expect(await service.calls(),).toHaveLength(1,);
      },
    },),
    it({
      name: 'takes the notice away when sudo ends without an answer',
      skip: LINUX_ONLY,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'sudo-notice-', },);
        await using service = await startRecordingService({ program: recordingService, },);
        await using sudo = await waitingStandIn();
        /**
         The running notice.
         */
        const { ended, } = await notice({
          folder: folder.path,
          address: service.address,
          sudo: sudo.process,
        },);
        await untilSomething(service.calls,);
        await sudo.end();
        expect(await untilSomething(service.closed,),).toEqual([1,],);
        expect(await ended,).toBe(0,);
      },
    },),
    it({
      name: 'leaves only the newest notice up when sudo asks again after a wrong password',
      skip: LINUX_ONLY,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'sudo-notice-', },);
        await using service = await startRecordingService({ program: recordingService, },);
        await using sudo = await waitingStandIn();
        /**
         What both notices are started with.
         */
        const both = {
          folder: folder.path,
          address: service.address,
          sudo: sudo.process,
        };
        /**
         The notice of the first question.
         */
        const first = await notice(both,);
        await untilSomething(service.calls,);
        /**
         The notice of the second, which another child of sudo starts.
         */
        const second = await notice({
          ...both,
          starter: process.pid + 1,
        },);
        expect(await first.ended,).toBe(0,);
        expect(await service.closed(),).toEqual([1,],);
        sudo.answer();
        expect(await second.ended,).toBe(0,);
        expect(await service.closed(),).toEqual([
          1,
          2,
        ],);
        // Nothing is left of the two in the folder they share.
        expect(
          await readdir(join(
            folder.path,
            'runtime',
            'sudo-request-notice',
          ),),
        ).toEqual([],);
      },
    },),
    it({
      name: 'shows nothing for a sudo that has ended already',
      skip: LINUX_ONLY,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'sudo-notice-', },);
        await using service = await startRecordingService({ program: recordingService, },);
        await using sudo = await waitingStandIn();
        await sudo.end();
        /**
         The running notice.
         */
        const { ended, } = await notice({
          folder: folder.path,
          address: service.address,
          sudo: sudo.process,
        },);
        expect(await ended,).toBe(0,);
        expect(await service.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'ends and writes down why when there is no desktop to show it on',
      skip: LINUX_ONLY,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'sudo-notice-', },);
        await using sudo = await waitingStandIn();
        /**
         The running notice.
         */
        const { ended, } = await notice({
          folder: folder.path,
          address: NO_BUS,
          sudo: sudo.process,
        },);
        expect(await ended,).toBe(1,);
        /**
         What it left behind.
         */
        const written = await readFile(
          join(
            folder.path,
            'runtime',
            'sudo-request-notice-last-failure.log',
          ),
          'utf8',
        );
        expect(written,).toContain('the desktop notification was not shown',);
      },
    },),
  ],
},);
