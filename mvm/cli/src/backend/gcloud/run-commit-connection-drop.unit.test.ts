/**
 A streamed Google Cloud command whose connection drops: the command keeps
 running in the guest, the caller reconnects from its committed offsets and sees
 every byte once, and a gone machine ends the run with its own status.

 Every case uses the stand-in `gcloud` and the stand-in `ssh` (which models
 OpenSSH) with the stand-in guest. The stand-ins are written by hand for this
 package; nothing here is a claim about what the real programs do.

 @module
 */

import { spawn, spawnSync, } from 'node:child_process';
import { existsSync, } from 'node:fs';
import {
  mkdir,
  mkdtemp,
  readFile,
  writeFile,
} from 'node:fs/promises';
// oxlint-disable-next-line no-restricted-syntax/no-system-tmpdir -- a socket path must be short, and a scratch folder's is not
import { tmpdir, } from 'node:os';
import {
  join,
} from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  DETACHED_COMMAND_KILLED_EXIT_STATUS,
  GCLOUD_STREAM_GIVE_UP_ENV,
  RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  RUN_COMMIT_NO_RECORD_EXIT_STATUS,
  detachedRunnerScript,
} from '../../../dist/final/node/index.mjs';
import {
  checkedSandboxEnvironment,
  createSandbox,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { it, LAST_RESORT_MS, } from '../../fixture.test-limits.ts';
import {
  gcloudEnv,
  prepareGcloudWorld,
  type GcloudWorld,
} from './fixture.gcloud-world.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

//region Constants

const ZONE = 'northamerica-northeast1-a';

const NAME = 'dev';

const MACHINE = {
  id: '111',
  name: 'mvm-dev',
  zone: ZONE,
};

const CHILD = join(
  import.meta.dirname,
  'fixture.stream-detached-child.ts',
);

/**
 Deadline of one listing call in the late-listing case, small so the case does
 not wait a real minute.
 */
const LATE_LISTING_TIMEOUT_MS = 3_000;

/**
 Bounded wait for a listing answer in the late-listing case, small so the case
 does not wait two real minutes.
 */
const LATE_LISTING_ANSWER_WAIT_MS = 15_000;

/**
 Pause between two listing tries in the late-listing case.
 */
const LATE_LISTING_ANSWER_PAUSE_MS = 1;

/**
 Pause before the tunnel is cut, so the first line has reached the caller.
 */
const CUT_AFTER_PRINT_MS = 400;

//endregion Constants

//region Helpers

/**
 One case's world and the child that streams a command in it.

 @param world - what else the stand-in world holds

 @param runtime - runtime folder for the kept-connection path, or absent for a fresh one

 @returns handles to start the child and break its connection

 */
async function streamCase({
  extraEnv = {},
  runtime,
  world = {},
}: {
  readonly extraEnv?: Readonly<Record<string, string>>;
  readonly runtime?: string;
  readonly world?: GcloudWorld;
} = {},) {
  /**
   Folders of this case.
   */
  const sandbox: Sandbox = await createSandbox({ domains: [], },);
  /**
   Stand-in world directory.
   */
  const state = await prepareGcloudWorld({
    sandbox,
    world: {
      instances: [MACHINE,],
      zones: [{ name: ZONE, region: 'northamerica-northeast1', status: 'UP', },],
      ...world,
    },
  },);
  /**
   Runtime folder short enough for a socket, as the kept-connection cases use.
   */
  const folder = runtime ?? await mkdtemp(join(
    process.env
      .XDG_RUNTIME_DIR ?? tmpdir(),
    'sd-',
  ),);
  /**
   Stand-in `ssh` and `scp`.
   */
  const standIn = join(
    import.meta.dirname,
    'fixture.openssh-stand-in.ts',
  );
  /**
   Environment of the child.
   */
  const env: Record<string, string> = {
    ...gcloudEnv({ state, }),
    MVM_GCLOUD_SCP_COMMAND: JSON.stringify([
      STAND_IN_RUNTIME,
      standIn,
      'scp',
    ],),
    MVM_GCLOUD_SSH_COMMAND: JSON.stringify([
      STAND_IN_RUNTIME,
      standIn,
      'ssh',
    ],),
    MVM_GCLOUD_ZONES: ZONE,
    XDG_RUNTIME_DIR: folder,
    ...extraEnv,
  };
  /**
   Tunnel process numbers the stand-in recorded, oldest first.
   */
  async function tunnels(): Promise<readonly number[]> {
    try {
      return (await readFile(
        join(
          state,
          'tunnels.jsonl',
        ),
        'utf8',
      )).trim()
        .split('\n',)
        .filter(function present(line,) {
          return line !== '';
        },)
        .map(Number,);
    }
    catch (error: unknown) {
      process.stderr.write(`no tunnels file yet: ${String(error,)}\n`,);
      return [];
    }
  }
  /**
   Waits until a condition holds, or the case's bound passes.
   
   @param holds - condition to wait for
   
   @returns whether it held
   */
  async function until(holds: () => Promise<boolean> | boolean,): Promise<boolean> {
    /**
     When this wait gives up.
     */
    const deadline = Date.now() + LAST_RESORT_MS;
    while (Date.now() < deadline) {
      // oxlint-disable-next-line no-await-in-loop -- one look at a time
      if (await holds())
        return true;
      // oxlint-disable-next-line no-await-in-loop -- deliberate poll interval
      await delay(50,);
    }
    return false;
  }
  /**
   Starts one streamed command in the stand-in guest.
   
   @param words - guest command words
   
   @returns the collected output and exit status
   */
  async function run(words: readonly string[], options: { readonly deadlineMs?: number; readonly onStdout?: (text: string,) => void; } = {},) {
    /**
     Child process of the streamer.
     */
    const child = spawn(
      process.execPath,
      [
        CHILD,
        JSON.stringify({
          name: NAME,
          words,
        },),
      ],
      {
        env: checkedSandboxEnvironment({
          env,
          home: sandbox.home,
        },),
        stdio: [
          'ignore',
          'pipe',
          'pipe',
        ],
      },
    );
    /**
     Standard output bytes.
     */
    const out: Buffer[] = [];
    /**
     Standard error bytes.
     */
    const err: Buffer[] = [];
    child.stdout.on(
      'data',
      function collect(chunk: Buffer,) {
        out.push(chunk,);
        options.onStdout?.(Buffer.concat(out,)
          .toString('utf8',),);
      },
    );
    child.stderr.on(
      'data',
      function collect(chunk: Buffer,) {
        err.push(chunk,);
      },
    );
    /**
     Deadline that kills a child the bounded stream should have ended.
     */
    const deadline = (options.deadlineMs === undefined)
      ? undefined
      : setTimeout(
        function stopLateChild() {
          child.kill(
            'SIGKILL',
          );
        },
        options.deadlineMs,
      );
    /**
     Exit status the child ended with.
     */
    const exitCode = await new Promise<number>(function ended(resolve,) {
      child.once(
        'close',
        function closed(code,) {
          if (deadline !== undefined)
            clearTimeout(deadline,);
          resolve(((typeof code) === 'number') ? code : -1,);
        },
      );
    },);
    return {
      exitCode,
      stderr: Buffer.concat(err,)
        .toString('utf8',),
      stdoutBytes: Buffer.concat(out,),
      stdout: Buffer.concat(out,)
        .toString('utf8',),
    };
  }
  /**
   Kills the newest tunnel of this case, as a connection dropping does.
   
   @returns the tunnel it killed, or 0 when none stood
   */
  async function breakNewestTunnel(): Promise<number> {
    /**
     Tunnels standing now.
     */
    const all = await tunnels();
    /**
     Newest tunnel.
     */
    const pid = all.at(-1,) ?? 0;
    if (pid !== 0) {
      try {
        process.kill(
          pid,
          'SIGKILL',
        );
      }
      catch (error: unknown) {
        process.stderr.write(`tunnel ${String(pid,)} already gone: ${String(error,)}\n`,);
      }
    }
    return pid;
  }
  return {
    breakNewestTunnel,
    env,
    folder,
    run,
    sandbox,
    state,
    tunnels,
    until,
    async writeWorld(change: GcloudWorld,) {
      await writeFile(
        join(
          state,
          'world.json',
        ),
        JSON.stringify({
          instances: [MACHINE,],
          zones: [{ name: ZONE, region: 'northamerica-northeast1', status: 'UP', },],
          ...world,
          ...change,
        },),
      );
    },
    async [Symbol.asyncDispose](): Promise<void> {
      await sandbox[Symbol.asyncDispose]();
    },
  };
}

//endregion Helpers

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'reconnects once in the middle of a line and of a UTF-8 character and prints every byte once',
      fn: async () => {
        await using box = await streamCase();
        // First byte of '€' is 0xE2, its remaining bytes are printed after the break.
        /**
         Command that prints part of a line and a partial UTF-8 character, waits, then prints the rest.
         */
        const script = String.raw`printf 'before-e2:' ; printf '\342' ; sleep 1 ; printf '\202\254 after\n' ; exit 0`;
        const running = box.run([
          'sh',
          '-c',
          script,
        ],);
        expect(await box.until(async () => (await box.tunnels()).length === 1,),).toBe(true,);
        // Let the first bytes reach the caller, then drop the tunnel.
        await delay(400,);
        await box.breakNewestTunnel();
        const result = await running;
        expect(result.stdoutBytes,).toEqual(Buffer.from('before-e2:€ after\n', 'utf8',),);
        expect(result.exitCode,).toBe(0,);
        expect((await box.tunnels()).length,).toBe(2,);
        expect(result.stderr.split('broke off').length - 1,).toBe(1,);
        expect(result.stderr.split('stands again').length - 1,).toBe(1,);
      },
    },),
    it({
      name: 'reconnects twice and still prints every line once, running the command once',
      fn: async () => {
        await using box = await streamCase();
        /**
         Command that appends to its folder once, then prints three lines, each later one only once the case lets it:
         it still runs at both cuts, however slow the computer is.
         */
        const script = String.raw`echo x >> once.txt; printf 'one\n'; until [ -e after-first-cut ]; do sleep 0.1; done; printf 'two\n'; until [ -e after-second-cut ]; do sleep 0.1; done; printf 'three\n'`;
        /**
         Lets the command print its next line.

         @param name - file the command waits for
         */
        async function letItGoOn(name: string,): Promise<void> {
          await writeFile(
            join(
              box.state,
              'guest-111',
              name,
            ),
            '',
          );
        }
        const running = box.run([
          'sh',
          '-c',
          script,
        ],);
        expect(await box.until(async () => (await box.tunnels()).length === 1,),).toBe(true,);
        await delay(600,);
        await box.breakNewestTunnel();
        expect(await box.until(async () => (await box.tunnels()).length === 2,),).toBe(true,);
        await letItGoOn('after-first-cut',);
        await delay(600,);
        await box.breakNewestTunnel();
        expect(await box.until(async () => (await box.tunnels()).length === 3,),).toBe(true,);
        await letItGoOn('after-second-cut',);
        const result = await running;
        expect(result.stdout,).toBe('one\ntwo\nthree\n',);
        expect(result.exitCode,).toBe(0,);
        expect((await box.tunnels()).length,).toBe(3,);
        expect(result.stderr.split('broke off').length - 1,).toBe(1,);
        expect(result.stderr.split('stands again').length - 1,).toBe(1,);
        /**
         Lines in the command's own counter file.
         */
        const once = await readFile(
          join(
            box.state,
            'guest-111',
            'once.txt',
          ),
          'utf8',
        );
        expect(once,).toBe('x\n',);
      },
    },),
    it({
      name: 'keeps a command running when the listing that looks the machine up hangs past its deadline once',
      fn: async () => {
        await using box = await streamCase({
          extraEnv: {
            MVM_GCLOUD_ANSWER_PAUSE_MS: String(LATE_LISTING_ANSWER_PAUSE_MS,),
            MVM_GCLOUD_ANSWER_WAIT_MS: String(LATE_LISTING_ANSWER_WAIT_MS,),
            MVM_GCLOUD_LIST_TIMEOUT_MS: String(LATE_LISTING_TIMEOUT_MS,),
          },
        },);
        const running = box.run([
          'sh',
          '-c',
          String.raw`printf 'started\n'; sleep 1; printf 'done\n'`,
        ],);
        expect(await box.until(async () => (await box.tunnels()).length === 1,),).toBe(true,);
        await delay(CUT_AFTER_PRINT_MS,);
        await box.writeWorld({ instanceListHangsTimes: 1, },);
        await box.breakNewestTunnel();
        const result = await running;
        expect(result.exitCode === 0 ? '' : result.stderr,).toBe('',);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toBe('started\ndone\n',);
        expect((await box.tunnels()).length,).toBe(2,);
        expect(result.stderr,).not.toContain('is gone',);
      },
    },),
    it({
      name: 'gives up with the machine-gone status and says so when the machine is gone',
      fn: async () => {
        await using box = await streamCase();
        const running = box.run([
          'sh',
          '-c',
          String.raw`printf 'started\n'; sleep 10; printf 'late\n'`,
        ],);
        expect(await box.until(async () => (await box.tunnels()).length === 1,),).toBe(true,);
        await delay(400,);
        await box.writeWorld({ instances: [], },);
        await box.breakNewestTunnel();
        const result = await running;
        expect(result.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
        expect(result.stderr,).toContain('is gone',);
        expect(result.stderr,).toContain('mvm-dev',);
      },
    },),
    it({
      name: 'prints a 50 MB command output unchanged',
      fn: async () => {
        await using box = await streamCase();
        const size = 50 * 1_024 * 1_024;
        const result = await box.run([
          'sh',
          '-c',
          `head -c ${String(size,)} /dev/zero | tr '\\0' 'a'`,
        ],);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdoutBytes.length,).toBe(size,);
        expect(result.stdoutBytes.every(function allA(byte,) {
          return byte === 0x61;
        },),).toBe(true,);
      },
    },),
    it({
      name: 'waits through a silent command on one connection',
      fn: async () => {
        await using box = await streamCase();
        const result = await box.run([
          'sh',
          '-c',
          String.raw`sleep 2; printf "done\n"`,
        ],);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toBe('done\n',);
        expect((await box.tunnels()).length,).toBe(1,);
      },
    },),
    it({
      name: 'connects again when the connection breaks off after a silence longer than the bounded time',
      fn: async () => {
        await using box = await streamCase();
        /**
         Bounded time without a connection in this case; the command is silent for twice as long.
         */
        const giveUpMs = 1_000;
        /**
         Stands once the first connection was made.
         */
        const once = join(
          box.sandbox.home,
          'the-first-connection-was-made',
        );
        /**
         Process group number the first connection writes for the case to cut.
         */
        const firstConnectionPid = join(
          box.sandbox.home,
          'first-connection.pid',
        );
        /**
         Stands once the second connection was made.
         */
        const secondConnection = join(
          box.sandbox.home,
          'second-connection-was-made',
        );
        /**
         Lets the command print its last line after the cut.
         */
        const letGo = join(
          box.sandbox.home,
          'after-the-first-cut',
        );
        // The pretend guest answers a command in one piece at its end, so this case runs the guest's shell line
        // itself: its output arrives as it is written. Each connection leads its own process group, and the case
        // cuts the first group once an output event showed the stream stands.
        box.env.MVM_GCLOUD_SSH_COMMAND = JSON.stringify([
          '/bin/sh',
          '-c',
          [
            'for line; do :; done',
            `export TMPDIR='${box.sandbox.home}'`,
            `if [ ! -e '${once}' ]; then`,
            `  : > '${once}'`,
            `  exec setsid sh -c 'printf "%s\\n" "$$" > "$1"; exec sh -c "$2"' mvm-first-connection '${firstConnectionPid}' "$line"`,
            'fi',
            `: > '${secondConnection}'`,
            'exec setsid sh -c "$line"',
          ].join('\n',),
        ],);
        box.env[GCLOUD_STREAM_GIVE_UP_ENV] = String(giveUpMs,);
        /**
         Whether the command's first output reached the caller.
         */
        const started = { value: false, };
        const running = box.run([
          'sh',
          '-c',
          `printf 'started\\n'; until [ -e '${letGo}' ]; do sleep 0.1; done; printf 'done\\n'`,
        ], {
          onStdout(text,) {
            if (text.includes('started\n',))
              started.value = true;
          },
        },);
        expect(await box.until(async () => existsSync(firstConnectionPid,) && started.value,),).toBe(true,);
        // The connection stands and the command stays silent for longer than the bounded time.
        await delay(giveUpMs * 2,);
        /**
         Process group of the first connection.
         */
        const firstConnection = Number((await readFile(
          firstConnectionPid,
          'utf8',
        )).trim(),);
        process.kill(-firstConnection, 'SIGKILL',);
        expect(await box.until(async () => existsSync(secondConnection,),),).toBe(true,);
        await writeFile(
          letGo,
          '',
        );
        const result = await running;
        expect((result.exitCode === 0) ? '' : `status ${String(result.exitCode,)}: ${result.stderr}`,).toBe('',);
        expect(result.stdout,).toBe('started\ndone\n',);
        expect(result.stderr.split('broke off',).length - 1,).toBe(1,);
        expect(result.stderr,).toContain('stands again',);
      },
    },),
    it({
      name: 'keeps the command statuses 0, 1 and 255 apart from a dropped connection',
      fn: async () => {
        await using box = await streamCase();
        for (const status of [
          0,
          1,
          255,
        ]) {
          // oxlint-disable-next-line no-await-in-loop -- one status at a time
          const result = await box.run([
            'sh',
            '-c',
            `exit ${String(status,)}`,
          ],);
          expect(result.exitCode,).toBe(status,);
        }
        expect((await box.tunnels()).length,).toBe(3,);
      },
    },),
    it({
      name: 'gives up after the bounded time with SSH words and the no-record status when no attempt ever carries a record',
      fn: async () => {
        await using box = await streamCase({
          extraEnv: {
            MVM_GCLOUD_SSH_COMMAND: JSON.stringify([
              '/bin/sh',
              '-c',
              String.raw`printf "Permission denied (publickey).\n" >&2; exit 255`,
            ],),
            MVM_GCLOUD_STREAM_GIVE_UP_MS: '900',
          },
        },);
        const started = Date.now();
        const result = await box.run(['true',], { deadlineMs: 8_000, },);
        expect(result.exitCode,).toBe(RUN_COMMIT_NO_RECORD_EXIT_STATUS,);
        expect(result.stderr,).toContain('Permission denied (publickey).',);
        expect(result.stderr,).toContain('no connection to mvm-dev',);
        expect(result.stderr,).toContain('probably did not start',);
        expect(result.stderr.split('broke off').length - 1,).toBe(1,);
        expect(result.stderr,).not.toContain('stands again',);
        expect(Date.now() - started,).toBeGreaterThanOrEqual(890,);
      },
    },),
    it({
      name: 'keeps the connection-lost status and says the command may still run in the guest when records had arrived before',
      fn: async () => {
        await using box = await streamCase();
        const counter = join(
          box.sandbox.home,
          'ssh-once-used',
        );
        const wrapper = join(
          box.sandbox.home,
          'ssh-once.mjs',
        );
        await writeFile(
          wrapper,
          `import { existsSync, writeFileSync } from 'node:fs'\nif (!existsSync(${JSON.stringify(counter,)})) {\n  writeFileSync(${JSON.stringify(counter,)}, 'x')\n  process.stdout.write('MVM1 READY\\n')\n  process.exit(0)\n}\nprocess.stderr.write('Connection timed out\\n')\nprocess.exit(255)\n`,
          { mode: 0o755, },
        );
        box.env.MVM_GCLOUD_SSH_COMMAND = JSON.stringify([
          process.execPath,
          wrapper,
        ],);
        box.env.MVM_GCLOUD_STREAM_GIVE_UP_MS = '900';
        const result = await box.run(['true',], { deadlineMs: 8_000, },);
        expect(result.exitCode,).toBe(RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,);
        expect(result.stderr,).toContain('Connection timed out',);
        expect(result.stderr,).toContain('may still be running in the guest',);
        expect(result.stderr.split('broke off').length - 1,).toBe(1,);
        expect(result.stderr,).not.toContain('stands again',);
      },
    },),
    it({
      name: 'ends with the killed status when the shell around the command dies',
      fn: async () => {
        await using box = await streamCase();
        const result = await box.run([
          'sh',
          '-c',
          'kill -9 "$(cat "$TMPDIR"/mvm-run-*/pid)"',
        ], { deadlineMs: 8_000, },);
        expect(result.exitCode,).toBe(DETACHED_COMMAND_KILLED_EXIT_STATUS,);
      },
    }),
    it({
      name: 'never starts the command again when a process number stands and no lock is held',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const tmp = join(
          sandbox.state,
          'runner-tmp',
        );
        const runFolder = join(
          tmp,
          'mvm-run-restartpid',
        );
        const marker = join(
          sandbox.state,
          'started-marker',
        );
        await mkdir(
          runFolder,
          { recursive: true, },
        );
        await writeFile(
          join(
            runFolder,
            'pid',
          ),
          '999999\n',
        );
        const result = spawnSync(
          '/bin/sh',
          [
            '-c',
            detachedRunnerScript(),
            'mvm-detached',
            'restartpid',
            `touch '${marker}'`,
            '0',
            '0',
          ],
          {
            encoding: 'utf8',
            env: {
              PATH: '/usr/bin:/bin',
              TMPDIR: tmp,
            },
          },
        );
        expect(result.stdout,).toContain(`MVM1 END ${String(DETACHED_COMMAND_KILLED_EXIT_STATUS,)}`,);
        expect(existsSync(marker,),).toBe(false,);
      },
    }),
    it({
      name: 'never starts the command again when the run folder is gone after a restart but offsets are above zero',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const tmp = join(
          sandbox.state,
          'runner-tmp-gone',
        );
        const marker = join(
          sandbox.state,
          'started-marker-gone',
        );
        await mkdir(
          tmp,
          { recursive: true, },
        );
        const result = spawnSync(
          '/bin/sh',
          [
            '-c',
            detachedRunnerScript(),
            'mvm-detached',
            'gonefolder',
            `touch '${marker}'`,
            '5',
            '0',
          ],
          {
            encoding: 'utf8',
            env: {
              PATH: '/usr/bin:/bin',
              TMPDIR: tmp,
            },
          },
        );
        expect(result.stdout,).toContain(`MVM1 END ${String(DETACHED_COMMAND_KILLED_EXIT_STATUS,)}`,);
        expect(existsSync(marker,),).toBe(false,);
      },
    }),
  ],
},);
