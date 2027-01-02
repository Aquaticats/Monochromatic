/**
 What the quick-checks command chooses, runs and reports, driven with stand-in checks so that no check of the repository
 runs in a unit test.

 @module
 */

import { Buffer, } from 'node:buffer';
import { spawnSync, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readFile,
  unlink,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, resolve as resolvePath, } from 'node:path';
import { setImmediate, } from 'node:timers/promises';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  environmentACheckChildIsGiven,
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  QUICK_CHECKS,
  runQuickChecks,
  selectQuickChecks,
  type Change,
  type QuickCheck,
  type QuickCheckProgramResult,
  type RunProgramRequest,
} from '../dist/final/node/quick-checks-testing.mjs';

//region Stand-in fixtures

/**
 Exit status of a program that succeeded.
 */
const SUCCESS_STATUS = 0;

/**
 Exit status of a program that ran and refused.
 */
const FAILURE_STATUS = 1;

/**
 Exit status the stand-in gives a program that could not be started, as a shell reports a missing command.
 */
const NOT_FOUND_STATUS = 127;

/**
 How long the overlap test waits for the second check before it calls the run stalled.
 */
const OVERLAP_DEADLINE_MILLISECONDS = 1_000;

/**
 The quick-checks program on this branch, started from source as the landing command does.
 */
const QUICK_CHECKS_PROGRAM = fileURLToPath(new URL('quick-checks-before-main.ts', import.meta.url,),);

/**
 How many changed files the count test adds for its second run.
 */
const COUNT_TEST_CHANGED_FILES = 20;

/**
 Milliseconds the count test waits for the quick-checks program.
 */
const QUICK_CHECKS_PROGRAM_TIMEOUT_MILLISECONDS = 60_000;

/**
 The picture's bytes: no UTF-8, with a NUL byte and a line feed among them.
 */
const PICTURE_BYTES = Buffer.from([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0xFF, 0x80, 0x0A],);

/**
 Source of a Git program that logs every start and then runs the standing Git.

 @returns the program's source
 */
function gitCountingProgramOf(): string {
  return `#!/usr/bin/env node
const { appendFileSync } = require('node:fs')
const { spawnSync } = require('node:child_process')
appendFileSync(process.env.GIT_START_LOG, process.argv.slice(2).join(' ') + '\\n')
const result = spawnSync(${JSON.stringify(standingGitProgram,)}, process.argv.slice(2), { stdio: 'inherit', env: process.env })
process.exit(result.status ?? 1)
`;
}

/**
 Runs one Git command of the fixture repository and answers its trimmed standard output.

 @param options - the repository, the arguments after `git` and the environment Git gets

 @returns what Git wrote, trimmed

 @throws Error when Git failed
 */
function fixtureGit({ repo, args, environment }: {
  readonly repo: string;
  readonly args: readonly string[];
  readonly environment: NodeJS.ProcessEnv;
},): string {
  const result = spawnSync(standingGitProgram, args, {
    cwd: repo,
    env: environment,
    encoding: 'utf8',
  },);
  if (result.status !== 0) throw new Error(`git ${args.join(' ',)} failed: ${result.stderr}`,);
  return result.stdout.trim();
}

/**
 The folders and environment of one throwaway checkout whose Git logs every start.

 @param folder - the fixture's own folder

 @returns the repository, the log of Git starts and the environment its programs get
 */
async function loggingCheckoutOf(folder: string,): Promise<{
  readonly repo: string;
  readonly log: string;
  readonly environment: NodeJS.ProcessEnv;
}> {
  const home = join(folder, 'home',);
  const runtime = join(folder, 'runtime',);
  const temporary = join(folder, 'tmp',);
  const programs = join(folder, 'programs',);
  const repo = join(folder, 'repo',);
  const log = join(folder, 'git-starts.log',);
  await Promise.all([
    mkdir(home, { recursive: true, },),
    mkdir(runtime, { recursive: true, },),
    mkdir(temporary, { recursive: true, },),
    mkdir(programs, { recursive: true, },),
    mkdir(repo, { recursive: true, },),
  ],);
  await writeFile(join(programs, 'git',), gitCountingProgramOf(),);
  await chmod(join(programs, 'git',), 0o755,);
  const environment: NodeJS.ProcessEnv = {
    ...environmentACheckChildIsGiven({ folder, home, runtime, temporary, },),
    ...fixtureGitEnvironment({ runtimeDirectory: runtime, leadingSearchDirectories: [programs,], },),
    GIT_AUTHOR_NAME: 'Fixture',
    GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
    GIT_COMMITTER_NAME: 'Fixture',
    GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
    GIT_START_LOG: log,
  };
  return { repo, log, environment, };
}

/**
 Runs the quick-checks command over one change holding a binary picture between two text files and checks that the
 container ledger check, named by the text of the last one, passed.

 @param binaryAtBase - whether the picture is in the base commit only, rather than added at the head

 @throws Error when the command failed or did not select the ledger check
 */
async function expectLedgerCheckPassedOverPicture(binaryAtBase: boolean,): Promise<void> {
  await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-binary-file-',),);
  const { repo, environment, } = await loggingCheckoutOf(fixture.path,);
  const ledger = QUICK_CHECKS.find(function isLedger(check,) {
    return check.name.includes('podman or docker',);
  },);
  if (ledger === undefined) throw new Error('the quick checks have no container ledger check',);
  fixtureGit({ repo, args: ['init', '--quiet', '--initial-branch=main', '.'], environment, },);
  const discovery = join(repo, 'package', 'monorepo-task', 'core-exec', 'src', 'root-unit-test-discovery.ts',);
  await mkdir(dirname(discovery,), { recursive: true, },);
  // A stand-in for the discovery program: it ends green without running a test the fixture does not hold.
  await writeFile(discovery, 'process.exit(0);\n',);
  await writeFile(join(repo, 'a.txt',), 'first text\n',);
  await writeFile(join(repo, 'c.txt',), 'last text\n',);
  if (binaryAtBase) await writeFile(join(repo, 'b.png',), PICTURE_BYTES,);
  fixtureGit({ repo, args: ['add', '--all',], environment, },);
  fixtureGit({ repo, args: ['commit', '--quiet', '--message', 'base',], environment, },);
  const base = fixtureGit({ repo, args: ['rev-parse', 'HEAD',], environment, },);
  await writeFile(join(repo, 'a.txt',), 'first text changed\n',);
  await writeFile(join(repo, 'c.txt',), 'docker run --rm\n',);
  await (binaryAtBase ? unlink(join(repo, 'b.png',),) : writeFile(join(repo, 'b.png',), PICTURE_BYTES,));
  fixtureGit({ repo, args: ['add', '--all',], environment, },);
  fixtureGit({ repo, args: ['commit', '--quiet', '--message', 'head',], environment, },);
  const result = spawnSync(process.execPath, [QUICK_CHECKS_PROGRAM, '--base', base, '--only', ledger.name,], {
    cwd: repo,
    env: environment,
    encoding: 'utf8',
    timeout: QUICK_CHECKS_PROGRAM_TIMEOUT_MILLISECONDS,
  },);
  if (result.status !== 0) {
    throw new Error(`quick-checks-before-main exited ${String(result.status,)}: ${result.stderr}`,);
  }
  const resultLine = result.stdout
    .split('\n',)
    .find(function namesLedger(line: string,): boolean {
      return line.endsWith(ledger.name,);
    },);
  expect(resultLine,).toBeDefined();
  expect(resultLine?.startsWith('passed ',),).toBe(true,);
}

/**
 Runs the quick-checks program over one change and counts the Git programs it started.

 @param options - the repository, the base commit, the start log and the environment

 @returns the number of Git starts

 @throws Error when the program failed
 */
async function gitStartsOfQuickChecks({ repo, base, log, environment }: {
  readonly repo: string;
  readonly base: string;
  readonly log: string;
  readonly environment: NodeJS.ProcessEnv;
},): Promise<number> {
  await writeFile(log, '',);
  const result = spawnSync(process.execPath, [QUICK_CHECKS_PROGRAM, '--base', base,], {
    cwd: repo,
    env: environment,
    encoding: 'utf8',
    timeout: QUICK_CHECKS_PROGRAM_TIMEOUT_MILLISECONDS,
  },);
  if (result.status !== 0) throw new Error(`quick-checks-before-main exited ${String(result.status,)}: ${result.stderr}`,);
  return (await readFile(log, 'utf8',))
    .split('\n',)
    .filter(function hasLine(line: string,): boolean {
      return line !== '';
    },)
    .length;
}

/**
 A change with the given paths and no file text.

 @param paths - repository-relative changed paths

 @returns the change the selection reads

 @example
 ```ts
 changeOf(['package/a/b/src/index.ts']);
 ```
 */
function changeOf(paths: readonly string[],): Change {
  return {
    base: 'base-commit',
    head: 'head-commit',
    paths,
    textsAt: async function noText(asked: readonly string[],) {
      return new Map(asked.map(function entryOf(path: string,): [string, readonly string[]] {
        return [path, ['', '',],];
      },),);
    },
  };
}

/**
 A change whose one changed file holds the given text.

 @param text - the text of the changed file at both the base and the head

 @returns the change the selection reads

 @example
 ```ts
 changeNamingProgramOf('podman run --rm');
 ```
 */
function changeNamingProgramOf(text: string,): Change {
  return {
    ...changeOf(['package/a/b/src/run.ts',],),
    textsAt: async function changedText(asked: readonly string[],) {
      return new Map(asked.map(function entryOf(path: string,): [string, readonly string[]] {
        return [path, [text, text,],];
      },),);
    },
  };
}

/**
 One stand-in check whose one command runs the given words.

 @param name - the check's name

 @param reads - the path patterns that call for it

 @param command - the command words

 @returns the check

 @example
 ```ts
 standInCheckOf({ name: 'a', reads: ['package/a/b/'], command: ['node', 'stand-in'] });
 ```
 */
function standInCheckOf({
  name,
  reads,
  command,
}: {
  readonly name: string;
  readonly reads: readonly string[];
  readonly command: readonly string[];
},): QuickCheck {
  return {
    name,
    calledBy: reads,
    runs: [command,],
  };
}

//endregion Stand-in fixtures

await describe({
  name: '',
  children: [
    //region Choosing the checks a change calls for

    describe({
      name: selectQuickChecks.name,
      children: [
        it({
          name: 'chooses a check whose path pattern a changed path matches',
          fn: async () => {
            const selected = await selectQuickChecks({
              checks: [
                standInCheckOf({
                  name: 'in-folder',
                  reads: ['package/a/b/',],
                  command: ['node', 'stand-in-in-folder',],
                },),
              ],
              change: changeOf(['package/a/b/src/index.ts',],),
            },);
            expect(selected.map((check,) => check.name,),).toEqual(['in-folder',],);
          },
        },),
        it({
          name: 'leaves out a check none of whose path patterns a changed path matches',
          fn: async () => {
            const selected = await selectQuickChecks({
              checks: [
                standInCheckOf({
                  name: 'package-only',
                  reads: ['package/a/b/',],
                  command: ['node', 'stand-in-package-only',],
                },),
              ],
              change: changeOf(['doc/notes.md',],),
            },);
            expect(selected,).toEqual([],);
          },
        },),
        it({
          name: 'chooses the container ledger when a changed file names podman or docker',
          fn: async () => {
            const podman = await selectQuickChecks({
              checks: QUICK_CHECKS,
              change: changeNamingProgramOf('podman run --rm',),
            },);
            const docker = await selectQuickChecks({
              checks: QUICK_CHECKS,
              change: changeNamingProgramOf('docker run --rm',),
            },);
            expect(
              podman.some((check,) => check.name.includes('podman or docker',),),
            ).toBe(true,);
            expect(
              docker.some((check,) => check.name.includes('podman or docker',),),
            ).toBe(true,);
          },
        },),
        it({
          name: 'chooses the check of the programs on a rented machine only when a BUILD file asks for one it did not ask for',
          fn: async () => {
            /**
             Whether a change of one file calls for the check.
             */
            async function selected({
              path,
              before,
              after,
            }: {
              readonly path: string;
              readonly before: string;
              readonly after: string;
            },): Promise<boolean> {
              const chosen = await selectQuickChecks({
                checks: QUICK_CHECKS,
                change: {
                  base: 'base',
                  head: 'head',
                  paths: [path,],
                  textsAt: async () => new Map([[path, [before, after,],],]),
                },
              },);
              return chosen.some(function isProgramsCheck(check,) {
                return check.name.includes('known to be on a rented machine',);
              },);
            }
            const node = 'adhoc_tool(\n    name="lint",\n    runnable="//:node",\n)';
            const oxlint = 'adhoc_tool(\n    name="lint",\n    runnable="//:oxlint",\n)';
            const path = 'package/a/core/BUILD';
            expect(await selected({ path, before: node, after: oxlint, },),).toBe(true,);
            expect(await selected({ path, before: '', after: node, },),).toBe(true,);
            expect(await selected({ path: 'BUILD', before: '', after: 'system_binary(name="rg", binary_name="rg")', },),).toBe(true,);
            expect(await selected({ path, before: `${node}\n${oxlint}`, after: node, },),).toBe(false,);
            expect(await selected({ path, before: node, after: `${node}\n# a note`, },),).toBe(false,);
            expect(await selected({ path: 'package/a/core/README.md', before: '', after: node, },),).toBe(false,);
          },
        },),
        it({
          name: 'chooses the check of generated files when a manifest, the catalogue or the configuration changed',
          fn: async () => {
            /**
             Whether the change calls for the check of generated files.
             */
            async function selected(path: string,): Promise<boolean> {
              const chosen = await selectQuickChecks({
                checks: QUICK_CHECKS,
                change: changeOf([path,],),
              },);
              return chosen.some(function isGeneratedFiles(check,) {
                return check.name.includes('that file-enforcer writes',);
              },);
            }
            /**
             Whether each of the paths that call for the check does.
             */
            const called = await Promise.all([
              'package/waits-logs-and-checksums/core-rust/Cargo.toml',
              'rust-catalog.toml',
              'file-enforcer.config.jsonc',
              'AGENTS.md',
            ].map(selected,),);
            expect(called,).toStrictEqual([true, true, true, true,],);
            /**
             Whether each of the paths that do not call for the check does not.
             */
            const notCalled = await Promise.all([
              'doc/notes.md',
              'package/logger/core/src/index.ts',
            ].map(selected,),);
            expect(notCalled,).toStrictEqual([false, false,],);
          },
        },),
        it({
          name: 'chooses the sandbox-deps check only when the lock, the manifest or the generator changed',
          fn: async () => {
            /**
             Whether the change calls for the sandbox-deps check.
             */
            async function selected(path: string,): Promise<boolean> {
              const chosen = await selectQuickChecks({
                checks: QUICK_CHECKS,
                change: changeOf([path,],),
              },);
              return chosen.some(function isSandboxDeps(check,) {
                return check.name.includes('sandbox-deps.json against the manifest',);
              },);
            }
            /**
             Whether each of the paths that call for the check does.
             */
            const called = await Promise.all([
              'pnpm-lock.yaml',
              'sandbox-deps.json',
              'package/monorepo-task/pants-build/src/sandbox.ts',
            ].map(selected,),);
            expect(called,).toStrictEqual([true, true, true,],);
            /**
             Whether each of the paths that do not call for the check does not.
             */
            const notCalled = await Promise.all([
              'doc/notes.md',
              'pnpm-workspace.yaml',
              'package/logger/core/package.json',
            ].map(selected,),);
            expect(notCalled,).toStrictEqual([false, false, false,],);
          },
        },),
        it({
          name: 'chooses the harness-first import-order check when a package manifest or a unit test file below package/ changed',
          fn: async () => {
            const manifestAndTest = await selectQuickChecks({
              checks: QUICK_CHECKS,
              change: changeOf([
                'package/monorepo-task/core-exec/package.json',
                'package/monorepo-task/core-exec/src/oxlint-fix-until-stable.unit.test.ts',
              ],),
            },);
            const docOnly = await selectQuickChecks({
              checks: QUICK_CHECKS,
              change: changeOf(['doc/notes.md',],),
            },);
            expect(
              manifestAndTest.some((check,) => check.name.includes('loads the test harness first',),),
            ).toBe(true,);
            expect(
              docOnly.some((check,) => check.name.includes('loads the test harness first',),),
            ).toBe(false,);
          },
        },),
      ],
    },),

    //endregion Choosing the checks a change calls for

    //region Programs started deciding the checks

    describe({
      name: 'the quick-checks command',
      children: [
        it({
          name: 'starts a number of Git programs that does not grow with the changed files',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-git-start-count-',),);
            const { repo, log, environment, } = await loggingCheckoutOf(fixture.path,);
            fixtureGit({ repo, args: ['init', '--quiet', '--initial-branch=main', '.'], environment, },);
            await writeFile(join(repo, 'base.txt',), 'base\n',);
            fixtureGit({ repo, args: ['add', '--all',], environment, },);
            fixtureGit({ repo, args: ['commit', '--quiet', '--message', 'base',], environment, },);
            const base = fixtureGit({ repo, args: ['rev-parse', 'HEAD',], environment, },);
            await mkdir(join(repo, 'doc',), { recursive: true, },);
            await writeFile(join(repo, 'doc', 'change-0.txt',), 'changed\n',);
            fixtureGit({ repo, args: ['add', '--all',], environment, },);
            fixtureGit({ repo, args: ['commit', '--quiet', '--message', 'one change',], environment, },);
            const oneFile = await gitStartsOfQuickChecks({ repo, base, log, environment, },);
            await Promise.all(Array.from({ length: COUNT_TEST_CHANGED_FILES - 1, }, async function add(_: unknown, index: number,) {
              await writeFile(join(repo, 'doc', `change-${String(index + 1,)}.txt`,), 'changed\n',);
            },),);
            fixtureGit({ repo, args: ['add', '--all',], environment, },);
            fixtureGit({ repo, args: ['commit', '--quiet', '--message', 'many changes',], environment, },);
            const manyFiles = await gitStartsOfQuickChecks({ repo, base, log, environment, },);
            expect(oneFile,).toBeGreaterThan(0,);
            expect(manyFiles,).toBe(oneFile,);
          },
          timeout: QUICK_CHECKS_PROGRAM_TIMEOUT_MILLISECONDS + OVERLAP_DEADLINE_MILLISECONDS,
        },),
        it({
          name: 'reads the text after a binary file the change adds',
          fn: async () => {
            await expectLedgerCheckPassedOverPicture(false,);
          },
          timeout: QUICK_CHECKS_PROGRAM_TIMEOUT_MILLISECONDS + OVERLAP_DEADLINE_MILLISECONDS,
        },),
        it({
          name: 'reads the text after a binary file that exists at the base only',
          fn: async () => {
            await expectLedgerCheckPassedOverPicture(true,);
          },
          timeout: QUICK_CHECKS_PROGRAM_TIMEOUT_MILLISECONDS + OVERLAP_DEADLINE_MILLISECONDS,
        },),
      ],
    },),

    //endregion Programs started deciding the checks

    //region Running and reporting the checks

    describe({
      name: runQuickChecks.name,
      children: [
        it({
          name: 'reports a red check beside green ones, leaves out the check no path calls for, and fails the run',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-red-beside-green-',),);
            const ran: string[] = [];
            const results = await runQuickChecks({
              checks: [
                standInCheckOf({
                  name: 'green',
                  reads: ['package/a/b/',],
                  command: ['node', 'stand-in-green',],
                },),
                standInCheckOf({
                  name: 'red',
                  reads: ['package/a/b/',],
                  command: ['node', 'stand-in-red',],
                },),
                standInCheckOf({
                  name: 'not-called-for',
                  reads: ['package/x/y/',],
                  command: ['node', 'stand-in-not-called-for',],
                },),
              ],
              change: changeOf(['package/a/b/src/index.ts',],),
              root: fixture.path,
              runProgram: async (request: RunProgramRequest,): Promise<QuickCheckProgramResult> => {
                ran.push(request.args[0] ?? '',);
                if (request.args.includes('stand-in-red',)) {
                  return {
                    status: FAILURE_STATUS,
                    stdout: '',
                    stderr: 'the line that says why the stand-in check went red\n',
                  };
                }
                return {
                  status: SUCCESS_STATUS,
                  stdout: 'stand-in green output\n',
                  stderr: '',
                };
              },
            },);
            const red = results.results.find((result,) => result.name === 'red',);
            const green = results.results.find((result,) => result.name === 'green',);
            expect(results.results.map((result,) => [result.name, result.status,],),).toEqual([
              ['green', 'passed',],
              ['red', 'failed',],
              ['not-called-for', 'not-needed',],
            ],);
            expect(results.failed,).toBe(true,);
            expect(red?.reasons.join('\n',),).toContain('the line that says why the stand-in check went red',);
            expect(red?.reasons.join('\n',),).toContain('$ node stand-in-red',);
            expect(green?.reasons,).toEqual([],);
            const outputLine = red?.reasons.find((reason,) => reason.startsWith('whole output: ',),);
            expect(outputLine,).toBeDefined();
            if (outputLine === undefined) throw new Error('the whole output path was not printed',);
            const outputPath = resolvePath(fixture.path, outputLine.slice('whole output: '.length,),);
            expect(await readFile(outputPath, 'utf8',),).toContain('the line that says why the stand-in check went red',);
            expect(ran,).toEqual(['stand-in-green', 'stand-in-red',],);
          },
        },),
        it({
          name: 'marks a check whose program cannot start and still runs its neighbours',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-cannot-start-',),);
            const results = await runQuickChecks({
              checks: [
                standInCheckOf({
                  name: 'cannot-start',
                  reads: ['package/a/b/',],
                  command: ['node', 'stand-in-missing',],
                },),
                standInCheckOf({
                  name: 'green',
                  reads: ['package/a/b/',],
                  command: ['node', 'stand-in-green',],
                },),
              ],
              change: changeOf(['package/a/b/src/index.ts',],),
              root: fixture.path,
              runProgram: async (request: RunProgramRequest,): Promise<QuickCheckProgramResult> => {
                if (request.args.includes('stand-in-missing',)) {
                  return {
                    status: NOT_FOUND_STATUS,
                    stdout: '',
                    stderr: '',
                    startErrorCode: 'ENOENT',
                  };
                }
                return {
                  status: SUCCESS_STATUS,
                  stdout: '',
                  stderr: '',
                };
              },
            },);
            const missing = results.results.find((result,) => result.name === 'cannot-start',);
            expect(missing?.status,).toBe('cannot-start',);
            expect(missing?.reasons.join('\n',),).toContain('ENOENT',);
            expect(missing?.reasons.join('\n',),).toContain('stand-in-missing',);
            expect(results.results.find((result,) => result.name === 'green',)?.status,).toBe('passed',);
            expect(results.failed,).toBe(true,);
          },
        },),
        it({
          name: 'says in plain words when the computer refused to start a check program (EAGAIN)',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-start-refused-',),);
            const results = await runQuickChecks({
              checks: [
                standInCheckOf({
                  name: 'refused',
                  reads: ['package/a/b/',],
                  command: ['node', 'stand-in-refused',],
                },),
              ],
              change: changeOf(['package/a/b/src/index.ts',],),
              root: fixture.path,
              runProgram: async (): Promise<QuickCheckProgramResult> => ({
                status: NOT_FOUND_STATUS,
                stdout: '',
                stderr: '',
                startErrorCode: 'EAGAIN',
              }),
            },);
            const refused = results.results.find((result,) => result.name === 'refused',);
            expect(refused?.reasons.join('\n',),).toContain('$ node stand-in-refused',);
            expect(refused?.reasons.join('\n',),).toContain('the computer refused to start another program (EAGAIN)',);
          },
        },),
        it({
          name: 'starts two node checks before either ends',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-node-overlap-',),);
            const events: string[] = [];
            const firstStarted = Promise.withResolvers<void>();
            const run = runQuickChecks({
              checks: [
                standInCheckOf({
                  name: 'first',
                  reads: ['package/a/b/',],
                  command: ['node', 'stand-in-a',],
                },),
                standInCheckOf({
                  name: 'second',
                  reads: ['package/a/b/',],
                  command: ['node', 'stand-in-b',],
                },),
              ],
              change: changeOf(['package/a/b/src/index.ts',],),
              root: fixture.path,
              runProgram: async (request: RunProgramRequest,): Promise<QuickCheckProgramResult> => {
                const name = request.args[0] ?? '';
                events.push(`start ${name}`,);
                if (name === 'stand-in-a') await firstStarted.promise;
                if (name === 'stand-in-b') firstStarted.resolve();
                events.push(`end ${name}`,);
                return {
                  status: SUCCESS_STATUS,
                  stdout: '',
                  stderr: '',
                };
              },
            },);
            const deadline = new Promise<never>(function deadlineOf(_resolve, reject,) {
              const timer = setTimeout(function stopWaiting() {
                reject(new Error('the first node check never saw the second start',),);
              }, OVERLAP_DEADLINE_MILLISECONDS,);
              timer.unref();
            },);
            const results = await Promise.race([run, deadline,],);
            expect(results.failed,).toBe(false,);
            expect(events.slice(0, 2,),).toEqual(['start stand-in-a', 'start stand-in-b',],);
            expect(events,).toContain('end stand-in-b',);
            expect(events,).toContain('end stand-in-a',);
          },
        },),
        it({
          name: 'runs pants commands one after another, with one build of all that the checks read first',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-pants-chain-',),);
            const events: string[] = [];
            const results = await runQuickChecks({
              checks: [
                {
                  ...standInCheckOf({
                    name: 'needs-build',
                    reads: ['package/a/b/',],
                    command: ['node', 'stand-in-needs-build',],
                  },),
                  buildsFirst: '//package/a/b:build',
                },
                {
                  ...standInCheckOf({
                    name: 'needs-another-build',
                    reads: ['package/a/b/',],
                    command: ['node', 'stand-in-needs-another-build',],
                  },),
                  buildsFirst: '//package/c/d:build',
                },
                {
                  ...standInCheckOf({
                    name: 'not-called-for',
                    reads: ['package/e/f/',],
                    command: ['node', 'stand-in-not-called-for',],
                  },),
                  buildsFirst: '//package/e/f:build',
                },
                standInCheckOf({
                  name: 'pants-one',
                  reads: ['package/a/b/',],
                  command: ['pants', 'one',],
                },),
                standInCheckOf({
                  name: 'pants-two',
                  reads: ['package/a/b/',],
                  command: ['pants', 'two',],
                },),
              ],
              change: changeOf(['package/a/b/src/index.ts',],),
              root: fixture.path,
              runProgram: async (request: RunProgramRequest,): Promise<QuickCheckProgramResult> => {
                const targets = request.args.filter(function isTarget(word,): boolean {
                  return word.startsWith('//',);
                },);
                const word = (targets.length > 0) ? `build of ${targets.join(' ',)}` : request.args[0] ?? '';
                events.push(`start ${word}`,);
                // A build takes longer than it takes to start every other command.
                if (targets.length > 0) await setImmediate();
                events.push(`end ${word}`,);
                return {
                  status: SUCCESS_STATUS,
                  stdout: '',
                  stderr: '',
                };
              },
            },);
            expect(results.failed,).toBe(false,);
            expect(events.slice(0, 2,),).toEqual([
              'start build of //package/a/b:build //package/c/d:build',
              'end build of //package/a/b:build //package/c/d:build',
            ],);
            expect(events,).toContain('start stand-in-needs-build',);
            expect(events,).toContain('start stand-in-needs-another-build',);
            expect(events.indexOf('end one',),).toBeLessThan(events.indexOf('start two',),);
          },
        },),
      ],
    },),

    //endregion Running and reporting the checks
  ],
},);
