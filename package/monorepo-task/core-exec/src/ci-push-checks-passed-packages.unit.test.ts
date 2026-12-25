/**
 Cases for what the publish to the private registry takes from the push checks: whether each package passed them at a
 commit, read from one run's record steps and the commit's files.

 The commits are real ones of a throwaway repository, made and read with the standing Git in the shared fixture
 environment; only the Actions API is a stand-in. The step programs run as the workflow starts them, in a full clone and
 a shallow one, and leave each as it was: nothing here or there fetches.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { text as readText, } from 'node:stream/consumers';
import { fileURLToPath, pathToFileURL, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  decidePackageTestsCheck,
  packagePushResultsOf,
  pushRunFor,
  testedPackagesOf,
  type PackagePushResult,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import {
  CHECK_CATALOGUE,
  recordStepNameOf,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  createStepFixture,
  type StepFixture,
} from './github-actions-step-fixture.ts';

//region A throwaway repository and stand-in answers

/**
 A unit test target of a generated `BUILD` file.
 */
const TEST_TARGET = 'adhoc_tool(\n    name="test.unit",\n)\n';

/**
 A type check target of a generated `BUILD` file, which names the compiler's wrapper as the generated script does.
 */
const TYPE_CHECK_TARGET = 'adhoc_tool(\n    name="lint.types",\n    args=["-e", "run(\'tsrs-filter\')"],\n)\n';

/**
 The files of the first commit: a package of each kind the check tells apart.
 */
const FIRST_FILES: Readonly<Record<string, string>> = {
  'BUILD': '',
  'package/a/clear/BUILD': `${TYPE_CHECK_TARGET}${TEST_TARGET}`,
  'package/a/clear/package.json': '{"name":"@made-up/a-clear","version":"1.0.0"}',
  'package/a/broken/BUILD': `${TYPE_CHECK_TARGET}${TEST_TARGET}`,
  'package/a/broken/package.json': '{"name":"@made-up/a-broken","version":"1.0.0"}',
  'package/a/typed/BUILD': TYPE_CHECK_TARGET,
  'package/a/typed/package.json': '{"name":"@made-up/a-typed","version":"1.0.0"}',
  'package/a/bare/package.json': '{"name":"@made-up/a-bare","version":"1.0.0"}',
  'package/logger/core/BUILD': `${TYPE_CHECK_TARGET}${TEST_TARGET}`,
  'package/logger/core/package.json': '{"name":"@made-up/logger-core","version":"1.0.0"}',
  'unit_test_exempt_packages.json': '{"package/a/typed":{"own-tests":"stand-in excuse"}}',
};

/**
 Runs one Git command in a fixture's folder and answers what it wrote.

 @param args - its arguments

 @param cwd - the folder

 @returns its status and standard output

 @example
 ```ts
 await ranGit({ args: ['status'], cwd: '/repo' });
 ```
 */
async function ranGit({
  args,
  cwd,
  input = '',
}: {
  readonly args: readonly string[];
  readonly cwd: string;
  readonly input?: string;
},): Promise<{
  readonly code: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   The running program.
   */
  const child = spawn(
    standingGitProgram,
    [...args,],
    {
      cwd,
      env: fixtureGitEnvironment(),
      stdio: [
        // A command given nothing may end before it reads, and writing to it then would fail on a closed pipe.
        input === '' ? 'ignore' : 'pipe',
        'pipe',
        'pipe',
      ],
    },
  );
  child.stdin
    ?.end(input,);
  if ((child.stdout === null) || (child.stderr === null))
    throw new Error('git started without its output streams',);
  const [stdout, stderr, ended,] = await Promise.all([
    readText(child.stdout,),
    readText(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  return {
    code: Number(ended[0],),
    stdout,
    stderr,
  };
}

/**
 A throwaway repository with the given commits, removed on scope exit.

 @param commits - the files each commit writes, in order

 @returns the folder, the commits' names and a way to remove it

 @example
 ```ts
 await using repository = await repositoryOf([FIRST_FILES]);
 ```
 */
async function repositoryOf(commits: readonly Readonly<Record<string, string>>[],): Promise<{
  readonly root: string;
  readonly heads: readonly string[];
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  const root = await mkdtemp(join(
    scratchRoot(),
    'passed-packages-',
  ),);
  const git = async (...args: readonly string[]): Promise<string> => {
    const answer = await ranGit({
      args: [
        '-c',
        'user.name=stand-in',
        '-c',
        'user.email=stand-in@example.invalid',
        ...args,
      ],
      cwd: root,
    },);
    if (answer.code !== 0)
      throw new Error(`git ${args.join(' ',)} failed: ${answer.stderr}`,);
    return answer.stdout
      .trim();
  };
  await git(
    'init',
    '--quiet',
    '--initial-branch=main',
  );
  const heads: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- each commit builds on the one before it. */
  // The checkout ends one push later than the commits asked for, as the publish job's checkout of `main` does, so
  // their files are read from Git and not from the folder.
  for (const files of [
    ...commits,
    { 'a-later-push.txt': 'stand-in\n', },
  ]) {
    for (const [path, text,] of Object.entries(files,)) {
      await mkdir(
        join(
          root,
          dirname(path,),
        ),
        { recursive: true, },
      );
      await writeFile(
        join(
          root,
          path,
        ),
        text,
      );
    }
    await git(
      'add',
      '--',
      ...Object.keys(files,),
    );
    await git(
      'commit',
      '--quiet',
      '--message=stand-in',
    );
    heads.push(await git(
      'rev-parse',
      'HEAD',
    ),);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return {
    root,
    heads: heads.slice(
      0,
      commits.length,
    ),
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        root,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 The name of the record step a run holds for one check, as the workflow writes it.

 @param checkId - the check

 @param tokens - what follows the marker

 @returns the step's name

 @example
 ```ts
 recordName({ checkId: 'package-tests', tokens: 'state=0' });
 ```
 */
function recordName({
  checkId,
  tokens,
}: {
  readonly checkId: string;
  readonly tokens: string;
},): string {
  const check = CHECK_CATALOGUE.find(function hasId(candidate,) {
    return candidate.id === checkId;
  },);
  if (check === undefined)
    throw new Error(`no check ${checkId}`,);
  return `${recordStepNameOf({ check, },)} ${tokens}`.trim();
}

/**
 What the push checks of one run say, with the run's record steps given.

 @param root - the throwaway repository

 @param head - the commit the run tested

 @param steps - names of the record steps that passed

 @returns each package folder's result, as `verdict reason` or with why it is untested

 @example
 ```ts
 await resultsOf({ root, head, steps: [] });
 ```
 */
async function resultsOf({
  root,
  head,
  steps,
}: {
  readonly root: string;
  readonly head: string;
  readonly steps: readonly string[];
},): Promise<ReadonlyMap<string, PackagePushResult>> {
  const results = await packagePushResultsOf({
    runner: async function standIn({
      program,
      args,
      input = '',
    }: {
      readonly program: string;
      readonly args: readonly string[];
      readonly input?: string;
    },) {
      if (program === 'gh')
        return {
          code: 0,
          stdout: JSON.stringify({ jobs: [{ steps: steps.map(function passed(name,) {
            return {
              name,
              conclusion: 'success',
            };
          },), },], },),
          stderr: '',
        };
      // A fetch with a depth would cut the history every worktree of a repository shares, so the reader may make none.
      if (args[0] === 'fetch')
        throw new Error('the reader must fetch nothing',);
      return await ranGit({
        args,
        cwd: root,
        input,
      },);
    },
    repository: 'made-up/repository',
    run: {
      id: 1,
      headSha: head,
    },
    tree: head,
    attempts: 1,
  },);
  return new Map(results.map(function byFolder(result,) {
    return [
      result.folder,
      result,
    ] as const;
  },),);
}

/**
 Each folder's verdict.

 @param results - the results by folder

 @returns verdicts by folder

 @example
 ```ts
 verdictsOf(new Map());
 ```
 */
function verdictsOf(results: ReadonlyMap<string, PackagePushResult>,): Readonly<Record<string, string>> {
  return Object.fromEntries([...results.values(),].map(function toPair(result,) {
    return [
      result.folder,
      result.verdict,
    ];
  },),);
}

/**
 A runner whose every API read answers with one value.

 @param answer - the value

 @returns the runner

 @example
 ```ts
 answering({ id: 1 });
 ```
 */
function answering(answer: unknown,) {
  return async function standIn() {
    return {
      code: 0,
      stdout: JSON.stringify(answer,),
      stderr: '',
    };
  };
}

/**
 A push run of the push checks on `main`, as the API answers it.
 */
const PUSH_RUN = {
  id: 7,
  head_sha: 'a'.repeat(40,),
  head_branch: 'main',
  event: 'push',
  path: '.github/workflows/push-checks.yml',
  conclusion: 'failure',
};

/**
 A stand-in `gh` that answers the two reads of run 7 from the variables the case gives it.
 */
const STAND_IN_GH = `
const argv = process.argv.slice(2);
const asked = argv[argv.length - 1];
if (asked === 'repos/made-up/repository/actions/runs/7') {
  process.stdout.write(JSON.stringify({ id: 7, head_sha: process.env.STAND_IN_HEAD, head_branch: 'main', event: 'push', path: '.github/workflows/push-checks.yml' }));
} else if (asked.startsWith('repos/made-up/repository/actions/runs/7/jobs')) {
  const steps = JSON.parse(process.env.STAND_IN_STEPS).map((name) => ({ name, conclusion: 'success' }));
  process.stdout.write(JSON.stringify({ jobs: [{ steps }] }));
} else {
  process.stderr.write('not stood in: ' + asked);
  process.exit(1);
}
`;

/**
 The step programs as the workflow starts them.
 */
const [RUN_TO_PUBLISH, PASSED_PACKAGES,] = [
  'ci-push-checks-run-to-publish.ts',
  'ci-push-checks-passed-packages.ts',
].map(function programPath(name,) {
  return fileURLToPath(new URL(name, import.meta.url,),);
},);

/**
 Runs one command of the disposable runner and fails the case when it fails.

 @param fixture - the runner

 @param command - the program and its arguments

 @param cwd - the folder

 @param env - more variables

 @returns what the command left

 @example
 ```ts
 await ranStep({ fixture, command: ['git', 'status'], cwd: '/repo', env: {} });
 ```
 */
async function ranStep({
  fixture,
  command,
  cwd,
  env = {},
}: {
  readonly fixture: StepFixture;
  readonly command: readonly string[];
  readonly cwd: string;
  readonly env?: Readonly<Record<string, string>>;
},) {
  const run = await fixture.run({
    command,
    cwd,
    env,
  },);
  if (run.status !== 0)
    throw new Error(`${command.join(' ',)} ended with ${String(run.status,)}: ${run.stderr}`,);
  return run;
}

/**
 Runs both step programs in a clone of a throwaway repository, as a job that checked the run's commit out would.

 @param depth - clone depth arguments, none for a full clone

 @returns the first step's outputs, the verdict of each folder, and whether the clone is shallow afterwards

 @example
 ```ts
 await stepsInAClone({ depth: ['--depth=1'] });
 ```
 */
async function stepsInAClone({ depth, }: { readonly depth: readonly string[]; },) {
  await using fixture = await createStepFixture();
  await using repository = await repositoryOf([FIRST_FILES,],);
  const clone = join(
    fixture.root,
    'clone',
  );
  await ranStep({
    fixture,
    command: ['git', 'clone', '--quiet', ...depth, pathToFileURL(repository.root,).href, clone,],
    cwd: fixture.root,
  },);
  const head = (await ranStep({
    fixture,
    command: ['git', 'rev-parse', 'HEAD',],
    cwd: clone,
  },)).stdout
    .trim();
  await fixture.writeProgram({
    name: 'gh',
    source: STAND_IN_GH,
  },);
  const env = {
    GITHUB_REPOSITORY: 'made-up/repository',
    CHECKS_RUN_ID: '7',
    STAND_IN_HEAD: head,
    STAND_IN_STEPS: JSON.stringify([
      recordName({ checkId: 'package-tests', tokens: 'state=1:package/a/broken', },),
      recordName({ checkId: 'unit-logger-core', tokens: '', },),
    ],),
  };
  const first = await ranStep({
    fixture,
    command: [process.execPath, RUN_TO_PUBLISH ?? '',],
    cwd: clone,
    env,
  },);
  const resultsFile = join(
    fixture.runnerTemp,
    'results.json',
  );
  await ranStep({
    fixture,
    command: [process.execPath, PASSED_PACKAGES ?? '',],
    cwd: clone,
    env: {
      ...env,
      RESULTS_FILE: resultsFile,
    },
  },);
  const results = JSON.parse(await readFile(
    resultsFile,
    'utf8',
  ),) as readonly PackagePushResult[];
  return {
    output: first.githubOutput,
    head,
    verdicts: verdictsOf(
      new Map(results.map(function byFolder(result,) {
        return [
          result.folder,
          result,
        ] as const;
      },),),
    ),
    shallow: (await ranStep({
      fixture,
      command: ['git', 'rev-parse', '--is-shallow-repository',],
      cwd: clone,
    },)).stdout
      .trim(),
  };
}

//endregion A throwaway repository and stand-in answers

await describe({
  name: '',
  children: [
    describe({
      name: 'the step programs',
      children: [
        it({
          name: 'read the checked-out commit in a full clone and in a shallow one, and leave each as it was',
          fn: async () => {
            const [full, shallow,] = await Promise.all([
              stepsInAClone({ depth: [], },),
              stepsInAClone({ depth: ['--depth=1',], },),
            ],);
            for (const clone of [full, shallow,]) {
              expect(clone.output,).toBe(`run=7\ncommit=${clone.head}\n`,);
              expect(clone.verdicts,).toEqual({
                'package/a/clear': 'passed',
                'package/a/broken': 'red',
                'package/a/typed': 'passed',
                'package/a/bare': 'passed',
                'package/logger/core': 'passed',
              },);
            }
            expect([full.shallow, shallow.shallow,],).toEqual(['false', 'true',],);
          },
        },),
        it({
          name: 'would have been noticed had they fetched with a depth, which turns a full clone shallow',
          fn: async () => {
            await using fixture = await createStepFixture();
            await using repository = await repositoryOf([FIRST_FILES,],);
            const clone = join(
              fixture.root,
              'clone',
            );
            await ranStep({
              fixture,
              command: ['git', 'clone', '--quiet', pathToFileURL(repository.root,).href, clone,],
              cwd: fixture.root,
            },);
            await ranStep({
              fixture,
              command: ['git', 'fetch', '--quiet', '--depth=1', 'origin', 'main',],
              cwd: clone,
            },);
            expect((await ranStep({
              fixture,
              command: ['git', 'rev-parse', '--is-shallow-repository',],
              cwd: clone,
            },)).stdout
              .trim(),).toBe('true',);
          },
        },),
      ],
    },),
    describe({
      name: packagePushResultsOf.name,
      children: [
        it({
          name: 'passes what the package tests record does not name red, and fails what it names, whatever else the run did',
          fn: async () => {
            await using repository = await repositoryOf([FIRST_FILES,],);
            const head = repository.heads[0] ?? '';
            const results = await resultsOf({
              root: repository.root,
              head,
              steps: [
                recordName({ checkId: 'package-tests', tokens: 'state=1:package/a/broken', },),
                recordName({ checkId: 'unit-logger-core', tokens: '', },),
              ],
            },);
            expect(verdictsOf(results,),).toEqual({
              'package/a/clear': 'passed',
              'package/a/broken': 'red',
              'package/a/typed': 'passed',
              'package/a/bare': 'passed',
              'package/logger/core': 'passed',
            },);
            expect(results.get('package/a/bare',)
              ?.untested,).toContain('the push checks run nothing of it',);
            expect(results.get('package/a/typed',)
              ?.untested,).toContain('stand-in excuse',);
            expect(results.get('package/a/clear',)
              ?.untested,).toBe('',);
          },
        },),
        it({
          name: 'asks the check that runs a unit test the package tests leave out, and counts a carried pass only when it names the commit',
          fn: async () => {
            await using repository = await repositoryOf([FIRST_FILES,],);
            const head = repository.heads[0] ?? '';
            const packageTests = recordName({ checkId: 'package-tests', tokens: `state=0 passed=${head}`, },);
            const older = 'b'.repeat(40,);
            const verdictWith = async (tokens: string,): Promise<string> => (await resultsOf({
              root: repository.root,
              head,
              steps: tokens === 'none' ? [packageTests,] : [
                packageTests,
                recordName({ checkId: 'unit-logger-core', tokens, },),
              ],
            },)).get('package/logger/core',)
              ?.verdict
              ?? 'absent';
            expect([
              await verdictWith('none',),
              await verdictWith(`passed=${older}`,),
              await verdictWith(`passed=${head}`,),
            ],).toEqual([
              'unproven',
              'unproven',
              'passed',
            ],);
          },
        },),
        it({
          name: 'asks the browser tests record of a package that holds browser tests, and fails one it names',
          fn: async () => {
            await using repository = await repositoryOf([{
              ...FIRST_FILES,
              'package/a/clear/src/page.browser.test.ts': 'export {};\n',
            },],);
            const head = repository.heads[0] ?? '';
            const packageTests = recordName({ checkId: 'package-tests', tokens: 'state=0', },);
            const verdictWith = async (tokens: string,): Promise<string> => (await resultsOf({
              root: repository.root,
              head,
              steps: tokens === 'none' ? [packageTests,] : [
                packageTests,
                recordName({ checkId: 'browser-tests', tokens, },),
              ],
            },)).get('package/a/clear',)
              ?.verdict
              ?? 'absent';
            expect([
              await verdictWith('none',),
              await verdictWith('state=1:package/a/clear',),
              await verdictWith('state=0',),
            ],).toEqual([
              'unproven',
              'red',
              'passed',
            ],);
          },
        },),
        it({
          name: 'leaves every package the package tests cover without a result when their record names an older commit, as it does while they run',
          fn: async () => {
            await using repository = await repositoryOf([FIRST_FILES,],);
            const results = await resultsOf({
              root: repository.root,
              head: repository.heads[0] ?? '',
              steps: [recordName({ checkId: 'package-tests', tokens: `state=0 passed=${'b'.repeat(40,)}`, },),],
            },);
            expect(results.get('package/a/clear',)
              ?.verdict,).toBe('unproven',);
            expect(results.get('package/a/clear',)
              ?.reason,).toContain('package-tests',);
          },
        },),
        it({
          name: 'loses nothing to a replaced run: the next run tests what the replaced push changed, and its record passes it',
          fn: async () => {
            // The second push changes a package and its run is replaced before it starts; the third changes another file.
            await using repository = await repositoryOf([
              FIRST_FILES,
              { 'package/a/clear/package.json': '{"name":"@made-up/a-clear","version":"1.0.1"}', },
              { 'package/a/broken/README.md': 'stand-in\n', },
            ],);
            const [first = '', , third = '',] = repository.heads;
            const changed = await ranGit({
              args: [
                'diff',
                '--name-only',
                first,
                third,
              ],
              cwd: repository.root,
            },);
            const testable = testedPackagesOf({
              buildFiles: new Map(Object.entries(FIRST_FILES,)
                .filter(function isBuild([path,],) {
                  return path.endsWith('/BUILD',);
                },)
                .map(function byFolder([path, text,],) {
                  return [
                    path.slice(
                      0,
                      -'/BUILD'.length,
                    ),
                    text,
                  ] as const;
                },),),
              tsconfigTexts: new Map(),
              rootBuildText: '',
              otherChecksTasks: [],
              exemptions: [],
            },);
            // The last record is the first commit's, since the replaced run wrote none.
            const decision = await decidePackageTestsCheck({
              record: {
                kind: 'found',
                commit: first,
                state: 'state=0',
              },
              kind: 'push-main',
              requestChanged: {
                start: first,
                paths: new Set(),
              },
              changedPathsFrom: async function changedSince() {
                return {
                  start: first,
                  paths: new Set(changed.stdout
                    .trim()
                    .split('\n',),),
                };
              },
              graph: {
                folderOfName: new Map(),
                declares: new Map(),
              },
              testable,
              headCommit: third,
              textAt: async function noLock() {
                return '';
              },
            },);
            expect(decision.packages
              .split(' ',),).toContain('package/a/clear',);
            const results = await resultsOf({
              root: repository.root,
              head: third,
              steps: [recordName({ checkId: 'package-tests', tokens: 'state=0', },),],
            },);
            expect(results.get('package/a/clear',)
              ?.verdict,).toBe('passed',);
          },
        },),
      ],
    },),
    describe({
      name: pushRunFor.name,
      children: [
        it({
          name: 'takes the named run, the newest kept run of a named commit, and refuses a run that records nothing',
          fn: async () => {
            const request = {
              repository: 'made-up/repository',
              attempts: 1,
            };
            expect(await pushRunFor({
              ...request,
              runner: answering(PUSH_RUN,),
              runId: '7',
              commit: '',
            },),).toEqual({
              id: 7,
              headSha: PUSH_RUN.head_sha,
            },);
            expect(await pushRunFor({
              ...request,
              runner: answering({ workflow_runs: [
                {
                  ...PUSH_RUN,
                  id: 8,
                  conclusion: 'cancelled',
                },
                PUSH_RUN,
              ], },),
              runId: '',
              commit: PUSH_RUN.head_sha,
            },),).toEqual({
              id: 7,
              headSha: PUSH_RUN.head_sha,
            },);
            const refusals = await Promise.all([
              { head_branch: 'feat/x', },
              { event: 'workflow_dispatch', },
              { path: '.github/workflows/other.yml', },
            ].map(async function refused(difference,): Promise<string> {
              try {
                await pushRunFor({
                  ...request,
                  runner: answering({
                    ...PUSH_RUN,
                    ...difference,
                  },),
                  runId: '7',
                  commit: '',
                },);
                return 'taken';
              }
              catch (error) {
                return String(error,);
              }
            },),);
            for (const refusal of refusals)
              expect(refusal,).toContain('is no push run of push-checks.yml on main',);
          },
        },),
      ],
    },),
  ],
},);
