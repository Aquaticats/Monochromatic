/**
 The daily update's notice, read where it arrives. Each test tells one notice in a process of its own, on a private
 D-Bus bus whose notification service records each call, with a home, data, config, state and runtime folder of its
 own, so nothing reaches the person's desktop or files.

 The recording service and the program that builds it are the notification package's test fixtures, so these tests
 need Cargo and `dbus-daemon`.

 @module
 */

import {
  type RecordedCall,
  startRecordingService,
} from '@monochromatic-dev/desktop-notification-core/ts/recording-service-fixture.ts';
import { buildRustPrograms, } from '@monochromatic-dev/desktop-notification-core/ts/rust-programs-fixture.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

import { NOTIFICATION_BODY_CHARACTERS, } from '../dist/final/node/testing.mjs';
import type { NotificationJob, } from './daily-update-notification-program-fixture.ts';

/**
 Why these tests are passed over elsewhere.
 */
const LINUX_ONLY = process.platform === 'linux' ? false : 'the tests post on a private D-Bus bus, which is Linux';

/**
 Longest one of these tests may take, in milliseconds: each starts a bus and Node, on a machine that may be busy.
 */
const TEST_TIMEOUT_MS = 120_000;

/**
 Delay of a notification server that does not answer while a test runs: ten minutes.
 */
const NEVER_MILLISECONDS = 600_000;

/**
 The byte of a `Notify` call that says normal urgency, from the desktop notification specification.
 */
const NORMAL_URGENCY = 1;

/**
 The expiry of a `Notify` call that leaves it to the desktop when the notification goes away.
 */
const DESKTOP_DECIDES_WHEN_IT_GOES = -1;

/**
 Name of the channel the daily update posts on, which the owner's switches are kept under.
 */
const CHANNEL_NAME = 'monochromatic-daily-update';

/**
 Title of a notice as the update writes one.
 */
const TITLE = 'Daily update needs a look';

/**
 Text of a notice.
 */
const BODY = 'the group dependency locks failed, and nothing from it was landed';

/**
 The words the program writes when a notification was not shown.
 */
const NOT_SHOWN = 'daily-update: no desktop notification was shown: ';

/**
 The program that tells one notice.
 */
const PROGRAM = join(
  import.meta.dirname,
  'daily-update-notification-program-fixture.ts',
);

/**
 The recording service, built once. The other programs the build gives are the notification package's.
 */
const { recordingService, } = process.platform === 'linux'
  ? await buildRustPrograms()
  : { recordingService: '', };

/**
 What a process that told one notice left behind.
 */
type Told = {
  /**
   How the process ended, as `exit 0` or the name of a signal.
   */
  readonly ending: string;
  /**
   What it wrote to standard output.
   */
  readonly output: string;
  /**
   What it wrote to standard error, which the journal gets.
   */
  readonly journal: string;
};

/**
 Tells one notice in a process of its own and waits for that process to end.

 @param job - what to tell

 @param address - bus the process posts on, never the session's

 @param folder - folder that holds the home, data, config, state and runtime folders the process is given

 @returns how the process ended and what it wrote
 */
async function tell({
  job,
  address,
  folder,
}: {
  readonly job: NotificationJob;
  readonly address: string;
  readonly folder: string;
},): Promise<Told> {
  /**
   The running program. Its environment is this list alone, so nothing of the person's session comes with it.
   */
  const child = spawn(
    process.execPath,
    [
      PROGRAM,
      JSON.stringify(job,),
    ],
    {
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
      env: {
        PATH: process.env
          .PATH,
        HOME: join(
          folder,
          'home',
        ),
        XDG_DATA_HOME: join(
          folder,
          'data',
        ),
        XDG_CONFIG_HOME: join(
          folder,
          'config',
        ),
        XDG_STATE_HOME: join(
          folder,
          'state',
        ),
        XDG_RUNTIME_DIR: folder,
        DBUS_SESSION_BUS_ADDRESS: address,
      },
    },
  );
  /**
   What the program wrote, and its end.
   */
  const [
    output,
    journal,
  ] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  return {
    ending: child.signalCode ?? `exit ${String(child.exitCode,)}`,
    output,
    journal,
  };
}

/**
 Tells one notice to a recording notification service of its own.

 @param job - what to tell

 @param serviceArgs - how the service behaves, in the words its program reads

 @returns how the process ended, what it wrote and the calls the service recorded
 */
async function told({
  job,
  serviceArgs = [],
}: {
  readonly job: NotificationJob;
  readonly serviceArgs?: readonly string[];
},): Promise<Told & { readonly calls: readonly RecordedCall[]; }> {
  /**
   Folders of the process's own.
   */
  await using folder = await usingTempDirectory({ prefix: 'daily-update-notification-', },);
  /**
   A private bus and the service that records what arrives on it.
   */
  await using desktop = await startRecordingService({
    program: recordingService,
    args: serviceArgs,
  },);
  return {
    ...await tell({
      job,
      address: desktop.address,
      folder: folder.path,
    },),
    calls: await desktop.calls(),
  };
}

await describe({
  name: 'the daily update notice on a private bus',
  children: [
    it({
      name: `arrives on the channel ${CHANNEL_NAME} with the warning icon, pops up, and goes away by itself`,
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async function arrivesOnItsChannel() {
        /**
         Folders of the process's own, which the channel is written into.
         */
        await using folder = await usingTempDirectory({ prefix: 'daily-update-notification-', },);
        /**
         A notification service that says it is Plasma, so the channel is created.
         */
        await using desktop = await startRecordingService({
          program: recordingService,
          args: ['--plasma',],
        },);
        /**
         How the process ended.
         */
        const ended = await tell({
          job: {
            title: TITLE,
            body: BODY,
          },
          address: desktop.address,
          folder: folder.path,
        },);
        expect(ended.ending,).toBe('exit 0',);
        expect(ended.journal,).toContain(`${TITLE}\n${BODY}\n`,);
        expect(ended.journal,).not.toContain(NOT_SHOWN,);
        expect((await desktop.calls()).map(function whatArrived(call,) {
          return {
            appName: call.appName,
            appIcon: call.appIcon,
            summary: call.summary,
            body: call.body,
            urgency: call.urgency,
            expireTimeout: call.expireTimeout,
            channel: call.channel,
          };
        },),).toEqual([
          {
            appName: 'toolchain-daily-update',
            appIcon: 'dialog-warning',
            summary: TITLE,
            body: BODY,
            urgency: NORMAL_URGENCY,
            expireTimeout: DESKTOP_DECIDES_WHEN_IT_GOES,
            channel: CHANNEL_NAME,
          },
        ],);
        // What System Settings lists the channel by.
        expect(await readFile(
          join(
            folder.path,
            'data',
            'knotifications6',
            `${CHANNEL_NAME}.notifyrc`,
          ),
          'utf8',
        ),).toContain(
          '[Global]\nName=Daily update needs a look\n'
            + 'Comment=The daily toolchain update stopped or found something\nIconName=dialog-warning\n',
        );
        // A channel that pops up gets no switch of its own: nothing is written into the config folder.
        expect(await readdir(folder.path,),).not.toContain('config',);
      },
    },),
    it({
      name: `sends the first ${String(NOTIFICATION_BODY_CHARACTERS,)} characters of a long body to the desktop and `
        + 'all of it to the journal',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async function cutsALongBody() {
        /**
         A body longer than the desktop is sent.
         */
        const body = `${'a'.repeat(NOTIFICATION_BODY_CHARACTERS,)}and the rest of it`;
        /**
         What happened.
         */
        const outcome = await told({
          job: {
            title: TITLE,
            body,
          },
        },);
        expect(outcome.calls.map((call,) => call.body),).toEqual([body.slice(
          0,
          NOTIFICATION_BODY_CHARACTERS,
        ),],);
        expect(outcome.journal,).toContain(body,);
      },
    },),
    it({
      name: 'logs why and goes on when the desktop refuses the notification',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async function goesOnWhenRefused() {
        /**
         What happened.
         */
        const outcome = await told({
          job: {
            title: TITLE,
            body: BODY,
          },
          serviceArgs: [
            '--refuse-first',
            '1',
          ],
        },);
        expect(outcome.journal,).toContain(NOT_SHOWN,);
        expect(outcome.journal,).toContain('refused on purpose',);
        expect(outcome.output,).toBe('went on\n',);
        expect(outcome.ending,).toBe('exit 0',);
      },
    },),
    it({
      name: 'logs why and goes on when the notification server never answers',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async function goesOnWithoutAnAnswer() {
        /**
         What happened.
         */
        const outcome = await told({
          job: {
            title: TITLE,
            body: BODY,
          },
          serviceArgs: [
            '--delay-milliseconds',
            String(NEVER_MILLISECONDS,),
          ],
        },);
        expect(outcome.journal,).toContain(NOT_SHOWN,);
        expect(outcome.journal,).toContain('no answer in time',);
        expect(outcome.output,).toBe('went on\n',);
        expect(outcome.ending,).toBe('exit 0',);
      },
    },),
    it({
      name: 'logs why and goes on when the notification library is not there',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async function goesOnWithoutTheLibrary() {
        /**
         What happened.
         */
        const outcome = await told({
          job: {
            title: TITLE,
            body: BODY,
            libraryFile: '/nonexistent/desktop-notification-library.so',
          },
        },);
        expect(outcome.journal,).toContain(NOT_SHOWN,);
        expect(outcome.journal,).toContain('/nonexistent/desktop-notification-library.so cannot be opened',);
        expect(outcome.calls,).toEqual([],);
        expect(outcome.output,).toBe('went on\n',);
        expect(outcome.ending,).toBe('exit 0',);
      },
    },),
  ],
},);
