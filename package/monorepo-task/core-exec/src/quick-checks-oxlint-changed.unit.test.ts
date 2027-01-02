/**
 The quick check that runs GitHub's Oxlint package check over the changed TypeScript files, with a stand-in Git, a
 worktree whose links are missing or present, and a stand-in program runner for the report's not-judged status.

 @module
 */

import {
  chmod,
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
import spawn, { SubprocessError, } from 'nano-spawn';

import {
  NOT_JUDGED_STATUS,
  QUICK_CHECKS,
  runQuickChecks,
  selectQuickChecks,
  type Change,
  type QuickCheckProgramResult,
  type RunProgramRequest,
} from '../dist/final/node/quick-checks-testing.mjs';

//region Constants

/**
 The exit status a program ends with when it succeeds.
 */
const SUCCESS_STATUS = 0;

/**
 The base commit the stand-in check compares with, standing for the merge base of `origin/main` and the branch.

 It is a made-up commit identifier, not a real object.
 */
const BASE = '1111111111111111111111111111111111111111';

/**
 The changed TypeScript file the stand-in Git lists.
 */
const CHANGED_TS = 'package/monorepo-task/core-exec/src/quick-checks-running.ts';

/**
 The Markdown file that calls for no Oxlint check.
 */
const MARKDOWN = 'README.md';

/**
 The Oxlint check's name in the quick-checks table.
 */
const OXLINT_CHECK_NAME = 'the Oxlint package check over the changed TypeScript files';

/**
 The quick-check script the Oxlint row runs.
 */
const OXLINT_SCRIPT = 'package/monorepo-task/core-exec/src/quick-checks-oxlint-changed.ts';

/**
 The links a ready worktree holds for the check.
 */
const REQUIRED_LINKS: readonly string[] = [
  'node_modules/.bin/oxlint',
  'node_modules/.bin/rolldown',
  'node_modules/.bin/tsrs',
  'node_modules/.bin/tsrs-lint',
];

/**
 The stand-in Git program: it lists the one changed TypeScript file NUL-terminated.
 */
const STAND_IN_GIT = `#!/bin/sh\nprintf '%s\\0' '${CHANGED_TS}'\n`;

//endregion Constants

//region Stand-ins

/**
 One change whose paths are the given ones.

 @param paths - repository-relative changed paths

 @returns the change the quick-checks selection reads

 @example
 ```ts
 changeOf(['package/monorepo-task/core-exec/src/quick-checks-running.ts']);
 ```
 */
function changeOf(paths: readonly string[],): Change {
  return {
    base: BASE,
    head: '2222222222222222222222222222222222222222',
    paths,
    textsAt: async function noText(asked: readonly string[],) {
      return new Map(asked.map(function entryOf(path: string,): [string, readonly string[]] {
        return [path, ['', '',],];
      },),);
    },
  };
}

/**
 Puts the stand-in Git into one fixture worktree.

 @param root - the fixture worktree root

 @example
 ```ts
 await makeStandInGit(fixture.path);
 ```
 */
async function makeStandInGit(root: string,): Promise<void> {
  const programs = join(
    root,
    'programs',
  );
  await mkdir(programs, { recursive: true, },);
  await writeFile(
    join(programs, 'git',),
    STAND_IN_GIT,
  );
  await chmod(
    join(programs, 'git',),
    0o755,
  );
}

/**
 Runs the quick-check script from source in one fixture worktree.

 @param root - the fixture worktree root

 @returns the exit status and both output streams

 @example
 ```ts
 await runCheckIn(fixture.path);
 ```
 */
async function runCheckIn(root: string,): Promise<{
  readonly status: number;
  readonly output: string;
}> {
  /**
   The folder holding the stand-in Git.
   */
  const programs = join(
    root,
    'programs',
  );
  try {
    const result = await spawn(
      process.execPath,
      [join(import.meta.dirname, 'quick-checks-oxlint-changed.ts',),],
      {
        cwd: root,
        env: {
          PATH: `${programs}:${process.env.PATH ?? '/usr/bin:/bin'}`,
          SINCE: BASE,
        },
      },
    );
    return {
      status: SUCCESS_STATUS,
      output: `${result.stdout}${result.stderr}`,
    };
  }
  catch (error) {
    if (!(error instanceof SubprocessError)) throw error;
    return {
      status: error.exitCode ?? (-1),
      output: `${error.stdout}${error.stderr}`,
    };
  }
}

//endregion Stand-ins

await describe({
  name: '',
  children: [
    describe({
      name: 'the quick-checks table',
      children: [
        it({
          name: 'chooses the Oxlint check for a changed TypeScript file and not for Markdown',
          fn: async () => {
            const withTypeScript = await selectQuickChecks({
              checks: QUICK_CHECKS,
              change: changeOf([CHANGED_TS,],),
            },);
            const withMarkdown = await selectQuickChecks({
              checks: QUICK_CHECKS,
              change: changeOf([MARKDOWN,],),
            },);
            const oxlint = withTypeScript.find(function isOxlint(check,) {
              return check.name === OXLINT_CHECK_NAME;
            },);
            expect(oxlint,).toBeDefined();
            expect(oxlint?.runs,).toContainEqual(['node', OXLINT_SCRIPT,],);
            expect(
              withMarkdown.some(function isOxlint(check,) {
                return check.name === OXLINT_CHECK_NAME;
              },),
            ).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: 'quick-checks-oxlint-changed',
      children: [
        it({
          name: 'says it could not judge when the worktree links are missing',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-oxlint-missing-links-',),);
            await makeStandInGit(fixture.path,);
            const outcome = await runCheckIn(fixture.path,);
            expect(outcome.status,).toBe(NOT_JUDGED_STATUS,);
            expect(outcome.output,).toContain('Oxlint did not judge the changed TypeScript files because node_modules/.bin/oxlint is missing in this worktree',);
            expect(outcome.output,).toContain('GitHub\'s check still looks',);
          },
        },),
        it({
          name: 'reaches the Oxlint package check when the worktree links are ready',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-oxlint-ready-links-',),);
            await makeStandInGit(fixture.path,);
            await Promise.all(REQUIRED_LINKS.map(async function writeLink(link: string,) {
              const full = join(
                fixture.path,
                link,
              );
              await mkdir(dirname(full,), { recursive: true, },);
              await writeFile(full, '',);
            },),);
            const outcome = await runCheckIn(fixture.path,);
            expect(outcome.status,).toBe(SUCCESS_STATUS,);
            expect(outcome.output,).toContain('No changed TypeScript package has an Oxlint task',);
            expect(outcome.output,).not.toContain('Oxlint did not judge',);
          },
        },),
      ],
    },),
    describe({
      name: runQuickChecks.name,
      children: [
        it({
          name: 'reports a not-judged check with its line and does not fail the run',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-not-judged-',),);
            const sentence = 'Oxlint did not judge the changed TypeScript files because node_modules/.bin/oxlint is missing, and GitHub\'s check still looks.';
            const results = await runQuickChecks({
              checks: [{
                name: 'not-judged',
                calledBy: ['package/a/b/',],
                runs: [['node', 'stand-in-not-judged',],],
                notJudgedStatus: NOT_JUDGED_STATUS,
              },],
              change: changeOf(['package/a/b/src/index.ts',],),
              root: fixture.path,
              runProgram: async (request: RunProgramRequest,): Promise<QuickCheckProgramResult> => {
                expect(request.args,).toEqual(['stand-in-not-judged',],);
                return {
                  status: NOT_JUDGED_STATUS,
                  stdout: `${sentence}\n`,
                  stderr: '',
                };
              },
            },);
            const [result] = results.results;
            expect(result?.status,).toBe('not-judged',);
            expect(result?.reasons,).toEqual([sentence,],);
            expect(results.failed,).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
