/**
 Tests that load the built package the way Pi does, on a private D-Bus bus whose notification service records
 each call, and read what arrived.

 The process that posts gets the private bus's address and a home, data, config and runtime folder of its own,
 so nothing reaches the person's desktop or files. It ends the moment Pi's quit event returns, as Pi does.

 The recording service and the program that builds it are the notification package's test fixtures, so these
 tests need Cargo and `dbus-daemon`, and the built notification library.

 @module
 */

import {
  NO_BUS,
  startRecordingService,
  type RecordedCall,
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
import { existsSync, } from 'node:fs';
import {
  mkdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

//region Constants

/**
 Why these tests are passed over elsewhere.
 */
const LINUX_ONLY = process.platform === 'linux' ? false : 'the tests post on a private D-Bus bus, which is Linux';

/**
 Longest one of these tests may take: each starts a bus and Pi's loader.
 */
const TEST_TIMEOUT_MS = 120_000;

/**
 Program that loads the package as Pi does, settles one agent and quits.
 */
const SETTLE_IN_PI = join(
  import.meta.dirname,
  'settle-in-pi-fixture.ts',
);

/**
 Folder the settled agent worked in.
 */
const AGENT_FOLDER = '/work/agent-7';

/**
 Name of the channel, as the owner was told it.
 */
const CHANNEL = 'monochromatic-pi-agent-finished';

/**
 Urgency byte of the Freedesktop specification for `normal`, which `notify-send` sends when told nothing.
 */
const NORMAL_URGENCY = 1;

/**
 Expiry of the specification that leaves the time to the desktop, as `notify-send` did.
 */
const EXPIRY_OF_THE_DESKTOP = -1;

/**
 First wait before a refused notification is posted again, less the milliseconds Node's timers may fall short by.
 */
const FIRST_REPEAT_WAIT_MS = 1_495;

/**
 How long the service is told to sit on a call, far past every bound of the crate and the extension.
 */
const NEVER_ANSWERS_MS = 60_000;

/**
 Longest a quit may take when the desktop does not answer: the extension's own limit of 4 000 ms, and 2 000 ms for
 a loaded machine to run the timer and the reports.
 */
const UNANSWERED_QUIT_MOST_MS = 6_000;

/**
 The recording service, built once. The other two programs the build gives are the notification package's.
 */
const { recordingService, } = process.platform === 'linux'
  ? await buildRustPrograms()
  : { recordingService: '', };

//endregion Constants

//region Running Pi's side

/**
 How one run of the fixture ended.
 */
type SettleRun = {
  /**
   Exit status of the process, or the signal that ended it.
   */
  readonly ending: string;

  /**
   Milliseconds Pi's quit took, absent when the process ended without quitting.
   */
  readonly quitMs?: number;

  /**
   What the process logged.
   */
  readonly errorOutput: string;
};

/**
 Settles one agent in a process of its own.

 @param address - bus the process posts on, never the session's

 @param person - folder that holds the home, data, config and runtime folders the process is given

 @param quitting - whether Pi's quit event is delivered before the process ends

 @returns how the run ended
 */
async function settleInPi({
  address,
  person,
  quitting = true,
}: {
  readonly address: string;
  readonly person: string;
  readonly quitting?: boolean;
},): Promise<SettleRun> {
  /**
   Folders of the process's own, made before it starts.
   */
  const folders = {
    HOME: join(person, 'home',),
    XDG_DATA_HOME: join(person, 'data',),
    XDG_CONFIG_HOME: join(person, 'config',),
    XDG_RUNTIME_DIR: join(person, 'runtime',),
  };
  /**
   Pi's agent directory, empty.
   */
  const agentDirectory = join(person, 'agent',);
  await Promise.all([...Object.values(folders,), agentDirectory,].map(async function make(folder,) {
    await mkdir(folder, { recursive: true, },);
  },),);
  /**
   The running program.
   */
  const child = spawn(
    process.execPath,
    [
      SETTLE_IN_PI,
      AGENT_FOLDER,
      agentDirectory,
      quitting ? 'quitting' : 'without-quitting',
    ],
    {
      cwd: person,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
      env: {
        PATH: process.env.PATH,
        ...folders,
        DBUS_SESSION_BUS_ADDRESS: address,
      },
    },
  );
  /**
   What the program printed and complained of, and its end.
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
  /**
   The last line, which is the report when there is one.
   */
  const reportLine = output
    .trimEnd()
    .split('\n',)
    .at(-1,)
    ?? '';
  /**
   Milliseconds the program said its quit took.
   */
  const reported: unknown = reportLine.startsWith('{"quitMs":',) ? JSON.parse(reportLine,) : {};
  /**
   How the process ended.
   */
  const ending = child.signalCode ?? `exit ${String(child.exitCode,)}`;
  if (((typeof reported) === 'object') && (reported !== null) && ('quitMs' in reported)
    && ((typeof reported.quitMs) === 'number'))
    return { ending, errorOutput, quitMs: reported.quitMs, };
  return { ending, errorOutput, };
}

/**
 Settles one agent against a recording service started with the given words.

 @param serviceArgs - how the service behaves

 @param quitting - whether Pi's quit event is delivered before the process ends

 @returns how the run ended, what arrived, and what was written into the person's folders
 */
async function settleOnAPrivateBus({
  serviceArgs,
  quitting = true,
}: {
  readonly serviceArgs: readonly string[];
  readonly quitting?: boolean;
},): Promise<{
  readonly run: SettleRun;
  readonly calls: readonly RecordedCall[];
  readonly channelFile: string;
  readonly desktopSwitches: string;
}> {
  await using person = await usingTempDirectory({ prefix: 'settled-notification-', },);
  await using service = await startRecordingService({
    program: recordingService,
    args: serviceArgs,
  },);
  /**
   How the run ended.
   */
  const run = await settleInPi({
    address: service.address,
    person: person.path,
    quitting,
  },);
  /**
   Where the channel is kept.
   */
  const channelPath = join(person.path, 'data', 'knotifications6', `${CHANNEL}.notifyrc`,);
  /**
   Where Plasma keeps the switches of each channel.
   */
  const switchesPath = join(person.path, 'config', 'plasmanotifyrc',);
  return {
    run,
    calls: await service.calls(),
    channelFile: existsSync(channelPath,) ? await readFile(channelPath, 'utf8',) : '',
    desktopSwitches: existsSync(switchesPath,) ? await readFile(switchesPath, 'utf8',) : '',
  };
}

//endregion Running Pi's side

await describe({
  name: 'the settled-agent notification on a private bus',
  children: [
    it({
      name: 'arrives with the words it had, on the channel "Pi agent finished", popping up, though Pi ends at once',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async () => {
        const { run, calls, channelFile, desktopSwitches, } = await settleOnAPrivateBus({
          serviceArgs: ['--plasma',],
        },);

        expect(run.ending,).toBe('exit 0',);
        expect(calls,).toHaveLength(1,);
        expect(calls[0],).toMatchObject({
          appName: 'Pi',
          appIcon: '',
          summary: 'Pi agent finished',
          body: `Idle in ${AGENT_FOLDER}`,
          actions: [],
          urgency: NORMAL_URGENCY,
          channel: CHANNEL,
          expireTimeout: EXPIRY_OF_THE_DESKTOP,
        },);
        expect(channelFile,).toContain('Name=Pi agent finished\n',);
        expect(channelFile,).toContain('Comment=An agent is idle and ready for input\n',);
        expect(desktopSwitches,).not.toContain(CHANNEL,);
      },
    },),

    it({
      name: 'is lost when the process ends without Pi\'s quit event, which is why the extension holds the quit',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async () => {
        const { run, calls, } = await settleOnAPrivateBus({
          serviceArgs: ['--plasma',],
          quitting: false,
        },);

        expect(run.ending,).toBe('exit 0',);
        expect(calls,).toEqual([],);
      },
    },),

    it({
      name: 'is posted again when the desktop refuses it once, before Pi has quit',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async () => {
        const { run, calls, } = await settleOnAPrivateBus({
          serviceArgs: [
            '--refuse-first',
            '1',
          ],
        },);

        expect(run.ending,).toBe('exit 0',);
        expect(calls,).toHaveLength(1,);
        expect(run.quitMs,).toBeGreaterThanOrEqual(FIRST_REPEAT_WAIT_MS,);
      },
    },),

    it({
      name: 'holds Pi\'s quit no longer than its limit, and logs why, when the desktop does not answer',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async () => {
        const { run, } = await settleOnAPrivateBus({
          serviceArgs: [
            '--delay-milliseconds',
            String(NEVER_ANSWERS_MS,),
          ],
        },);

        expect(run.ending,).toBe('exit 0',);
        expect(run.quitMs,).toBeLessThan(UNANSWERED_QUIT_MOST_MS,);
        expect(run.errorOutput,).toContain('settled-agent desktop notification unavailable',);
      },
    },),

    it({
      name: 'lets Pi settle and quit, and logs why, when there is no desktop at all',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async () => {
        await using person = await usingTempDirectory({ prefix: 'settled-notification-', },);

        /** How the run without a bus ended. */
        const run = await settleInPi({ address: NO_BUS, person: person.path, },);

        expect(run.ending,).toBe('exit 0',);
        expect(run.errorOutput,).toContain('settled-agent desktop notification unavailable',);
      },
    },),
  ],
},);
