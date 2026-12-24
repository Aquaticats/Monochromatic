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
  writeFile,
} from 'node:fs/promises';
import { tmpdir, } from 'node:os';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import spawn from 'nano-spawn';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  checkedSandboxEnvironment,
  CLI_PATH,
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  gcloudCalls,
  gcloudEnv,
  prepareGcloudWorld,
  type GcloudWorld,
} from './fixture.gcloud-world.ts';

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
  readonly world?: Partial<GcloudWorld>;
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
    MVM_GCLOUD_CONNECTION_IDLE_SECONDS: '30',
    // The stand-ins are Node processes, slow to start on a loaded computer;
    // only the cases about a silent connection wait this long for nothing.
    MVM_GCLOUD_CONNECTION_PROBE_MS: '40000',
    MVM_GCLOUD_SCP_COMMAND: JSON.stringify([
      process.execPath,
      standIn,
      'scp',
    ],),
    MVM_GCLOUD_SSH_COMMAND: JSON.stringify([
      process.execPath,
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
        .map(function parsed(line,): unknown {
          return JSON.parse(line,);
        },);
    }
    catch {
      return [];
    }
  }

  async function tunnels(): Promise<readonly number[]> {
    return await lines('tunnels.jsonl',) as readonly number[];
  }

  async function ran(command: string,): Promise<number> {
    return (await lines('guest-ran.jsonl',)).filter(function same(line,) {
      return line === command;
    },).length;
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
    catch {
      return [];
    }
  }

  return {
    env,
    folder,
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
    async world(change: Partial<GcloudWorld>,) {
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
        catch {
          // Already ended, as it should have.
        }
      }
      await rm(
        folder,
        {
          force: true,
          recursive: true,
        },
      );
      await sandbox[Symbol.asyncDispose]();
    },
  };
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
  catch {
    return false;
  }
}

/**
 Waits until a condition holds, or a bound passes.
 */
async function until(holds: () => Promise<boolean> | boolean,): Promise<boolean> {
  const deadline = Date.now() + 25_000;
  while (Date.now() < deadline) {
    if (await holds())
      return true;
    await delay(50,);
  }
  return false;
}

/**
 The command words the guest reads for one `sh -c` script.
 */
function line(script: string,): string {
  return `'sh' '-c' '${script}'`;
}

await describe({
  name: '',
  children: [
    it({
      name: 'a second call asks gcloud nothing and travels the first call\'s connection, with its exit status and output',
      timeout: 60_000,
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
      },
    },),
    it({
      name: 'standard input reaches the command over the kept connection',
      timeout: 60_000,
      fn: async () => {
        await using box = await connectionCase();
        await box.exec('true',);
        const run = await spawn(
          process.execPath,
          [
            CLI_PATH,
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
        );
        expect(run.stdout,).toBe('typed',);
      },
    },),
    it({
      name: 'push and pull travel the kept connection',
      timeout: 60_000,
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
      timeout: 60_000,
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
      timeout: 60_000,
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
        expect(await box.ran(line('echo again',),),).toBe(1,);
        expect((await box.tunnels()).length,).toBe(2,);
      },
    },),
    it({
      name: 'a command whose connection ends under it fails and is not run again, and the next call connects anew',
      timeout: 60_000,
      fn: async () => {
        await using box = await connectionCase();
        await box.exec('true',);
        const [old = 0,] = await box.tunnels();
        const running = box.exec('sleep 2; echo late',);
        expect(await until(async () => (await box.ran(line('sleep 2; echo late',),)) === 1,),).toBe(true,);
        process.kill(
          old,
          'SIGKILL',
        );
        expect((await running).exitCode,).toBe(255,);
        expect(await box.ran(line('sleep 2; echo late',),),).toBe(1,);
        expect((await box.exec('echo next',)).stdout,).toBe('next',);
      },
    },),
    it({
      name: 'a command whose socket went before it was sent makes its own connection and runs once',
      timeout: 60_000,
      fn: async () => {
        await using box = await connectionCase();
        await box.exec('true',);
        await box.world({ closeAfterTrue: true, },);
        const run = await box.exec('echo gone',);
        expect(run.stdout,).toBe('gone',);
        expect(await box.ran(line('echo gone',),),).toBe(1,);
      },
    },),
    it({
      name: 'an instance IAP does not know yet is waited for before anything of the caller runs',
      timeout: 60_000,
      fn: async () => {
        await using box = await connectionCase({ world: { tunnelRefusals: 2, }, },);
        const run = await box.exec('echo ready',);
        expect(run.stdout,).toBe('ready',);
        expect(await box.ran(line('echo ready',),),).toBe(1,);
      },
    },),
    it({
      name: 'an interrupt while the connection is being opened ends the ssh opening it',
      timeout: 60_000,
      fn: async () => {
        await using box = await connectionCase({ world: { tunnelDelayMs: 30_000, }, },);
        const call = spawn(
          process.execPath,
          [
            CLI_PATH,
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
        const ended = thrown(call,);
        expect(await until(async () => (await box.lines('ssh-processes.jsonl',)).length === 1,),).toBe(true,);
        const [opener = 0,] = await box.lines('ssh-processes.jsonl',) as readonly number[];
        const child = await call.nodeChildProcess;
        child.kill('SIGINT',);
        expect(await ended,).toContain('SIGINT',);
        expect(await until(() => !runs(opener,),),).toBe(true,);
      },
    },),
    it({
      name: 'a command printing what a refused session prints and leaving 255 runs once',
      timeout: 60_000,
      fn: async () => {
        await using box = await connectionCase();
        await box.exec('true',);
        const script = 'echo session request failed >&2; exit 255';
        expect((await box.exec(script,)).exitCode,).toBe(255,);
        expect(await box.ran(line(script,),),).toBe(1,);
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
        timeout: 60_000,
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
              'ls; echo new',
            ],
            { MVM_GCLOUD_CONNECTION_PROBE_MS: SILENT_PROBE_MS, },
          );
          expect(run.stdout,).toBe('new',);
        },
      },);
    },),
    it({
      name: 'destroying the machine ends its connection at once',
      timeout: 60_000,
      fn: async () => {
        await using box = await connectionCase();
        await box.exec('true',);
        const [pid = 0,] = await box.tunnels();
        expect((await box.sockets()).length,).toBe(1,);
        const destroyed = await box.mvm([
          'destroy',
          NAME,
        ],);
        expect(destroyed.exitCode,).toBe(0,);
        expect(await box.sockets(),).toEqual([],);
        expect(await until(() => !runs(pid,),),).toBe(true,);
      },
    },),
    it({
      name: 'a connection with no call on it ends by itself',
      timeout: 60_000,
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
      timeout: 60_000,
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
          await writeFile(
            join(
              config,
              'configurations',
              'config_default',
            ),
            `[core]\nproject = ${project}\n`,
          );
          expect((await call()).exitCode,).toBe(0,);
        }
        expect((await box.tunnels()).length,).toBe(2,);
      },
    },),
    it({
      name: 'a socket folder others may enter keeps no connection, and the call goes through gcloud',
      timeout: 60_000,
      fn: async () => {
        await using box = await connectionCase({ world: { sshStdout: 'through gcloud', } as Partial<GcloudWorld>, },);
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
        timeout: 60_000,
        fn: async () => {
          await using box = await connectionCase({ world: { sshStdout: 'through gcloud', } as Partial<GcloudWorld>, },);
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
      name: 'where ssh may not make its socket, the call goes through gcloud and says why',
      timeout: 60_000,
      fn: async () => {
        await using box = await connectionCase({
          world: {
            sshBindFails: true,
            sshStdout: 'through gcloud',
          } as Partial<GcloudWorld>,
        },);
        const run = await box.exec('echo x',);
        expect(run.exitCode,).toBe(0,);
        expect(run.stdout,).toBe('through gcloud',);
        expect(run.stderr,).toContain('cannot bind to path',);
      },
    },),
  ],
},);
