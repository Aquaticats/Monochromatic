/**
 Picks what a run scans and writes the changed-entry list the later steps read.

 The pull-request and merge-group arms scan the cumulative merge-base comparison `origin/main...HEAD`, which already
 survives a cancelled run. Every other run scans the tree-to-tree delta from a validated baseline (issue 993), and falls
 back to the current tree whenever no listed run may serve as one: the first marked run, a rewritten `main`, an
 unreadable run list, or a head outside this checkout's history. The current tree is the only coverage-safe answer when
 validation state is unknown, which is why every fallback chooses it.

 The daily run and a run started by hand belong to the second kind, and the check chooser gives both the whole tree.
 Compared with `main`, the daily run on `main` would find no change and pass without reading a file, and a branch
 started by hand has no merge base in the runner's shallow checkout.

 `--raw` carries each entry's mode in the tree next to its path, which the file scan needs to tell a link from a file, and
 `--no-renames` keeps one record and one path per change, as `--name-only` did.

 @module
 */

import { EXCLUDE_GAMES, } from './ci-repository-paths.ts';
import { writeFile, } from 'node:fs/promises';

import {
  type BaselineCandidateSource,
  BaselineUnavailableError,
  selectValidatedBaseline,
} from './forbidden-strings-scan-baseline.ts';
import { gitOutcome, } from './forbidden-strings-scan-git-baseline-questions.ts';
import type { ScanStateFiles, } from './forbidden-strings-scan-state-files.ts';

/**
 The event names of the runs that propose a change to `main`, whose range is what they add to it.
 */
const PROPOSING_EVENTS: ReadonlySet<string> = new Set([
  'pull_request',
  'merge_group',
],);

/**
 The comparison the pull-request and merge-group arms scan against, which Git resolves to the merge base of the two.
 */
export const MERGE_BASE_COMPARISON = 'origin/main...HEAD';

/**
 The notice a run prints when its run list cannot be read, so the log says why it scanned the whole tree.
 */
export const UNREADABLE_RUN_LIST_NOTICE = '::notice::Workflow-run listing failed; scanning the current tree instead.';

/**
 What the scope decision needs to know about the run.
 */
export type ScopeRequest = {
  /**
   The event GitHub reported, such as `push` or `pull_request`.
   */
  readonly eventName: string;
  /**
   This run's own commit.
   */
  readonly head: string;
  /**
   The branch this run is for.
   */
  readonly branch: string;
  /**
   Where baseline candidates come from.
   */
  readonly baselineSource: BaselineCandidateSource;
  /**
   The files this run reads and writes under the runner's temporary folder.
   */
  readonly files: ScanStateFiles;
  /**
   The checkout.
   */
  readonly cwd: string;
};

/**
 Prints one line on standard output, as `echo` did.

 @param line - Text without its line break

 @example
 ```ts
 say({ line: UNREADABLE_RUN_LIST_NOTICE, });
 ```
 */
function say({ line, }: { readonly line: string; },): void {
  process.stdout
    .write(`${line}\n`,);
}

/**
 Prints one line on standard error, as `echo ... >&2` did.

 @param line - Text without its line break

 @example
 ```ts
 sayOnStandardError({ line: '::error::Could not list files changed against origin/main.', });
 ```
 */
function sayOnStandardError({ line, }: { readonly line: string; },): void {
  process.stderr
    .write(`${line}\n`,);
}

/**
 Chooses the scan scope and writes the state files the later steps read.

 A delta writes the raw changed-entry list and the comparison text; the fallback writes the whole-tree marker, and the
 changed list is left as it was.

 @param request - The event, the head, the branch, where candidates come from, the state files and the checkout

 @returns 0 when the scope was chosen, and the status to end the step with when it could not be

 @example
 ```ts
 const status = await selectScanScope({ eventName, head, branch, baselineSource, files, cwd });
 ```
 */
export async function selectScanScope(request: ScopeRequest,): Promise<number> {
  if (PROPOSING_EVENTS.has(request.eventName,))
    return await scopeMergeBaseRun({ request, },);
  return await scopeBaselineRun({ request, },);
}

/**
 Scans the cumulative merge-base comparison of a pull request or merge group.

 @param request - The run's scope request

 @returns 0 when the changed list was written, 1 when Git could not list it

 @example
 ```ts
 const status = await scopeMergeBaseRun({ request });
 ```
 */
async function scopeMergeBaseRun({ request, }: { readonly request: ScopeRequest; },): Promise<number> {
  /**
   Whether the comparison produced its listing.
   */
  const listed = await writeRawDiff({
    range: [MERGE_BASE_COMPARISON,],
    target: request.files
      .changedRaw,
    cwd: request.cwd,
  },);
  if (!listed) {
    sayOnStandardError({ line: '::error::Could not list files changed against origin/main.', },);
    return 1;
  }
  await writeComparison({
    files: request.files,
    comparison: MERGE_BASE_COMPARISON,
  },);
  return 0;
}

/**
 Scans the tree-to-tree delta from the nearest validated baseline, or the current tree when there is none.

 @param request - The run's scope request

 @returns 0 when the scope was chosen, 1 when Git could not list the delta

 @example
 ```ts
 const status = await scopeBaselineRun({ request });
 ```
 */
async function scopeBaselineRun({ request, }: { readonly request: ScopeRequest; },): Promise<number> {
  /**
   The listed run heads, newest first; empty when the listing could not be read at all.
   */
  const candidates = await readCandidateHeads({ request, },);
  /**
   The nearest ancestor whose own workflow revision carries the marker, when one exists.
   */
  const baseline = await selectValidatedBaseline({
    candidates,
    candidatesAreAncestors: request.baselineSource
      .namesOnlyAncestors,
    head: request.head,
    cwd: request.cwd,
  },);
  if (baseline.commit === undefined) {
    await markWholeTree({ files: request.files, },);
    await writeComparison({
      files: request.files,
      comparison: '',
    },);
    return 0;
  }
  /**
   The commit the delta is taken from.
   */
  const from = baseline.commit;
  /**
   Whether the comparison produced its listing.
   */
  const listed = await writeRawDiff({
    range: [
      from,
      request.head,
    ],
    target: request.files
      .changedRaw,
    cwd: request.cwd,
  },);
  if (!listed) {
    sayOnStandardError({ line: `::error::Could not list files changed since validated commit ${from}.`, },);
    return 1;
  }
  await writeComparison({
    files: request.files,
    comparison: `${from}..${request.head}`,
  },);
  return 0;
}

/**
 Reads the baseline candidates, reporting an unreadable run list instead of failing the run.

 An unreadable list means no run's head is known to be a validated tree, and the current tree is the only coverage-safe
 scope left, so the failure is a notice rather than the step's status.

 @param request - The run's scope request

 @returns The candidate heads, or an empty list when the source could not answer

 @example
 ```ts
 const candidates = await readCandidateHeads({ request });
 ```
 */
async function readCandidateHeads({ request, }: { readonly request: ScopeRequest; },): Promise<readonly string[]> {
  try {
    return await request.baselineSource
      .listCandidateHeads();
  }
  catch (error) {
    if (!(error instanceof BaselineUnavailableError))
      throw error;
    say({ line: UNREADABLE_RUN_LIST_NOTICE, },);
    return [];
  }
}

/**
 Marks the run as one that scans the whole tree, which the next steps read as "no changed-entry list exists".

 @param files - The run's state files

 @example
 ```ts
 await markWholeTree({ files });
 ```
 */
async function markWholeTree({ files, }: { readonly files: ScanStateFiles; },): Promise<void> {
  await writeFile(
    files.wholeTreeMarker,
    '',
  );
}

/**
 Writes what the changed entries were compared against, as `printf '%s\n'` wrote it.

 @param files - The run's state files

 @param comparison - The comparison text, empty for a whole-tree run

 @example
 ```ts
 await writeComparison({ files, comparison: 'origin/main...HEAD' });
 ```
 */
async function writeComparison(
  {
    files,
    comparison,
  }: {
    readonly files: ScanStateFiles;
    readonly comparison: string;
  },
): Promise<void> {
  await writeFile(
    files.comparison,
    `${comparison}\n`,
    'utf8',
  );
}

/**
 Writes one raw changed-entry listing, as `git diff --raw` printed it.

 @param range - The comparison's revisions

 @param target - The file to write the listing to

 @param cwd - The checkout

 @returns True when the listing was written, false when Git refused the comparison

 @example
 ```ts
 const listed = await writeRawDiff({ range: ['origin/main...HEAD'], target: files.changedRaw, cwd });
 ```
 */
async function writeRawDiff(
  {
    range,
    target,
    cwd,
  }: {
    readonly range: readonly string[];
    readonly target: string;
    readonly cwd: string;
  },
): Promise<boolean> {
  /**
   What the comparison left behind.
   */
  const outcome = await gitOutcome({
    args: [
      'diff',
      '--raw',
      '--no-renames',
      '--diff-filter=ACMRT',
      '-z',
      ...range,
      '--',
      EXCLUDE_GAMES,
    ],
    cwd,
  },);
  if (outcome.status !== 0) {
    // Git's own words reach the step's log, as they did when only the listing was redirected to the file.
    process.stderr
      .write(outcome.stderr,);
    return false;
  }
  await writeFile(
    target,
    outcome.stdout,
  );
  return true;
}
