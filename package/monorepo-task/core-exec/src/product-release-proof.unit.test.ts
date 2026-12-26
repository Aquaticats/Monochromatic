/**
 Cases for the proof a release takes from the push checks: which runs prove a commit, what is started when none will,
 when a release waits and when it is refused, and what becomes of the branch a run is started on. The step programs run as
 the release workflows start them, in clones of a throwaway repository whose commits are real ones, made with the
 standing Git in the shared fixture environment; only the Actions API is a stand-in. The job installs no workspace
 package, so the programs run with Node told to resolve none.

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
  CHECK_CATALOGUE,
  recordEntriesInJobsOf,
  recordStepNameOf,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  createStepFixture,
  type StepFixture,
} from './github-actions-step-fixture.ts';
import { nodeOptionsThatFindNothingInstalled, } from './node-that-finds-nothing-installed-fixture.ts';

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

/**
 The built seam that holds the writer of a leg's record state.
 */
const RUST_TESTS_SEAM = new URL('../dist/final/node/ci-push-checks-rust-tests-testing.mjs', import.meta.url,).href;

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
 The crates the player of the released commit is built from, as a run must have looked at them.
 */
const PLAYER_CRATES: readonly string[] = [
  'package/music-player/desktop-app',
  'package/music-player/search-core',
  'package/shared/core-rust',
];

/**
 The token that names what a manual run looked at.

 @param folders - the folders

 @returns the token

 @example
 ```ts
 looked(['package/a/core-rust']); // 'looked=1:package/a/core-rust'
 ```
 */
function looked(folders: readonly string[],): string {
  return `looked=${String(folders.length,)}:${folders.join(',',)}`;
}

/**
 The record steps of a push run that passed everything either product needs.
 */
const PUSH_PASSED: readonly string[] = [
  recordName({ checkId: 'rust-tests', tokens: 'state=0', },),
  recordName({ checkId: 'music-player-android-app', tokens: '', },),
];

/**
 The record steps of a manual run that looked at the player's crates and passed them and the Android app.
 */
const MANUAL_PASSED: readonly string[] = [
  recordName({ checkId: 'rust-tests', tokens: `state=0 ${looked(PLAYER_CRATES,)}`, },),
  recordName({ checkId: 'music-player-android-app', tokens: '', },),
];

/**
 What a workflow's line starts with that limits a job's or a step's time.
 */
const TIME_LIMIT_KEY = 'timeout-minutes: ';

/**
 The step the push checks' Android job runs when its check ran and did not pass.
 */
const ANDROID_FAILED: string = `failed music-player-android-app ${
  CHECK_CATALOGUE.find(function isAndroid(candidate,) {
    return candidate.id === 'music-player-android-app';
  },)
    ?.marker ?? ''
}`;

/**
 The record step of the Rust tests of a push run that found the shared crate red.
 */
const SHARED_CRATE_RED: string = recordName({
  checkId: 'rust-tests',
  tokens: 'state=1:package/shared/core-rust',
},);

/**
 When an older run of a case was made, and when a newer one was: both before the released commit of a case, which is made
 as the case runs.
 */
const OLDER = '2001-01-01T00:00:00Z';
const NEWER = '2001-01-02T00:00:00Z';

/**
 One run a stand-in lists.
 */
type StandInRun = {
  readonly id: number;
  readonly head?: string;
  readonly status?: string;
  readonly conclusion?: string;
  readonly created?: string;
  readonly steps: readonly string[];
  readonly log?: string;
};

/**
 What the API holds at one look: push runs of `main`, manual runs of the released commit, and the run the release
 started, as it stands then, listed once it was started.
 */
type Look = {
  readonly push?: readonly StandInRun[];
  readonly manual?: readonly StandInRun[];
  readonly started?: StandInRun;
  /**
   Whether the API refuses to create a branch, as it has at some commits.
   */
  readonly refusesBranch?: boolean;
  /**
   Whether the API refuses to cancel a run, as it does one that just ended.
   */
  readonly refusesCancel?: boolean;
  /**
   Whether the API fails to remove a branch.
   */
  readonly failsDelete?: boolean;
  /**
   Whether every read of this look fails.
   */
  readonly failsReads?: boolean;
};

/**
 A stand-in `gh`. Each look takes the next entry of `STAND_IN_LOOKS`, the last one again once they are used up. What
 the step changes is written down in `STAND_IN_FOLDER`: every change in `changes`, the branches in `refs.json`.
 */
const STAND_IN_GH = `
const { appendFileSync, existsSync, readFileSync, writeFileSync } = await import('node:fs');
const argv = process.argv.slice(2);
const method = argv[2];
const path = argv[3];
const fields = Object.fromEntries(argv.slice(4).filter((value, index) => index % 2 === 1).map((field) => [field.slice(0, field.indexOf('=')), field.slice(field.indexOf('=') + 1)]));
const folder = process.env.STAND_IN_FOLDER;
const looks = JSON.parse(process.env.STAND_IN_LOOKS);
const read = (name, otherwise) => existsSync(folder + '/' + name) ? JSON.parse(readFileSync(folder + '/' + name, 'utf8')) : otherwise;
const keep = (name, value) => writeFileSync(folder + '/' + name, JSON.stringify(value));
const next = (name) => { const taken = read(name, 0); keep(name, taken + 1); return looks[Math.min(taken, looks.length - 1)]; };
const answered = (value) => process.stdout.write(JSON.stringify(value));
const run = (entry, extra) => ({ id: entry.id, head_sha: entry.head ?? extra.head, head_branch: extra.branch, event: extra.event, path: '.github/workflows/push-checks.yml', status: entry.status ?? 'completed', conclusion: entry.conclusion ?? 'success', html_url: 'https://example.invalid/runs/' + entry.id, created_at: entry.created ?? new Date().toISOString() });
const refs = read('refs.json', {});
const refused = (message) => { process.stderr.write(message); process.exit(1); };
if (method === 'GET') appendFileSync(folder + '/reads', path + '\\n');
if (method === 'DELETE' && looks[0].failsDelete === true) refused('gh: Server Error (HTTP 502)');
if (method === 'POST' && path.endsWith('/cancel') && looks[0].refusesCancel === true) refused('gh: Cannot cancel a workflow run that is completed. (HTTP 409)');
if (method === 'GET' && looks[Math.min(read('manual-looks', 0), looks.length - 1)].failsReads === true) { if (path.includes('event=workflow_dispatch')) next('manual-looks'); refused('gh: Server Error (HTTP 502)'); }
if (method !== 'GET') appendFileSync(folder + '/changes', JSON.stringify({ method, path, fields }) + '\\n');
if (method === 'POST' && path === 'repos/made-up/repository/git/refs' && looks[0].refusesBranch === true) {
  process.stderr.write('gh: Resource not accessible by integration (HTTP 403)');
  process.exit(1);
} else if (method === 'POST' && path === 'repos/made-up/repository/git/refs') {
  refs[fields.ref.slice('refs/heads/'.length)] = fields.sha;
  keep('refs.json', refs);
} else if (method === 'POST' && path.endsWith('/push-checks.yml/dispatches')) {
  if (refs[fields.ref] === undefined) { process.stderr.write('gh: No ref found for: ' + fields.ref + ' (HTTP 422)'); process.exit(1); }
  keep('started.json', { branch: fields.ref, head: refs[fields.ref] });
} else if (method === 'DELETE') {
  const name = path.slice('repos/made-up/repository/git/refs/heads/'.length);
  if (refs[name] === undefined) { process.stderr.write('gh: Reference does not exist (HTTP 422)'); process.exit(1); }
  delete refs[name];
  keep('refs.json', refs);
} else if (method === 'POST' && path.endsWith('/cancel')) {
} else if (path.includes('event=workflow_dispatch')) {
  const look = next('manual-looks');
  const commit = /head_sha=([0-9a-f]+)/.exec(path)[1];
  const started = read('started.json', null);
  const manual = (look.manual ?? []).map((entry) => run(entry, { head: commit, branch: 'a-branch-of-someone', event: 'workflow_dispatch' }));
  if (started !== null && look.started !== undefined) manual.push(run(look.started, { head: started.head, branch: started.branch, event: 'workflow_dispatch' }));
  answered({ workflow_runs: manual });
} else if (path.includes('event=push')) {
  const page = Number(/&page=([0-9]+)/.exec(path)[1]);
  const look = page === 1 ? next('push-looks') : looks[Math.min(read('push-looks', 1) - 1, looks.length - 1)];
  answered({ workflow_runs: (look.push ?? []).slice((page - 1) * 100, page * 100).map((entry) => run(entry, { head: '', branch: 'main', event: 'push' })) });
} else if (/actions\\/runs\\/[0-9]+\\/jobs/.test(path)) {
  const id = Number(/actions\\/runs\\/([0-9]+)/.exec(path)[1]);
  const look = looks[Math.min(Math.max(read('push-looks', 1), read('manual-looks', 1)) - 1, looks.length - 1)];
  const found = [...(look.push ?? []), ...(look.manual ?? []), ...(look.started === undefined ? [] : [look.started])].find((entry) => entry.id === id);
  answered({ jobs: [{ id: found.id * 10, conclusion: found.conclusion ?? 'success', steps: found.steps.map((name) => ({ name, conclusion: 'success' })) }] });
} else if (/actions\\/jobs\\/[0-9]+\\/logs/.test(path)) {
  // As the newer gh refuses a log with color codes unless told to print it.
  if (!argv.includes('--allow-escape-sequences')) { process.stderr.write('the response contains terminal escape sequences; pass --allow-escape-sequences to output it anyway'); process.exit(1); }
  const job = Number(/actions\\/jobs\\/([0-9]+)/.exec(path)[1]);
  const all = looks.flatMap((look) => [...(look.push ?? []), ...(look.manual ?? []), ...(look.started === undefined ? [] : [look.started])]);
  process.stdout.write(all.find((entry) => entry.id * 10 === job && entry.log !== undefined)?.log ?? '');
} else {
  process.stderr.write('not stood in: ' + method + ' ' + path);
  process.exit(1);
}
`;

/**
 The step programs as the workflows start them.
 */
const [PROOF_PROGRAM, CLEANUP_PROGRAM,] = [
  'product-release-proof.ts',
  'product-release-proof-cleanup.ts',
].map(function programPath(name,) {
  return fileURLToPath(new URL(
    name,
    import.meta.url,
  ),);
},);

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
  shallow = false,
}: {
  readonly fixture: StepFixture;
  readonly origin: string;
  readonly released: string;
  readonly shallow?: boolean;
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
 Runs the proof step over a checkout.

 @param fixture - the disposable runner

 @param clone - the checkout

 @param released - the released commit

 @param looks - what each look finds

 @param product - the product released

 @param waitMinutes - how long it waits

 @returns the status, what it printed, its summary and what it changed

 @example
 ```ts
 await prove({ fixture, clone, released, looks: [{}], product: 'ide', waitMinutes: '0' });
 ```
 */
async function prove({
  fixture,
  clone,
  released,
  looks,
  product = 'music-player',
  waitMinutes = '5',
  pace = {
    POLL_SECONDS: '1',
  },
}: {
  readonly fixture: StepFixture;
  readonly clone: string;
  readonly released: string;
  readonly looks: readonly Look[];
  readonly product?: string;
  readonly waitMinutes?: string;
  /**
   The times a case shortens.
   */
  readonly pace?: Readonly<Record<string, string>>;
},): Promise<{
  readonly status: Awaited<ReturnType<StepFixture['run']>>['status'];
  readonly said: string;
  readonly summary: string;
  readonly changes: string;
  readonly reads: string;
}> {
  /**
   Where the stand-in writes down what was changed.
   */
  const folder = join(
    fixture.runnerTemp,
    `stand-in-${crypto.randomUUID()}`,
  );
  await mkdir(folder,);
  // Empty, so that a run that changes nothing, or reads nothing, leaves a file to read.
  await Promise.all(['changes', 'reads',].map(async function emptied(name: string,): Promise<void> {
    await writeFile(
      join(
        folder,
        name,
      ),
      '',
    );
  },),);
  const run = await fixture.run({
    command: [
      process.execPath,
      PROOF_PROGRAM ?? '',
    ],
    cwd: clone,
    env: {
      // The job that runs the program installs no workspace package.
      NODE_OPTIONS: await nodeOptionsThatFindNothingInstalled(folder,),
      GITHUB_REPOSITORY: 'made-up/repository',
      GITHUB_RUN_ID: '9',
      GITHUB_RUN_ATTEMPT: '1',
      RELEASED_PRODUCT: product,
      RELEASE_COMMIT: released,
      WAIT_MINUTES: waitMinutes,
      ...pace,
      STAND_IN_LOOKS: JSON.stringify(looks,),
      STAND_IN_FOLDER: folder,
    },
  },);
  return {
    status: run.status,
    said: `${run.stdout}${run.stderr}`,
    summary: run.githubSummary,
    changes: await readFile(
      join(
        folder,
        'changes',
      ),
      'utf8',
    ),
    reads: await readFile(
      join(
        folder,
        'reads',
      ),
      'utf8',
    ),
  };
}

/**
 The changes a step made, as the stand-in wrote them down.

 @param written - its file's text

 @returns each change in order

 @example
 ```ts
 changesOf('{"method":"DELETE","path":"p","fields":{}}\n');
 ```
 */
function changesOf(written: string,): readonly { readonly method: string; readonly path: string; readonly fields: unknown; }[] {
  return written
    .split('\n',)
    .filter(function isLine(line: string,): boolean {
      return line !== '';
    },)
    .map(function parsed(line: string,) {
      return JSON.parse(line,) as { readonly method: string; readonly path: string; readonly fields: unknown; };
    },);
}

/**
 A disposable runner with a clone of a throwaway origin at its released commit.

 @param releasedFiles - the files of the released commit

 @returns them, removed together on scope exit

 @example
 ```ts
 await using scene = await sceneOf();
 ```
 */
async function sceneOf(releasedFiles: Readonly<Record<string, string>> = RELEASED_FILES,) {
  const fixture = await createStepFixture();
  const origin = await originRepository(releasedFiles,);
  const clone = await checkout({
    fixture,
    origin: origin.root,
    released: origin.released,
  },);
  return {
    fixture,
    origin,
    clone,
    request: {
      fixture,
      clone,
      released: origin.released,
    },
    async [Symbol.asyncDispose](): Promise<void> {
      await origin[Symbol.asyncDispose]();
      await fixture[Symbol.asyncDispose]();
    },
  };
}

/**
 The line the summary holds for a proving run.

 @param id - the run

 @param head - the commit it tested

 @returns the line

 @example
 ```ts
 provingLine({ id: 1, head: 'abc' });
 ```
 */
function provingLine({
  id,
  head,
}: {
  readonly id: number;
  readonly head: string;
},): string {
  return `- https://example.invalid/runs/${String(id,)} at \`${head}\``;
}

//endregion Stand-in answers

//region A branch to clean up

/**
 What the API is asked to remove.
 */
const MADE_BRANCH_PATH = 'repos/made-up/repository/git/refs/heads/release-proof/music-player/9-1';

/**
 The state an attempt leaves behind: the branch it made with a run on it, and what it wrote down of it.

 @param scene - the disposable runner and its clone

 @param looks - what the API answers

 @param wrote - whether the attempt wrote down a branch

 @returns how to run the cleanup step over it, and what the step changed

 @example
 ```ts
 const attempt = await madeBranchOf({ scene, looks: [{}] });
 await attempt.clean('failure');
 ```
 */
async function madeBranchOf({
  scene,
  looks,
  wrote = true,
}: {
  readonly scene: Awaited<ReturnType<typeof sceneOf>>;
  readonly looks: readonly Look[];
  readonly wrote?: boolean;
},) {
  /**
   Where the stand-in keeps what it holds.
   */
  const folder = join(
    scene.fixture.runnerTemp,
    'cleanup',
  );
  await mkdir(folder,);
  await Promise.all([
    [join(folder, 'refs.json',), JSON.stringify({ 'release-proof/music-player/9-1': scene.origin.released, },),],
    [join(folder, 'started.json',), JSON.stringify({ branch: 'release-proof/music-player/9-1', head: scene.origin.released, },),],
    [join(folder, 'changes',), '',],
    ...(wrote ? [[join(scene.fixture.runnerTemp, 'release-proof-branch',), 'release-proof/music-player/9-1',],] : []),
  ].map(async function written([path, text,],): Promise<void> {
    await writeFile(
      path ?? '',
      text ?? '',
    );
  },),);
  /**
   As for the other program: nothing installed.
   */
  const nodeOptions = await nodeOptionsThatFindNothingInstalled(folder,);
  return {
    async clean(status: string,) {
      return scene.fixture.run({
        command: [
          process.execPath,
          CLEANUP_PROGRAM ?? '',
        ],
        cwd: scene.clone,
        env: {
          NODE_OPTIONS: nodeOptions,
          GITHUB_REPOSITORY: 'made-up/repository',
          RELEASE_COMMIT: scene.origin.released,
          JOB_STATUS: status,
          STAND_IN_LOOKS: JSON.stringify(looks,),
          STAND_IN_FOLDER: folder,
        },
      },);
    },
    async made(): Promise<readonly string[]> {
      return changesOf(await readFile(
        join(
          folder,
          'changes',
        ),
        'utf8',
      ),)
        .map(function asLine(change,): string {
          return `${change.method} ${change.path}`;
        },);
    },
  };
}

//endregion A branch to clean up

//region Reading a release workflow

/**
 One job of a release workflow, as far as the proof matters to it.
 */
type ReleaseJob = {
  readonly name: string;
  /**
   Whether it attests files or creates a release.
   */
  readonly publishes: boolean;
  /**
   Whether it reads the key the released Android app is signed with.
   */
  readonly signs: boolean;
  /**
   Whether it needs the proof job.
   */
  readonly waits: boolean;
};

/**
 The jobs of a workflow: each starts at a line indented by two spaces that ends in a colon, below `jobs:`.

 @param text - the workflow

 @returns each job

 @example
 ```ts
 jobsOfWorkflow('jobs:\n  a:\n    needs: [proof]\n');
 ```
 */
function jobsOfWorkflow(text: string,): readonly ReleaseJob[] {
  /**
   The lines below `jobs:`.
   */
  const lines = text.split('\n',);
  /**
   The ones below the `jobs:` line.
   */
  const below = lines.slice(lines.indexOf('jobs:',) + 1,);
  /**
   Where each job's header stands.
   */
  const starts = below.flatMap(function headerAt(
    line: string,
    at: number,
  ): readonly number[] {
    return line.startsWith('  ',) && (line[2] !== ' ') && (line[2] !== '#') && line.endsWith(':',) ? [at,] : [];
  },);
  return starts.map(function jobAt(
    start: number,
    index: number,
  ): ReleaseJob {
    /**
     The job's own lines.
     */
    const own = below.slice(
      start,
      starts[index + 1],
    );
    /**
     Its list of needed jobs, empty when it names a single one or none.
     */
    const needs = own.find(function isList(line: string,): boolean {
      return line.startsWith('    needs: [',);
    },)
      ?? '';
    /**
     The jobs the list names.
     */
    const listed = needs.slice(
      '    needs: ['.length,
      -1,
    );
    return {
      name: (below[start] ?? '').slice(
        2,
        -1,
      ),
      publishes: own.some(function makes(line: string,): boolean {
        return line.includes('actions/attest-build-provenance',) || line.includes('create-github-pre-release.ts',);
      },),
      signs: own.some(function readsTheKey(line: string,): boolean {
        return line.includes('secrets.MUSIC_PLAYER_KEYSTORE',);
      },),
      waits: listed
        .split(', ',)
        .includes('proof',),
    };
  },);
}

//endregion Reading a release workflow

await describe({
  name: 'product-release-proof.ts',
  children: [
    describe({
      name: 'takes the result the push checks already have',
      children: [
        it({
          name: 'from the push run of the released commit, naming every suite, and starts nothing',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              looks: [{ push: [{ id: 1, head: scene.origin.released, steps: PUSH_PASSED, },], },],
            },);
            expect(proof.status,).toBe(0,);
            expect(proof.said,).toContain(`${PLAYER_CRATES.join(' ',)} music-player-android-app.`,);
            expect(proof.summary,).toContain(provingLine({ id: 1, head: scene.origin.released, },),);
            expect(proof.changes,).toBe('',);
          },
        },),
        it({
          name: 'from an older pass, past a cancelled run whose Android check was not finished',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              looks: [{
                push: [
                  {
                    id: 2,
                    head: scene.origin.released,
                    created: NEWER,
                    conclusion: 'cancelled',
                    steps: [recordName({ checkId: 'music-player-android-app', tokens: `passed=${scene.origin.unrelated} passedAt=978307200`, },),],
                  },
                  { id: 1, head: scene.origin.released, created: OLDER, steps: PUSH_PASSED, },
                ],
              },],
            },);
            expect(proof.status,).toBe(0,);
            expect(proof.summary,).toContain('runs/1',);
          },
        },),
        it({
          name: 'and reads no cancelled run that is older than the pass it takes',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              looks: [{
                push: [
                  { id: 3, head: scene.origin.released, created: NEWER, steps: PUSH_PASSED, },
                  { id: 2, head: scene.origin.released, created: OLDER, conclusion: 'cancelled', steps: [], },
                ],
              },],
            },);
            expect(proof.status,).toBe(0,);
            expect(proof.reads,).toContain('actions/runs/3/jobs',);
            expect(proof.reads,).not
              .toContain('actions/runs/2/jobs',);
          },
        },),
        it({
          name: 'after a read that failed, at the next look',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              looks: [{ failsReads: true, }, { push: [{ id: 1, head: scene.origin.released, steps: PUSH_PASSED, },], },],
            },);
            expect(proof.status,).toBe(0,);
          },
        },),
        it({
          name: 'looking every two minutes unless told otherwise',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              waitMinutes: '0',
              pace: {},
              looks: [{ push: [{ id: 1, head: scene.origin.released, steps: PUSH_PASSED, },], },],
            },);
            expect(proof.said,).toContain('Looking every 120 seconds',);
          },
        },),
        it({
          name: 'from a later push run when the run of the commit was replaced and nothing its suites read changed since',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              looks: [{
                push: [
                  { id: 2, head: scene.origin.unrelated, steps: PUSH_PASSED, },
                  { id: 1, head: scene.origin.released, conclusion: 'cancelled', steps: [], },
                ],
              },],
            },);
            expect(proof.summary,).toContain(provingLine({ id: 2, head: scene.origin.unrelated, },),);
            expect(proof.changes,).toBe('',);
          },
        },),
        it({
          name: 'from a push run under way, which it waits for and does not start beside',
          fn: async () => {
            await using scene = await sceneOf();
            const started = Date.now();
            const proof = await prove({
              ...scene.request,
              looks: [
                {
                  push: [{
                    id: 1,
                    head: scene.origin.released,
                    status: 'in_progress',
                    steps: [recordName({ checkId: 'rust-tests', tokens: `state=0 passed=${'b'.repeat(40,)}`, },),],
                  },],
                },
                { push: [{ id: 1, head: scene.origin.released, status: 'in_progress', steps: PUSH_PASSED, },], },
              ],
            },);
            expect((Date.now() - started) >= 1_000,).toBe(true,);
            expect(proof.said,).toContain('Waiting: https://example.invalid/runs/1 is under way',);
            expect(proof.status,).toBe(0,);
            expect(proof.changes,).toBe('',);
          },
        },),
        it({
          name: 'for the IDE without the Android checks, which are the player\'s',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              product: 'ide',
              looks: [{
                push: [{
                  id: 1,
                  head: scene.origin.released,
                  steps: [recordName({ checkId: 'rust-tests', tokens: 'state=1:package/shared/core-rust', },),],
                },],
              },],
            },);
            expect(proof.status,).toBe(0,);
            expect(proof.changes,).toBe('',);
          },
        },),
        it({
          name: 'behind a page of replaced runs, and ends at an older run that already differs without fetching further',
          fn: async () => {
            await using scene = await sceneOf();
            const replaced = Array.from(
              { length: 100, },
              function cancelled(
                _unused,
                index: number,
              ): StandInRun {
                return { id: 100 + index, head: scene.origin.unrelated, conclusion: 'cancelled', steps: [], };
              },
            );
            const paged = await prove({
              ...scene.request,
              looks: [{ push: [...replaced, { id: 1, head: scene.origin.released, steps: PUSH_PASSED, },], },],
            },);
            expect(paged.summary,).toContain(provingLine({ id: 1, head: scene.origin.released, },),);
            const stopped = await prove({
              ...scene.request,
              waitMinutes: '0',
              looks: [{
                push: [
                  { id: 5, head: scene.origin.product, created: '2000-01-02T00:00:00Z', steps: PUSH_PASSED, },
                  // A commit nobody holds: reaching it would fail the fetch.
                  { id: 4, head: 'f'.repeat(40,), created: '2000-01-01T00:00:00Z', steps: PUSH_PASSED, },
                ],
              },],
            },);
            expect(stopped.said,).toContain('No run passed, and none under way will',);
            expect(stopped.said,).not
              .toContain('could not be read',);
          },
        },),
      ],
    },),
    describe({
      name: 'starts the run that is missing',
      children: [
        it({
          name: 'at once when no run exists, on a branch at the released commit, for every suite, and is proven by it',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              looks: [
                {},
                { started: { id: 7, status: 'in_progress', steps: [], }, },
                { started: { id: 7, steps: MANUAL_PASSED, }, },
              ],
            },);
            expect(proof.status,).toBe(0,);
            expect(proof.summary,).toContain(provingLine({ id: 7, head: scene.origin.released, },),);
            expect(changesOf(proof.changes,),).toEqual([
              {
                method: 'POST',
                path: 'repos/made-up/repository/git/refs',
                fields: { ref: 'refs/heads/release-proof/music-player/9-1', sha: scene.origin.released, },
              },
              {
                method: 'POST',
                path: 'repos/made-up/repository/actions/workflows/push-checks.yml/dispatches',
                fields: {
                  ref: 'release-proof/music-player/9-1',
                  'inputs[checks]': 'rust-tests music-player-android-app',
                  'inputs[packages]': PLAYER_CRATES.join(' ',),
                },
              },
            ],);
          },
        },),
        it({
          name: 'beside a push run that only waits, which a newer push may replace',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              looks: [
                { push: [{ id: 1, head: scene.origin.released, status: 'pending', steps: [], },], },
                { started: { id: 7, steps: MANUAL_PASSED, }, },
              ],
            },);
            expect(proof.changes,).toContain('push-checks.yml/dispatches',);
            expect(proof.summary,).toContain('runs/7',);
          },
        },),
        it({
          name: 'unless GitHub refuses the branch, which refuses the release before any run is started',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              looks: [{ refusesBranch: true, },],
            },);
            expect(proof.status,).toBe(1,);
            expect(proof.said,).toContain('Resource not accessible by integration',);
            expect(proof.said,).toContain(`So the branch release-proof/music-player/9-1 at ${scene.origin.released}`,);
            expect(proof.changes,).not
              .toContain('dispatches',);
          },
        },),
        it({
          name: 'after writing down the branch it is about to make, which the cleanup step reads',
          fn: async () => {
            await using scene = await sceneOf();
            await prove({
              ...scene.request,
              looks: [{ refusesBranch: true, },],
            },);
            expect(await readFile(
              join(
                scene.fixture.runnerTemp,
                'release-proof-branch',
              ),
              'utf8',
            ),).toBe('release-proof/music-player/9-1',);
          },
        },),
        it({
          name: 'for the suites no run passed, and no others',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              looks: [
                { push: [{ id: 1, head: scene.origin.released, steps: [recordName({ checkId: 'music-player-android-app', tokens: '', },),], },], },
                {
                  push: [{ id: 1, head: scene.origin.released, steps: [recordName({ checkId: 'music-player-android-app', tokens: '', },),], },],
                  // Asked for the Rust tests alone, so the started run records nothing else.
                  started: { id: 7, steps: [recordName({ checkId: 'rust-tests', tokens: `state=0 ${looked(PLAYER_CRATES,)}`, },),], },
                },
              ],
            },);
            expect(proof.changes,).toContain('"inputs[checks]":"rust-tests"',);
            expect(proof.summary,).toContain('runs/1',);
            expect(proof.summary,).toContain('runs/7',);
          },
        },),
        it({
          name: 'when a manual run looked at other packages alone, which proves nothing of these',
          fn: async () => {
            await using scene = await sceneOf();
            /**
             A run that passed everything it looked at, which was not every crate the player is built from.
             */
            const narrow: StandInRun = {
              id: 3,
              steps: [
                recordName({ checkId: 'rust-tests', tokens: `state=0 ${looked(['package/other/core-rust', 'package/shared/core-rust',],)}`, },),
                recordName({ checkId: 'music-player-android-app', tokens: '', },),
              ],
            };
            const proof = await prove({
              ...scene.request,
              looks: [
                { manual: [narrow,], },
                { manual: [narrow,], started: { id: 7, steps: MANUAL_PASSED, }, },
              ],
            },);
            expect(proof.changes,).toContain(`"inputs[packages]":"package/music-player/desktop-app package/music-player/search-core"`,);
            expect(proof.summary,).toContain('runs/7',);
          },
        },),
        it({
          name: 'when a manual run\'s record names no looked-at package, or a list cut short',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              waitMinutes: '0',
              looks: [{
                manual: [
                  { id: 3, steps: [recordName({ checkId: 'rust-tests', tokens: 'state=0', },),], },
                  { id: 4, steps: [recordName({ checkId: 'rust-tests', tokens: 'state=0 looked=3:package/shared/core-rust', },),], },
                ],
              },],
            },);
            expect(proof.changes,).toContain('"inputs[packages]":"package/music-player/desktop-app package/music-player/search-core package/shared/core-rust"',);
          },
        },),
      ],
    },),
    describe({
      name: 'refuses',
      children: [
        it({
          name: 'a suite red in the run it started, naming the suite and the run',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              looks: [
                {},
                {
                  started: {
                    id: 7,
                    conclusion: 'failure',
                    steps: [
                      recordName({ checkId: 'rust-tests', tokens: `state=1:package/shared/core-rust ${looked(PLAYER_CRATES,)}`, },),
                      recordName({ checkId: 'music-player-android-app', tokens: '', },),
                    ],
                    log: [
                      '2026-12-25T09:00:00.000Z ##[group]package/shared/core-rust: test (1 of 1)',
                      '2026-12-25T09:00:01.000Z         FAIL [   0.010s] (1/2) stand-in tests::red_one',
                      '2026-12-25T09:00:02.000Z ##[endgroup]',
                      '2026-12-25T09:00:03.000Z         FAIL [   0.010s] (1/1) other tests::of_another_crate',
                    ].join('\n',),
                  },
                },
              ],
            },);
            expect(proof.status,).toBe(1,);
            expect(proof.said,).toContain(`Not released: red: package/shared/core-rust failed at ${scene.origin.released} in https://example.invalid/runs/7.`,);
            expect(proof.said,).toContain('package/shared/core-rust: FAIL [   0.010s] (1/2) stand-in tests::red_one.',);
            expect(proof.said,).not
              .toContain('of_another_crate',);
            expect(proof.summary,).toBe('',);
          },
        },),
        it({
          name: 'a suite red in a push run of the commit, without starting anything',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              looks: [{
                push: [{
                  id: 1,
                  head: scene.origin.released,
                  status: 'in_progress',
                  steps: [recordName({ checkId: 'rust-tests', tokens: 'state=1:package/shared/core-rust', },),],
                },],
              },],
            },);
            expect(proof.status,).toBe(1,);
            expect(proof.said,).toContain(`package/shared/core-rust failed at ${scene.origin.released} in https://example.invalid/runs/1`,);
            expect(proof.changes,).toBe('',);
          },
        },),
        it({
          name: 'what the run it started ended without passing, naming it',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              looks: [
                {},
                {
                  started: {
                    id: 7,
                    conclusion: 'failure',
                    steps: [recordName({ checkId: 'rust-tests', tokens: `state=0 ${looked(PLAYER_CRATES,)}`, },),],
                  },
                },
              ],
            },);
            expect(proof.status,).toBe(1,);
            expect(proof.said,).toContain(`https://example.invalid/runs/7, which this release started at ${scene.origin.released}, ended without a pass of music-player-android-app`,);
          },
        },),
        it({
          name: 'nothing for an older failure that a newer run of the commit passed over',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              looks: [{
                push: [{ id: 1, head: scene.origin.released, created: '2001-01-01T00:00:00Z', steps: [recordName({ checkId: 'rust-tests', tokens: 'state=1:package/shared/core-rust', },),], },],
                manual: [{ id: 7, head: scene.origin.released, steps: MANUAL_PASSED, },],
              },],
            },);
            expect(proof.status,).toBe(0,);
            expect(proof.summary,).toContain('runs/7',);
            expect(proof.changes,).toBe('',);
          },
        },),
        it({
          name: 'nothing while a newer run is under way, lets no older pass stand in for the newer failure, and gives up saying so',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              waitMinutes: '0',
              looks: [{
                push: [
                  { id: 3, head: scene.origin.unrelated, status: 'in_progress', steps: [], },
                  { id: 2, head: scene.origin.released, created: NEWER, steps: [SHARED_CRATE_RED, ...PUSH_PASSED.slice(1,),], },
                  { id: 1, head: scene.origin.released, created: OLDER, steps: PUSH_PASSED, },
                ],
              },],
            },);
            expect(proof.status,).toBe(1,);
            expect(proof.said,).toContain('Still no proof',);
            expect(proof.said,).not
              .toContain('Not released',);
            expect(proof.summary,).toBe('',);
          },
        },),
        it({
          name: 'once the run that was under way ended without passing what an older run found red',
          fn: async () => {
            await using scene = await sceneOf();
            /**
             The newer failure and the older pass, which both looks list.
             */
            const ended: readonly StandInRun[] = [
              { id: 2, head: scene.origin.released, created: NEWER, steps: [SHARED_CRATE_RED, ...PUSH_PASSED.slice(1,),], },
              { id: 1, head: scene.origin.released, created: OLDER, steps: PUSH_PASSED, },
            ];
            const proof = await prove({
              ...scene.request,
              looks: [
                { push: [{ id: 3, head: scene.origin.unrelated, status: 'in_progress', steps: [], }, ...ended,], },
                { push: [{ id: 3, head: scene.origin.unrelated, conclusion: 'failure', steps: [], }, ...ended,], },
              ],
            },);
            expect(proof.status,).toBe(1,);
            expect(proof.said,).toContain(`package/shared/core-rust failed at ${scene.origin.released} in https://example.invalid/runs/2`,);
          },
        },),
        it({
          name: 'an Android check the released commit failed, although an older run passed it',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              looks: [{
                push: [
                  {
                    id: 2,
                    head: scene.origin.released,
                    created: NEWER,
                    conclusion: 'failure',
                    steps: [
                      recordName({ checkId: 'rust-tests', tokens: 'state=0', },),
                      recordName({ checkId: 'music-player-android-app', tokens: `passed=${scene.origin.unrelated} passedAt=978307200`, },),
                      ANDROID_FAILED,
                    ],
                  },
                  { id: 1, head: scene.origin.released, created: OLDER, steps: PUSH_PASSED, },
                ],
              },],
            },);
            expect(proof.status,).toBe(1,);
            expect(proof.said,).toContain(`Not released: red: music-player-android-app failed at ${scene.origin.released} in https://example.invalid/runs/2.`,);
            expect(proof.changes,).toBe('',);
          },
        },),
        it({
          name: 'an Android check the released commit failed with no pass anywhere, without running it again',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              waitMinutes: '0',
              looks: [{
                push: [{
                  id: 2,
                  head: scene.origin.released,
                  conclusion: 'failure',
                  steps: [recordName({ checkId: 'rust-tests', tokens: 'state=0', },), ANDROID_FAILED,],
                },],
              },],
            },);
            expect(proof.status,).toBe(1,);
            expect(proof.said,).toContain('music-player-android-app failed at',);
            expect(proof.changes,).toBe('',);
          },
        },),
        it({
          name: 'an Android check a manual run of the commit failed after an older pass',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              looks: [{
                push: [{ id: 1, head: scene.origin.released, created: OLDER, steps: PUSH_PASSED, },],
                manual: [{ id: 7, head: scene.origin.released, conclusion: 'failure', steps: [ANDROID_FAILED,], },],
              },],
            },);
            expect(proof.status,).toBe(1,);
            expect(proof.said,).toContain('music-player-android-app failed at',);
          },
        },),
        it({
          name: 'a crate one leg found red although another leg recorded nothing',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              looks: [{
                push: [
                  {
                    id: 2,
                    head: scene.origin.released,
                    created: NEWER,
                    conclusion: 'failure',
                    steps: [recordName({ checkId: 'rust-tests', tokens: 'state=1:package/shared/core-rust part=1/2', },), ...PUSH_PASSED.slice(1,),],
                  },
                  { id: 1, head: scene.origin.released, created: OLDER, steps: PUSH_PASSED, },
                ],
              },],
            },);
            expect(proof.status,).toBe(1,);
            expect(proof.said,).toContain('package/shared/core-rust failed at',);
          },
        },),
        it({
          name: 'a failure a cancelled run recorded after an older pass',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              looks: [{
                push: [
                  { id: 2, head: scene.origin.released, created: NEWER, conclusion: 'cancelled', steps: [SHARED_CRATE_RED,], },
                  { id: 1, head: scene.origin.released, created: OLDER, steps: PUSH_PASSED, },
                ],
              },],
            },);
            expect(proof.status,).toBe(1,);
            expect(proof.said,).toContain('package/shared/core-rust failed at',);
          },
        },),
        it({
          name: 'a failure in a run of another commit, naming the commit that run tested',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              looks: [{ push: [{ id: 2, head: scene.origin.unrelated, conclusion: 'failure', steps: [SHARED_CRATE_RED, ...PUSH_PASSED.slice(1,),], },], },],
            },);
            expect(proof.status,).toBe(1,);
            expect(proof.said,).toContain(`package/shared/core-rust failed at ${scene.origin.unrelated}`,);
          },
        },),
        it({
          name: 'and says how to run a red run again, one a release started included',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              looks: [{ manual: [{ id: 7, head: scene.origin.released, conclusion: 'failure', steps: [recordName({ checkId: 'rust-tests', tokens: `state=1:package/shared/core-rust ${looked(PLAYER_CRATES,)}`, },),], },], },],
            },);
            expect(proof.status,).toBe(1,);
            expect(proof.said,).toContain('gh run rerun 7 --failed',);
          },
        },),
        it({
          name: 'when every look has failed for the time it allows, naming the failure',
          fn: async () => {
            await using scene = await sceneOf();
            const proof = await prove({
              ...scene.request,
              waitMinutes: '0.2',
              pace: {
                POLL_SECONDS: '1',
                UNREAD_MINUTES: '0.05',
              },
              looks: [{ failsReads: true, },],
            },);
            expect(proof.status,).toBe(1,);
            expect(proof.said,).toContain('The runs could not be read for 0.05 minutes, so nothing is released',);
            expect(proof.said,).toContain('HTTP 502',);
          },
        },),
        it({
          name: 'a product built from a crate whose tests another check runs, whose record would not say whether they passed',
          fn: async () => {
            await using scene = await sceneOf({
              ...RELEASED_FILES,
              ...crate({ folder: 'package/music-player/desktop-app', paths: ['../../windows-firewall/windows-access-rust',], },),
              ...crate({ folder: 'package/windows-firewall/windows-access-rust', paths: [], },),
            },);
            const proof = await prove({ ...scene.request, looks: [{},], },);
            expect(proof.status,).toBe(1,);
            expect(proof.said,).toContain('package/windows-firewall/windows-access-rust, whose tests the Rust tests check leaves to another check',);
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
              return checkout({ fixture, origin: origin.root, released: origin.released, shallow: isShallow, },);
            },),);
            /* oxlint-disable eslint/no-await-in-loop -- the two share the disposable runner's files. */
            const shallowness: string[] = [];
            for (const clone of [full ?? '', shallow ?? '',]) {
              // The run tested a commit after the released one, which neither checkout holds yet.
              const proof = await prove({
                fixture,
                clone,
                released: origin.released,
                looks: [{ push: [{ id: 4, head: origin.unrelated, steps: PUSH_PASSED, },], },],
              },);
              expect(proof.summary,).toContain(provingLine({ id: 4, head: origin.unrelated, },),);
              shallowness.push(await git({ args: ['rev-parse', '--is-shallow-repository',], cwd: clone, },),);
            }
            /* oxlint-enable eslint/no-await-in-loop */
            expect(shallowness,).toEqual(['false', 'true',],);
          },
        },),
      ],
    },),
    describe({
      name: 'product-release-proof-cleanup.ts',
      children: [
        it({
          name: 'removes the branch the attempt made, ends its run when the release was cancelled, and takes a branch already gone',
          fn: async () => {
            await using scene = await sceneOf();
            const attempt = await madeBranchOf({ scene, looks: [{ started: { id: 7, status: 'in_progress', steps: [], }, },], },);
            const first = await attempt.clean('cancelled',);
            const second = await attempt.clean('failure',);
            expect([first.status, second.status,],).toEqual([0, 0,],);
            expect(await attempt.made(),).toEqual([
              'POST repos/made-up/repository/actions/runs/7/cancel',
              `DELETE ${MADE_BRANCH_PATH}`,
              `DELETE ${MADE_BRANCH_PATH}`,
            ],);
          },
        },),
        it({
          name: 'removes the branch although the run refuses to be cancelled',
          fn: async () => {
            await using scene = await sceneOf();
            const attempt = await madeBranchOf({ scene, looks: [{ refusesCancel: true, started: { id: 7, status: 'in_progress', steps: [], }, },], },);
            const ended = await attempt.clean('cancelled',);
            expect(ended.status,).toBe(0,);
            expect(await attempt.made(),).toContain(`DELETE ${MADE_BRANCH_PATH}`,);
          },
        },),
        it({
          name: 'says that a branch it cannot remove stays, and stops no release',
          fn: async () => {
            await using scene = await sceneOf();
            const attempt = await madeBranchOf({ scene, looks: [{ failsDelete: true, },], },);
            const ended = await attempt.clean('success',);
            expect(ended.status,).toBe(0,);
            expect(`${ended.stdout}${ended.stderr}`,).toContain('::warning::The branch release-proof/music-player/9-1 stays',);
          },
        },),
        it({
          name: 'asks nothing of the API when the attempt made no branch',
          fn: async () => {
            await using scene = await sceneOf();
            const attempt = await madeBranchOf({ scene, looks: [{},], wrote: false, },);
            const ended = await attempt.clean('success',);
            expect(ended.status,).toBe(0,);
            expect(await attempt.made(),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'the record of a manual run',
      children: [
        it({
          name: 'names what each leg looked at, joined over the legs',
          fn: async () => {
            await using fixture = await createStepFixture();
            /**
             Writes one leg's record state as the Rust tests step does, and answers it as the workflow's record step.
             */
            const recordOfLeg = async (leg: Readonly<Record<string, unknown>>,) => {
              const run = await fixture.run({
                command: [
                  process.execPath,
                  '--input-type=module-typescript',
                  '-e',
                  'const { publishRedState, } = await import(process.env.SEAM); await publishRedState(JSON.parse(process.env.LEG));',
                ],
                cwd: fixture.root,
                env: {
                  SEAM: RUST_TESTS_SEAM,
                  LEG: JSON.stringify(leg,),
                },
              },);
              return {
                name: recordName({
                  checkId: 'rust-tests',
                  tokens: run.githubOutput
                    .trim()
                    .slice('record-state='.length,),
                },),
                succeeded: true,
              };
            };
            const first = await recordOfLeg({ redPackages: [], shard: { index: 1, total: 2, }, looked: ['package/a/core-rust',], },);
            const second = await recordOfLeg({ redPackages: ['package/b/core-rust',], shard: { index: 2, total: 2, }, looked: ['package/b/core-rust',], },);
            /**
             What the two records say together.
             */
            const joined = recordEntriesInJobsOf({ jobs: [[first, second,],], checks: CHECK_CATALOGUE, },)
              .get('rust-tests',);
            expect(joined,).toEqual({
              state: 'state=1:package/b/core-rust',
              looked: ['package/a/core-rust', 'package/b/core-rust',],
            },);
          },
        },),
      ],
    },),
    describe({
      name: 'the release workflows',
      children: [
        it({
          name: 'and the push checks state an Android check that ran and did not pass',
          fn: async () => {
            const workflow = await readFile(
              new URL('../../../../.github/workflows/push-checks.yml', import.meta.url,),
              'utf8',
            );
            expect(workflow,).toContain(`      - name: ${ANDROID_FAILED}
        if: \${{ !cancelled() && steps.music-player-android-app.outcome == 'failure' }}
`,);
            /**
             The Android job, up to the job after it.
             */
            const job = workflow.slice(
              workflow.indexOf('\n  music-player-android-app:\n',),
              workflow.indexOf('\n  windows-firewall-tests:\n',),
            );
            /**
             The time limits it names: its own, then the check's.
             */
            const limits = job.split('\n',)
              .map(function trimmed(line: string,): string {
                return line.trim();
              },)
              .filter(function isLimit(line: string,): boolean {
                return line.startsWith(TIME_LIMIT_KEY,);
              },)
              .map(function minutesOf(line: string,): number {
                return Number(line.slice(TIME_LIMIT_KEY.length,),);
              },);
            expect(limits,).toHaveLength(2,);
            // A check that hangs has to end before its job does, or nothing states that it failed.
            expect(limits[1],).toBeLessThan(limits[0] ?? 0,);
          },
        },),
        it({
          name: 'make a job wait for the proof exactly when it attests, publishes or signs, and let no build attest',
          fn: async () => {
            for (const file of ['ide-release.yml', 'music-player-release.yml', 'system-monitor-release.yml',]) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- one workflow after the other names the one that fails
              const jobs = jobsOfWorkflow(await readFile(
                new URL(`../../../../.github/workflows/${file}`, import.meta.url,),
                'utf8',
              ),);
              /**
               The jobs beside the proof itself whose waiting for it does not match what they make.
               */
              const mismatched = jobs.filter(function differs({ name, publishes, signs, waits, }: ReleaseJob,): boolean {
                return (name !== 'proof') && ((publishes || signs) !== waits);
              },);
              expect(mismatched,).toEqual([],);
              /**
               The jobs that attest or release.
               */
              const publishing = jobs
                .filter(function publishes(job: ReleaseJob,): boolean {
                  return job.publishes;
                },)
                .map(function nameOf(job: ReleaseJob,): string {
                  return job.name;
                },);
              expect(publishing,).toEqual(['checksums', 'release',],);
            }
            for (const action of ['music-player-alpine', 'music-player-desktop', 'music-player-notices',]) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- one action after the other names the one that fails
              expect(await readFile(
                new URL(`../../../../.github/actions/${action}/action.yml`, import.meta.url,),
                'utf8',
              ),).not
                .toContain('attest-build-provenance',);
            }
          },
        },),
      ],
    },),
  ],
},);
