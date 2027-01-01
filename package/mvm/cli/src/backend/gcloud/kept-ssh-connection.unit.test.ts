/**
 The kept SSH connection, through the built `mvm`, against the stand-in `gcloud`
 and the stand-in `ssh` and `scp`. The stand-ins model OpenSSH; nothing here is
 a claim about what the real programs do.
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
// oxlint-disable-next-line no-restricted-syntax/no-system-tmpdir -- a socket path must be short, and a scratch folder's is not
import { tmpdir, } from 'node:os';
import {
  dirname,
  join,
} from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';
import { randomUUID, } from 'node:crypto';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import spawn from 'nano-spawn';


import {
  QUOTED_END_CHARACTERS,
  RUN_COMMIT_REPOSITORY_DIR,
} from '../../../dist/final/node/index.mjs';
import {
  checkedSandboxEnvironment,
  CLI_PATH,
  createSandbox,
  MVM_UNDER_TEST,
  runCli,
  writeExecutable,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  gcloudCalls,
  gcloudEnv,
  prepareGcloudWorld,
  type GcloudWorld,
} from './fixture.gcloud-world.ts';
import {
  it,
  LAST_RESORT_MS,
} from '../../fixture.test-limits.ts';
import { releaseStandIns, } from '../../fixture.stand-in-hold.ts';
import { finishedInTime, } from '../../fixture.wait-with-an-end.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

const BACKEND = [
  '--backend',
  'gcloud',
];

const ZONE = 'northamerica-northeast1-a';

const NAME = 'dev';

/**
 Probe bound of the cases about a connection that says nothing.
 */
const SILENT_PROBE_MS = '8000';

const MACHINE = {
  id: '111',
  name: 'mvm-dev',
  zone: ZONE,
};

/**
 One case: a world, a runtime folder short enough for a socket, and `mvm`.
 */
async function connectionCase({
  world = {},
  runtime,
}: {
  readonly world?: GcloudWorld;
  readonly runtime?: string;
} = {},) {
  const sandbox: Sandbox = await createSandbox({ domains: [], },);
  const state = await prepareGcloudWorld({
    sandbox,
    world: {
      instances: [MACHINE,],
      ...world,
    },
  },);
  const folder = runtime ?? await mkdtemp(join(
    process.env
      .XDG_RUNTIME_DIR ?? tmpdir(),
    'mk-',
  ),);
  const standIn = join(
    import.meta.dirname,
    'fixture.openssh-stand-in.ts',
  );
  const env = {
    ...gcloudEnv({ state, }),
    // Longer than a loaded computer keeps one step of a case from the next.
    MVM_GCLOUD_CONNECTION_IDLE_SECONDS: '60',
    // The stand-ins are Node processes, slow to start on a loaded computer;
    // only the cases about a silent connection wait this long for nothing.
    MVM_GCLOUD_CONNECTION_PROBE_MS: '40000',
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
  };

  async function mvm(
    args: readonly string[],
    extra: Readonly<Record<string, string>> = {},
  ) {
    return await runCli({
      args,
      backendWords: BACKEND,
      env: {
        ...env,
        ...extra,
      },
      sandbox,
    },);
  }

  async function lines(file: string,): Promise<readonly unknown[]> {
    try {
      return (await readFile(
        join(
          state,
          file,
        ),
        'utf8',
      )).trim()
        .split('\n',)
        .map(function parsed(text,): unknown {
          return JSON.parse(text,);
        },);
    }
    catch (error: unknown) {
      process.stderr
        .write(`nothing in ${file} yet: ${String(error,)}\n`,);
      return [];
    }
  }

  async function tunnels(): Promise<readonly number[]> {
    return await lines('tunnels.jsonl',) as readonly number[];
  }

  async function ran(command: string,): Promise<number> {
    /**
     Every command the guest ran.
     */
    const all = await lines('guest-ran.jsonl',);
    return all.filter(function same(entry,) {
      return entry === command;
    },)
      .length;
  }

  async function sockets(): Promise<readonly string[]> {
    try {
      return (await readdir(join(
        folder,
        'mvm-gcloud-ssh',
      ),)).filter(function isSocket(entry,) {
        return !entry.startsWith('log-',);
      },);
    }
    catch (error: unknown) {
      process.stderr
        .write(`no socket folder: ${String(error,)}\n`,);
      return [];
    }
  }

  async function folderEntries(): Promise<readonly string[]> {
    return await readdir(join(
      folder,
      'mvm-gcloud-ssh',
    ),);
  }

  return {
    env,
    folder,
    folderEntries,
    mvm,
    ran,
    lines,
    sandbox,
    sockets,
    state,
    tunnels,
    async exec(command: string,) {
      return await mvm([
        'exec',
        NAME,
        '--',
        'sh',
        '-c',
        command,
      ],);
    },
    async world(change: GcloudWorld,) {
      await writeFile(
        join(
          state,
          'world.json',
        ),
        JSON.stringify({
          instances: [MACHINE,],
          ...world,
          ...change,
        },),
      );
    },
    async gcloudCallCount(): Promise<number> {
      return (await gcloudCalls({ state, },)).length;
    },
    async [Symbol.asyncDispose](): Promise<void> {
      for (const pid of await tunnels()) {
        try {
          process.kill(
            pid,
            'SIGKILL',
          );
        }
        catch (error: unknown) {
          process.stderr
            .write(`tunnel ${String(pid,)} had ended, as it should have: ${String(error,)}\n`,);
        }
      }
      // A call left behind by an interrupt may still write into the folder.
      await rm(
        folder,
        {
          force: true,
          maxRetries: 10,
          recursive: true,
          retryDelay: 500,
        },
      );
      await sandbox[Symbol.asyncDispose]();
    },
  };
}

/**
 Writes this computer's record of a machine `run-commit` made for a root command.

 @param sandbox - sandbox whose home holds the provider records
 */
async function writeRunCommitRecord(sandbox: Sandbox,): Promise<void> {
  /**
   Folder this account's provider records live in.
   */
  const folder = join(
    sandbox.home,
    '.local',
    'share',
    'mvm',
    'provider-records',
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  await writeFile(
    join(
      folder,
      `${NAME}.json`,
    ),
    JSON.stringify({
      attempt: 'attempt-1',
      commandUser: 'root',
      createdAt: '2027-01-01T12:00:00+00:00',
      name: NAME,
      pid: 1,
      processStart: '1',
      provider: 'gcloud',
      state: 'ready',
      version: 1,
    },),
  );
}

/**
 What a command threw, as text.
 */
async function thrown(call: Promise<unknown>,): Promise<string> {
  try {
    await call;
  }
  catch (error: unknown) {
    return String(error,);
  }
  return '';
}

/**
 Whether a process still runs.
 */
function runs(pid: number,): boolean {
  try {
    process.kill(
      pid,
      0,
    );
    return true;
  }
  catch (error: unknown) {
    process.stderr
      .write(`process ${String(pid,)} is gone: ${String(error,)}\n`,);
    return false;
  }
}

/**
 Waits until a condition holds, or a bound passes.
 */
async function until(holds: () => Promise<boolean> | boolean,): Promise<boolean> {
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
 The account's runtime folder, where its user manager listens, whatever this
 process was handed.
 */
const accountRuntime = `/run/user/${String(process.getuid?.() ?? 0,)}`;

/**
 Where the account's user manager is asked.
 */
const USER_BUS = `unix:path=${accountRuntime}/bus`;

/**
 Why a case that needs a user service is left out here, or `false` where a user
 manager answers.
 */
// oxlint-disable-next-line no-restricted-syntax/no-optional-escape -- mirrors the harness's `skip` option, a reason or `false`
async function noUserManager(): Promise<string | false> {
  try {
    await finishedInTime({
      running: spawn(
        'systemd-run',
        [
          '--user',
          '--scope',
          '--collect',
          '--quiet',
          '--',
          'true',
        ],
        // The package's test task passes no `XDG_RUNTIME_DIR` on, and
        // `systemd-run --scope` needs the account's.
        { env: { XDG_RUNTIME_DIR: accountRuntime, }, },
      ),
    },);
    return false;
  }
  catch (error: unknown) {
    return `no user manager answers systemd-run here: ${String(error,)}`;
  }
}

/**
 The command words the guest reads for one `sh -c` script.
 */
function line(script: string,): string {
  return `'sh' '-c' '${script}'`;
}

const userManagerMissing = await noUserManager();

await describe({
  name: '',
  children: [
    it({
      name: 'a connection opened from a user service outlives the service, under a command of another program',
      skip: userManagerMissing,
      fn: async () => {
        await using box = await connectionCase();
        // `systemd-run --scope` reaches the user manager through the socket in
        // `$XDG_RUNTIME_DIR/systemd`, so the case's runtime folder is given the
        // account's.
        await symlink(
          `${accountRuntime}/systemd`,
          join(
            box.folder,
            'systemd',
          ),
        );
        const release = join(
          box.folder,
          'release',
        );
        const environment = {
          ...checkedSandboxEnvironment({
            env: box.env,
            home: box.sandbox
              .home,
          },),
          DBUS_SESSION_BUS_ADDRESS: USER_BUS,
          MVM_GCLOUD_CONNECTION_IDLE_SECONDS: '45',
          PATH: '/usr/bin:/bin',
        };
        // The service opens the connection with one call, then stays until the
        // other program's command travels it.
        const service = spawn(
          'systemd-run',
          [
            '--user',
            '--wait',
            '--collect',
            '--quiet',
            '--pipe',
            '--expand-environment=no',
            `--unit=mvm-test-opener-${randomUUID()}`,
            '--property=RuntimeMaxSec=170',
            ...Object.entries(environment,)
              .map(function set([key, value,],) {
                return `--setenv=${key}=${value}`;
              },),
            '/bin/sh',
            '-c',
            'release="$1"; shift; "$@" --backend gcloud exec dev -- true; until [ -e "$release" ]; do sleep 0.1; done',
            'sh',
            release,
            MVM_UNDER_TEST.program,
            ...MVM_UNDER_TEST.words,
          ],
          // Asked from here as the probe asks; what the service itself sees is
          // set above.
          { env: { XDG_RUNTIME_DIR: accountRuntime, }, },
        );
        // Taken at once, so a failure above it cannot leave it unhandled.
        const ended = thrown(service,);
        // The opener's `true`, then the call's own.
        expect(await until(async () => (await box.ran('true',)) === 2,),).toBe(true,);
        const script = 'sleep 15; echo late; exit 5';
        const other = box.exec(script,);
        const sent = line(script,);
        expect(await until(async () => (await box.ran(sent,)) === 1,),).toBe(true,);
        await writeFile(
          release,
          '',
        );
        expect(await ended,).toBe('',);
        const run = await other;
        expect(run.stdout,).toBe('late',);
        expect(run.exitCode,).toBe(5,);
        expect((await box.tunnels()).length,).toBe(1,);
        const [pid = 0,] = await box.tunnels();
        expect(await until(() => !runs(pid,),),).toBe(true,);
        expect(await box.sockets(),).toEqual([],);
      },
    },),
    it({
      name: 'a systemd-run that refuses does not keep the connection from being opened',
      fn: async () => {
        await using box = await connectionCase();
        await writeExecutable({
          body: 'process.exitCode = 1;',
          name: 'systemd-run',
          sandbox: box.sandbox,
        },);
        const run = await box.mvm([
          'exec',
          NAME,
          '--',
          'echo',
          'kept',
        ],);
        expect(run.stdout,).toBe('kept',);
        expect((await box.tunnels()).length,).toBe(1,);
        expect((await box.sockets()).length,).toBe(1,);
      },
    },),
    it({
      name: 'a second call asks gcloud nothing and travels the first call\'s connection, with its exit status and output',
      fn: async () => {
        await using box = await connectionCase();
        const first = await box.exec('echo one',);
        expect(first.stdout,).toBe('one',);
        const asked = await box.gcloudCallCount();
        const second = await box.exec('echo two; echo bad >&2; exit 7',);
        expect(second.stdout,).toBe('two',);
        expect(second.stderr,).toContain('bad',);
        expect(second.exitCode,).toBe(7,);
        expect(await box.gcloudCallCount(),).toBe(asked,);
        expect((await box.tunnels()).length,).toBe(1,);
        const [sshWords,] = await box.lines('ssh-calls.jsonl',) as readonly (readonly string[])[];
        expect(sshWords,).toContain('StrictHostKeyChecking=accept-new',);
        expect(sshWords,).toContain('ubuntu@compute.111',);
        // The client that sends a command cannot connect by itself, and says at
        // the debug level that it never reached the server.
        const kept = (await box.lines('ssh-calls.jsonl',)).at(-1,);
        expect(kept,).toContain('ProxyCommand=false',);
        expect(kept,).toContain('LogLevel=DEBUG1',);
      },
    },),
    it({
      name: 'a typed command in a recorded machine sends the wrapped line and asks gcloud nothing more',
      fn: async () => {
        await using box = await connectionCase();
        await box.exec('true',);
        /**
         Google calls made before the recorded command.
         */
        const asked = await box.gcloudCallCount();
        await writeRunCommitRecord(box.sandbox,);
        await box.exec('id --user --name; pwd',);
        /**
         Every command the stand-in guest ran, as text.
         */
        const ran = await box.lines('guest-ran.jsonl',) as readonly string[];
        /**
         The last command the stand-in guest ran.
         */
        const last = ran.at(-1,) ?? '';
        expect(last,).toContain(RUN_COMMIT_REPOSITORY_DIR,);
        expect(last,).toContain(`mvm cannot run the command as root in ${RUN_COMMIT_REPOSITORY_DIR}: the checkout is missing`,);
        expect(last,).toContain('id --user --name; pwd',);
        expect(await box.gcloudCallCount(),).toBe(asked,);
        expect((await box.tunnels()).length,).toBe(1,);
      },
    },),
    it({
      name: 'standard input reaches the command over the kept connection',
      fn: async () => {
        await using box = await connectionCase();
        await box.exec('true',);
        const run = await finishedInTime({
          running: spawn(
            MVM_UNDER_TEST.program,
            [
              ...MVM_UNDER_TEST.words,
              ...BACKEND,
              'exec',
              '--stdin',
              NAME,
              '--',
              'cat',
            ],
            {
              env: checkedSandboxEnvironment({
                env: box.env,
                home: box.sandbox
                  .home,
              },),
              input: 'typed',
            },
          ),
        },);
        expect(run.stdout,).toBe('typed',);
      },
    },),
    it({
      name: 'push and pull travel the kept connection',
      fn: async () => {
        await using box = await connectionCase();
        await box.exec('true',);
        const asked = await box.gcloudCallCount();
        const source = join(
          box.folder,
          'six',
        );
        const back = join(
          box.folder,
          'back',
        );
        await writeFile(
          source,
          'sixsix',
        );
        const pushed = await box.mvm([
          'push',
          NAME,
          source,
          '/six',
        ],);
        expect(pushed.exitCode,).toBe(0,);
        const pulled = await box.mvm([
          'pull',
          NAME,
          '/six',
          back,
        ],);
        expect(pulled.exitCode,).toBe(0,);
        expect(await readFile(
          back,
          'utf8',
        ),).toBe('sixsix',);
        expect(await box.gcloudCallCount(),).toBe(asked,);
      },
    },),
    it({
      name: 'calls beside each other work, also past the sessions the server opens on one connection',
      fn: async () => {
        await using box = await connectionCase({ world: { maxSessions: 1, }, },);
        const beside = async () => await Promise.all([
          'a',
          'b',
          'c',
        ].map(async function one(letter,) {
          const run = await box.exec(`sleep 1; echo ${letter}`,);
          return run.stdout;
        },),);
        expect(await beside(),).toEqual([
          'a',
          'b',
          'c',
        ],);
        expect(await beside(),).toEqual([
          'a',
          'b',
          'c',
        ],);
      },
    },),
    it({
      name: 'a connection that died without a word is made anew and the command runs once',
      fn: async () => {
        await using box = await connectionCase();
        await box.exec('true',);
        const [old = 0,] = await box.tunnels();
        await writeFile(
          join(
            box.state,
            `silent-${String(old,)}`,
          ),
          '',
        );
        const run = await box.mvm(
          [
            'exec',
            NAME,
            '--',
            'sh',
            '-c',
            'echo again',
          ],
          { MVM_GCLOUD_CONNECTION_PROBE_MS: SILENT_PROBE_MS, },
        );
        expect(run.stdout,).toBe('again',);
        const sentOnce = line('echo again',);
        expect(await box.ran(sentOnce,),).toBe(1,);
        expect((await box.tunnels()).length,).toBe(2,);
      },
    },),
    it({
      name: 'a command whose connection ends under it fails and is not run again, and the next call connects anew',
      fn: async () => {
        await using box = await connectionCase();
        await box.exec('true',);
        const [old = 0,] = await box.tunnels();
        const running = box.exec('sleep 20; echo late',);
        expect(await until(async () => (await box.ran(line('sleep 20; echo late',),)) === 1,),).toBe(true,);
        process.kill(
          old,
          'SIGKILL',
        );
        expect((await running).exitCode,).toBe(255,);
        const sentOnce = line('sleep 20; echo late',);
        expect(await box.ran(sentOnce,),).toBe(1,);
        expect((await box.exec('echo next',)).stdout,).toBe('next',);
      },
    },),
    it({
      name: 'a command whose socket went before it was sent makes its own connection and runs once',
      fn: async () => {
        await using box = await connectionCase();
        await box.exec('true',);
        await box.world({ closeAfterTrue: true, },);
        const run = await box.exec('echo gone',);
        expect(run.stdout,).toBe('gone',);
        const sentOnce = line('echo gone',);
        expect(await box.ran(sentOnce,),).toBe(1,);
      },
    },),
    it({
      name: 'an instance IAP does not know yet is waited for before anything of the caller runs',
      fn: async () => {
        await using box = await connectionCase({ world: { tunnelRefusals: 2, }, },);
        const run = await box.exec('echo ready',);
        expect(run.stdout,).toBe('ready',);
        const sentOnce = line('echo ready',);
        expect(await box.ran(sentOnce,),).toBe(1,);
      },
    },),
    it({
      name: 'an IAP refusal in the middle of more output than a message quotes is waited out the same',
      fn: async () => {
        await using box = await connectionCase({ world: {
          tunnelRefusalNoiseCharacters: QUOTED_END_CHARACTERS + QUOTED_END_CHARACTERS,
          tunnelRefusals: 2,
        }, },);
        const run = await box.exec('echo ready',);
        expect(run.stdout,).toBe('ready',);
      },
    },),
    it({
      name: 'an interrupt while the connection is being opened ends the ssh opening it',
      fn: async () => {
        await using box = await connectionCase({ world: { tunnelDelayMs: LAST_RESORT_MS, }, },);
        const call = spawn(
          MVM_UNDER_TEST.program,
          [
            ...MVM_UNDER_TEST.words,
            ...BACKEND,
            'exec',
            NAME,
            '--',
            'true',
          ],
          {
            env: checkedSandboxEnvironment({
              env: box.env,
              home: box.sandbox
                .home,
            },),
          },
        );
        const ended = thrown(finishedInTime({ running: call, },),);
        expect(await until(async () => (await box.lines('ssh-processes.jsonl',)).length === 1,),).toBe(true,);
        const [opener = 0,] = await box.lines('ssh-processes.jsonl',) as readonly number[];
        const child = await call.nodeChildProcess;
        child.kill('SIGINT',);
        expect(await ended,).toContain('SIGINT',);
        expect(await until(() => !runs(opener,),),).toBe(true,);
      },
    },),
    it({
      name: 'an interrupted call leaves no file beside the connection',
      fn: async () => {
        await using box = await connectionCase();
        await box.exec('true',);
        const call = spawn(
          MVM_UNDER_TEST.program,
          [
            ...MVM_UNDER_TEST.words,
            ...BACKEND,
            'exec',
            NAME,
            '--',
            'sleep',
            '5',
          ],
          {
            env: checkedSandboxEnvironment({
              env: box.env,
              home: box.sandbox
                .home,
            },),
          },
        );
        const ended = thrown(finishedInTime({ running: call, },),);
        expect(await until(async () => (await box.lines('guest-ran.jsonl',)).includes("'sleep' '5'",),),).toBe(true,);
        const child = await call.nodeChildProcess;
        child.kill('SIGINT',);
        expect(await ended,).toContain('SIGINT',);
        expect((await box.folderEntries()).length,).toBe(1,);
      },
    },),
    it({
      name: 'a command printing what a refused session prints and leaving 255 runs once',
      fn: async () => {
        await using box = await connectionCase();
        await box.exec('true',);
        const script = 'echo session request failed >&2; exit 255';
        expect((await box.exec(script,)).exitCode,).toBe(255,);
        const sentOnce = line(script,);
        expect(await box.ran(sentOnce,),).toBe(1,);
      },
    },),
    ...[
      {
        name: 'at once',
        silent: false,
      },
      {
        name: 'while its connection says nothing',
        silent: true,
      },
    ].map(function remade({
      name,
      silent,
    },) {
      return it({
        name: `a machine made again under the same name is reached as the new one, ${name}`,
        fn: async () => {
          await using box = await connectionCase();
          await box.exec('touch old',);
          const [old = 0,] = await box.tunnels();
          if (silent) {
            await writeFile(
              join(
                box.state,
                `silent-${String(old,)}`,
              ),
              '',
            );
          }
          await box.world({
            instances: [{
              ...MACHINE,
              id: '222',
            },],
          },);
          if (!silent)
            expect(await until(() => !runs(old,),),).toBe(true,);
          const run = await box.mvm(
            [
              'exec',
              NAME,
              '--',
              'sh',
              '-c',
              'test ! -e old && echo new',
            ],
            { MVM_GCLOUD_CONNECTION_PROBE_MS: SILENT_PROBE_MS, },
          );
          expect(run.stdout,).toBe('new',);
        },
      },);
    },),
    ...[
      {
        name: 'destroying the machine',
        words: [
          'destroy',
          NAME,
        ],
        gone: false,
        exitCode: 0,
      },
      {
        name: 'destroying every machine',
        words: [
          'destroy',
          '--all',
          '--no-enforce-one-round',
        ],
        gone: false,
        exitCode: 0,
      },
      {
        name: 'destroying a machine already gone from the listing',
        words: [
          'destroy',
          NAME,
        ],
        gone: true,
        exitCode: 1,
      },
    ].map(function destroyed({
      name,
      words,
      gone,
      exitCode,
    },) {
      return it({
        name: `${name} ends its connection at once`,
        fn: async () => {
          // A tunnel that stays when its machine goes, so only the destroy can
          // end the connection.
          await using box = await connectionCase({ world: { tunnelOutlivesMachine: true, }, },);
          await box.exec('true',);
          const [pid = 0,] = await box.tunnels();
          expect((await box.sockets()).length,).toBe(1,);
          if (gone)
            await box.world({ instances: [], },);
          const run = await box.mvm(words,);
          expect(run.exitCode,).toBe(exitCode,);
          expect(await box.sockets(),).toEqual([],);
          expect(await until(() => !runs(pid,),),).toBe(true,);
        },
      },);
    },),
    it({
      name: 'a destroy whose ssh cannot be run to end the connection still ends the machine',
      fn: async () => {
        await using box = await connectionCase();
        await box.exec('true',);
        const run = await box.mvm(
          [
            'destroy',
            NAME,
          ],
          { MVM_GCLOUD_SSH_COMMAND: JSON.stringify(['/nonexistent-ssh',],), },
        );
        expect(run.exitCode,).toBe(0,);
      },
    },),
    it({
      name: 'an interrupt of this process group does not keep a connection from being ended',
      fn: async () => {
        await using box = await connectionCase({
          world: {
            controlHeld: true,
            tunnelOutlivesMachine: true,
          },
        },);
        // Idle far past the case's own waits, so only being told ends it.
        await box.mvm(
          [
            'exec',
            NAME,
            '--',
            'true',
          ],
          { MVM_GCLOUD_CONNECTION_IDLE_SECONDS: '600', },
        );
        const [pid = 0,] = await box.tunnels();
        // A removal that goes on after an interrupt, as a run's does.
        const script = join(
          box.folder,
          'close.mjs',
        );
        const built = join(
          dirname(CLI_PATH,),
          'index.mjs',
        );
        await writeFile(
          script,
          [
            `import { closeGcloudConnections, } from ${JSON.stringify(built,)};`,
            "process.on('SIGINT', () => {});",
            `await closeGcloudConnections({ name: ${JSON.stringify(NAME,)}, });`,
          ].join('\n',),
        );
        const closing = spawn(
          process.execPath,
          [script,],
          {
            detached: true,
            env: checkedSandboxEnvironment({
              env: box.env,
              home: box.sandbox
                .home,
            },),
          },
        );
        const ended = thrown(finishedInTime({ running: closing, },),);
        expect(await until(async () => (await box.lines('ssh-calls.jsonl',)).some(function ends(words,) {
          return Array.isArray(words,) && words.includes('-O',);
        },),),).toBe(true,);
        const child = await closing.nodeChildProcess;
        process.kill(
          -(child.pid ?? 0),
          'SIGINT',
        );
        // Only now may `ssh -O` answer: the interrupt has been sent while it ran.
        await releaseStandIns(box.state,);
        expect(await ended,).toBe('',);
        expect(await until(() => !runs(pid,),),).toBe(true,);
      },
    },),
    it({
      name: 'a connection with no call on it ends by itself',
      fn: async () => {
        await using box = await connectionCase();
        await box.mvm(
          [
            'exec',
            NAME,
            '--',
            'true',
          ],
          { MVM_GCLOUD_CONNECTION_IDLE_SECONDS: '1', },
        );
        const [pid = 0,] = await box.tunnels();
        expect(await until(() => !runs(pid,),),).toBe(true,);
        expect(await box.sockets(),).toEqual([],);
      },
    },),
    it({
      name: 'another configured gcloud project does not travel the older connection',
      fn: async () => {
        await using box = await connectionCase();
        const config = join(
          box.folder,
          'gcloud-config',
        );
        await mkdir(
          join(
            config,
            'configurations',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            config,
            'active_config',
          ),
          'default',
        );
        const call = async () => await box.mvm(
          [
            'exec',
            NAME,
            '--',
            'true',
          ],
          { CLOUDSDK_CONFIG: config, },
        );
        for (const project of [
          'one',
          'two',
        ]) {
          // oxlint-disable-next-line no-await-in-loop -- the second call must follow the first
          await writeFile(
            join(
              config,
              'configurations',
              'config_default',
            ),
            `[core]\nproject = ${project}\n`,
          );
          // oxlint-disable-next-line no-await-in-loop -- the second call must follow the first
          expect((await call()).exitCode,).toBe(0,);
        }
        expect((await box.tunnels()).length,).toBe(2,);
      },
    },),
    it({
      name: 'a socket folder others may enter keeps no connection, and the call goes through gcloud',
      fn: async () => {
        await using box = await connectionCase({ world: { sshStdout: 'through gcloud', }, },);
        const folder = join(
          box.folder,
          'mvm-gcloud-ssh',
        );
        await mkdir(folder,);
        await chmod(
          folder,
          0o755,
        );
        expect((await box.exec('echo x',)).stdout,).toBe('through gcloud',);
        expect(await box.tunnels(),).toEqual([],);
      },
    },),
    ...[
      {
        name: 'too long for a socket',
        sub: 'x'.repeat(100,),
      },
      {
        name: 'holding a space',
        sub: 'a b',
      },
    ].map(function unusable({
      name,
      sub,
    },) {
      return it({
        name: `a runtime folder ${name} keeps no connection, and the call goes through gcloud`,
        fn: async () => {
          await using box = await connectionCase({ world: { sshStdout: 'through gcloud', }, },);
          const runtime = join(
            box.folder,
            sub,
          );
          await mkdir(runtime,);
          const run = await box.mvm(
            [
              'exec',
              NAME,
              '--',
              'echo',
              'x',
            ],
            { XDG_RUNTIME_DIR: runtime, },
          );
          expect(run.stdout,).toBe('through gcloud',);
          expect(await box.tunnels(),).toEqual([],);
        },
      },);
    },),
    it({
      name: 'the external-ip route is connected to by its address, with the same host-key policy',
      fn: async () => {
        await using box = await connectionCase({ world: { sshStdout: 'through gcloud', }, },);
        await box.mvm(
          [
            'exec',
            NAME,
            '--',
            'true',
          ],
          { MVM_GCLOUD_NETWORK: 'external-ip', },
        );
        const [opening,] = await box.lines('ssh-calls.jsonl',) as readonly (readonly string[])[];
        expect(opening,).toContain('HostName=203.0.113.7',);
        expect(opening,).toContain('StrictHostKeyChecking=accept-new',);
      },
    },),
    it({
      name: 'where ssh may not make its socket, the call goes through gcloud and says why',
      fn: async () => {
        await using box = await connectionCase({
          world: {
            sshBindFails: true,
            sshStdout: 'through gcloud',
          },
        },);
        const run = await box.exec('echo x',);
        expect(run.exitCode,).toBe(0,);
        expect(run.stdout,).toBe('through gcloud',);
        expect(run.stderr,).toContain('cannot bind to path',);
      },
    },),
  ],
},);
