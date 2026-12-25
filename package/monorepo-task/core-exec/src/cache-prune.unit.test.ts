/**
 Exercises `cache-prune.ts`, the step of `.github/workflows/cache-prune.yml`, as the workflow runs it, and the planning
 rules of `cache-prune-rules.ts` as built.

 `gh` is a stand-in that records its arguments and answers from a scenario, so no request reaches GitHub and no cache
 is deleted; it is on the runner's PATH ahead of any real `gh`, which would get a made-up token and repository anyway.
 The answers of the stand-in take the shape `gh api` 2.108.0 gave on 2026-12-24: the listing's fields, the status line,
 body and stderr line of a missing branch and of a missing repository, and the single line of a request nothing
 answered. The rate limit, server error and failed deletion answers are stand-ins: no real one was captured, and no
 claim about them rests on their words.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  prunePlanOf,
  type CacheEntry,
} from '../dist/final/node/testing-publish-and-cache-steps.mjs';
import { createStepFixture, } from './github-actions-step-fixture.ts';
import type { StepRun, } from './github-actions-step-fixture-types.ts';
import {
  callsOf,
  runStepProgram,
  writeRecorder,
} from './recording-stand-in-programs-fixture.ts';

//region The stand-in gh

/**
 How the stand-in answers the lookup of one branch.
 */
type BranchAnswer = 'present' | 'branch-not-found' | 'repository-not-found' | 'rate-limit' | 'server-error' | 'no-answer';

/**
 What the stand-in answers.
 */
type Scenario = {
  readonly pages: readonly (readonly CacheEntry[])[];
  readonly total?: number;
  readonly branches?: Readonly<Record<string, BranchAnswer>>;
  readonly listingFails?: boolean;
  readonly failingDeletion?: number;
};

/**
 Body of the stand-in `gh`, which sees its arguments as `args`.
 */
const STAND_IN_GH = `
const scenario = JSON.parse(fs.readFileSync(process.env.FAKE_GH_SCENARIO, 'utf8'));
const endpoint = args[args.length - 1];
const method = args.includes('--method') ? args[args.indexOf('--method') + 1] : 'GET';
function answer(status, reason, body) {
  if (args.includes('--include')) {
    process.stdout.write('HTTP/2.0 ' + status + ' ' + reason + '\\nContent-Type: application/json; charset=utf-8\\r\\n\\r\\n');
  }
  process.stdout.write(body);
  if (status >= 400) {
    process.stderr.write('gh: ' + reason + ' (HTTP ' + status + ')\\n');
    process.exit(1);
  }
  process.exit(0);
}
if (method === 'DELETE') {
  if (endpoint.endsWith('/' + scenario.failingDeletion)) answer(404, 'Not Found', '{"message":"Not Found"}');
  process.exit(0);
}
if (endpoint.includes('/actions/caches?')) {
  if (scenario.listingFails) answer(500, 'Server Error', '{"message":"Server Error"}');
  const page = Number(endpoint.slice(endpoint.indexOf('&page=') + '&page='.length));
  const entries = scenario.pages[page - 1] ?? [];
  answer(200, 'OK', JSON.stringify({
    total_count: scenario.total ?? scenario.pages.flat().length,
    actions_caches: entries,
  }));
}
const name = endpoint.slice(endpoint.indexOf('/branches/') + '/branches/'.length);
const kind = (scenario.branches ?? {})[name] ?? 'present';
if (kind === 'present') answer(200, 'OK', '{"name":"' + decodeURIComponent(name) + '"}');
if (kind === 'branch-not-found') answer(404, 'Not Found', '{"message":"Branch not found","status":"404"}');
if (kind === 'repository-not-found') answer(404, 'Not Found', '{"message":"Not Found","status":"404"}');
if (kind === 'rate-limit') answer(403, 'Forbidden', '{"message":"API rate limit exceeded"}');
if (kind === 'server-error') answer(502, 'Bad Gateway', '<html>Bad gateway</html>');
process.stderr.write('Get "https://api.github.com/' + endpoint + '": dial tcp: connect: connection refused\\n');
process.exit(1);
`;

//endregion The stand-in gh

//region Entries

/**
 A day of the month of the fixture's creation times: a later number is a newer entry.
 */
function createdOn(day: number,): string {
  return `2026-12-${String(day,).padStart(
    2,
    '0',
  )}T02:32:06.192513Z`;
}

/**
 One entry of the listing, with a size that tells the entries apart in a sum.

 @param options - Identifier, key, ref and the day it was saved

 @returns The entry

 @example
 ```ts
 entry({ id: 1, key: 'mp-win-v1-x64-nightly-a', ref: 'refs/heads/main', day: 1, });
 ```
 */
function entry(
  {
    id,
    key,
    ref,
    day,
  }: {
    readonly id: number;
    readonly key: string;
    readonly ref: string;
    readonly day: number;
  },
): CacheEntry {
  return {
    id,
    key,
    ref,
    size_in_bytes: 1_000 + id,
    created_at: createdOn(day,),
  };
}

/**
 A key of the Windows test family, which only its toolchain date and hash tell apart.
 */
function windowsKey(tail: string,): string {
  return `mp-win-v1-x64-nightly-${tail}`;
}

const olderOnMain = entry({ id: 1, key: windowsKey('old',), ref: 'refs/heads/main', day: 1, },);
const newerOnMain = entry({ id: 2, key: windowsKey('new',), ref: 'refs/heads/main', day: 2, },);
const otherWorkflowOnMain = entry({ id: 3, key: 'someone-else-v1-abc', ref: 'refs/heads/main', day: 1, },);
const otherWorkflowOlderOnMain = entry({ id: 4, key: 'someone-else-v1-abd', ref: 'refs/heads/main', day: 2, },);
const knownOnGone = entry({ id: 5, key: windowsKey('gone',), ref: 'refs/heads/feat/old', day: 3, },);
const unknownOnGone = entry({ id: 6, key: 'someone-else-v1-gone', ref: 'refs/heads/feat/old', day: 3, },);
const olderOnPull = entry({ id: 7, key: windowsKey('pull-old',), ref: 'refs/pull/7/merge', day: 1, },);
const newerOnPull = entry({ id: 8, key: windowsKey('pull-new',), ref: 'refs/pull/7/merge', day: 4, },);
const onTag = entry({ id: 9, key: windowsKey('tag',), ref: 'refs/tags/v1', day: 1, },);
const olderOnLive = entry({ id: 10, key: windowsKey('live-old',), ref: 'refs/heads/feat/live', day: 1, },);
const newerOnLive = entry({ id: 11, key: windowsKey('live-new',), ref: 'refs/heads/feat/live', day: 5, },);

/**
 Entries over two pages: a family on the default branch, keys of no family, a branch that is gone, a pull request, a tag
 and a branch that is there.
 */
const MIXED: Scenario = {
  pages: [
    [
      olderOnMain,
      newerOnMain,
      otherWorkflowOnMain,
      otherWorkflowOlderOnMain,
      knownOnGone,
      unknownOnGone,
    ],
    [
      olderOnPull,
      newerOnPull,
      onTag,
      olderOnLive,
      newerOnLive,
    ],
  ],
  branches: { 'feat%2Fold': 'branch-not-found', },
};

/**
 Entries the mixed listing loses, in the order the program deletes them.
 */
const MIXED_DELETIONS: readonly CacheEntry[] = [
  knownOnGone,
  unknownOnGone,
  olderOnMain,
  olderOnPull,
  olderOnLive,
];

//endregion Entries

//region Running the step

/**
 What a run of the step left, and every call of `gh`.
 */
type Pruned = StepRun & { readonly calls: readonly (readonly string[])[]; };

/**
 Runs the program against the stand-in.

 @param options - What the stand-in answers, and variables that differ from the workflow's own

 @returns What the step left and the calls of `gh`

 @example
 ```ts
 const run = await prune({ scenario: MIXED, env: { DRY_RUN: 'true', }, });
 ```
 */
async function prune(
  {
    scenario,
    env = {},
  }: {
    readonly scenario: Scenario;
    readonly env?: Readonly<Record<string, string>>;
  },
): Promise<Pruned> {
  await using fixture = await createStepFixture();
  await writeRecorder({
    fixture,
    name: 'gh',
    body: STAND_IN_GH,
  },);
  const scenarioPath = join(
    fixture.root,
    'gh-scenario.json',
  );
  await writeFile(
    scenarioPath,
    JSON.stringify(scenario,),
  );
  const run = await runStepProgram({
    fixture,
    program: 'cache-prune.ts',
    env: {
      FAKE_GH_SCENARIO: scenarioPath,
      GH_TOKEN: 'made-up-token',
      REPO: 'owner/repository',
      DEFAULT_BRANCH: 'main',
      DRY_RUN: 'false',
      ...env,
    },
  },);
  return {
    ...run,
    calls: (await callsOf({
      fixture,
      name: 'gh',
    },)) as readonly (readonly string[])[],
  };
}

/**
 Identifiers the calls asked to delete, in order.
 */
function deletedIds(calls: readonly (readonly string[])[],): readonly number[] {
  return calls
    .filter((call,) => call.includes('DELETE',))
    .map((call,) => Number(call.at(-1,)?.split('/',)
      .at(-1,),));
}

/**
 Branch names the calls looked up, as they were written into the address.
 */
function lookedUp(calls: readonly (readonly string[])[],): readonly string[] {
  return calls
    .map((call,) => call.at(-1,) ?? '')
    .filter((endpoint,) => endpoint.includes('/branches/',))
    .map((endpoint,) => endpoint.slice(endpoint.indexOf('/branches/',) + '/branches/'.length,));
}

/**
 Sum of the sizes of entries.
 */
function bytesOf(entries: readonly CacheEntry[],): number {
  return entries.reduce(
    (sum, one,) => sum + one.size_in_bytes,
    0,
  );
}

//endregion Running the step

await describe({
  name: 'cache-prune.ts',
  children: [
    //region What it keeps

    it({
      name: 'deletes the older entries of a family on each ref and every entry of a gone branch, and nothing else',
      fn: async () => {
        const run = await prune({ scenario: MIXED, },);
        expect(run.status,).toBe(0,);
        expect(deletedIds(run.calls,),).toEqual(MIXED_DELETIONS.map((one,) => one.id),);
        expect(run.stdout,).toContain(
          `Deleted ${MIXED_DELETIONS.length} entries, ${bytesOf(MIXED_DELETIONS,)} bytes, across 1 gone branches and `,
        );
        for (const kept of [
          newerOnMain,
          newerOnPull,
          onTag,
          newerOnLive,
        ])
          expect(run.stdout,).toContain(`keeping ${kept.key}`,);
      },
    },),
    it({
      name: 'looks up each branch once, with its slash encoded, and never the default branch, a pull request or a tag',
      fn: async () => {
        const run = await prune({ scenario: MIXED, },);
        expect(lookedUp(run.calls,),).toEqual([
          'feat%2Fold',
          'feat%2Flive',
        ],);
      },
    },),
    it({
      name: 'reads every page until it holds the total',
      fn: async () => {
        const run = await prune({ scenario: MIXED, },);
        const total = MIXED.pages.flat().length;
        expect(run.stdout,).toContain(`Listed page 2: ${MIXED.pages[1]?.length} entries of ${total}`,);
        expect(run.stdout,).not.toContain('Listed page 3',);
      },
    },),
    ...([
      'rate-limit',
      'server-error',
      'repository-not-found',
    ] as const).map(function keepsOn(kind,) {
      return it({
        name: `keeps the entries of a branch whose lookup answers ${kind}`,
        fn: async () => {
          const run = await prune({ scenario: { ...MIXED, branches: { 'feat%2Fold': kind, }, }, },);
          expect(run.status,).toBe(0,);
          expect(deletedIds(run.calls,),).not.toContain(knownOnGone.id,);
          expect(deletedIds(run.calls,),).not.toContain(unknownOnGone.id,);
          expect(run.stdout,).toContain('refs/heads/feat/old: present, or its lookup did not say gone',);
        },
      },);
    },),

    //endregion What it keeps

    //region What it refuses

    it({
      name: 'deletes nothing when a lookup gets no HTTP answer',
      fn: async () => {
        const run = await prune({ scenario: { ...MIXED, branches: { 'feat%2Flive': 'no-answer', }, }, },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('got no HTTP answer',);
        expect(deletedIds(run.calls,),).toEqual([],);
      },
    },),
    it({
      name: 'asks about no branch and deletes nothing when the listing fails',
      fn: async () => {
        const run = await prune({ scenario: { ...MIXED, listingFails: true, }, },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('List failed',);
        expect(run.calls,).toHaveLength(1,);
      },
    },),
    it({
      name: 'deletes nothing when the listing is no cache listing',
      fn: async () => {
        const run = await prune({ scenario: { pages: [[{ key: 'mp-win-v1-x64-nightly-a', } as CacheEntry,],], }, },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('the answer is no cache listing',);
        expect(deletedIds(run.calls,),).toEqual([],);
      },
    },),
    it({
      name: 'stops at the first deletion that fails',
      fn: async () => {
        const run = await prune({ scenario: { ...MIXED, failingDeletion: unknownOnGone.id, }, },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`Delete failed for ${unknownOnGone.key}`,);
        expect(deletedIds(run.calls,),).toEqual([
          knownOnGone.id,
          unknownOnGone.id,
        ],);
      },
    },),
    ...[
      'GH_TOKEN',
      'REPO',
      'DRY_RUN',
    ].map(function needs(variable,) {
      return it({
        name: `calls gh not at all without ${variable}`,
        fn: async () => {
          await using fixture = await createStepFixture();
          await writeRecorder({
            fixture,
            name: 'gh',
          },);
          const env = {
            GH_TOKEN: 'made-up-token',
            REPO: 'owner/repository',
            DRY_RUN: 'false',
          };
          const run = await runStepProgram({
            fixture,
            program: 'cache-prune.ts',
            env: Object.fromEntries(Object.entries(env,)
              .filter(([name,],) => name !== variable),),
          },);
          expect(run.status,).toBe(1,);
          expect(run.stderr,).toContain(`The environment variable ${variable} is not set`,);
          expect(await callsOf({
            fixture,
            name: 'gh',
          },),).toEqual([],);
        },
      },);
    },),

    //endregion What it refuses

    //region Dry run

    it({
      name: 'lists what a dry run would delete and deletes nothing',
      fn: async () => {
        const run = await prune({ scenario: MIXED, env: { DRY_RUN: 'true', }, },);
        expect(run.status,).toBe(0,);
        expect(deletedIds(run.calls,),).toEqual([],);
        for (const one of MIXED_DELETIONS)
          expect(run.stdout,).toContain(`Would delete ${one.key} on ${one.ref} (${one.size_in_bytes} bytes)`,);
        expect(run.stdout,).toContain(`Would delete ${MIXED_DELETIONS.length} entries`,);
      },
    },),

    //endregion Dry run

    //region Speed

    it({
      name: 'asks once for each page and once for each branch, however many entries a branch holds',
      fn: async () => {
        const many = Array.from(
          { length: 100, },
          (_, index,) => entry({ id: index + 1, key: windowsKey(String(index,),), ref: 'refs/heads/feat/a', day: 1, },),
        );
        const run = await prune({ scenario: { pages: [many,], }, env: { DRY_RUN: 'true', }, },);
        expect(run.status,).toBe(0,);
        expect(run.calls,).toHaveLength(2,);
      },
    },),
    it({
      name: 'plans ten thousand entries of one family within a second',
      fn: async () => {
        const entries = Array.from(
          { length: 10_000, },
          (_, index,) => entry({ id: index + 1, key: windowsKey(String(index,),), ref: 'refs/heads/main', day: 1, },),
        );
        const start = performance.now();
        const plan = prunePlanOf({
          entries,
          goneRefs: new Set(),
        },);
        const elapsed = performance.now() - start;
        expect(plan.families[0]?.superseded,).toHaveLength(entries.length - 1,);
        expect(elapsed,).toBeLessThan(1_000,);
      },
    },),

    //endregion Speed
  ],
},);
