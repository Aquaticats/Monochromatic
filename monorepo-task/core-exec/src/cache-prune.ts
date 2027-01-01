#!/usr/bin/env node

/**
 The prune step of `.github/workflows/cache-prune.yml`: deletes the Actions cache entries nothing can restore, as
 `cache-prune-rules.ts` decides.

 Reads `GH_TOKEN` (which `gh` itself uses, with `actions: write` to delete), `REPO` (`owner/name`), `DEFAULT_BRANCH`
 and `DRY_RUN` (`true` lists what would be deleted and deletes nothing). Every request is one `gh api` call.

 A branch counts as gone only when its lookup answers 404 with "Branch not found": an error page, a rate limit or any
 other answer keeps its entries for the next run, so a failing API never deletes a live branch's cache. The default
 branch is never looked up. A listing that fails, a lookup that gets no HTTP answer and a deletion that fails each end
 the step with status 1.

 Imports only `node:` modules and sibling files that do, because the workflow runs it right after checkout, before any
 dependency is installed, on the runner's own Node.

 @example
 ```bash
 DRY_RUN=true REPO=owner/name node package/monorepo-task/core-exec/src/cache-prune.ts
 ```
 */

import {
  branchNameOf,
  type CacheEntry,
  NOT_A_BRANCH,
  prunePlanOf,
} from './cache-prune-rules.ts';
import {
  jsonAt,
  type ProgramResult,
  requiredEnvironment,
  runProgram,
  runStep,
  say,
} from './github-actions-step-support.ts';

//region Asking GitHub

/**
 Entries one listing request asks for, the most GitHub gives.
 */
const ENTRIES_PER_PAGE = 100;

/**
 The status of a lookup of something that is not there.
 */
const NOT_FOUND_STATUS = 404;

/**
 Headers every request carries, so a change of GitHub's default API version cannot change what an answer means.
 */
const API_HEADERS: readonly string[] = [
  '--header',
  'Accept: application/vnd.github+json',
  '--header',
  'X-GitHub-Api-Version: 2022-11-28',
];

/**
 Runs one `gh api` request and keeps both of its streams.

 @param args - Arguments after the headers

 @returns What `gh` left

 @example
 ```ts
 const answer = await ghApi(['repos/owner/name/actions/caches',],);
 ```
 */
async function ghApi(args: readonly string[],): Promise<ProgramResult> {
  return await runProgram({
    file: 'gh',
    args: [
      'api',
      ...API_HEADERS,
      ...args,
    ],
    cwd: process.cwd(),
    captureStdout: true,
    captureStderr: true,
  },);
}

/**
 What a failed request said, for the error that ends the step.

 @param answer - What `gh` left

 @returns Its status and both streams

 @example
 ```ts
 throw new Error(`List failed: ${wordsOfFailure(answer,)}`,);
 ```
 */
function wordsOfFailure(answer: ProgramResult,): string {
  /**
   What `gh` said about the failure.
   */
  const said = answer
    .stderr
    .trim();
  /**
   The body it printed, which holds GitHub's own message.
   */
  const body = answer
    .stdout
    .trim();
  return `gh ended with status ${String(answer.status,)}: ${said} ${body}`;
}

/**
 The fields of a listed entry this program reads, with the type each must have.
 */
const ENTRY_FIELD_TYPES: Readonly<Record<keyof CacheEntry, 'number' | 'string'>> = {
  id: 'number',
  key: 'string',
  ref: 'string',
  size_in_bytes: 'number',
  created_at: 'string',
};

/**
 Whether a value of the listing holds the fields this program reads.

 @param value - One element of `actions_caches`

 @returns True when every field is there with its type

 @example
 ```ts
 isCacheEntry({ id: 1, key: 'k', ref: 'refs/heads/main', size_in_bytes: 1, created_at: '2026-12-01T00:00:00Z', });
 ```
 */
function isCacheEntry(value: unknown,): value is CacheEntry {
  if (((typeof value) !== 'object') || (value === null))
    return false;
  return Object.entries(ENTRY_FIELD_TYPES,)
    .every(function holds([name, type,]: readonly [
      string,
      string,
    ],): boolean {
      return (typeof Reflect.get(
        value,
        name,
      )) === type;
    },);
}

/**
 One page of the listing.

 @param text - The answer's body

 @returns Its entries and the number of entries the listing holds in all

 @throws {@link Error} When the body is not a cache listing, so nothing is decided from it

 @example
 ```ts
 cachePageOf('{"total_count":0,"actions_caches":[]}');
 ```
 */
function cachePageOf(text: string,): {
  readonly entries: readonly CacheEntry[];
  readonly total: number
} {
  /**
   The parsed body.
   */
  const body: unknown = JSON.parse(text,);
  /**
   The number of entries in all, when the body holds it.
   */
  const total: unknown = jsonAt({
    value: body,
    keys: ['total_count',],
  },);
  /**
   The entries of this page, when the body holds them.
   */
  const entries: unknown = jsonAt({
    value: body,
    keys: ['actions_caches',],
  },);
  if (((typeof total) !== 'number') || (!Array.isArray(entries,))
    || (!entries.every(isCacheEntry,)))
    throw new Error(`List failed: the answer is no cache listing: ${text}`,);
  return {
    entries,
    total,
  };
}

/**
 Every entry of the repository's cache, page by page.

 @param repository - `owner/name`

 @returns The entries in listing order

 @throws {@link Error} When a request fails

 @example
 ```ts
 const entries = await listAll('owner/name');
 ```
 */
async function listAll(repository: string,): Promise<readonly CacheEntry[]> {
  /**
   Entries of the pages read so far.
   */
  const all: CacheEntry[] = [];
  for (let page = 1; ; page += 1) {
    /**
     The listing request's answer for this page.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- whether there is a next page is known only from this one.
    const answer = await ghApi([
      `repos/${repository}/actions/caches?per_page=${String(ENTRIES_PER_PAGE,)}&page=${String(page,)}`,
    ],);
    if (answer.status !== 0)
      throw new Error(`List failed: ${wordsOfFailure(answer,)}`,);
    /**
     What this page holds.
     */
    const {
      entries,
      total,
    } = cachePageOf(answer.stdout,);
    all.push(...entries,);
    say(`Listed page ${String(page,)}: ${String(entries.length,)} entries of ${String(total,)}`,);
    if ((all.length >= total) || (entries.length === 0))
      return all;
  }
}

/**
 Whether GitHub says a branch is gone.

 @param repository - `owner/name`

 @param name - Branch name

 @returns True only on a 404 whose body names the missing branch

 @throws {@link Error} When the request got no HTTP answer at all

 @example
 ```ts
 const gone = await branchIsGone({ repository: 'owner/name', name: 'feat/a', },);
 ```
 */
async function branchIsGone(
  {
    repository,
    name,
  }: {
    readonly repository: string;
    readonly name: string;
  },
): Promise<boolean> {
  /**
   The lookup, with the status line and headers ahead of the body.
   */
  const answer = await ghApi([
    '--include',
    `repos/${repository}/branches/${encodeURIComponent(name,)}`,
  ],);
  /**
   The status line, the headers and the body, as `gh` printed them.
   */
  const printed = answer.stdout;
  /**
   Words of the status line, such as `HTTP/2.0 404 Not Found`.
   */
  const [protocol, status,] = printed.split(
    ' ',
    2,
  );
  if ((!(protocol ?? '').startsWith('HTTP/',)) || (status === undefined))
    throw new Error(`The lookup of branch ${name} got no HTTP answer: ${wordsOfFailure(answer,)}`,);
  return (Number(status,) === NOT_FOUND_STATUS) && printed.includes('"Branch not found"',);
}

//endregion Asking GitHub

//region The step

/**
 Deletes one entry, or says it would.

 @param repository - `owner/name`

 @param entry - Entry to delete

 @param dryRun - Whether to delete nothing

 @throws {@link Error} When the deletion fails

 @example
 ```ts
 await deleteEntry({ repository: 'owner/name', entry, dryRun: true, },);
 ```
 */
async function deleteEntry(
  {
    repository,
    entry,
    dryRun,
  }: {
    readonly repository: string;
    readonly entry: CacheEntry;
    readonly dryRun: boolean;
  },
): Promise<void> {
  say(`${dryRun ? 'Would delete' : 'Deleting'} ${entry.key} on ${entry.ref} (${String(entry.size_in_bytes,)} bytes)`,);
  if (dryRun)
    return;
  /**
   The deletion's answer.
   */
  const answer = await ghApi([
    '--method',
    'DELETE',
    `repos/${repository}/actions/caches/${String(entry.id,)}`,
  ],);
  if (answer.status !== 0)
    throw new Error(`Delete failed for ${entry.key}: ${wordsOfFailure(answer,)}`,);
}

/**
 Lists, asks about every branch that holds an entry, and deletes.

 @throws {@link StepExitError} When a variable the step needs is not set

 @throws {@link Error} When a request fails

 @example
 ```ts
 await prune();
 ```
 */
async function prune(): Promise<void> {
  // Without a token of its own, `gh` would act with whatever account the machine is signed in to.
  requiredEnvironment('GH_TOKEN',);
  /**
   `owner/name` of the repository whose cache is pruned.
   */
  const repository = requiredEnvironment('REPO',);
  /**
   Whether this run deletes nothing.
   */
  const dryRun = requiredEnvironment('DRY_RUN',) === 'true';
  /**
   Branch whose entries are never judged by a lookup.
   */
  const defaultBranch = process.env
    .DEFAULT_BRANCH
    ?? '';
  /**
   Every entry.
   */
  const all = await listAll(repository,);
  /**
   Refs of the branches that are gone.
   */
  const goneRefs = new Set<string>();
  for (const ref of new Set(all.map(function refOf(entry: CacheEntry,): string {
    return entry.ref;
  },),)) {
    /**
     The branch the ref names, when it names one.
     */
    const name = branchNameOf(ref,);
    if (name === NOT_A_BRANCH)
      continue;
    /**
     Whether GitHub no longer has it.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- one request at a time, which GitHub's secondary rate limit asks of a client.
    const gone = (name !== defaultBranch) && await branchIsGone({
      repository,
      name,
    },);
    say(`${ref}: ${gone ? 'gone, its entries go' : 'present, or its lookup did not say gone'}`,);
    if (gone)
      goneRefs.add(ref,);
  }

  /**
   What to delete.
   */
  const {
    ofGoneBranches,
    families,
  } = prunePlanOf({
    entries: all,
    goneRefs,
  },);
  /**
   Entries deleted, or that would be.
   */
  const deleted: CacheEntry[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- deletions run one at a time, so a failure stops the run at once. */
  for (const entry of ofGoneBranches) {
    await deleteEntry({
      repository,
      entry,
      dryRun,
    },);
    deleted.push(entry,);
  }
  for (const {
    id,
    kept,
    superseded,
  } of families) {
    say(`${id}: keeping ${kept.key}`,);
    for (const entry of superseded) {
      await deleteEntry({
        repository,
        entry,
        dryRun,
      },);
      deleted.push(entry,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /**
   Bytes the deleted entries held.
   */
  const freed = deleted.reduce(
    function addSize(
      sum: number,
      entry: CacheEntry,
    ): number {
      return sum + entry.size_in_bytes;
    },
    0,
  );
  say(`${dryRun ? 'Would delete' : 'Deleted'} ${String(deleted.length,)} entries, ${String(freed,)} bytes, across ${String(goneRefs.size,)} gone branches and ${String(families.length,)} families`,);
}

//endregion The step

await runStep(prune,);
