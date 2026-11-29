import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  findRootCached,
  MISE_MONOREPO,
} from '@monochromatic-dev/fs-path-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import spawn, { type SubprocessError, } from 'nano-spawn';
import { join, } from 'node:path';

import {
  BACKEND_ENV_VAR,
  BACKEND_FLAG,
  BACKENDS,
} from '../dist/final/node/index.mjs';

/** Mise monorepo root for spawn cwd, so the built bin path is invariant to the task's launch directory. */
const REPO_ROOT = await findRootCached({ marker: MISE_MONOREPO, },);

/** Built bin path, resolved from the monorepo root. */
const BIN_PATH = 'package/mvm/cli/dist/final/node/cli.mjs';

//region A world with no host tool in it

/**
 A home no guest can be recorded in and a `PATH` holding nothing, so a command that got past
 backend resolution fails on its first host tool instead of reaching a machine.
 
 Both are paths this file never creates: a run refused before any backend work writes nothing,
 and a run that did reach a backend finds neither a home to record a guest in nor a tool to
 ask.
 */
const NO_BACKEND_ENV: Readonly<Record<string, string>> = {
  HOME: join(scratchRoot(), 'mvm-no-backend-home',),
  PATH: join(scratchRoot(), 'mvm-no-backend-empty-path',),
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
    const result = await spawn(process.execPath, [BIN_PATH, ...args,], {
      cwd: REPO_ROOT,
      ...(env !== undefined ? { env, } : {}),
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
    //region Help: --help is the only inert path (every subcommand provisions or mutates KVM VMs), so test only --help

    it({
      name: 'prints help and exits 0 with --help',
      fn: async () => {
        const result = await runMvm({ args: ['--help',], },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('mvm',);
        expect(result.stdout,).toContain('Usage:',);
        expect(result.stdout,).toContain('create',);
        expect(result.stdout,).toContain('list',);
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
      },
    },),

    //endregion Backend selection
  ],
},);
