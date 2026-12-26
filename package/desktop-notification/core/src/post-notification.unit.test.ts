/**
 Posting from TypeScript, read back on a private bus: every post happens in a process of its own, whose
 environment names that bus.
 */

import {
  copyFile,
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  type NotificationChannel,
  postNotification,
} from '../dist/final/node/index.mjs';
import type { JobNotification, } from './what-the-posting-program-is-asked-and-prints-fixture.ts';
import {
  NO_BUS,
  startRecordingService,
} from './recording-service-fixture.ts';
import { runPostingProgram, } from './run-posting-program-fixture.ts';
import { buildRustPrograms, } from './rust-programs-fixture.ts';

/**
 Why the tests that post are passed over elsewhere.
 */
const LINUX_ONLY = process.platform === 'linux' ? false : 'the tests post on a private D-Bus bus, which is Linux';

/**
 The Rust programs and the panicking library, built once.
 */
const programs = process.platform === 'linux'
  ? await buildRustPrograms()
  : {
    recordingService: '',
    postOnce: '',
    panickingLibrary: '',
  };

/**
 Root folder of this package.
 */
const PACKAGE_DIR = join(
  import.meta.dirname,
  '..',
);

/**
 Longest D-Bus message there can be, from the D-Bus specification: 2 to the 27th power bytes.
 */
const DBUS_LONGEST_MESSAGE_BYTES = 2 ** 27;

/**
 A long body that a message can hold.
 */
const MEBIBYTE = 2 ** 20;

/**
 Delay of a service that does not answer while the test runs: ten minutes.
 */
const NEVER_MILLISECONDS = 600_000;

/**
 Delay of a service that answers late, long beside the time it takes to end a worker.
 */
const LATE_MILLISECONDS = 1_000;

/**
 The smallest notification.
 */
const SMALLEST: JobNotification = {
  appName: 'test',
  title: 'title',
};

/**
 A channel whose notifications pop up.
 */
const LOUD_CHANNEL: NotificationChannel = {
  name: 'org.example.disk-errors',
  title: 'Disk errors: Zażółć é 漢字 עברית 😀',
  description: 'A disk could not be read [or written]',
  icon: 'drive-harddisk',
  startsWithoutPopUp: false,
};

/**
 Posts notifications in one process against a recording service.

 @param notifications - what to post, in turn

 @param serviceArgs - how the service is to misbehave

 @param personFolder - folder of the program's home, data and config folders, when the test reads them after

 @returns how the process ended, what became of each post and what the service recorded
 */
async function posted({
  notifications,
  serviceArgs = [],
  personFolder,
}: {
  readonly notifications: readonly JobNotification[];
  readonly serviceArgs?: readonly string[];
  readonly personFolder?: string;
},) {
  await using service = await startRecordingService({
    program: programs.recordingService,
    args: serviceArgs,
  },);
  /**
   The process that posted.
   */
  const ran = await runPostingProgram({
    job: {
      step: 'post',
      notifications,
    },
    address: service.address,
    ...(personFolder === undefined ? {} : { personFolder, }),
  },);
  expect(ran.ending,).toBe('exit 0',);
  return {
    report: ran.report,
    outcomes: ran.report.outcomes ?? [],
    calls: await service.calls(),
  };
}

await describe({
  name: postNotification.name,
  children: [
    //region What arrives

    it({
      name: 'posts title, body, urgency, channel, staying, sound, app name and icon as one call',
      skip: LINUX_ONLY,
      fn: async () => {
        const {
          outcomes,
          calls,
        } = await posted({
          notifications: [
            {
              appName: 'Disk watcher',
              appIcon: 'drive-harddisk',
              title: 'The disk reports errors',
              body: 'Back it up now.',
              urgency: 'critical',
              channel: LOUD_CHANNEL,
              stays: true,
              sound: 'silent',
            },
          ],
        },);
        expect(outcomes.map((outcome,) => outcome.shown),).toEqual([true,],);
        expect(calls,).toEqual([
          {
            appName: 'Disk watcher',
            replacesId: 0,
            appIcon: 'drive-harddisk',
            summary: 'The disk reports errors',
            body: 'Back it up now.',
            actions: [],
            hintNames: [
              'desktop-entry',
              'suppress-sound',
              'urgency',
              'x-kde-appname',
            ],
            urgency: 2,
            channel: 'org.example.disk-errors',
            expireTimeout: 0,
          },
        ],);
      },
    },),
    it({
      name: 'takes the defaults when only an app name and a title are given',
      skip: LINUX_ONLY,
      fn: async () => {
        const { calls, } = await posted({ notifications: [SMALLEST,], },);
        expect(calls,).toEqual([
          {
            appName: 'test',
            replacesId: 0,
            appIcon: '',
            summary: 'title',
            body: '',
            actions: [],
            hintNames: [
              'desktop-entry',
              'urgency',
            ],
            urgency: 1,
            expireTimeout: -1,
          },
        ],);
      },
    },),
    it({
      name: 'sends each urgency as its byte',
      skip: LINUX_ONLY,
      fn: async () => {
        const { calls, } = await posted({
          notifications: (['low', 'normal', 'critical',] as const).map((urgency,) => ({
            ...SMALLEST,
            urgency,
          })),
        },);
        expect(calls.map((call,) => call.urgency),).toEqual([
          0,
          1,
          2,
        ],);
      },
    },),
    it({
      name: 'sends text that is not ASCII as it is',
      skip: LINUX_ONLY,
      fn: async () => {
        /**
         Accents, Chinese, Hebrew written right to left and a character outside the first 65536.
         */
        const words = 'Zażółć é 漢字 עברית 😀';
        const { calls, } = await posted({
          notifications: [
            {
              appName: words,
              title: words,
              body: `${words}\n${words}`,
            },
          ],
        },);
        expect(calls.map((call,) => [call.appName, call.summary, call.body,]),).toEqual([
          [words, words, `${words}\n${words}`,],
        ],);
      },
    },),
    it({
      name: 'sends U+FFFD for a zero byte and for half of a surrogate pair, in every text',
      skip: LINUX_ONLY,
      fn: async () => {
        const {
          outcomes,
          calls,
        } = await posted({
          notifications: [
            {
              appName: 'a\0b',
              appIcon: 'c\0',
              title: 'd\0e',
              // A text cut in the middle of a character outside the first 65536 ends like this.
              body: 'cut 😀'.slice(
                0,
                -1,
              ),
              // The library makes U+FFFD of the zero byte, and no channel name may hold that.
              channel: {
                ...LOUD_CHANNEL,
                name: 'f\0',
              },
            },
          ],
        },);
        expect(outcomes.map((outcome,) => outcome.shown),).toEqual([true,],);
        expect(calls.map((call,) => [call.appName, call.appIcon, call.summary, call.body, call.channel,]),)
          .toEqual([
            ['a\uFFFDb', 'c\uFFFD', 'd\uFFFDe', 'cut \uFFFD', undefined,],
          ],);
      },
    },),
    it({
      name: 'sends a body of a mebibyte whole',
      skip: LINUX_ONLY,
      fn: async () => {
        const { calls, } = await posted({
          notifications: [
            {
              ...SMALLEST,
              bodyLength: MEBIBYTE,
            },
          ],
        },);
        expect(calls.map((call,) => call.body.length),).toEqual([MEBIBYTE,],);
      },
    },),

    //endregion What arrives

    //region Channels

    it({
      name: 'creates the file of a channel on Plasma before the notification, with its texts as given',
      skip: LINUX_ONLY,
      fn: async () => {
        await using person = await usingTempDirectory({ prefix: 'desktop-notification-person-', },);
        const {
          outcomes,
          calls,
        } = await posted({
          notifications: [
            {
              ...SMALLEST,
              channel: LOUD_CHANNEL,
            },
          ],
          serviceArgs: ['--plasma',],
          personFolder: person.path,
        },);
        expect(outcomes.map((outcome,) => outcome.shown),).toEqual([true,],);
        expect(calls.map((call,) => call.channel),).toEqual([LOUD_CHANNEL.name,],);
        /**
         The channel's file.
         */
        const written = await readFile(
          join(
            person.path,
            'data',
            'knotifications6',
            `${LOUD_CHANNEL.name}.notifyrc`,
          ),
          'utf8',
        );
        expect(written,).toBe(
          `[Global]\nName=${LOUD_CHANNEL.title}\nComment=${LOUD_CHANNEL.description}\nIconName=${LOUD_CHANNEL.icon}\n\n`
            + `[Event/notification]\nName=${LOUD_CHANNEL.title}\nComment=${LOUD_CHANNEL.description}\nAction=Popup\n`,
        );
      },
    },),
    it({
      name: 'writes nothing for a channel on a desktop that is not Plasma',
      skip: LINUX_ONLY,
      fn: async () => {
        await using person = await usingTempDirectory({ prefix: 'desktop-notification-person-', },);
        const {
          outcomes,
          calls,
        } = await posted({
          notifications: [
            {
              ...SMALLEST,
              channel: {
                ...LOUD_CHANNEL,
                startsWithoutPopUp: true,
              },
            },
          ],
          personFolder: person.path,
        },);
        expect(outcomes.map((outcome,) => outcome.shown),).toEqual([true,],);
        expect(calls.map((call,) => call.channel),).toEqual([LOUD_CHANNEL.name,],);
        expect(await readdir(person.path,),).toEqual([],);
      },
    },),

    //endregion Channels

    //region Failures

    it({
      name: 'throws for a body longer than any D-Bus message, and shows the next notification',
      skip: LINUX_ONLY,
      fn: async () => {
        const {
          outcomes,
          calls,
        } = await posted({
          notifications: [
            {
              ...SMALLEST,
              bodyLength: DBUS_LONGEST_MESSAGE_BYTES,
            },
            SMALLEST,
          ],
        },);
        expect(outcomes.map((outcome,) => [outcome.shown, outcome.isPackageError, outcome.reason,]),).toEqual([
          [false, true, 'other',],
          [true, false, '',],
        ],);
        expect(calls,).toHaveLength(1,);
      },
    },),
    it({
      name: 'throws no-service where the bus has no notification service',
      skip: LINUX_ONLY,
      fn: async () => {
        const { outcomes, } = await posted({
          notifications: [SMALLEST,],
          serviceArgs: ['--no-service',],
        },);
        expect(outcomes.map((outcome,) => [outcome.isPackageError, outcome.reason,]),).toEqual([
          [true, 'no-service',],
        ],);
        expect(outcomes[0]?.message,).toContain('no notification service',);
      },
    },),
    it({
      name: 'throws no-service where there is no bus at all',
      skip: LINUX_ONLY,
      fn: async () => {
        /**
         A process whose bus address leads nowhere.
         */
        const ran = await runPostingProgram({
          job: {
            step: 'post',
            notifications: [SMALLEST,],
          },
          address: NO_BUS,
        },);
        expect(ran.ending,).toBe('exit 0',);
        expect(ran.report.outcomes?.map((outcome,) => [outcome.isPackageError, outcome.reason,]),).toEqual([
          [true, 'no-service',],
        ],);
      },
    },),
    it({
      name: 'throws the words of a service that refuses, and shows the next notification',
      skip: LINUX_ONLY,
      fn: async () => {
        const {
          outcomes,
          calls,
        } = await posted({
          notifications: [
            SMALLEST,
            SMALLEST,
          ],
          serviceArgs: [
            '--refuse-first',
            '1',
          ],
        },);
        expect(outcomes.map((outcome,) => [outcome.shown, outcome.reason,]),).toEqual([
          [false, 'other',],
          [true, '',],
        ],);
        expect(outcomes[0]?.message,).toContain('refused on purpose',);
        expect(calls,).toHaveLength(1,);
      },
    },),
    it({
      name: 'throws no-answer when the service never answers',
      skip: LINUX_ONLY,
      fn: async () => {
        const { outcomes, } = await posted({
          notifications: [SMALLEST,],
          serviceArgs: [
            '--delay-milliseconds',
            String(NEVER_MILLISECONDS,),
          ],
        },);
        expect(outcomes.map((outcome,) => [outcome.isPackageError, outcome.reason,]),).toEqual([
          [true, 'no-answer',],
        ],);
        expect(outcomes[0]?.message,).toContain('no answer in time',);
        expect(outcomes[0]?.milliseconds,).toBeLessThan(NEVER_MILLISECONDS,);
      },
    },),
    it({
      name: 'throws bad-request for a choice the library does not know, as plain JavaScript can give',
      skip: LINUX_ONLY,
      fn: async () => {
        const { outcomes, } = await posted({
          notifications: [
            {
              ...SMALLEST,
              urgency: 'urgent' as 'critical',
            },
          ],
        },);
        expect(outcomes.map((outcome,) => [outcome.isPackageError, outcome.reason,]),).toEqual([
          [true, 'bad-request',],
        ],);
        expect(outcomes[0]?.message,).toContain('urgent',);
      },
    },),

    it({
      name: 'throws its own error for a value no request can be written with, as plain JavaScript can give',
      skip: LINUX_ONLY,
      fn: async () => {
        const {
          outcomes,
          calls,
        } = await posted({
          notifications: [
            {
              ...SMALLEST,
              unwritableBody: true,
            },
          ],
        },);
        expect(outcomes.map((outcome,) => [outcome.isPackageError, outcome.reason,]),).toEqual([
          [true, 'other',],
        ],);
        expect(outcomes[0]?.message,).toContain('BigInt',);
        expect(calls,).toHaveLength(0,);
      },
    },),

    //endregion Failures

    //region The library file

    it({
      name: 'loads the library at the first notification and not at import',
      skip: LINUX_ONLY,
      fn: async () => {
        const { report, } = await posted({ notifications: [SMALLEST,], },);
        expect([report.libraryMappedAfterImport, report.libraryMappedAfterPosting,],).toEqual([
          false,
          true,
        ],);
      },
    },),
    it({
      name: 'imports where the library file is not built, and throws only when a notification is posted',
      skip: LINUX_ONLY,
      fn: async () => {
        /**
         A process that claims a processor nothing was built for.
         */
        const ran = await runPostingProgram({
          job: {
            step: 'post',
            notifications: [SMALLEST,],
            pretendArchitecture: 'never-built',
          },
          address: NO_BUS,
        },);
        expect(ran.ending,).toBe('exit 0',);
        expect(ran.report.libraryMappedAfterImport,).toBe(false,);
        expect(ran.report.outcomes?.map((outcome,) => [outcome.isPackageError, outcome.reason,]),).toEqual([
          [true, 'library-unavailable',],
        ],);
        expect(ran.report.outcomes?.[0]?.message,).toContain('desktop-notification-linux-never-built.so',);
      },
    },),
    it({
      name: 'throws library-unavailable for a named file that is missing or is no such library, naming it',
      skip: LINUX_ONLY,
      fn: async () => {
        /**
         A file that is not there, and one that is no library.
         */
        const files = [
          join(
            PACKAGE_DIR,
            'no-such-library.so',
          ),
          join(
            PACKAGE_DIR,
            'package.json',
          ),
        ];
        const { outcomes, } = await posted({
          notifications: files.map((libraryFile,) => ({
            ...SMALLEST,
            libraryFile,
          })),
        },);
        expect(outcomes.map((outcome,) => [outcome.isPackageError, outcome.reason,]),).toEqual([
          [true, 'library-unavailable',],
          [true, 'library-unavailable',],
        ],);
        expect(outcomes.map((outcome, index,) => outcome.message.includes(files[index] ?? '-',)),).toEqual([
          true,
          true,
        ],);
      },
    },),
    it({
      name: 'opens a library file the caller names, as a program installed outside the checkout does',
      skip: LINUX_ONLY,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'desktop-notification-installed-', },);
        /**
         Copy of the built library, away from the package.
         */
        const libraryFile = join(
          folder.path,
          'installed.so',
        );
        await copyFile(
          join(
            PACKAGE_DIR,
            'dist',
            'native',
            `desktop-notification-${process.platform}-${process.arch}.so`,
          ),
          libraryFile,
        );
        await using service = await startRecordingService({ program: programs.recordingService, },);
        /**
         A process whose own library file does not exist.
         */
        const ran = await runPostingProgram({
          job: {
            step: 'post',
            notifications: [
              {
                ...SMALLEST,
                libraryFile,
              },
            ],
            pretendArchitecture: 'never-built',
          },
          address: service.address,
        },);
        expect(ran.report.outcomes?.map((outcome,) => outcome.shown),).toEqual([true,],);
        expect(await service.calls(),).toHaveLength(1,);
      },
    },),

    //endregion The library file

    //region No failure ends the process

    it({
      name: 'hands a Rust panic to the caller as an error, and the process goes on',
      skip: LINUX_ONLY,
      fn: async () => {
        const {
          outcomes,
          calls,
        } = await posted({
          notifications: [
            {
              ...SMALLEST,
              libraryFile: programs.panickingLibrary,
            },
            SMALLEST,
          ],
        },);
        expect(outcomes.map((outcome,) => [outcome.shown, outcome.isPackageError, outcome.reason,]),).toEqual([
          [false, true, 'panic',],
          [true, false, '',],
        ],);
        expect(outcomes[0]?.message,).toContain('panicking on purpose, for a test',);
        expect(calls,).toHaveLength(1,);
      },
    },),
    it({
      name: 'lets the program exit while a post waits for the service',
      skip: LINUX_ONLY,
      fn: async () => {
        await using service = await startRecordingService({
          program: programs.recordingService,
          args: [
            '--delay-milliseconds',
            String(NEVER_MILLISECONDS,),
          ],
        },);
        /**
         A process that exits with its post unanswered.
         */
        const ran = await runPostingProgram({
          job: {
            step: 'exit-while-posting',
            notification: SMALLEST,
          },
          address: service.address,
        },);
        expect([ran.ending, ran.report.libraryMappedAfterPosting,],).toEqual([
          'exit 0',
          true,
        ],);
      },
    },),
    it({
      name: 'goes on after a worker is ended while its post waits for the service',
      skip: LINUX_ONLY,
      fn: async () => {
        await using service = await startRecordingService({
          program: programs.recordingService,
          args: [
            '--delay-milliseconds',
            String(LATE_MILLISECONDS,),
          ],
        },);
        /**
         A process that waits past the answer the ended worker was waiting for.
         */
        const ran = await runPostingProgram({
          job: {
            step: 'end-a-worker-while-posting',
            notification: SMALLEST,
            waitMilliseconds: 2 * LATE_MILLISECONDS,
          },
          address: service.address,
        },);
        expect([ran.ending, ran.report.aliveAfterwards,],).toEqual([
          'exit 0',
          true,
        ],);
      },
    },),

    //endregion No failure ends the process
  ],
},);
