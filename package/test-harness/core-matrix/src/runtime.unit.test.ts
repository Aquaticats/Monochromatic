/**
 Tests for runtime installation and execution command generation.
 
 @module
 */

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  chmod,
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import spawn from 'nano-spawn';

import {
  runtimeExecCommand,
  runtimeInstallCommand,
} from '../dist/final/node/index.mjs';

/** Unique prefix avoids collisions with parallel test runs. */
const TEST_DIR_PREFIX = 'matrix-runtime-test';

/**
 One adversarial file name that a shell would split, expand or execute if the path around it were unquoted.
 Every case is safe: the substitutions and separators only print text and never touch the filesystem.
 */
const ADVERSARIAL_FILE_NAMES: readonly string[] = [
  'with space.unit.ts',
  "single'quote.unit.ts",
  'double"quote.unit.ts',
  'semi;printf injected;colon.unit.ts',
  'dollar$(printf injected).unit.ts',
  'backtick`printf injected`.unit.ts',
  'glob*.unit.ts',
  String.raw`back\slash.unit.ts`,
  'line\nbreak.unit.ts',
  'tab\tname.unit.ts',
  `source \${HOME}.unit.ts`,
  'runner && printf injected.unit.ts',
] as const;

/**
 Script placed where the bun runtime's `$HOME/.bun/bin/bun` path points; it prints the arguments it received as a JSON
 array, so a test can see exactly which words the shell passed.
 */
const ARGUMENT_PRINTING_RUNTIME = [
  '#!/usr/bin/env node',
  "process.stdout.write(JSON.stringify(process.argv.slice(2),),);",
  '',
].join('\n',);

/**
 Disposable scratch directory that cleans itself up via `Symbol.asyncDispose`.
 */
type ScratchDir = {
  /** Absolute path to the scratch directory */
  readonly path: string;
  [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Creates a disposable scratch directory for one adversarial file name.

 @param id - unique suffix for this test's directory

 @returns disposable scratch directory handle
 */
async function createScratchDir(id: string,): Promise<ScratchDir> {
  const path = await mkdtemp(join(scratchRoot(), `${TEST_DIR_PREFIX}-${id}-`,),);

  return {
    path,
    [Symbol.asyncDispose]: async function cleanup(): Promise<void> {
      await rm(
        path,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

await describe({
  name: 'runtime',
  children: [
    //region runtimeInstallCommand

    describe({
      name: runtimeInstallCommand.name,
      children: [
        it({
          name: 'bun install uses bun.sh',
          fn: async () => {
            const cmd = runtimeInstallCommand('bun',);
            expect(cmd,).toContain('bun.sh/install',);
            expect(cmd,).toContain('curl',);
          },
        },),

        it({
          name: 'deno install uses deno.land',
          fn: async () => {
            const cmd = runtimeInstallCommand('deno',);
            expect(cmd,).toContain('deno.land/install.sh',);
            expect(cmd,).toContain('curl',);
          },
        },),

        it({
          name: 'node install reads the locked artifact from chromapm.lock.json and checks its SHA-256',
          fn: async () => {
            const cmd = runtimeInstallCommand('node',);

            expect(cmd,).toContain('cd /workspace',);
            expect(cmd,).toContain('chromapm.lock.json',);
            expect(cmd,).toContain('.tools.node.artifacts[$p].url',);
            expect(cmd,).toContain('.tools.node.artifacts[$p].sha256',);
            expect(cmd,).toContain('sha256sum --check',);
            expect(cmd,).toContain('--strip-components=1',);
            // Order: read the lock, fetch, verify, then extract.
            expect(cmd.indexOf('chromapm.lock.json',),)
              .toBeLessThan(cmd.indexOf('curl --fail',),);
            expect(cmd.indexOf('curl --fail',),)
              .toBeLessThan(cmd.indexOf('sha256sum --check',),);
            expect(cmd.indexOf('sha256sum --check',),)
              .toBeLessThan(cmd.indexOf('tar --extract',),);
            // Nothing resolves a version ad hoc.
            expect(cmd.includes('mise',),)
              .toBe(false,);
          },
        },),

        it({
          name: 'node install extracts into $HOME/node before any exec path uses it',
          fn: async () => {
            const cmd = runtimeInstallCommand('node',);

            expect(cmd.indexOf('mkdir -p "$HOME/node"',),)
              .toBeLessThan(cmd.indexOf('tar --extract',),);
          },
        },),
      ],
    },),

    //endregion runtimeInstallCommand

    //region runtimeExecCommand

    describe({
      name: runtimeExecCommand.name,
      children: [
        it({
          name: 'bun exec uses $HOME/.bun/bin/bun run',
          fn: async () => {
            const cmd = runtimeExecCommand({
              runtime: 'bun',
              filePath: '/workspace/test.ts',
            },);
            expect(cmd,).toBe("$HOME/.bun/bin/bun run '/workspace/test.ts'",);
          },
        },),

        it({
          name: 'deno exec uses $HOME/.deno/bin/deno run --allow-all',
          fn: async () => {
            const cmd = runtimeExecCommand({
              runtime: 'deno',
              filePath: '/workspace/test.ts',
            },);
            expect(cmd,).toBe("$HOME/.deno/bin/deno run --allow-all '/workspace/test.ts'",);
          },
        },),

        it({
          name: 'preserves absolute file paths',
          fn: async () => {
            const cmd = runtimeExecCommand({
              runtime: 'bun',
              filePath: '/workspace/packages/foo/src/bar.ts',
            },);
            expect(cmd,).toContain('/workspace/packages/foo/src/bar.ts',);
          },
        },),

        it({
          name: 'node exec runs the file through the locked node binary, with the preload that fails a file which ran no test',
          fn: async () => {
            const cmd = runtimeExecCommand({
              runtime: 'node',
              filePath: '/workspace/test.ts',
            },);

            expect(cmd,).toBe("$HOME/node/bin/node --import=/workspace/package/test-harness/core/src/refuse-a-test-file-that-ran-no-test.ts '/workspace/test.ts'",);
          },
        },),

        ...ADVERSARIAL_FILE_NAMES.map(function mapAdversarialFileName(fileName: string,) {
          return it({
            name: `passes ${JSON.stringify(fileName,)} as one argument through sh`,
            fn: async () => {
              await using dir = await createScratchDir('adversarial',);
              /**
               Where the bun binary's `$HOME` expansion points inside the scratch directory.
               */
              const runtimeDirectory = join(
                dir.path,
                '.bun',
                'bin',
              );
              await mkdir(runtimeDirectory, { recursive: true, },);
              /**
               Stand-in runtime reached through the command's `$HOME` expansion; it prints the words the shell passed.
               */
              const runtimePath = join(runtimeDirectory, 'bun',);
              await writeFile(runtimePath, ARGUMENT_PRINTING_RUNTIME, 'utf8',);
              await chmod(runtimePath, 0o755,);

              /**
               File whose name carries the adversarial characters the shell must read as one word.
               */
              const filePath = join(dir.path, fileName,);
              await writeFile(filePath, '', 'utf8',);
              if (fileName.includes('*',)) {
                await writeFile(join(dir.path, fileName.replace('*', 'decoy',),), '', 'utf8',);
              }

              /**
               Command the container shell runs for this file.
               */
              const command = runtimeExecCommand({
                runtime: 'bun',
                filePath,
              },);
              /**
               What the stand-in runtime received after the shell read the command.
               */
              const result = await spawn('sh', ['-c', command,], { env: { HOME: dir.path, }, },);

              expect(JSON.parse(result.stdout,),).toEqual(['run', filePath,],);
            },
          },);
        },),
      ],
    },),
    //endregion runtimeExecCommand
  ],
},);
