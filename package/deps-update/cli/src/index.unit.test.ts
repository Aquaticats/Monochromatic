/**
 Unit tests for the entry point's failure output, run as the real executable.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  scratchRoot,
  usingTempDirectory,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { writeStandInNodePrograms, } from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';
import { commandStartEnvironment, } from '@monochromatic-dev/test-harness-core/ts/time-a-program-run-of-a-command.ts';

/**
 Path of the entry executable.
 */
const indexPath = join(import.meta.dirname, 'index.ts',);

/**
 Root manifest of the invented workspace the stand-in pnpm answers for.
 */
const WORKSPACE_PACKAGE_JSON = '{"name":"invented-workspace","private":true,"type":"module"}\n';

/**
 Workspace manifest carrying the strict release-age gate the stand-in refuses under.
 */
const WORKSPACE_MANIFEST = [
  'packages:',
  "  - 'package/*'",
  'minimumReleaseAge: 1440',
  'minimumReleaseAgeStrict: true',
  'minimumReleaseAgeExclude:',
  "  - '@invented/agent-*'",
  '',
].join('\n',);

/**
 Strict refusal lines a hand-written stand-in pnpm prints, copied from the real
 pnpm 12.4.2 capture in `doc/troubleshooting/pnpm-update-no-save-strict-release-age.md`, section "Symptom".
 */
const STRICT_REFUSAL_LINES = [
  'Progress: resolved 0, reused 496, downloaded 0, added 0',
  'Error: ERR_PNPM_STRICT_MIN_RELEASE_AGE_REQUIRES_SAVE',
  '',
  '  \u00D7 updating dependencies',
  '  \u2570\u2500\u25B6 minimumReleaseAgeStrict cannot be combined with --no-save: approval would require writing to',
  '      minimumReleaseAgeExclude in pnpm-workspace.yaml, which --no-save prevents.',
  '  help: Drop --no-save so the exclude list can be persisted, or set minimumReleaseAgeStrict: false.',
];

/**
 Peer-dependency failure lines a hand-written stand-in pnpm prints, copied from the real
 pnpm capture in `doc/troubleshooting/pnpm-update-no-save-strict-release-age.md`, section "Verification".
 */
const PEER_FAILURE_LINES = [
  'Progress: resolved 0, reused 688, downloaded 0, added 0, done',
  '[ERR_PNPM_PEER_DEP_ISSUES] Unmet peer dependencies',
  '\u2715 missing peer @luma.gl/webgpu',
];

/**
 Disposable empty directory to use as the child's search path.
 */
type EmptyPath = AsyncDisposable & {
  /**
   Absolute directory path.
   */
  readonly path: string;
};

/**
 Create an empty directory that removes itself when its `await using` scope ends.

 @returns disposable directory
 */
async function makeEmptyPath(): Promise<EmptyPath> {
  /**
   Fresh directory.
   */
  const path = await mkdtemp(join(scratchRoot(), 'deps-update-empty-path-',),);
  return {
    path,
    [Symbol.asyncDispose]: async function removePath(): Promise<void> {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Builds a hand-written stand-in pnpm program that answers the update and diagnosis commands with the given update lines.

 @param updateLines - lines written to standard error before the update exits 1

 @returns CommonJS program body for `writeStandInNodePrograms`
 */
function standInPnpm({ updateLines, }: { readonly updateLines: readonly string[]; },): string {
  return [
    "const { appendFileSync } = require('node:fs')",
    'const args = process.argv.slice(2)',
    "if ((args[0] === 'update') && args.includes('--no-save')) {",
    ...updateLines.map(function writeLine(line,): string {
      return `  process.stderr.write(${JSON.stringify(`${line}\n`,)},)`;
    },),
    '  process.exitCode = 1',
    "} else if ((args[0] === 'update') && args.includes('--lockfile-only')) {",
    `  appendFileSync('pnpm-workspace.yaml', ${JSON.stringify("  - '@invented/rocket@1.4.0'\n",)},)`,
    "} else if (args[0] === 'list') {",
    "  process.stdout.write(JSON.stringify([{ name: 'invented-workspace', path: process.cwd() }]),)",
    "} else if (args[0] === 'config') {",
    `  process.stdout.write(${JSON.stringify('http://127.0.0.1:1/\n',)},)`,
    "} else if (args[0] === 'why') {",
    "  process.stdout.write(JSON.stringify([{ name: '@invented/rocket', version: '1.4.0', "
      + "dependents: [{ name: 'invented-workspace', version: '1.0.0' }] }]),)",
    '} else {',
    String.raw`  process.stderr.write('stand-in pnpm: unexpected command ' + args.join(' ') + '\n')`,
    '  process.exitCode = 2',
    '}',
  ].join('\n',);
}

/**
 Starts the real entry executable against a fixture workspace with the stand-in pnpm on its search path.

 @param updateLines - lines the stand-in writes to standard error for the update

 @returns finished child with its status and both output streams
 */
async function runEntry({ updateLines, }: { readonly updateLines: readonly string[]; }): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  await using folder = await usingTempDirectory({ prefix: 'deps-update-entry-output-', },);
  /**
   Folder holding the stand-in `pnpm`, first on the child's search path.
   */
  const programs = join(folder.path, 'programs',);
  await writeStandInNodePrograms({
    folder: programs,
    programs: { pnpm: standInPnpm({ updateLines, }), },
  },);
  await writeFile(join(folder.path, 'package.json',), WORKSPACE_PACKAGE_JSON, 'utf8',);
  await writeFile(join(folder.path, 'pnpm-workspace.yaml',), WORKSPACE_MANIFEST, 'utf8',);
  /**
   Complete environment of the child, with its own home, temp folders and search path.
   */
  const env = await commandStartEnvironment({
    folder: folder.path,
    programPath: `${programs}:/usr/bin:/bin`,
  },);
  /**
   Finished child running the real entry point.
   */
  const child = spawnSync(process.execPath, [indexPath,], {
    cwd: folder.path,
    env,
    encoding: 'utf8',
    timeout: 30_000,
  },);
  if (child.status === null)
    throw new Error(`entry point did not exit: ${child.stderr}`,);
  return {
    status: child.status,
    stdout: child.stdout,
    stderr: child.stderr,
  };
}

await describe({
  name: 'deps-update entry point',
  children: [
    it({
      name: 'names a pnpm that could not start instead of reporting a signal',
      fn: async () => {
        /**
         Empty search path so the pnpm spawn fails with ENOENT.
         */
        await using empty = await makeEmptyPath();
        /**
         Finished child running the real entry point.
         */
        const child = spawnSync(process.execPath, [indexPath,], {
          cwd: empty.path,
          env: { ...process.env, PATH: empty.path, },
          encoding: 'utf8',
        },);
        expect(child.status,).toBe(1,);
        expect(child.stdout,).toBe('',);
        expect(child.stderr,).toContain('could not start pnpm',);
        expect(child.stderr,).toContain('ENOENT',);
        expect(child.stderr,).not.toContain('by signal',);
        expect(child.stderr,).not.toContain("see pnpm's output above",);
        expect(child.stderr,).not.toContain('PnpmUpdateError',);
        expect(child.stderr,).not.toContain('    at ',);
      },
    },),
    it({
      name: 'prints the strict refusal report alone on stderr and leaves stdout empty',
      fn: async () => {
        /**
         Refused update run.
         */
        const run = await runEntry({ updateLines: STRICT_REFUSAL_LINES, },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toBe('',);
        expect(run.stderr,).toContain('pnpm update refused 1 version(s) younger than minimumReleaseAge:',);
        expect(run.stderr,).toContain('@invented/rocket@1.4.0',);
        expect(run.stderr,).not.toContain('ImmaturePicksError',);
        expect(run.stderr,).not.toContain('    at ',);
        expect(run.stderr,).not.toContain('Node.js v',);
      },
    },),
    it({
      name: 'prints the update failure message alone on stderr and leaves stdout empty',
      fn: async () => {
        /**
         Failed update run.
         */
        const run = await runEntry({ updateLines: PEER_FAILURE_LINES, },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toBe('',);
        expect(run.stderr,).toContain(
          'pnpm update --recursive --no-save failed (exit 1); see pnpm\'s output above.',
        );
        expect(run.stderr,).not.toContain('PnpmUpdateError',);
        expect(run.stderr,).not.toContain('    at ',);
        expect(run.stderr,).not.toContain('Node.js v',);
      },
    },),
  ],
},);
