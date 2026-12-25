/**
 Tests that run the alert entry the way the two alert units and the watcher's two hooks start it, on a private
 D-Bus bus whose notification service says it is Plasma and records each call, and read what arrived.

 The command lines are taken from the unit files and the watcher's config, so a flag the entry needs and one
 of them lacks fails here. Every process gets the private bus's address and a home, data, config, state and
 runtime folder of its own, so nothing reaches the person's desktop or files. `journalctl` is a stand-in.

 The recording service and the program that builds it are the notification package's test fixtures, so these
 tests need Cargo and `dbus-daemon`.

 @module
 */

import {
  NO_BUS,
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
  chmod,
  mkdir,
  readdir,
  readFile,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

import { JOURNAL_TIMEOUT_MS, } from './alert-journal.ts';
import { readStreak, } from './alert-streak.ts';
import {
  SYNC_UNIT,
  WATCH_UNIT,
} from './units.ts';

/**
 This package's folder.
 */
const PACKAGE_FOLDER = join(
  import.meta.dirname,
  '..',
);

/**
 The repository's folder, which a unit reaches as `Monochromatic` in the home folder.
 */
const REPOSITORY_FOLDER = join(
  PACKAGE_FOLDER,
  '..',
  '..',
  '..',
);

/**
 Why these tests are passed over elsewhere.
 */
const LINUX_ONLY = process.platform === 'linux' ? false : 'the tests post on a private D-Bus bus, which is Linux';

/**
 Longest one of these tests may take, in milliseconds: each starts a bus and Node several times.
 */
const TEST_TIMEOUT_MS = 120_000;

/**
 Template unit that runs the entry for a failed run.
 */
const FAILURE_UNIT_FILE = 'rclone-bisync-garage-alert@.service';

/**
 Template unit that runs the entry for a run that ended cleanly.
 */
const RECOVERY_UNIT_FILE = 'rclone-bisync-garage-recovered@.service';

/**
 What systemd tells a handler about a failed run.
 */
const FAILED_RUN = {
  MONITOR_UNIT: SYNC_UNIT,
  MONITOR_SERVICE_RESULT: 'exit-code',
  MONITOR_EXIT_CODE: 'exited',
  MONITOR_EXIT_STATUS: '1',
} as const;

/**
 What systemd tells a handler about a run that exited with status 0.
 */
const CLEAN_RUN = {
  MONITOR_UNIT: SYNC_UNIT,
  MONITOR_SERVICE_RESULT: 'success',
  MONITOR_EXIT_CODE: 'exited',
  MONITOR_EXIT_STATUS: '0',
} as const;

/**
 The recording service, built once. The other two programs the build gives are the notification package's.
 */
const { recordingService, } = process.platform === 'linux'
  ? await buildRustPrograms()
  : { recordingService: '', };

//region Command lines as the units and the watcher hold them

/**
 The value of one setting of a unit file.

 @param unitFile - file name under `systemd/`

 @param key - setting with its `=`, such as `ExecStart=`

 @returns what follows the key on its line

 @throws Error when the file has no such line
 */
async function unitSetting({
  unitFile,
  key,
}: Readonly<{
  unitFile: string;
  key: string;
}>,): Promise<string> {
  /**
   Text of the unit file.
   */
  const unit = await readFile(
    join(
      PACKAGE_FOLDER,
      'systemd',
      unitFile,
    ),
    'utf8',
  );
  /**
   The line that holds the setting.
   */
  const line = unit.split('\n',)
    .find(function holdsTheSetting(each,) {
      return each.startsWith(key,);
    },);
  if (line === undefined) throw new Error(`${unitFile} has no ${key} line`,);
  return line.slice(key.length,);
}

/**
 The command of a unit, with the two specifiers systemd fills in.

 @param unitFile - file name under `systemd/`

 @returns the `ExecStart=` line for a shell, `%h` as the home folder and `%i` as the sync unit
 */
async function unitCommand(unitFile: string,): Promise<string> {
  /**
   The command as the unit holds it.
   */
  const command = await unitSetting({
    unitFile,
    key: 'ExecStart=',
  },);
  /**
   The command with the home folder a shell fills in.
   */
  const inHome = command.replaceAll(
    '%h',
    '"$HOME"',
  );
  return inHome.replaceAll(
    '%i',
    SYNC_UNIT,
  );
}

/**
 The command of one of the watcher's hooks that runs the entry. Each such hook starts the entry on one line of
 the config and passes its arguments on the next; what stands before the entry on its line, as `||`, is left
 out, so nothing else of the hook runs.

 @param trigger - value the hook passes as `--trigger=`

 @returns the hook's command for the entry, as a shell reads it

 @throws Error when no hook runs the entry with that trigger
 */
async function hookCommand(trigger: string,): Promise<string> {
  /**
   Text of the watcher's config.
   */
  const config = await readFile(
    join(
      PACKAGE_FOLDER,
      'config',
      'garage-plain.yml',
    ),
    'utf8',
  );
  /**
   Its lines without their indentation.
   */
  const lines = config.split('\n',)
    .map(function unindented(line,) {
      return line.trim();
    },);
  /**
   Position of the line with the arguments, -1 when no hook passes the trigger.
   */
  const argumentsAt = lines.findIndex(function passesTheTrigger(line,) {
    return line.endsWith(`--trigger=${trigger}`,);
  },);
  /**
   The line before it, which starts the entry.
   */
  const starting = lines[argumentsAt - 1] ?? '';
  /**
   Where the entry's command begins on that line, -1 when it does not.
   */
  const commandAt = starting.indexOf('/usr/bin/env node ',);
  if ((argumentsAt < 1) || (commandAt === (-1)))
    throw new Error(`no hook runs the entry with --trigger=${trigger}`,);
  return `${starting.slice(commandAt,)} ${String(lines[argumentsAt],)}`;
}

/**
 How long the alert units may run, read from the failure template.

 @returns the unit's `TimeoutStartSec=` in milliseconds

 @throws Error when the unit does not set it in whole seconds
 */
async function unitTimeoutMs(): Promise<number> {
  /**
   Seconds the unit's line names.
   */
  const seconds = Number(await unitSetting({
    unitFile: FAILURE_UNIT_FILE,
    key: 'TimeoutStartSec=',
  },),);
  if (!Number.isInteger(seconds,)) throw new Error(`${FAILURE_UNIT_FILE} sets no TimeoutStartSec= in seconds`,);
  /**
   Milliseconds in one second.
   */
  const msPerSecond = 1_000;
  return seconds * msPerSecond;
}

//endregion Command lines as the units and the watcher hold them

//region A person of the test's own

/**
 Lays out the folders one test's entry runs see: a home that holds the repository, data, config, state and
 runtime folders, and a stand-in `journalctl` that reports one error line.

 @param person - empty folder to lay out
 */
async function layOutPerson(person: string,): Promise<void> {
  await Promise.all([
    'home',
    'data',
    'config',
    'state',
    'runtime',
    'bin',
  ].map(async function makeFolder(name,) {
    await mkdir(join(
      person,
      name,
    ),);
  },),);
  await symlink(
    REPOSITORY_FOLDER,
    join(
      person,
      'home',
      'Monochromatic',
    ),
  );
  /**
   The stand-in for `journalctl`.
   */
  const journalctl = join(
    person,
    'bin',
    'journalctl',
  );
  // A stand-in: the line is made up, in the shape of the ERROR lines the entry reads from rclone.
  await writeFile(
    journalctl,
    '#!/bin/sh\necho "ERROR : disk full"\n',
  );
  await chmod(
    journalctl,
    0o700,
  );
}

/**
 Runs one command line of a unit or a hook as the person laid out, on the given bus.

 @param command - command line for a shell

 @param person - folder `layOutPerson` filled

 @param address - bus the entry posts on, never the session's

 @param monitor - what systemd tells a handler about the run it handles

 @returns how the command ended, as `exit 0` or the name of a signal, and what it wrote to standard error
 */
async function runEntry({
  command,
  person,
  address,
  monitor = {},
}: Readonly<{
  command: string;
  person: string;
  address: string;
  monitor?: Readonly<Record<string, string>>;
}>,): Promise<{ readonly ending: string; readonly errorOutput: string; }> {
  /**
   This process's environment.
   */
  const { env, } = process;
  /**
   The running command.
   */
  const child = spawn(
    '/bin/sh',
    [
      '-c',
      command,
    ],
    {
      cwd: join(
        person,
        'home',
      ),
      env: {
        PATH: `${join(
          person,
          'bin',
        )}:${String(env.PATH,)}`,
        HOME: join(
          person,
          'home',
        ),
        XDG_DATA_HOME: join(
          person,
          'data',
        ),
        XDG_CONFIG_HOME: join(
          person,
          'config',
        ),
        XDG_STATE_HOME: join(
          person,
          'state',
        ),
        XDG_RUNTIME_DIR: join(
          person,
          'runtime',
        ),
        DBUS_SESSION_BUS_ADDRESS: address,
        ...monitor,
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Both streams read to their end, and the end of the command.
   */
  const [, errorOutput,] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  return {
    ending: child.signalCode ?? `exit ${String(child.exitCode,)}`,
    errorOutput,
  };
}

/**
 Reads the file the desktop lists a channel by.

 @param person - folder `layOutPerson` filled

 @param channel - name of the channel

 @returns the text of the channel's file
 */
async function channelFile({
  person,
  channel,
}: Readonly<{
  person: string;
  channel: string;
}>,): Promise<string> {
  return await readFile(
    join(
      person,
      'data',
      'knotifications6',
      `${channel}.notifyrc`,
    ),
    'utf8',
  );
}

//endregion A person of the test's own

await describe({
  name: 'the alert entry on a private bus',
  children: [
    it({
      name: 'the two units and the two watcher hooks post a failure on "File sync failed" and a recovery on "File sync recovered"',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async function postsOnEachChannel() {
        await using folder = await usingTempDirectory({ prefix: 'garage-alert-bus-', },);
        /**
         The folder the entry runs see as the person's.
         */
        const person = folder.path;
        await layOutPerson(person,);
        await using service = await startRecordingService({
          program: recordingService,
          args: ['--plasma',],
        },);
        /**
         Bus every run of this test posts on.
         */
        const { address, } = service;
        // The runs follow each other, because a recovery needs the streak its failure wrote.
        /**
         The failed sync, as the failure template runs the entry.
         */
        const failed = await runEntry({
          command: await unitCommand(FAILURE_UNIT_FILE,),
          person,
          address,
          monitor: FAILED_RUN,
        },);
        /**
         The clean run after it, as the success template runs the entry.
         */
        const recovered = await runEntry({
          command: await unitCommand(RECOVERY_UNIT_FILE,),
          person,
          address,
          monitor: CLEAN_RUN,
        },);
        /**
         The watcher's change hook that could not start a sync.
         */
        const hookFailed = await runEntry({
          command: await hookCommand('hook-failed',),
          person,
          address,
        },);
        /**
         The watcher starting again.
         */
        const watcherStarted = await runEntry({
          command: await hookCommand('watcher-started',),
          person,
          address,
        },);
        for (const ran of [
          failed,
          recovered,
          hookFailed,
          watcherStarted,
        ]) {
          expect(ran,).toMatchObject({ ending: 'exit 0', },);
        }
        /**
         Every call the service recorded.
         */
        const calls = await service.calls();
        expect(calls.map(function whatArrived(call,) {
          return [
            call.summary,
            call.channel,
            call.urgency,
            call.expireTimeout,
            call.appName,
            call.appIcon,
          ];
        },),).toEqual([
          ['Garage sync failed', 'monochromatic-file-sync-failed', 2, 0, 'Garage sync', 'dialog-error',],
          ['Garage sync recovered', 'monochromatic-file-sync-recovered', 1, -1, 'Garage sync', 'dialog-information',],
          [`Garage sync failed (${WATCH_UNIT})`, 'monochromatic-file-sync-failed', 2, 0, 'Garage sync', 'dialog-error',],
          [
            `Garage sync recovered (${WATCH_UNIT})`,
            'monochromatic-file-sync-recovered',
            1,
            -1,
            'Garage sync',
            'dialog-information',
          ],
        ],);
        expect(calls[0]?.body,).toContain('disk full',);
        expect(await channelFile({
          person,
          channel: 'monochromatic-file-sync-failed',
        },),).toContain('\nName=File sync failed\n',);
        expect(await channelFile({
          person,
          channel: 'monochromatic-file-sync-recovered',
        },),).toContain('\nName=File sync recovered\n',);
        /**
         The person's config folder, where the desktop's switches would be.
         */
        const configFiles = await readdir(join(
          person,
          'config',
        ),);
        // A switch is written only for a channel that starts without a pop-up.
        expect(configFiles,).not.toContain('plasmanotifyrc',);
      },
    },),
    it({
      name: 'a notice no desktop took is logged with its reason, exits 1 and opens no streak',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async function noBus() {
        await using folder = await usingTempDirectory({ prefix: 'garage-alert-bus-', },);
        /**
         The folder the entry runs see as the person's.
         */
        const person = folder.path;
        await layOutPerson(person,);
        /**
         The failed sync, with no bus to post on.
         */
        const ran = await runEntry({
          command: await unitCommand(FAILURE_UNIT_FILE,),
          person,
          address: NO_BUS,
          monitor: FAILED_RUN,
        },);
        expect(ran,).toMatchObject({ ending: 'exit 1', },);
        expect(ran.errorOutput,).toContain(
          `${SYNC_UNIT}: the alert was not shown, so the streak is unchanged: no-service:`,
        );
        expect(await readStreak({
          home: join(
            person,
            'home',
          ),
          unit: SYNC_UNIT,
        },),).toEqual({},);
      },
    },),
    it({
      name: 'a server that never answers ends the alert inside the time its unit leaves after the journal read',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async function silentServer() {
        await using folder = await usingTempDirectory({ prefix: 'garage-alert-bus-', },);
        /**
         The folder the entry runs see as the person's.
         */
        const person = folder.path;
        await layOutPerson(person,);
        /**
         Longest the whole alert unit may run.
         */
        const unitMs = await unitTimeoutMs();
        await using service = await startRecordingService({
          program: recordingService,
          args: [
            '--delay-milliseconds',
            String(unitMs,),
          ],
        },);
        /**
         When the entry was started.
         */
        const startedAt = performance.now();
        /**
         The failed sync, with a server that answers no sooner than the unit's whole time.
         */
        const ran = await runEntry({
          command: await unitCommand(FAILURE_UNIT_FILE,),
          person,
          address: service.address,
          monitor: FAILED_RUN,
        },);
        expect(performance.now() - startedAt,).toBeLessThan(unitMs - JOURNAL_TIMEOUT_MS,);
        expect(ran,).toMatchObject({ ending: 'exit 1', },);
        expect(ran.errorOutput,).toContain('no-answer:',);
      },
    },),
  ],
},);
