/**
 Exercise the shipped command against a private D-Bus bus whose notification service records each call.

 Every hook process gets that bus's address and a home, data and config folder of its own, with only Node on PATH.
 Neither the desktop nor a project key can take part.

 The service is a test fixture of the notification package, so these tests need Cargo and `dbus-daemon`. The hook
 loads the library `pants --no-pantsd export-codegen //package/desktop-notification/core:build` makes.

 @module
 */

import {
  buildRustPrograms,
  NO_BUS,
  startRecordingService,
} from '@monochromatic-dev/claude-code-plugin-source/running-committed-hooks-in-tests/private-bus-that-records-notifications';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  type ChildProcess,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import { existsSync, } from 'node:fs';
import {
  copyFile,
  mkdir,
  readdir,
  readFile,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';
import { text, } from 'node:stream/consumers';

//region Isolated hook process

/**
 The checked-in entry is what both hosts run.
 */
const BUNDLE = resolve(
  import.meta.dirname,
  '../bundle/node/index.mjs',
);

/**
 Example answer that must never reach the desktop.
 */
const ANSWER = 'The private sample passed.';

/**
 Session names are data even when a host supplies a path-like value.
 */
const SESSION = '../sample session';

/**
 Turn of the stand-in Codex history.
 */
const TURN = 'check-the-build';

/**
 Channel the owner sees in System Settings.
 */
const CHANNEL = 'monochromatic-stop-check-needs-a-key';

/**
 Why these tests are passed over elsewhere.
 */
const LINUX_ONLY = process.platform === 'linux' ? false : 'the tests post on a private D-Bus bus, which is Linux';

/**
 Longest one of these tests may take, in milliseconds: each starts a bus and Node several times.
 */
const TEST_TIMEOUT_MS = 120_000;

/**
 How long the service that does not answer stays silent, far longer than any wait of the hook.
 */
const SERVER_SILENCE_MS = 60_000;

/**
 The recording service, built once. The other two programs the build gives are the notification package's.
 */
const { recordingService, } = process.platform === 'linux'
  ? await buildRustPrograms()
  : { recordingService: '', };

/**
 Makes the home of the hook processes of one test: Node, and one history for each host.
 */
async function installHome(home: string,): Promise<void> {
  await Promise.all([
    symlink(
      process.execPath,
      join(
        home,
        'node',
      ),
    ),
    writeFile(
      join(
        home,
        'claude-history',
      ),
      '{"type":"user","origin":{"kind":"human"}}\n',
    ),
    writeFile(
      join(
        home,
        'codex-history',
      ),
      `${JSON.stringify({
        type: 'event_msg',
        payload: {
          type: 'task_started',
          turn_id: TURN,
          collaboration_mode_kind: 'default',
        },
      },)}\n`,
    ),
  ],);
}

/**
 What one hook process gave back.
 */
type StopResult = {
  readonly answer: string;
  readonly errors: string;
  readonly status: ChildProcess['exitCode'];
  readonly milliseconds: number;
};

/**
 Starts a new hook process for one stop, as a host does, and waits for it to end.
 */
async function stop({
  home,
  bus,
  session = SESSION,
  message = ANSWER,
  codex = false,
  bundle = BUNDLE,
}: {
  readonly home: string;
  readonly bus: string;
  readonly session?: string;
  readonly message?: string;
  readonly codex?: boolean;
  readonly bundle?: string;
},): Promise<StopResult> {
  /**
   When the host started the hook.
   */
  const started = performance.now();
  /**
   The hook process.
   */
  const child = spawn(
    process.execPath,
    [bundle,],
    {
      cwd: home,
      stdio: [
        'pipe',
        'pipe',
        'pipe',
      ],
      env: {
        HOME: home,
        XDG_DATA_HOME: join(
          home,
          'data',
        ),
        XDG_CONFIG_HOME: join(
          home,
          'config',
        ),
        PATH: home,
        DBUS_SESSION_BUS_ADDRESS: bus,
        MONOCHROMATIC_STOP_AUTO_CONTINUE: 'on',
        MONOCHROMATIC_STOP_VERDICT_LOG: join(
          home,
          'verdicts.jsonl',
        ),
      },
    },
  );
  child.stdin.end(JSON.stringify({
    session_id: session,
    transcript_path: join(
      home,
      codex ? 'codex-history' : 'claude-history',
    ),
    hook_event_name: 'Stop',
    cwd: home,
    permission_mode: 'default',
    stop_hook_active: false,
    last_assistant_message: message,
    ...(codex ? {
      turn_id: TURN,
      model: 'fixture',
    } : {}),
  },),);
  const [answer, errors,] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  return {
    answer,
    errors,
    status: child.exitCode,
    milliseconds: performance.now() - started,
  };
}

/**
 Contents of the receipts of a home, one for each session that has one.
 */
async function receipts(home: string,): Promise<readonly string[]> {
  /**
   Folder beside the verdict log.
   */
  const folder = join(
    home,
    'missing-key-notices',
  );
  if (!existsSync(folder,))
    return [];
  return await Promise.all((await readdir(folder,)).map(async function contents(name,): Promise<string> {
    return await readFile(
      join(
        folder,
        name,
      ),
      'utf8',
    );
  },),);
}

/**
 The call a host's missing key has to make, in the words the notice had before it had a channel.
 */
function noticeOf(host: string,) {
  return {
    appName: 'Monochromatic',
    replacesId: 0,
    appIcon: '',
    summary: `${host} stop check needs an LLM Gateway key for Jev`,
    body: 'Set STOP_REMINDER_LLMGATEWAY_API_KEY in the hook environment or the encrypted store. '
      + 'Local checks are still active.',
    actions: [],
    urgency: 1,
    channel: CHANNEL,
    expireTimeout: -1,
  } as const;
}

//endregion Isolated hook process

await describe({
  name: 'missing Gateway key, against the built hook on a private bus',
  children: [
    it({
      name: 'posts once per session on the channel of its own without exposing the reply, path or session name',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async () => {
        await using fixture = await usingTempDirectory({ prefix: 'stop-key-', },);
        const { path: home, } = fixture;
        await installHome(home,);
        await using service = await startRecordingService({
          program: recordingService,
          args: ['--plasma',],
        },);
        const bus = service.address;

        expect((await stop({ home, bus, },)).answer,).toBe('{}',);
        const first = await service.calls();
        expect(first,).toHaveLength(1,);
        expect(first[0],).toMatchObject(noticeOf('Claude Code',),);
        expect(first[0]?.hintNames,).not.toContain('suppress-sound',);

        expect((await stop({ home, bus, },)).answer,).toBe('{}',);
        expect(await service.calls(),).toEqual(first,);

        expect((await stop({ home, bus, session: 'another', codex: true, },)).answer,).toBe('{}',);
        const both = await service.calls();
        expect(both,).toHaveLength(first.length + 1,);
        expect(both[1],).toMatchObject(noticeOf('Codex',),);

        const payload = JSON.stringify(both,);
        expect(payload,).not.toContain(ANSWER,);
        expect(payload,).not.toContain(SESSION,);
        expect(payload,).not.toContain(home,);
        expect(await receipts(home,),).toEqual(['sent', 'sent',],);
      },
    },),
    it({
      name: 'creates the channel Stop check needs a key, which starts with its pop-up',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async () => {
        await using fixture = await usingTempDirectory({ prefix: 'stop-key-channel-', },);
        const { path: home, } = fixture;
        await installHome(home,);
        await using service = await startRecordingService({
          program: recordingService,
          args: ['--plasma',],
        },);

        await stop({ home, bus: service.address, },);

        const channel = await readFile(
          join(
            home,
            'data',
            'knotifications6',
            `${CHANNEL}.notifyrc`,
          ),
          'utf8',
        );
        expect(channel,).toContain('Name=Stop check needs a key\n',);
        expect(channel,).toContain('Comment=The stop check has no key for its model\n',);
        expect(channel,).toContain('Action=Popup\n',);
        // The quiet start is a switch in this file, so a channel that pops up leaves it unwritten.
        const quietSwitch = join(
          home,
          'config',
          'plasmanotifyrc',
        );
        expect(existsSync(quietSwitch,),).toBe(false,);
      },
    },),
    it({
      name: 'keeps standard output to its answer and exits 0 while Node warns about node:ffi on standard error',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async () => {
        await using fixture = await usingTempDirectory({ prefix: 'stop-key-streams-', },);
        const { path: home, } = fixture;
        await installHome(home,);
        await using service = await startRecordingService({ program: recordingService, },);

        for (const codex of [false, true,]) {
          // oxlint-disable-next-line no-await-in-loop -- one hook process at a time, as a host starts them
          const result = await stop({ home, bus: service.address, session: String(codex,), codex, },);
          expect(result.status,).toBe(0,);
          expect(result.answer,).toBe('{}',);
          expect(result.errors,).toContain('ExperimentalWarning: FFI',);
        }
        expect(await service.calls(),).toHaveLength(2,);
      },
    },),
    it({
      name: 'retries a refused delivery, records only what the desktop took and keeps independent wording checks',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async () => {
        await using fixture = await usingTempDirectory({ prefix: 'stop-key-retry-', },);
        const { path: home, } = fixture;
        await installHome(home,);
        await using service = await startRecordingService({
          program: recordingService,
          args: ['--refuse-first', '1',],
        },);
        const bus = service.address;

        const refused = await stop({ home, bus, },);
        expect(refused.answer,).toBe('{}',);
        expect(refused.errors,).toContain('refused on purpose',);
        expect(await service.calls(),).toEqual([],);
        expect(await receipts(home,),).toEqual([],);

        expect((await stop({ home, bus, message: 'It probably passed.', },)).answer,).toContain('uncertain language',);
        expect(await service.calls(),).toHaveLength(1,);
        expect(await receipts(home,),).toEqual(['sent',],);

        expect((await stop({ home, bus, },)).answer,).toBe('{}',);
        expect(await service.calls(),).toHaveLength(1,);
      },
    },),
    it({
      name: 'answers and ends without waiting for a desktop that never answers, and keeps no receipt',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async () => {
        await using fixture = await usingTempDirectory({ prefix: 'stop-key-silent-', },);
        const { path: home, } = fixture;
        await installHome(home,);
        await using service = await startRecordingService({
          program: recordingService,
          args: ['--delay-milliseconds', String(SERVER_SILENCE_MS,),],
        },);

        const result = await stop({ home, bus: service.address, },);

        expect(result.status,).toBe(0,);
        expect(result.answer,).toBe('{}',);
        expect(result.errors,).toContain('Missing-key notice could not be delivered or recorded',);
        expect(result.milliseconds,).toBeLessThan(SERVER_SILENCE_MS,);
        expect(await receipts(home,),).toEqual([],);
        process.stderr.write(
          `a stop with a desktop that never answers ended after ${String(Math.round(result.milliseconds,),)} ms\n`,
        );
      },
    },),
    it({
      name: 'answers as before and logs why when there is no notification service',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async () => {
        await using fixture = await usingTempDirectory({ prefix: 'stop-key-no-bus-', },);
        const { path: home, } = fixture;
        await installHome(home,);

        const result = await stop({ home, bus: NO_BUS, },);

        expect(result.status,).toBe(0,);
        expect(result.answer,).toBe('{}',);
        expect(result.errors,).toContain('the desktop notification was not shown',);
        expect(await receipts(home,),).toEqual([],);
      },
    },),
    it({
      name: 'answers as before when the notification library is not built where the bundle looks for it',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async () => {
        await using fixture = await usingTempDirectory({ prefix: 'stop-key-unbuilt-', },);
        const { path: home, } = fixture;
        await installHome(home,);
        // The bundle alone, at the place it has in a checkout, so the place it looks in for the library is empty.
        const bundle = join(
          home,
          'checkout/package/claude-code-plugin/stop-reminder/bundle/node/index.mjs',
        );
        await mkdir(
          dirname(bundle,),
          { recursive: true, },
        );
        await copyFile(
          BUNDLE,
          bundle,
        );
        await using service = await startRecordingService({ program: recordingService, },);

        const result = await stop({ home, bus: service.address, bundle, },);

        expect(result.status,).toBe(0,);
        expect(result.answer,).toBe('{}',);
        expect(result.errors,).toContain(
          join(
            home,
            'checkout/package/desktop-notification/core/dist/native',
          ),
        );
        expect(result.errors,).toContain('cannot be opened',);
        expect(await service.calls(),).toEqual([],);
        expect(await receipts(home,),).toEqual([],);
      },
    },),
  ],
},);
