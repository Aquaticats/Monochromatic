/**
 Cases for the proof a release takes from the push checks: which run proves a commit, when a release waits and when it
 is refused. The step program runs as the release workflow starts it, in clones of a throwaway repository whose commits
 are real ones, made with the standing Git in the shared fixture environment; only the Actions API is a stand-in.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  mkdtemp,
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
  CHECK_CATALOGUE,
  recordStepNameOf,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  createStepFixture,
  type StepFixture,
} from './github-actions-step-fixture.ts';

//region A throwaway repository

/**
 A crate's test target, as a `BUILD` file declares it.
 */
const CRATE_TEST = 'run_shell_command(\n    name="test",\n    command="cargo nextest run",\n)\n';

/**
 One crate's files: its test target and a manifest with path entries.

 @param folder - the crate folder

 @param paths - its `path =` entries, each relative to the folder

 @returns the files by path

 @example
 ```ts
 crate({ folder: 'package/a/core-rust', paths: [] });
 ```
 */
function crate({
  folder,
  paths,
}: {
  readonly folder: string;
  readonly paths: readonly string[];
},): Readonly<Record<string, string>> {
  /**
   One entry per path.
   */
  const entries = paths.map(function entry(
    path: string,
    index: number,
  ): string {
    return `dependency-${String(index,)} = { path = "${path}" }\n`;
  },)
    .join('',);
  return {
    [`${folder}/BUILD`]: CRATE_TEST,
    [`${folder}/Cargo.toml`]: `[package]\nname = "stand-in"\n\n[dependencies]\n${entries}`,
  };
}

/**
 The files of the released commit: both products, a crate the player is built from and one neither is.
 */
const RELEASED_FILES: Readonly<Record<string, string>> = {
  'BUILD': '',
  ...crate({
    folder: 'package/ide/app',
    paths: [],
  },),
  ...crate({
    folder: 'package/music-player/desktop-app',
    paths: ['../../shared/core-rust',],
  },),
  'package/music-player/android-app/rust/Cargo.toml': '[package]\nname = "android"\n\n[dependencies]\nsearch-core = { path = "../../search-core" }\n',
  ...crate({
    folder: 'package/music-player/search-core',
    paths: [],
  },),
  ...crate({
    folder: 'package/shared/core-rust',
    paths: [],
  },),
  ...crate({
    folder: 'package/other/core-rust',
    paths: [],
  },),
};

/**
 Runs one Git command in a folder and answers what it wrote.

 @param args - its arguments

 @param cwd - the folder

 @returns standard output without its end of line

 @throws Error when Git fails

 @example
 ```ts
 await git({ args: ['status'], cwd: '/repo' });
 ```
 */
async function git({
  args,
  cwd,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
},): Promise<string> {
  /**
   The running program.
   */
  const child = spawn(
    standingGitProgram,
    [
      '-c',
      'user.name=stand-in',
      '-c',
      'user.email=stand-in@example.invalid',
      ...args,
    ],
    {
      cwd,
      env: fixtureGitEnvironment(),
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  const [stdout, stderr, ended,] = await Promise.all([
    readText(child.stdout,),
    readText(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  if (Number(ended[0],) !== 0)
    throw new Error(`git ${args.join(' ',)} failed: ${stderr}`,);
  return stdout.trim();
}

/**
 Writes files into a repository and commits them.

 @param root - the repository

 @param files - the files by path

 @returns the new commit

 @example
 ```ts
 await commit({ root: '/repo', files: { 'a.txt': 'a' } });
 ```
 */
async function commit({
  root,
  files,
}: {
  readonly root: string;
  readonly files: Readonly<Record<string, string>>;
},): Promise<string> {
  await Promise.all(Object.entries(files,)
    .map(async function written([path, text,],) {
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
    },),);
  await git({
    args: [
      'add',
      '--',
      ...Object.keys(files,),
    ],
    cwd: root,
  },);
  await git({
    args: [
      'commit',
      '--quiet',
      '--message=stand-in',
    ],
    cwd: root,
  },);
  return git({
    args: [
      'rev-parse',
      'HEAD',
    ],
    cwd: root,
  },);
}

/**
 A throwaway origin whose `main` holds the released commit, a push that changes no crate of a product, and one that
 changes a crate the player is built from.

 @param releasedFiles - the files of the released commit

 @returns the folder, the three commits and a way to remove it

 @example
 ```ts
 await using origin = await originRepository();
 ```
 */
async function originRepository(releasedFiles: Readonly<Record<string, string>> = RELEASED_FILES,): Promise<{
  readonly root: string;
  readonly released: string;
  readonly unrelated: string;
  readonly product: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  const root = await mkdtemp(join(
    scratchRoot(),
    'release-proof-',
  ),);
  await git({
    args: [
      'init',
      '--quiet',
      '--initial-branch=main',
    ],
    cwd: root,
  },);
  // A server that answers a fetch of any commit it holds, as GitHub does.
  await git({
    args: [
      'config',
      'uploadpack.allowAnySHA1InWant',
      'true',
    ],
    cwd: root,
  },);
  const released = await commit({
    root,
    files: releasedFiles,
  },);
  const unrelated = await commit({
    root,
    files: { 'package/other/core-rust/src/lib.rs': '// stand-in\n', },
  },);
  const product = await commit({
    root,
    files: { 'package/shared/core-rust/src/lib.rs': '// stand-in\n', },
  },);
  return {
    root,
    released,
    unrelated,
    product,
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

//endregion A throwaway repository

//region Stand-in answers

/**
 The name of the record step a run holds for one check, as the workflow writes it.

 @param checkId - the check

 @param tokens - what follows the marker

 @returns the step's name

 @example
 ```ts
 recordName({ checkId: 'rust-tests', tokens: 'state=0' });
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
  return [
    recordStepNameOf({ check, },),
    tokens,
  ].join(' ',)
    .trim();
}

/**
 The record steps of a run that passed everything either product needs.
 */
const ALL_PASSED: readonly string[] = [
  recordName({ checkId: 'rust-tests', tokens: 'state=0', },),
  recordName({ checkId: 'music-player-android-app', tokens: '', },),
];

/**
 One run a stand-in lists.
 */
type StandInRun = {
  readonly id: number;
  readonly head: string;
  readonly status?: string;
  readonly conclusion?: string;
  readonly created?: string;
  readonly steps: readonly string[];
};

/**
 A stand-in `gh`: the run list and each run's jobs from `STAND_IN_LOOKS`, one entry per look and the last one again,
 and every comparison as `ahead`.
 */
const STAND_IN_GH = `
const { existsSync, readFileSync, writeFileSync } = await import('node:fs');
const argv = process.argv.slice(2);
const asked = argv[argv.length - 1];
const looks = JSON.parse(process.env.STAND_IN_LOOKS);
const counter = process.env.STAND_IN_COUNTER;
const taken = existsSync(counter) ? Number(readFileSync(counter, 'utf8')) : 0;
const listing = asked.startsWith('repos/made-up/repository/actions/workflows/push-checks.yml/runs?');
// A look begins with the list's first page.
const page = listing ? Number(/&page=([0-9]+)/.exec(asked)[1]) : 0;
if (page === 1) writeFileSync(counter, String(taken + 1));
const runs = looks[Math.min(page === 1 ? taken : taken - 1, looks.length - 1)];
const jobs = /^repos\\/made-up\\/repository\\/actions\\/runs\\/([0-9]+)\\/jobs/.exec(asked);
if (listing) {
  process.stdout.write(JSON.stringify({ workflow_runs: runs.slice((page - 1) * 100, page * 100).map((run) => ({ id: run.id, head_sha: run.head, head_branch: 'main', event: 'push', path: '.github/workflows/push-checks.yml', status: run.status ?? 'completed', conclusion: run.conclusion ?? 'success', html_url: 'https://example.invalid/runs/' + run.id, created_at: run.created ?? new Date().toISOString() })) }));
} else if (jobs !== null) {
  const run = runs.find((candidate) => String(candidate.id) === jobs[1]);
  process.stdout.write(JSON.stringify({ jobs: [{ steps: run.steps.map((name) => ({ name, conclusion: 'success' })) }] }));
} else if (asked.startsWith('repos/made-up/repository/compare/')) {
  process.stdout.write(JSON.stringify({ status: 'ahead' }));
} else {
  process.stderr.write('not stood in: ' + asked);
  process.exit(1);
}
`;

/**
 The step program as the workflows start it.
 */
const PROOF_PROGRAM = fileURLToPath(new URL(
  'product-release-proof.ts',
  import.meta.url,
),);

/**
 Clones the origin as a runner checks it out, at the released commit.

 @param fixture - the disposable runner

 @param origin - the origin's folder

 @param released - the commit to check out

 @param shallow - whether the clone holds that commit alone

 @returns the clone's folder

 @example
 ```ts
 await checkout({ fixture, origin, released, shallow: true });
 ```
 */
async function checkout({
  fixture,
  origin,
  released,
  shallow,
}: {
  readonly fixture: StepFixture;
  readonly origin: string;
  readonly released: string;
  readonly shallow: boolean;
},): Promise<string> {
  const clone = join(
    fixture.root,
    shallow ? 'shallow' : 'full',
  );
  await git({
    args: [
      'init',
      '--quiet',
      clone,
    ],
    cwd: fixture.root,
  },);
  await git({
    args: [
      'remote',
      'add',
      'origin',
      pathToFileURL(origin,).href,
    ],
    cwd: clone,
  },);
  await git({
    args: [
      'fetch',
      '--quiet',
      ...(shallow ? ['--depth=1',] : []),
      'origin',
      released,
    ],
    cwd: clone,
  },);
  await git({
    args: [
      'checkout',
      '--quiet',
      released,
    ],
    cwd: clone,
  },);
  await fixture.writeProgram({
    name: 'gh',
    source: STAND_IN_GH,
  },);
  return clone;
}

/**
 Runs the proof step once over a checkout.

 @param fixture - the disposable runner

 @param clone - the checkout

 @param released - the released commit

 @param looks - the runs each look lists

 @param product - the product released

 @param dryRun - whether it is a dry run

 @param waitMinutes - how long a real one waits

 @returns the status, what it printed and its outputs

 @example
 ```ts
 await prove({ fixture, clone, released, looks: [[]], product: 'ide', dryRun: 'false', waitMinutes: '0' });
 ```
 */
async function prove({
  fixture,
  clone,
  released,
  looks,
  product = 'music-player',
  dryRun = 'false',
  waitMinutes = '0',
}: {
  readonly fixture: StepFixture;
  readonly clone: string;
  readonly released: string;
  readonly looks: readonly (readonly StandInRun[])[];
  readonly product?: string;
  readonly dryRun?: string;
  readonly waitMinutes?: string;
},): Promise<{
  readonly status: Awaited<ReturnType<StepFixture['run']>>['status'];
  readonly said: string;
  readonly output: string;
}> {
  const run = await fixture.run({
    command: [
      process.execPath,
      PROOF_PROGRAM,
    ],
    cwd: clone,
    env: {
      GITHUB_REPOSITORY: 'made-up/repository',
      RELEASED_PRODUCT: product,
      RELEASE_COMMIT: released,
      DRY_RUN: dryRun,
      WAIT_MINUTES: waitMinutes,
      POLL_SECONDS: '1',
      STAND_IN_LOOKS: JSON.stringify(looks,),
      STAND_IN_COUNTER: join(
        fixture.runnerTemp,
        `looks-${crypto.randomUUID()}`,
      ),
    },
  },);
  return {
    status: run.status,
    said: `${run.stdout}${run.stderr}`,
    output: run.githubOutput,
  };
}

/**
 The outputs of a proof by one run.

 @param id - the run

 @param head - the commit it tested

 @returns the outputs' text

 @example
 ```ts
 provenBy({ id: 1, head: 'abc' });
 ```
 */
function provenBy({
  id,
  head,
}: {
  readonly id: number;
  readonly head: string;
},): string {
  return `proof-url=https://example.invalid/runs/${String(id,)}\nproof-commit=${head}\n`;
}

//endregion Stand-in answers

await describe({
  name: 'product-release-proof.ts',
  children: [
    describe({
      name: 'proves',
      children: [
        it({
          name: 'by the run of the released commit, naming the crates the product is built from',
          fn: async () => {
            await using fixture = await createStepFixture();
            await using origin = await originRepository();
            const clone = await checkout({
              fixture,
              origin: origin.root,
              released: origin.released,
              shallow: false,
            },);
            const proof = await prove({
              fixture,
              clone,
              released: origin.released,
              looks: [[{
                id: 1,
                head: origin.released,
                steps: ALL_PASSED,
              },],],
            },);
            expect(proof.status,).toBe(0,);
            expect(proof.output,).toBe(provenBy({
              id: 1,
              head: origin.released,
            },),);
            expect(proof.said,).toContain('the Rust tests of package/music-player/desktop-app package/music-player/search-core package/shared/core-rust; and music-player-android-app.',);
          },
        },),
        it({
          name: 'by a later run when the run of the commit was replaced and nothing its suites read changed since',
          fn: async () => {
            await using fixture = await createStepFixture();
            await using origin = await originRepository();
            const clone = await checkout({
              fixture,
              origin: origin.root,
              released: origin.released,
              shallow: false,
            },);
            const proof = await prove({
              fixture,
              clone,
              released: origin.released,
              looks: [[
                {
                  id: 2,
                  head: origin.unrelated,
                  steps: ALL_PASSED,
                },
                {
                  id: 1,
                  head: origin.released,
                  conclusion: 'cancelled',
                  steps: [],
                },
              ],],
            },);
            expect(proof.output,).toBe(provenBy({
              id: 2,
              head: origin.unrelated,
            },),);
          },
        },),
        it({
          name: 'after waiting for a run under way, and pauses between the looks',
          fn: async () => {
            await using fixture = await createStepFixture();
            await using origin = await originRepository();
            const clone = await checkout({
              fixture,
              origin: origin.root,
              released: origin.released,
              shallow: false,
            },);
            const started = Date.now();
            const proof = await prove({
              fixture,
              clone,
              released: origin.released,
              waitMinutes: '5',
              looks: [
                [{
                  id: 1,
                  head: origin.released,
                  status: 'in_progress',
                  steps: [recordName({ checkId: 'rust-tests', tokens: `state=0 passed=${'b'.repeat(40,)}`, },),],
                },],
                [{
                  id: 1,
                  head: origin.released,
                  status: 'in_progress',
                  steps: ALL_PASSED,
                },],
              ],
            },);
            expect((Date.now() - started) >= 1_000,).toBe(true,);
            expect(proof.said,).toContain('Waiting: ',);
            expect(proof.output,).toBe(provenBy({
              id: 1,
              head: origin.released,
            },),);
          },
        },),
        it({
          name: 'the IDE without the Android checks, which are the player\'s',
          fn: async () => {
            await using fixture = await createStepFixture();
            await using origin = await originRepository();
            const clone = await checkout({
              fixture,
              origin: origin.root,
              released: origin.released,
              shallow: false,
            },);
            const proof = await prove({
              fixture,
              clone,
              released: origin.released,
              product: 'ide',
              looks: [[{
                id: 1,
                head: origin.released,
                steps: [recordName({ checkId: 'rust-tests', tokens: 'state=1:package/shared/core-rust', },),],
              },],],
            },);
            expect(proof.output,).toBe(provenBy({
              id: 1,
              head: origin.released,
            },),);
          },
        },),
      ],
    },),
    describe({
      name: 'refuses',
      children: [
        it({
          name: 'a crate the product is built from that a run found red, naming it',
          fn: async () => {
            await using fixture = await createStepFixture();
            await using origin = await originRepository();
            const clone = await checkout({
              fixture,
              origin: origin.root,
              released: origin.released,
              shallow: false,
            },);
            const proof = await prove({
              fixture,
              clone,
              released: origin.released,
              looks: [[{
                id: 1,
                head: origin.released,
                status: 'in_progress',
                steps: [recordName({ checkId: 'rust-tests', tokens: 'state=1:package/shared/core-rust', },),],
              },],],
              waitMinutes: '5',
            },);
            expect(proof.status,).toBe(1,);
            expect(proof.output,).toBe('',);
            expect(proof.said,).toContain('package/shared/core-rust: its Rust tests failed',);
          },
        },),
        it({
          name: 'a product built from a crate whose tests another check runs, whose record would not say whether they passed',
          fn: async () => {
            await using fixture = await createStepFixture();
            await using origin = await originRepository({
              ...RELEASED_FILES,
              ...crate({
                folder: 'package/music-player/desktop-app',
                paths: ['../../windows-firewall/rule-core-rust',],
              },),
              ...crate({
                folder: 'package/windows-firewall/rule-core-rust',
                paths: [],
              },),
            },);
            const clone = await checkout({
              fixture,
              origin: origin.root,
              released: origin.released,
              shallow: false,
            },);
            const proof = await prove({
              fixture,
              clone,
              released: origin.released,
              looks: [[{
                id: 1,
                head: origin.released,
                steps: ALL_PASSED,
              },],],
            },);
            expect(proof.status,).toBe(1,);
            expect(proof.said,).toContain('package/windows-firewall/rule-core-rust, whose tests the Rust tests check leaves to another check',);
          },
        },),
        it({
          name: 'a commit whose every run ended without one suite',
          fn: async () => {
            await using fixture = await createStepFixture();
            await using origin = await originRepository();
            const clone = await checkout({
              fixture,
              origin: origin.root,
              released: origin.released,
              shallow: false,
            },);
            const proof = await prove({
              fixture,
              clone,
              released: origin.released,
              waitMinutes: '5',
              looks: [[{
                id: 1,
                head: origin.released,
                conclusion: 'failure',
                steps: [recordName({ checkId: 'rust-tests', tokens: 'state=0', },),],
              },],],
            },);
            expect(proof.status,).toBe(1,);
            expect(proof.said,).toContain('every run that tested it has ended',);
            expect(proof.said,).toContain('music-player-android-app',);
          },
        },),
        it({
          name: 'a commit no run can speak for once main moved on with a change to what it is built from, and a dry run only says so',
          fn: async () => {
            await using fixture = await createStepFixture();
            await using origin = await originRepository();
            const clone = await checkout({
              fixture,
              origin: origin.root,
              released: origin.released,
              shallow: false,
            },);
            const request = {
              fixture,
              clone,
              released: origin.released,
              waitMinutes: '5',
              looks: [[{
                id: 3,
                head: origin.product,
                steps: ALL_PASSED,
              },],],
            };
            const [real, dry,] = await Promise.all([
              prove(request,),
              prove({
                ...request,
                dryRun: 'true',
              },),
            ],);
            expect(real.status,).toBe(1,);
            expect(real.said,).toContain('with changes to package/music-player/desktop-app, package/shared/core-rust',);
            expect(dry.status,).toBe(0,);
            expect(dry.said,).toContain('a real release would be refused',);
            expect(dry.output,).toBe('proof-url=\nproof-commit=\n',);
          },
        },),
        it({
          name: 'once its time is up, saying what to run again',
          fn: async () => {
            await using fixture = await createStepFixture();
            await using origin = await originRepository();
            const clone = await checkout({
              fixture,
              origin: origin.root,
              released: origin.released,
              shallow: false,
            },);
            const proof = await prove({
              fixture,
              clone,
              released: origin.released,
              looks: [[],],
            },);
            expect(proof.status,).toBe(1,);
            expect(proof.said,).toContain('no push run of main that tested',);
            expect(proof.said,).toContain('Re-run the failed jobs',);
          },
        },),
      ],
    },),
    describe({
      name: 'the search',
      children: [
        it({
          name: 'reads further pages of runs until it reaches the released commit, past a page of replaced ones',
          fn: async () => {
            await using fixture = await createStepFixture();
            await using origin = await originRepository();
            const clone = await checkout({
              fixture,
              origin: origin.root,
              released: origin.released,
              shallow: false,
            },);
            // One page of replaced runs, all newer than the run that passed.
            const replaced = Array.from(
              { length: 100, },
              function cancelled(
                _unused,
                index: number,
              ): StandInRun {
                return {
                  id: 100 + index,
                  head: origin.unrelated,
                  conclusion: 'cancelled',
                  steps: [],
                };
              },
            );
            const proof = await prove({
              fixture,
              clone,
              released: origin.released,
              looks: [[
                ...replaced,
                {
                  id: 1,
                  head: origin.released,
                  steps: ALL_PASSED,
                },
              ],],
            },);
            expect(proof.output,).toBe(provenBy({
              id: 1,
              head: origin.released,
            },),);
          },
        },),
        it({
          name: 'waits while a newer run is under way although an older one found a failure',
          fn: async () => {
            await using fixture = await createStepFixture();
            await using origin = await originRepository();
            const clone = await checkout({
              fixture,
              origin: origin.root,
              released: origin.released,
              shallow: false,
            },);
            const proof = await prove({
              fixture,
              clone,
              released: origin.released,
              looks: [[
                {
                  id: 2,
                  head: origin.unrelated,
                  status: 'in_progress',
                  steps: [],
                },
                {
                  id: 1,
                  head: origin.released,
                  steps: [recordName({ checkId: 'rust-tests', tokens: 'state=1:package/shared/core-rust', },),],
                },
              ],],
            },);
            expect(proof.status,).toBe(1,);
            expect(proof.said,).toContain('Still no proof',);
            expect(proof.said,).not
              .toContain('This commit is not released',);
          },
        },),
        it({
          name: 'ends at a run older than the released commit that already differs, and fetches nothing further back',
          fn: async () => {
            await using fixture = await createStepFixture();
            await using origin = await originRepository();
            const clone = await checkout({
              fixture,
              origin: origin.root,
              released: origin.released,
              shallow: false,
            },);
            const proof = await prove({
              fixture,
              clone,
              released: origin.released,
              looks: [[
                {
                  id: 5,
                  head: origin.product,
                  created: '2000-01-02T00:00:00Z',
                  steps: ALL_PASSED,
                },
                // A commit nobody holds: reaching it would fail the fetch.
                {
                  id: 4,
                  head: 'f'.repeat(40,),
                  created: '2000-01-01T00:00:00Z',
                  steps: ALL_PASSED,
                },
              ],],
            },);
            expect(proof.said,).toContain('main has moved past',);
            expect(proof.said,).not
              .toContain('fetching',);
          },
        },),
      ],
    },),
    describe({
      name: 'the fetch of a tested commit',
      children: [
        it({
          name: 'takes it with a depth in a shallow checkout and never gives a whole one a shallow boundary',
          fn: async () => {
            await using fixture = await createStepFixture();
            await using origin = await originRepository();
            const [full, shallow,] = await Promise.all([false, true,].map(async function cloned(isShallow: boolean,) {
              return checkout({
                fixture,
                origin: origin.root,
                released: origin.released,
                shallow: isShallow,
              },);
            },),);
            // The run tested a commit after the released one, which neither checkout holds yet.
            const later = origin.unrelated;
            const proofs = await Promise.all([full, shallow,].map(async function proved(clone,) {
              const proof = await prove({
                fixture,
                clone: clone ?? '',
                released: origin.released,
                looks: [[{
                  id: 4,
                  head: later,
                  steps: ALL_PASSED,
                },],],
              },);
              return [
                // The two runs share the disposable runner's output file, which holds both proofs by now.
                proof.output
                  .includes(provenBy({
                    id: 4,
                    head: later,
                  },),),
                await git({
                  args: [
                    'rev-parse',
                    '--is-shallow-repository',
                  ],
                  cwd: clone ?? '',
                },),
              ];
            },),);
            expect(proofs,).toEqual([
              [true, 'false',],
              [true, 'true',],
            ],);
          },
        },),
      ],
    },),
  ],
},);
