import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  findRootCached,
  MISE_MONOREPO,
} from '@monochromatic-dev/fs-path-core/ts';
import spawn, { type SubprocessError, } from 'nano-spawn';

/** Mise monorepo root for the spawn cwd, so the bin path is invariant to the task's launch directory. */
const REPO_ROOT = await findRootCached({ marker: MISE_MONOREPO, },);

/** Built cli-fy entry point, named absolutely so a fixture's working directory can sit anywhere. */
const CLI_ENTRY = join(
  REPO_ROOT,
  'package',
  'fy',
  'cli',
  'dist',
  'final',
  'node',
  'index.mjs',
);

/** Prefix emitted by the tagged logger on info-level lines */
const LOG_PREFIX = '[info]';

/**
 Filters out logger `[info]` lines from raw stdout,
 returning only the application output.
 
 @param raw - Raw stdout string including logger lines
 @returns Lines that are not logger output, joined with newlines
 
 @example
 ```ts
 stripLogLines({ raw: '[info] ...debug\n/tmp/test\n' });
 // => '/tmp/test'
 ```
 */
function stripLogLines({ raw, }: { raw: string; },): string {
  return raw
    .split('\n',)
    .filter(function isNotLogLine(line,) {
      return !line.startsWith(LOG_PREFIX,);
    },)
    .join('\n',)
    .trim();
}

/**
 Runs cli-fy as a subprocess and returns stdout (with log lines stripped),
 raw stderr, and exit code.
 
 @param args - CLI arguments to pass after `cli-fy`
 @param cwd - Working directory the CLI runs in, normally the repository root
 @param env - Environment the CLI reads, normally inherited
 @returns Cleaned stdout text, raw stderr text, and numeric exit code
 
 @example
 ```ts
 const result = await runCliFy({ args: ['node:path', 'join', '/tmp', 'test'] });
 // result.stdout === '/tmp/test'
 ```
 */
async function runCliFy(
  {
    args,
    cwd = REPO_ROOT,
    env,
  }: {
    readonly args: readonly string[];
    readonly cwd?: string;
    readonly env?: Readonly<NodeJS.ProcessEnv>;
  },
): Promise<{
  stdout: string;
  stderr: string;
  exitCode: number;
}> {
  try {
    const result = await spawn('node', [CLI_ENTRY, ...args,], {
      cwd,
      ...(env === undefined ? {} : { env, }),
    },);
    return {
      exitCode: 0,
      stderr: result.stderr,
      stdout: stripLogLines({ raw: result.stdout, },),
    };
  }
  catch (error: unknown) {
    const spawnError = error as SubprocessError;
    return {
      exitCode: spawnError.exitCode ?? 1,
      stderr: spawnError.stderr,
      stdout: stripLogLines({ raw: spawnError.stdout, },),
    };
  }
}

/**
 Writes a fixture package tree, making every parent folder each file needs.
 
 @param directory - Root folder the fixture package stands under
 @param files - Relative path and content of each file
 */
async function writeFixtureFiles(
  {
    directory,
    files,
  }: {
    readonly directory: string;
    readonly files: Readonly<Record<string, string>>;
  },
): Promise<void> {
  await Promise.all(
    Object.entries(files,)
      .map(async ([relativePath, content,],) => {
        /**
         Absolute path of the file being written.
         */
        const filePath = join(
          directory,
          relativePath,
        );
        await mkdir(dirname(filePath,), { recursive: true, },);
        await writeFile(filePath, content,);
      },),
  );
}

await describe({
  name: 'cli-fy integration',
  children: [
    //region Function calls: calling exported functions with arguments

    it({
      name: 'calls node:path join with two arguments',
      fn: async () => {
        const result = await runCliFy({ args: ['node:path', 'join', '/tmp', 'test',], },);
        expect(result.stdout.trim(),).toBe('/tmp/test',);
        expect(result.exitCode,).toBe(0,);
      },
    },),

    it({
      name: 'calls node:path basename with ext argument',
      fn: async () => {
        const result = await runCliFy({
          args: ['node:path', 'basename', '/tmp/foo.txt', '.txt',],
        },);
        expect(result.stdout.trim(),).toBe('foo',);
        expect(result.exitCode,).toBe(0,);
      },
    },),

    it({
      name: 'coerces numeric arguments for arithmetic',
      fn: async () => {
        const result = await runCliFy({ args: ['node:path', 'join', '/a', 'b',], },);
        expect(result.stdout.trim(),).toBe('/a/b',);
        expect(result.exitCode,).toBe(0,);
      },
    },),

    //endregion Function calls

    //region Non-function exports: accessing values without calling

    it({
      name: 'prints non-function export value when no args given',
      fn: async () => {
        const result = await runCliFy({ args: ['node:path', 'sep',], },);
        expect(result.stdout.trim(),).toBe('/',);
        expect(result.exitCode,).toBe(0,);
      },
    },),

    it({
      name: 'prints delimiter export value',
      fn: async () => {
        const result = await runCliFy({ args: ['node:path', 'delimiter',], },);
        expect(result.stdout.trim(),).toBe(':',);
        expect(result.exitCode,).toBe(0,);
      },
    },),

    //endregion Non-function exports

    //region Default export: accessing default export via "default" keyword

    it({
      name: 'prints default export value from a local fixture',
      fn: async () => {
        const result = await runCliFy({
          args: ['./package/fy/cli/src/fixture/return1.ts', 'default',],
        },);
        expect(result.stdout,).toBe('1',);
        expect(result.exitCode,).toBe(0,);
      },
    },),

    it({
      name: 'calls default export function and prints its return value',
      fn: async () => {
        const result = await runCliFy({
          args: ['./package/fy/cli/src/fixture/return1-fn.ts', 'default',],
        },);
        expect(result.stdout,).toBe('1',);
        expect(result.exitCode,).toBe(0,);
      },
    },),

    //endregion Default export

    //region Error cases: non-existent exports, type mismatches, bad specifiers

    it({
      name: 'errors when export does not exist',
      fn: async () => {
        const result = await runCliFy({ args: ['node:path', 'doesNotExist',], },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('not found',);
        expect(result.stderr,).toContain('Available exports',);
      },
    },),

    it({
      name: 'errors when non-function export receives arguments',
      fn: async () => {
        const result = await runCliFy({ args: ['node:path', 'sep', 'extraArg',], },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('not a function',);
      },
    },),

    it({
      name: 'errors when specifier cannot be resolved',
      fn: async () => {
        const result = await runCliFy({ args: ['nonexistent-pkg-99999', 'foo',], },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('Cannot resolve',);
      },
    },),

    //endregion Error cases

    //region Help: verifies --help output

    it({
      name: 'prints help with --help flag',
      fn: async () => {
        const result = await runCliFy({ args: ['--help',], },);
        expect(result.stdout,).toContain('cli-fy',);
        expect(result.stdout,).toContain('SPECIFIER',);
        expect(result.stdout,).toContain('EXPORT',);
      },
    },),

    //endregion Help

    //region Missing arguments: verifies parser errors

    it({
      name: 'errors when no arguments provided',
      fn: async () => {
        const result = await runCliFy({ args: [], },);
        expect(result.exitCode,).not.toBe(0,);
      },
    },),

    it({
      name: 'errors when only specifier provided',
      fn: async () => {
        const result = await runCliFy({ args: ['node:path',], },);
        expect(result.exitCode,).not.toBe(0,);
      },
    },),
    //endregion Missing arguments

    //region ESM and global resolution

    it({
      name: 'resolves an ESM-only package whose exports map has only an import condition',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(
          scratchRoot(),
          'cli-fy-esm-only-',
        ),);
        await writeFixtureFiles({
          directory: join(
            fixture.path,
            'node_modules',
            'esm-only-fixture',
          ),
          files: {
            'package.json': JSON.stringify({
              name: 'esm-only-fixture',
              version: '1.0.0',
              type: 'module',
              exports: { import: './index.mjs', },
            },),
            'index.mjs': 'export function origin() { return "esm-only"; }\n',
          },
        },);
        const result = await runCliFy({
          args: ['esm-only-fixture', 'origin',],
          cwd: fixture.path,
        },);
        expect(result.stdout,).toBe('esm-only',);
        expect(result.exitCode,).toBe(0,);
      },
    },),

    it({
      name: 'resolves a dual package to its import condition rather than its require build',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(
          scratchRoot(),
          'cli-fy-dual-package-',
        ),);
        await writeFixtureFiles({
          directory: join(
            fixture.path,
            'node_modules',
            'dual-fixture',
          ),
          files: {
            'package.json': JSON.stringify({
              name: 'dual-fixture',
              version: '1.0.0',
              exports: {
                '.': {
                  import: './index.mjs',
                  require: './index.cjs',
                },
              },
            },),
            'index.mjs': 'export default function origin() { return "import-condition"; }\n',
            'index.cjs': 'module.exports = function origin() { return "require-condition"; };\n',
          },
        },);
        const result = await runCliFy({
          args: ['dual-fixture', 'default',],
          cwd: fixture.path,
        },);
        expect(result.stdout,).toBe('import-condition',);
        expect(result.exitCode,).toBe(0,);
      },
    },),

    it({
      name: 'resolves a package from a pnpm global root outside the npm and Bun locations',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(
          scratchRoot(),
          'cli-fy-pnpm-global-',
        ),);
        /**
         Disposable home directory holding the pnpm global root.
         */
        const home = join(
          fixture.path,
          'home',
        );
        /**
         Directory without a project, so only the global fallback can resolve the package.
         */
        const work = join(
          fixture.path,
          'work',
        );
        await mkdir(work, { recursive: true, },);
        await writeFixtureFiles({
          directory: join(
            home,
            '.local',
            'share',
            'pnpm',
            'global',
            'v11',
            'fixture-entry',
            'node_modules',
            'pnpm-global-fixture',
          ),
          files: {
            'package.json': JSON.stringify({
              name: 'pnpm-global-fixture',
              version: '1.0.0',
              type: 'module',
              exports: { import: './index.mjs', },
            },),
            'index.mjs': 'export function origin() { return "pnpm-global"; }\n',
          },
        },);
        const result = await runCliFy({
          args: ['pnpm-global-fixture', 'origin',],
          cwd: work,
          env: {
            ...process.env,
            HOME: home,
            PNPM_HOME: join(
              home,
              '.local',
              'share',
              'pnpm',
            ),
            XDG_DATA_HOME: join(
              home,
              '.local',
              'share',
            ),
          },
        },);
        expect(result.stdout,).toBe('pnpm-global',);
        expect(result.exitCode,).toBe(0,);
      },
    },),

    //endregion ESM and global resolution
  ],
},);
