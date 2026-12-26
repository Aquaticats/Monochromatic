/**
 The `post-notification` command: its words, and the notification it posts on a private bus.
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  NO_BUS,
  startRecordingService,
} from './recording-service-fixture.ts';
import { buildRecordingService, } from './rust-programs-fixture.ts';

/**
 Why the tests that post are passed over elsewhere.
 */
const LINUX_ONLY = process.platform === 'linux' ? false : 'the tests post on a private D-Bus bus, which is Linux';

/**
 The program that records.
 */
const recordingService = process.platform === 'linux' ? await buildRecordingService() : '';

/**
 The command, which Node runs as it is.
 */
const PROGRAM = join(
  import.meta.dirname,
  'bin',
  'post-notification.ts',
);

/**
 Words of a notification with everything the command offers.
 */
const EVERY_WORD = [
  '--app-name=mount-860',
  '--app-icon=dialog-error',
  '--title=860 drive',
  '--body=-- Unlocked but failed to mount "$HOME"',
  '--channel-name=monochromatic-860-drive',
  '--channel-title=860 drive',
  '--channel-description=The drive could not be unlocked or mounted',
  '--channel-icon=drive-harddisk',
];

/**
 Runs the command in a process of its own, away from the session bus and the person's folders.

 @param words - its words

 @param address - bus it posts on, never the session's

 @returns how it ended, and what it printed
 */
async function runCommand({
  words,
  address = NO_BUS,
}: {
  readonly words: readonly string[];
  readonly address?: string;
},): Promise<{
  readonly status: number;
  readonly output: string;
  readonly errorOutput: string;
}> {
  /**
   The person's folders of this run.
   */
  await using person = await usingTempDirectory({ prefix: 'post-notification-test-', },);
  /**
   The running command.
   */
  const child = spawn(
    process.execPath,
    [
      PROGRAM,
      ...words,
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
        HOME: person.path,
        XDG_RUNTIME_DIR: person.path,
        DBUS_SESSION_BUS_ADDRESS: address,
      },
    },
  );
  /**
   What it printed, and its end.
   */
  const [
    output,
    errorOutput,
  ] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  return {
    status: child.exitCode ?? (-1),
    output,
    errorOutput,
  };
}

await describe({
  name: 'the post-notification command',
  children: [
    it({
      name: 'posts what its words say, each text unchanged, and ends with 0',
      skip: LINUX_ONLY,
      fn: async () => {
        await using service = await startRecordingService({ program: recordingService, },);
        /**
         The command's end.
         */
        const ran = await runCommand({
          words: EVERY_WORD,
          address: service.address,
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.output,).toBe('',);
        /**
         What the service was asked to show.
         */
        const calls = await service.calls();
        expect(calls,).toHaveLength(1,);
        expect(calls[0]?.appName,).toBe('mount-860',);
        expect(calls[0]?.appIcon,).toBe('dialog-error',);
        expect(calls[0]?.summary,).toBe('860 drive',);
        expect(calls[0]?.body,).toBe('-- Unlocked but failed to mount "$HOME"',);
        expect(calls[0]?.channel,).toBe('monochromatic-860-drive',);
      },
    },),
    it({
      name: 'needs an application name and a title alone',
      skip: LINUX_ONLY,
      fn: async () => {
        await using service = await startRecordingService({ program: recordingService, },);
        /**
         The command's end.
         */
        const ran = await runCommand({
          words: [
            '--app-name=a',
            '--title=t',
          ],
          address: service.address,
        },);
        expect(ran.status,).toBe(0,);
        /**
         What the service was asked to show.
         */
        const [call,] = await service.calls();
        expect(call?.summary,).toBe('t',);
        expect(call?.body,).toBe('',);
        expect('channel' in (call ?? {}),).toBe(false,);
      },
    },),
    it({
      name: 'ends with 1 and says why when nothing can be shown',
      skip: LINUX_ONLY,
      fn: async () => {
        /**
         The command's end on a bus that is not there.
         */
        const ran = await runCommand({ words: EVERY_WORD, },);
        expect(ran.status,).toBe(1,);
        expect(ran.output,).toBe('',);
        expect(ran.errorOutput,).toContain('the desktop notification was not shown',);
      },
    },),
    it({
      name: 'prints its usage and ends with 0 when asked for it',
      fn: async () => {
        /**
         The command's end.
         */
        const ran = await runCommand({ words: ['--help',], },);
        expect(ran.status,).toBe(0,);
        expect(ran.output,).toContain('--channel-description=<text>',);
      },
    },),
    ...[
      {
        what: 'no words',
        words: [],
        says: '--app-name is missing',
      },
      {
        what: 'an empty title',
        words: [
          '--app-name=a',
          '--title=',
        ],
        says: '--title is missing',
      },
      {
        what: 'an option it does not have',
        words: [
          '--app-name=a',
          '--title=t',
          '--loud=yes',
        ],
        says: '--loud',
      },
      {
        what: 'a channel without a description',
        words: [
          '--app-name=a',
          '--title=t',
          '--channel-name=c',
          '--channel-title=C',
        ],
        says: '--channel-description is missing',
      },
    ].map(function refusedWords({
      what,
      words,
      says,
    },) {
      return it({
        name: `ends with 2 and shows its usage for ${what}`,
        fn: async () => {
          /**
           The command's end.
           */
          const ran = await runCommand({ words, },);
          expect(ran.status,).toBe(2,);
          expect(ran.output,).toBe('',);
          expect(ran.errorOutput,).toContain(says,);
          expect(ran.errorOutput,).toContain('Usage: ',);
        },
      },);
    },),
  ],
},);
