import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  findRootCached,
  MISE_MONOREPO,
} from '@monochromatic-dev/fs-path-core/ts';
import spawn, { type SubprocessError, } from 'nano-spawn';

import { validateName, } from '../dist/final/node/index.mjs';

/** Mise monorepo root for spawn cwd, so the built bin path is invariant to the task's launch directory. */
const REPO_ROOT = await findRootCached({ marker: MISE_MONOREPO, },);

/** Built bin path, resolved from the monorepo root. */
const BIN_PATH = 'package/vmsync/cli/dist/final/node/cli.mjs';

/**
 Subcommands that take a machine name on the command line.
 */
const NAME_TAKING_COMMANDS = ['boot', 'sync', 'status', 'config',] as const;

/**
 Names `validateName` refuses, each standing for one boundary the refusal protects:
 path traversal, PowerShell interpolation, and a leading hyphen.
 */
const BAD_VM_NAMES = [
  '../evil-4780',
  'vmsync-$(id)',
  'my.vm',
] as const;

/**
 Returns the refusal message `validateName` produces for `name`.
 
 @param name - a bad VM name the control expects `validateName` to refuse
 @returns the thrown error's message, which the CLI must repeat unchanged
 */
function refusalMessageFor(name: string,): string {
  try {
    validateName(name,);
  }
  catch (error) {
    if (!(Error.isError(error,)))
      throw error;
    return error.message;
  }
  throw new Error(`validateName accepted ${JSON.stringify(name,)}`,);
}

/**
 Runs the built vmsync bin as a subprocess and returns stdout, stderr, and exit code.
 
 @param args - CLI arguments to pass after `vmsync`
 @returns Stdout text, stderr text, and numeric exit code
 
 @example
 ```ts
 const result = await runVmsync({ args: ['--help'] });
 // result.exitCode === 0
 ```
 */
async function runVmsync({ args, }: { args: readonly string[]; },): Promise<{
  stdout: string;
  stderr: string;
  exitCode: number;
}> {
  try {
    const result = await spawn('node', [BIN_PATH, ...args,], { cwd: REPO_ROOT, },);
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
  name: 'vmsync bin (built artifact smoke test)',
  children: [
    //region Help: --help is the only inert path (every subcommand provisions or mutates VM disk images)

    it({
      name: 'prints help and exits 0 with --help',
      fn: async () => {
        const result = await runVmsync({ args: ['--help',], },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('vmsync',);
        expect(result.stdout,).toContain('Usage:',);
        expect(result.stdout,).toContain('import',);
        expect(result.stdout,).toContain('sync',);
      },
    },),

    //endregion Help

    //region Bad VM names: every name-taking command refuses before building a path or script

    ...NAME_TAKING_COMMANDS.flatMap(function mapCommand(command,) {
      return BAD_VM_NAMES.map(function mapBadName(badName,) {
        return it({
          name: `${command} refuses ${JSON.stringify(badName,)} with validateName's message`,
          fn: async () => {
            const result = await runVmsync({ args: [command, badName,], },);
            expect(result.exitCode,).not.toBe(0,);
            expect(result.stderr,).toContain(refusalMessageFor(badName,),);
          },
        },);
      },);
    },),

    it({
      name: 'a leading hyphen after -- is refused by validateName with its own message',
      fn: async () => {
        const badName = '-leading';
        const result = await runVmsync({ args: ['boot', '--', badName,], },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain(refusalMessageFor(badName,),);
      },
    },),

    it({
      name: 'import refuses a bad --name with validateName\'s message',
      fn: async () => {
        const [badName,] = BAD_VM_NAMES;
        const result = await runVmsync({
          args: ['import', 'missing-image.qcow2', '--name', badName,],
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain(refusalMessageFor(badName,),);
      },
    },),

    //endregion Bad VM names
  ],
},);
