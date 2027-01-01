import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  findRootCached,
  PNPM_WORKSPACE,
} from '@monochromatic-dev/fs-path-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import spawn, { type SubprocessError, } from 'nano-spawn';
import {
  cp,
  mkdtemp,
  mkdtempDisposable,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  BACKEND_ENV_VAR,
  BACKENDS,
} from '../dist/final/node/index.mjs';
import { it, } from './fixture.test-limits.ts';
import { finishedInTime, } from './fixture.wait-with-an-end.ts';

/**
 The flag a command names its backend on, written as a person types it.

 Spelled here rather than read from the package: the words of a refusal are what this file is
 about, and a package that stopped exporting the flag would otherwise stop the file loading
 instead of failing a claim.
 */
const BACKEND_FLAG = '--backend';

/** Workspace root for spawn cwd, so the built bin path is invariant to the task's launch directory. */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

//region Registry entry without the checkout's source

/** Isolate the package so a workspace launcher cannot reach src/cli.ts. */
await using installed = await mkdtempDisposable(join(scratchRoot(), 'mvm-registry-',),);

/** Runtime dependencies are shared with the checkout. Only built files go into the fixture. */
const PACKAGE_ROOT = join(REPO_ROOT, 'package/mvm/cli',);

/** Preserve relative imports across the CLI's built chunks. */
const BUILT_FOLDER = 'dist/final/node';

await Promise.all([
  cp(join(PACKAGE_ROOT, BUILT_FOLDER,), join(installed.path, BUILT_FOLDER,), { recursive: true, },),
  symlink(join(PACKAGE_ROOT, 'node_modules',), join(installed.path, 'node_modules',), 'dir',),
],);

/** The target of publishConfig.bin in the installed package. */
const BIN_PATH = join(installed.path, BUILT_FOLDER, 'cli.published.mjs',);

//endregion Registry entry without the checkout's source

//region A world with no host tool in it

/**
 A `PATH` holding no executable and a home nothing can be written under.
 
 The `PATH` is a real empty directory, so a command that reached a backend says it found no tool
 there, which is the positive control these cases rest on. The home is a path under `/dev/null`,
 which is a file: a command that regressed and reached a backend fails with `ENOTDIR` at its first
 write instead of recording a guest or downloading an image into this machine's cache.
 */
const NO_BACKEND_ENV: Readonly<Record<string, string>> = {
  HOME: '/dev/null/mvm-no-backend-home',
  PATH: await mkdtemp(join(
    scratchRoot(),
    'mvm-no-backend-empty-path-',
  ),),
};

//endregion A world with no host tool in it

//region The commands that take a backend

/**
 One command line per command that takes a backend, as the parsers declare them
 (`src/index-parsers-cmds.ts`, `src/index-parsers-transfer.ts`), aliases included.
 
 Each names nothing about a backend: these are the words a person types when they have not
 decided where the machine lives.
 */
const COMMANDS_TAKING_A_BACKEND: readonly {
  readonly args: readonly string[];
  readonly command: string;
}[] = [
  { args: ['create', 'dev-01',], command: 'create', },
  { args: ['shell', 'dev-01',], command: 'shell', },
  { args: ['list',], command: 'list', },
  { args: ['ls',], command: 'ls', },
  { args: ['update',], command: 'update', },
  { args: ['destroy', 'dev-01',], command: 'destroy', },
  { args: ['destroy', '--all',], command: 'destroy --all', },
  { args: ['rm', 'dev-01',], command: 'rm', },
  { args: ['exec', 'dev-01', '--', 'echo', 'hi',], command: 'exec', },
  { args: ['run', '--', 'echo', 'hi',], command: 'run', },
  { args: ['sizes',], command: 'sizes', },
  { args: ['push', 'dev-01', 'a.txt', 'b.txt',], command: 'push', },
  { args: ['pull', 'dev-01', 'a.txt', 'b.txt',], command: 'pull', },
];

//endregion The commands that take a backend

/**
 Runs the built mvm bin as a subprocess and returns stdout, stderr, and exit code.
 
 @param args - CLI arguments to pass after `mvm`
 @param env - Variables for the child, or `undefined` to inherit this process's
 @returns Stdout text, stderr text, and numeric exit code
 
 @example
 ```ts
 const result = await runMvm({ args: ['--help'] });
 // result.exitCode === 0
 ```
 */
async function runMvm({ args, env, }: {
  args: readonly string[];
  env?: Readonly<Record<string, string>>;
},): Promise<{
  stdout: string;
  stderr: string;
  exitCode: number;
}> {
  try {
    const result = await finishedInTime({
      running: spawn(process.execPath, [BIN_PATH, ...args,], {
        cwd: REPO_ROOT,
        ...(env !== undefined ? { env, } : {}),
      },),
    },);
    return {
      exitCode: 0,
      stderr: result.stderr,
      stdout: result.stdout,
    };
  }
  catch (error: unknown) {
    const spawnError = error as SubprocessError;
    return {
      exitCode: spawnError.exitCode ?? 1,
      stderr: spawnError.stderr,
      stdout: spawnError.stdout,
    };
  }
}

await describe({
  name: 'mvm bin (built artifact smoke test)',
  children: [
    //region Help without contacting a backend

    it({
      name: 'prints help and exits 0 with --help',
      fn: async () => {
        const result = await runMvm({ args: ['--help',], },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('mvm',);
        expect(result.stdout,).toContain('Usage:',);
        expect(result.stdout,).toContain('create',);
        expect(result.stdout,).toContain('list',);
        expect(result.stdout,).toContain('scan-a-branch',);
      },
    },),

    it({
      name: 'explains offline branch scans from the installed command without checkout source',
      fn: async () => {
        const result = await runMvm({ args: ['scan-a-branch', '--help',], env: NO_BACKEND_ENV, },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('Usage: mvm scan-a-branch',);
        expect(result.stdout,).toContain('--live-listing',);
      },
    },),

    it({
      name: 'documents the --backend flag in help (it is stripped before optique)',
      fn: async () => {
        const result = await runMvm({ args: ['--help',], },);
        expect(result.stdout,).toContain(BACKEND_FLAG,);
      },
    },),

    it({
      name: 'says in help that a command naming no backend is refused',
      fn: async () => {
        const result = await runMvm({ args: ['--help',], },);
        expect(result.stdout,).toContain('There is no default',);
        expect(result.stdout,).toContain(BACKEND_ENV_VAR,);
      },
    },),

    it({
      name: 'answers a subcommand\'s own help without a backend',
      fn: async () => {
        // Help asks nothing of a backend, so it stays reachable where every command is not.
        const result = await runMvm({
          args: ['create', '--help',],
          env: NO_BACKEND_ENV,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('Usage: mvm create',);
        expect(result.stdout,).toContain('--end-with-process',);
      },
    },),

    //endregion Help

    //region No backend named: every command that takes one is refused before any backend is asked anything.
    // Each run is handed a home and a PATH holding no host tool, so a command that reached a
    // backend would say so by naming the tool it looked for; the cases below hold that it never did.

    ...COMMANDS_TAKING_A_BACKEND.map(function mapRefusedCommand(commandCase,) {
      return it({
        name: `refuses ${commandCase.command} when neither the flag nor the variable names a backend`,
        fn: async () => {
          const result = await runMvm({
            args: commandCase.args,
            env: NO_BACKEND_ENV,
          },);
          /** Everything the run said, which is where the refusal has to be readable. */
          const said = `${result.stdout}${result.stderr}`;
          expect(result.exitCode,).not.toBe(0,);
          expect(said,).toContain('no backend named',);
          expect(result.stderr,).toContain(BACKEND_ENV_VAR,);
          expect(result.stderr,).toContain(BACKEND_FLAG,);
          for (const kind of Object.keys(BACKENDS,)) {
            expect(result.stderr,).toContain(kind,);
          }
          // A run that had reached the local backend would have looked for one of its tools;
          // naming none is what proves the refusal came first.
          expect(said,).not.toContain('virsh',);
          expect(said,).not.toContain('qemu-img',);
        },
      },);
    },),

    //endregion No backend named

    //region Backend selection: non-billable boundary (errors before any network call)

    it({
      name: 'reaches the named backend when --backend names one, so the refusal is all that stopped the run above',
      fn: async () => {
        // Positive control for every case in the region above: the same empty world, the same
        // command, and one word more. The local backend's own tool is now missing, which is what
        // a run that got past resolution says.
        const result = await runMvm({
          args: [BACKEND_FLAG, 'libvirt', 'list',],
          env: NO_BACKEND_ENV,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('virsh',);
        expect(result.stderr,).not.toContain('no backend named',);
        expect(result.stderr,).not.toContain('could not sweep',);
      },
    },),

    it({
      name: `reaches the backend ${BACKEND_ENV_VAR} names, so the variable is still a way of naming one`,
      fn: async () => {
        const result = await runMvm({
          args: ['list',],
          env: { ...NO_BACKEND_ENV, [BACKEND_ENV_VAR]: 'libvirt', },
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('virsh',);
        expect(result.stderr,).not.toContain('no backend named',);
        expect(result.stderr,).not.toContain('could not sweep',);
      },
    },),

    it({
      name: 'errors clearly when the hetzner backend is selected without a token',
      fn: async () => {
        const result = await runMvm({
          args: [
            BACKEND_FLAG,
            'hetzner',
            'list',
          ],
          env: {
            ...NO_BACKEND_ENV,
            HCLOUD_TOKEN: '',
          },
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(`${result.stdout}${result.stderr}`,).toContain('HCLOUD_TOKEN',);
        expect(result.stderr,).not.toContain('could not sweep',);
      },
    },),

    //endregion Backend selection

    //region What the built command does with --network, without making a machine

    it({
      name: 'prints the network option in both commands\' own help',
      fn: async () => {
        const helps = await Promise.all(
          ['create', 'run',].map(function helpOf(command,) {
            return runMvm({ args: [command, '--help',], },);
          },),
        );
        for (const result of helps) {
          expect(result.exitCode,).toBe(0,);
          // Ask for the words both programs print, not for either program's layout of them.
          expect(result.stdout,).toContain('--network',);
          expect(result.stdout,).toContain('MODE',);
          expect(result.stdout,).toContain('user (the default)',);
        }
      },
    },),

    it({
      name: 'refuses a network mode this build does not implement, naming the ones it does',
      fn: async () => {
        const result = await runMvm({
          args: ['create', '--network', 'bridge', 'dev-01',],
          env: NO_BACKEND_ENV,
        },);
        expect(result.exitCode,).not.toBe(0,);
        // The words come from the option's own list, so the refusal is about the value
        // rather than about anything a backend would have been asked.
        expect(result.stderr,).toContain('Expected one of "user" and "none", but got "bridge"',);
        expect(result.stderr,).not.toContain('virsh',);
      },
    },),

    it({
      name: 'refuses --network none beside --from on create before the clone is read',
      fn: async () => {
        const result = await runMvm({
          args: [BACKEND_FLAG, 'libvirt', 'create', '--from', 'base-01', '--network', 'none', 'clone-01',],
          env: NO_BACKEND_ENV,
        },);
        expect(result.exitCode,).not.toBe(0,);
        // A clone's definition takes the user-mode interface, so the ask cannot be
        // honoured. Nothing was defined or copied: the local backend's own tool is never
        // looked for.
        expect(result.stderr,).toContain('base-01',);
        expect(result.stderr,).toContain('network device',);
        expect(result.stderr,).not.toContain('virsh',);
        expect(result.stderr,).not.toContain('qemu-img',);
      },
    },),

    it({
      name: 'refuses --network none beside --from on run before the clone is read',
      fn: async () => {
        const result = await runMvm({
          args: [BACKEND_FLAG, 'libvirt', 'run', '--from', 'base-01', '--network', 'none', '--', 'echo', 'hi',],
          env: NO_BACKEND_ENV,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('base-01',);
        expect(result.stderr,).toContain('network device',);
        expect(result.stderr,).not.toContain('virsh',);
      },
    },),

    it({
      name: 'refuses --network none on a rented backend, naming the one whose domain is written here',
      fn: async () => {
        const result = await runMvm({
          args: [BACKEND_FLAG, 'ovh', 'create', '--network', 'none', 'quiet-01',],
          env: {
            ...NO_BACKEND_ENV,
            OVH_ENDPOINT: '',
          },
        },);
        expect(result.exitCode,).not.toBe(0,);
        // Refused before the OVHcloud keys are read, so a missing key cannot be what
        // stopped it.
        expect(result.stderr,).toContain('network interface',);
        expect(result.stderr,).toContain('--backend libvirt',);
        expect(result.stderr,).not.toContain('OVH_APPLICATION_KEY',);
      },
    },),

    it({
      name: 'passes --network none to the utm backend so its own per-kind reason is printed',
      fn: async () => {
        const folder = await mkdtemp(join(scratchRoot(), 'mvm-utm-hosts-',),);
        const hosts = join(folder, 'hosts.jsonc',);
        await writeFile(hosts, JSON.stringify({ hosts: { m1: { backends: ['utm',], }, }, },),);
        const result = await runMvm({
          args: [BACKEND_FLAG, 'utm', '--host', 'm1', 'create', '--network', 'none', 'quiet-01',],
          env: {
            ...NO_BACKEND_ENV,
            MVM_HOSTS_FILE: hosts,
          },
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('does not make a Linux machine with --network none',);
        expect(result.stderr,).not.toContain('--backend libvirt',);
      },
    },),
    it({
      name: 'lets --network none reach the hyper-v backend instead of refusing it as a rented machine',
      fn: async () => {
        const result = await runMvm({
          args: [BACKEND_FLAG, 'hyper-v', 'create', '--network', 'none', 'quiet-01',],
          env: NO_BACKEND_ENV,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).not.toContain('network interface',);
        expect(result.stderr,).not.toContain('provider starts',);
      },
    },),

    it({
      name: 'documents --only-what-changed in update help',
      fn: async () => {
        const result = await runMvm({ args: ['update', '--help',], },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('Usage: mvm update',);
        expect(result.stdout,).toContain('--only-what-changed',);
        expect(result.stdout,).toContain('Renew only what changed',);
      },
    },),

    it({
      name: 'refuses a network mode on the command that bakes the templates, which no caller can name',
      fn: async () => {
        const result = await runMvm({
          args: [BACKEND_FLAG, 'libvirt', 'update', '--network', 'none',],
          env: NO_BACKEND_ENV,
        },);
        expect(result.exitCode,).not.toBe(0,);
        // `--network` is `create`'s and `run`'s word: a bake's machine takes the user-mode
        // device and no argument reaches it, so the command that rebuilds the templates
        // does not accept the word at all.
        expect(result.stderr,).toContain('Unexpected option or subcommand: `--network`',);
        expect(result.stderr,).toContain('Usage: mvm update',);
      },
    },),

    //endregion What the built command does with --network, without making a machine
  ],
},);
