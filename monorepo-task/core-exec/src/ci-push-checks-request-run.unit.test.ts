/**
 The plan of a pull request and of a merge group, run as the workflow runs it: a checkout as `actions/checkout` makes it
 for those events (one commit deep and filtered to `blob:none`), the workflow's own fetch step, and the event payload
 GitHub hands the run.

 Nothing here reaches a network: the server is a bare repository over `file://` that allows what GitHub allows, a filtered
 fetch and a fetch of a reachable commit by its identifier, and `gh` is the stand-in the plan suites share.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { spawnSync, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { fixtureGitEnvironment, } from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  answerOf,
  gitIn,
  STAND_IN_GH,
  workflowFetchArguments,
} from './ci-push-checks-chooser-fixture.ts';

//region The program and the history

/**
 The step under test, run as the workflow runs it.
 */
const PROGRAM = join(import.meta.dirname, 'choose-which-checks-a-push-needs.ts',);

/**
 How long one arm may take: a few dozen Git commands, one clone and one run of the plan, with no network.
 */
const ARM_TIMEOUT_MILLISECONDS = 120_000;

/**
 The files every fixture's `main` starts with: two packages a fast-subset task each reads, a crate, and a document.
 */
const STARTING_FILES: Readonly<Record<string, string>> = {
  'package/logger/core/package.json': '{"name":"@monochromatic-dev/logger-core"}\n',
  'package/logger/core/src/wait.ts': 'export const wait = 1;\n',
  // The Oxlint check is planned only for packages whose `BUILD` file declares an Oxlint task, read from its body.
  'package/logger/core/BUILD': 'adhoc_tool(\n    name="lint.oxlint",\n    runnable="//:node",\n    args=["--input-type=module-typescript", "-e", "runWorkspaceNode(\'package/monorepo-task/core-exec\', \'oxlint-wrapper\', [])"],\n)\n',
  'package/toml-edit/core/package.json': '{"name":"@monochromatic-dev/toml-edit-core"}\n',
  'package/toml-edit/core/src/parse.ts': 'export const parse = 1;\n',
  'package/some/core-rust/Cargo.toml': '[package]\nname = "some-core"\n',
  'doc/decision/logger-fuzzing.md': '# fuzzing\n',
};

//endregion The program and the history

//region Building the history without a commit service

/**
 A repository a fixture builds commits in, one tree at a time through the index.
 */
type Seed = {
  /**
   The fixture's own folder, which holds the `HOME` every Git command is given.
   */
  readonly folder: string;
  /**
   The repository.
   */
  readonly checkout: string;
};

/**
 Commits the files written over one parent commit's tree.

 @param seed - the repository

 @param parents - the commit's parents, the first of which gives the tree the files are written over

 @param files - the files to write, by repository-relative path

 @returns the new commit

 @example
 ```ts
 await commitOn({ seed, parents: [base], files: { 'doc/a.md': '# a\n' } });
 ```
 */
async function commitOn({
  seed,
  parents,
  files,
}: {
  readonly seed: Seed;
  readonly parents: readonly string[];
  readonly files: Readonly<Record<string, string>>;
},): Promise<string> {
  /**
   The commit whose tree the files are written over.
   */
  const [first,] = parents;
  await gitIn({
    ...seed,
    args: first === undefined ? ['read-tree', '--empty',] : ['read-tree', first,],
  },);
  /* oxlint-disable eslint/no-await-in-loop -- each file goes into the one index in turn. */
  for (const [path, text,] of Object.entries(files,)) {
    await mkdir(
      join(seed.checkout, path, '..',),
      { recursive: true, },
    );
    await writeFile(join(seed.checkout, path,), text,);
    await gitIn({
      ...seed,
      args: ['add', '--', path,],
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /**
   The tree the index now holds.
   */
  const tree = (await gitIn({
    ...seed,
    args: ['write-tree',],
  },)).stdout.trim();
  return (await gitIn({
    ...seed,
    args: [
      'commit-tree',
      tree,
      ...parents.flatMap(function asParent(parent: string,): readonly string[] {
        return ['-p', parent,];
      },),
      '-m',
      'fixture',
    ],
  },)).stdout.trim();
}

//endregion Building the history without a commit service

//region The checkout a request's run gets

/**
 One request's history on a server, the commit GitHub validates, and the commit it names as the base.
 */
type Request = {
  /**
   The commit the run is started for.
   */
  readonly head: string;
  /**
   The ref the run is started for.
   */
  readonly ref: string;
  /**
   The base the request is to be compared with.
   */
  readonly base: string;
  /**
   What the event payload says, as GitHub writes it.
   */
  readonly payload: unknown;
};

/**
 A checkout made the way the workflow makes one for a request, and what a run of the plan in it reads.
 */
type Fixture = AsyncDisposable & Request & {
  /**
   The checkout the check chooser runs in.
   */
  readonly checkout: string;
  /**
   The fixture's own folder.
   */
  readonly folder: string;
  /**
   Runs the plan with one event and one payload.
   */
  readonly plan: (request: {
    readonly event: string;
    readonly payload: unknown;
  },) => Promise<{
    readonly status: number;
    readonly stderr: string;
    readonly output: string;
    readonly ghCalls: string;
  }>;
};

/**
 Builds one request's history on a bare server and checks it out as `actions/checkout` does, then runs the workflow's own
 fetch step.

 @param requestOf - makes the request's commits over `main`'s first commit, and names what the event would

 @returns the checkout; declare it with `await using`

 @example
 ```ts
 await using fixture = await createFixture({ requestOf: pullRequest });
 ```
 */
async function createFixture({
  requestOf,
}: {
  readonly requestOf: (request: {
    readonly seed: Seed;
    readonly start: string;
  },) => Promise<Request & { readonly main: string; }>;
},): Promise<Fixture> {
  /**
   The fixture's own folder, under the harness scratch root.
   */
  const folder = await mkdtemp(join(scratchRoot(), 'ci-push-checks-request-',),);
  await chmod(folder, 0o700,);
  /**
   The repository the commits are made in.
   */
  const seed: Seed = {
    folder,
    checkout: join(folder, 'seed',),
  };
  /**
   The server the checkout fetches from, and the checkout itself.
   */
  const server = join(folder, 'server.git',);
  const checkout = join(folder, 'checkout',);
  /**
   The folder the stand-in `gh` lives in, which goes first on `PATH`.
   */
  const standIn = join(folder, 'stand-in',);
  await mkdir(seed.checkout,);
  await mkdir(checkout,);
  await mkdir(join(folder, 'home',),);
  await mkdir(standIn, { mode: 0o700, },);
  await writeFile(join(standIn, 'gh',), STAND_IN_GH,);
  await chmod(join(standIn, 'gh',), 0o755,);
  await gitIn({
    ...seed,
    args: ['init', '--quiet', '--initial-branch=main', '.',],
  },);
  /**
   `main`'s first commit, which every request's history grows from.
   */
  const start = await commitOn({
    seed,
    parents: [],
    files: STARTING_FILES,
  },);
  /**
   The request's own commits.
   */
  const request = await requestOf({
    seed,
    start,
  },);
  await gitIn({
    ...seed,
    args: ['update-ref', 'refs/heads/main', request.main,],
  },);
  await gitIn({
    ...seed,
    args: ['update-ref', request.ref, request.head,],
  },);
  await gitIn({
    ...seed,
    checkout: folder,
    args: ['clone', '--quiet', '--mirror', seed.checkout, server,],
  },);
  /* oxlint-disable eslint/no-await-in-loop -- the two server options are written to one configuration file in turn. */
  for (const option of ['uploadpack.allowFilter', 'uploadpack.allowReachableSHA1InWant',]) {
    await gitIn({
      folder,
      checkout: server,
      args: ['config', option, 'true',],
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /* oxlint-disable eslint/no-await-in-loop -- the checkout is made by these commands in this order. */
  for (const args of [
    ['init', '--quiet', '.',],
    ['remote', 'add', 'origin', `file://${server}`,],
    ['fetch', '--no-tags', '--prune', '--depth=1', '--filter=blob:none', 'origin', `+${request.head}:refs/remotes/pull/head`,],
    ['checkout', '--quiet', '--force', 'refs/remotes/pull/head',],
    await workflowFetchArguments(),
  ]) {
    /**
     What this command of the checkout answered.
     */
    const done = await gitIn({
      folder,
      checkout,
      args,
    },);
    if (done.status !== 0) throw new Error(`git ${args.join(' ',)} failed: ${done.stderr}`,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return {
    head: request.head,
    ref: request.ref,
    base: request.base,
    payload: request.payload,
    checkout,
    folder,
    async plan({
      event,
      payload,
    },) {
      /**
       The event payload GitHub writes beside a run, and the output file the plan appends to.
       */
      const eventPath = join(folder, 'event.json',);
      const output = join(folder, 'output',);
      /**
       Where every `gh` call would be recorded.
       */
      const ghCalls = join(folder, 'gh-calls',);
      await writeFile(eventPath, JSON.stringify(payload,),);
      await writeFile(output, '',);
      await writeFile(ghCalls, '',);
      /**
       What the step answered.
       */
      const done = spawnSync(
        process.execPath,
        [PROGRAM,],
        {
          cwd: checkout,
          encoding: 'utf8',
          env: {
            ...fixtureGitEnvironment({
              leadingSearchDirectories: [standIn,],
            },),
            HOME: join(folder, 'home',),
            GIT_CONFIG_GLOBAL: join(folder, 'missing-global-config',),
            GITHUB_EVENT_NAME: event,
            GITHUB_EVENT_PATH: eventPath,
            GITHUB_SHA: request.head,
            GITHUB_REF: request.ref,
            GITHUB_OUTPUT: output,
            GITHUB_REPOSITORY: 'Example/Repository',
            STAND_IN_GH_CALLS: ghCalls,
          },
        },
      );
      return {
        status: done.status ?? 1,
        stderr: done.stderr,
        output: await readFile(output, 'utf8',),
        ghCalls: await readFile(ghCalls, 'utf8',),
      };
    },
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 A pull request: its branch changes the logger package, and `main` moves three times: before the merge ref is made, which
 the payload's `base.sha` does not show (GitHub names the base as it stood when the event happened), and after it. The run
 is started for that merge commit.

 @param seed - the repository

 @param start - `main`'s first commit

 @returns the merge commit, its ref, the commit it was merged into, the payload and where `main` ends

 @example
 ```ts
 await pullRequest({ seed, start });
 ```
 */
async function pullRequest({
  seed,
  start,
}: {
  readonly seed: Seed;
  readonly start: string;
},): Promise<Request & { readonly main: string; }> {
  /**
   Where `main` stood when the request's merge ref was made: one commit past what the payload names.
   */
  const base = await commitOn({
    seed,
    parents: [start,],
    files: { 'package/toml-edit/core/src/parse.ts': 'export const parse = 2;\n', },
  },);
  /**
   The request's own commit.
   */
  const proposed = await commitOn({
    seed,
    parents: [start,],
    files: { 'package/logger/core/src/wait.ts': 'export const wait = 2;\n', },
  },);
  /**
   GitHub's test merge of the two, whose tree is the base with the request's change.
   */
  const merge = await commitOn({
    seed,
    parents: [base, proposed,],
    files: { 'package/logger/core/src/wait.ts': 'export const wait = 2;\n', },
  },);
  return {
    head: merge,
    ref: 'refs/pull/1/merge',
    base,
    payload: { pull_request: { base: { sha: start, }, head: { sha: proposed, }, }, },
    main: await commitOn({
      seed,
      parents: [base,],
      files: { 'doc/plan/one.md': '# one\n', },
    },),
  };
}

/**
 A merge group behind another one in the queue: its base is the group before it, a commit `main` does not hold.

 @param seed - the repository

 @param start - `main`'s first commit

 @returns the group's commit, its ref, the base the payload names and where `main` ends

 @example
 ```ts
 await queuedMergeGroup({ seed, start });
 ```
 */
async function queuedMergeGroup({
  seed,
  start,
}: {
  readonly seed: Seed;
  readonly start: string;
},): Promise<Request & { readonly main: string; }> {
  /**
   The group ahead in the queue.
   */
  const ahead = await commitOn({
    seed,
    parents: [start,],
    files: { 'package/toml-edit/core/src/parse.ts': 'export const parse = 2;\n', },
  },);
  return {
    head: await commitOn({
      seed,
      parents: [ahead,],
      files: { 'package/logger/core/src/wait.ts': 'export const wait = 2;\n', },
    },),
    ref: 'refs/heads/gh-readonly-queue/main/pr-2',
    base: ahead,
    payload: { merge_group: { base_sha: ahead, }, },
    main: start,
  };
}

//endregion The checkout a request's run gets

//region What a request's run plans

/**
 The paths the forbidden-strings scan of a request compares, which the scan reads with this comparison of its own.

 @param fixture - the checkout the check chooser ran in

 @returns the comparison's status and the paths it lists

 @example
 ```ts
 await scanComparisonOf({ fixture });
 ```
 */
async function scanComparisonOf({ fixture, }: { readonly fixture: Fixture; },) {
  /**
   What Git answered for the scan's own comparison.
   */
  const listed = await gitIn({
    folder: fixture.folder,
    checkout: fixture.checkout,
    args: ['diff', '--name-only', '--no-renames', 'origin/main...HEAD',],
  },);
  return {
    status: listed.status,
    paths: listed.stdout.trim(),
  };
}

await describe({
  name: 'the plan of a pull request and a merge group',
  children: [
    it({
      name: 'compares a pull request with the commit it was merged into and starts what that difference is read by',
      timeout: ARM_TIMEOUT_MILLISECONDS,
      fn: async () => {
        await using fixture = await createFixture({ requestOf: pullRequest, },);
        /**
         What the step answered for the pull request.
         */
        const run = await fixture.plan({
          event: 'pull_request',
          payload: fixture.payload,
        },);
        expect(run.stderr.includes('::error::',),).toBe(false,);
        expect(run.status,).toBe(0,);
        expect(run.ghCalls,).toBe('',);
        /**
         The base in the short form the records line names it in.
         */
        const short = fixture.base.slice(0, 7,);
        expect(answerOf({ output: run.output, name: 'records', },),).toBe(
          `this run reads no record; compared with the base ${short}`,
        );
        expect(answerOf({ output: run.output, name: 'check-lint-since', },),).toBe(fixture.base,);
        expect(answerOf({ output: run.output, name: 'check-build-logger-core-runs', },),).toBe('true',);
        expect(answerOf({ output: run.output, name: 'check-build-toml-edit-core-runs', },),).toBe('false',);
        // A check that runs on every push runs on every request too.
        expect(answerOf({ output: run.output, name: 'check-unit-container-limit-core-runs', },),).toBe('true',);
        expect(answerOf({ output: run.output, name: 'check-pnpr-config-drift-runs', },),).toBe('true',);
        // A change to logger-core selects every package: the shared Oxlint configuration and its plugins import it.
        expect(answerOf({ output: run.output, name: 'check-oxlint-packages-packages', },),).toBe('*',);
        expect(answerOf({ output: run.output, name: 'check-closure-rust-runs', },),).toBe('false',);
        // The scan of a request compares with the merge base of `main`, which the plan's deepening makes readable.
        expect(await scanComparisonOf({ fixture, },),).toEqual({
          status: 0,
          paths: 'package/logger/core/src/wait.ts',
        },);
      },
    },),
    it({
      name: 'compares a merge group with the group ahead of it in the queue',
      timeout: ARM_TIMEOUT_MILLISECONDS,
      fn: async () => {
        await using fixture = await createFixture({ requestOf: queuedMergeGroup, },);
        /**
         What the step answered for the merge group.
         */
        const run = await fixture.plan({
          event: 'merge_group',
          payload: fixture.payload,
        },);
        expect(run.status,).toBe(0,);
        expect(answerOf({ output: run.output, name: 'check-lint-since', },),).toBe(fixture.base,);
        expect(answerOf({ output: run.output, name: 'check-build-logger-core-runs', },),).toBe('true',);
        expect(answerOf({ output: run.output, name: 'check-build-toml-edit-core-runs', },),).toBe('false',);
        expect(await scanComparisonOf({ fixture, },),).toEqual({
          status: 0,
          paths: 'package/logger/core/src/wait.ts\npackage/toml-edit/core/src/parse.ts',
        },);
      },
    },),
    ...[
      {
        name: 'the payload names no base',
        payload: { pull_request: {}, },
        says: 'the event names no comparison base',
      },
      {
        name: 'the server holds no such base',
        payload: { pull_request: { base: { sha: '0123456789012345678901234567890123456789', }, }, },
        says: 'could not be fetched',
      },
      {
        name: 'the base is no commit identifier',
        payload: { pull_request: { base: { sha: '--upload-pack=touch', }, }, },
        says: 'is no commit identifier',
      },
    ].map(function runsEverything(arm,) {
      return it({
        name: `runs every check, the two package selections included, when ${arm.name}`,
        timeout: ARM_TIMEOUT_MILLISECONDS,
        fn: async () => {
          await using fixture = await createFixture({ requestOf: pullRequest, },);
          /**
           What the step answered when there was nothing to compare with.
           */
          const run = await fixture.plan({
            event: 'pull_request',
            payload: arm.payload,
          },);
          expect(run.status,).toBe(0,);
          expect(answerOf({ output: run.output, name: 'records', },),).toContain(arm.says,);
          expect(answerOf({ output: run.output, name: 'check-lint-since', },),).toBe('whole-tree',);
          expect(answerOf({ output: run.output, name: 'check-build-toml-edit-core-runs', },),).toBe('true',);
          expect(answerOf({ output: run.output, name: 'check-oxlint-packages-packages', },),).toBe('*',);
          expect(answerOf({ output: run.output, name: 'check-closure-rust-packages', },),).toBe('package/some/core-rust',);
        },
      },);
    },),
  ],
},);

//endregion What a request's run plans
