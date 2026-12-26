/**
 Withdrawing from TypeScript, read back on a private bus: every post happens in a process of its own, whose
 environment names that bus.
 */

import { readdir, } from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { postWithdrawableNotification, } from '../dist/final/node/index.mjs';
import { requestText, } from '../dist/final/node/testing.mjs';
import type { JobNotification, } from './what-the-posting-program-is-asked-and-prints-fixture.ts';
import { startRecordingService, } from './recording-service-fixture.ts';
import { runPostingProgram, } from './run-posting-program-fixture.ts';
import { buildRustPrograms, } from './rust-programs-fixture.ts';

/**
 Why the tests that post are passed over elsewhere.
 */
const LINUX_ONLY = process.platform === 'linux' ? false : 'the tests post on a private D-Bus bus, which is Linux';

/**
 The program that records.
 */
const { recordingService, } = process.platform === 'linux' ? await buildRustPrograms() : { recordingService: '', };

/**
 Pause between two looks at whether the program has its answers.
 */
const LOOK_AGAIN_MILLISECONDS = 5;

/**
 Three notifications: held by a block, left up, and withdrawn by asking.
 */
const NOTIFICATIONS: readonly JobNotification[] = [
  'held by a block',
  'left up',
  'withdrawn by asking',
].map((title,) => ({
  appName: 'test',
  title,
  stays: true,
}),);

/**
 Reads the file a bus listens on from its address.

 @param address - address as `dbus-daemon` prints it, such as `unix:path=/run/user/1000/x/bus,guid=12ab`

 @returns the file

 @throws when the address names none
 */
function socketOf(address: string,): string {
  /**
   Start of the part that names the file.
   */
  const start = 'unix:path=';
  /**
   The parts of the address.
   */
  const [first = '',] = address.split(',',);
  if (!first.startsWith(start,))
    throw new Error(`the address names no file: ${address}`,);
  return first.slice(start.length,);
}

await describe({
  name: postWithdrawableNotification.name,
  children: [
    it({
      name: 'withdraws at the end of a block and by asking, once each, and leaves the others up',
      skip: LINUX_ONLY,
      fn: async () => {
        await using service = await startRecordingService({ program: recordingService, },);
        /**
         The process that posted and withdrew.
         */
        const ran = await runPostingProgram({
          job: {
            step: 'post-and-withdraw',
            notifications: NOTIFICATIONS,
          },
          address: service.address,
        },);
        expect(ran.ending,).toBe('exit 0',);
        expect((await service.calls()).map((call,) => call.summary),).toEqual(
          NOTIFICATIONS.map((notification,) => notification.title),
        );
        /**
         The service numbers its notifications from one, in the order they were posted.
         */
        const idsOf = (titles: readonly string[],): readonly number[] =>
          titles.map((title,) => 1 + NOTIFICATIONS.findIndex((notification,) => notification.title === title));
        expect(await service.closed(),).toEqual(idsOf([
          'held by a block',
          'withdrawn by asking',
        ],),);
        // Asking a second time withdraws nothing more and is no failure.
        expect(ran.report.withdrawals,).toEqual([
          '',
          '',
        ],);
      },
    },),
    it({
      name: 'throws what the library says when the bus is gone by the time it withdraws, each time it is asked',
      skip: LINUX_ONLY,
      fn: async () => {
        /**
         Ended below, while the program holds a notification that is up.
         */
        await using service = await startRecordingService({ program: recordingService, },);
        /**
         Folder that holds one file once the program has the answer to its last post.
         */
        await using answered = await usingTempDirectory({ prefix: 'desktop-notification-answered-', },);
        /**
         The process that posts, and withdraws once the bus is gone.
         */
        const running = runPostingProgram({
          job: {
            step: 'post-and-withdraw',
            notifications: NOTIFICATIONS,
            withdrawOnceGone: socketOf(service.address,),
            tellOnceAnswered: join(
              answered.path,
              'answered',
            ),
          },
          address: service.address,
        },);
        // oxlint-disable-next-line no-await-in-loop -- each look at the folder comes after the one before it
        while ((await readdir(answered.path,)).length === 0)
          // oxlint-disable-next-line no-await-in-loop -- the pause between two looks
          await wait(LOOK_AGAIN_MILLISECONDS,);
        await service[Symbol.asyncDispose]();
        /**
         How the process ended.
         */
        const ran = await running;
        expect(ran.ending,).toBe('exit 0',);
        expect(ran.report.withdrawals,).toHaveLength(2,);
        expect(ran.report.withdrawals?.[0],).toContain('the desktop notification was not withdrawn: ',);
        expect(ran.report.withdrawals?.[1],).toBe(ran.report.withdrawals?.[0],);
      },
    },),
    it({
      name: 'throws as an ordinary post does when nothing can be shown',
      skip: LINUX_ONLY,
      fn: async () => {
        await using service = await startRecordingService({
          program: recordingService,
          args: ['--no-service',],
        },);
        /**
         A process whose first post fails, which nothing in it catches.
         */
        const ran = await runPostingProgram({
          job: {
            step: 'post-and-withdraw',
            notifications: NOTIFICATIONS,
          },
          address: service.address,
        },);
        expect(ran.ending,).toBe('exit 1',);
        expect(ran.errorOutput,).toContain('the desktop notification was not shown: ',);
        expect(ran.errorOutput,).toContain('no-service',);
      },
    },),
    it({
      name: 'asks to be withdrawable only here, so a library built before that existed reads an ordinary request',
      fn: async () => {
        /**
         The smallest notification.
         */
        const notification = {
          appName: 'test',
          title: 'title',
        };
        /**
         Both requests as they cross to the library.
         */
        const ordinary = requestText(notification,);
        /**
         The one that asks to be kept.
         */
        const withdrawable = requestText({
          ...notification,
          withdrawable: true,
        },);
        expect(ordinary,).not.toContain('withdrawable',);
        expect(withdrawable,).toContain('"withdrawable":true',);
      },
    },),
  ],
},);
