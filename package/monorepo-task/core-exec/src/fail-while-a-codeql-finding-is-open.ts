#!/usr/bin/env node

/**
 The last job of `.github/workflows/codeql.yml`: ends red while a CodeQL finding is open on `main`, so that GitHub's
 e-mail about the failed run tells the owner of each new one
 (`doc/decision/codeql-runs-once-a-week-and-only-looks-for-real-attackers.md`).

 The run's log is public and the findings are not, so it says how many are open and where to read them, and nothing about
 what they are.

 It ends red as well when GitHub could not process the newest result of a part of the scan. GitHub then keeps the part's older
 findings and names no new one, while the job that made the result ends green ("Unknown Error", run 52971411916).

 Reads `GH_TOKEN` (which `gh` itself uses, with `security-events: read`) and `GITHUB_REPOSITORY` (`owner/name`).

 Imports only `node:` modules and sibling files that do, because the job runs it right after checkout, on the runner's own
 Node.

 @example
 ```bash
 GITHUB_REPOSITORY=owner/name node package/monorepo-task/core-exec/src/fail-while-a-codeql-finding-is-open.ts
 ```
 */

import {
  requiredEnvironment,
  runProgram,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 How many CodeQL findings are open on `main`.

 @param repository - `owner/name`

 @returns the number over all pages of the listing

 @throws {@link Error} When GitHub does not answer with a listing, so a failed request never counts as no finding

 @example
 ```ts
 await openFindingsOf('owner/name'); // 3
 ```
 */
async function openFindingsOf(repository: string,): Promise<number> {
  /**
   One line for each page of the listing, holding the number of findings on it.
   */
  const answer = await runProgram({
    file: 'gh',
    args: [
      'api',
      '--paginate',
      `repos/${repository}/code-scanning/alerts?state=open&tool_name=CodeQL&ref=refs/heads/main&per_page=100`,
      '--jq',
      'length',
    ],
    cwd: process.cwd(),
    captureStdout: true,
  },);
  /**
   What `gh` printed.
   */
  const printed = answer.stdout
    .trim();
  /**
   The number of findings on each page, and no number for a line that holds none.
   */
  const pages = printed
    .split('\n',)
    .map(function countOf(line: string,): number {
      return (line === '') ? Number.NaN : Number(line,);
    },);
  /**
   Whether each page gave a number.
   */
  const everyPageCounted = pages.every(function isCount(page: number,): boolean {
    return Number.isInteger(page,);
  },);
  if ((answer.status !== 0) || (!everyPageCounted))
    throw new Error(`GitHub did not list the CodeQL findings: gh ended with status ${String(answer.status,)}`,);
  return pages.reduce(
    function sum(
      total: number,
      page: number,
    ): number {
      return total + page;
    },
    0,
  );
}

/**
 The parts of the scan whose newest result on `main` GitHub could not process.

 @param repository - `owner/name`

 @returns each part's category, none when all were processed

 @throws {@link Error} When GitHub does not list the results, so a failed request never counts as all processed

 @example
 ```ts
 await unprocessedPartsOf('owner/name'); // ['/language:rust/most-crates']
 ```
 */
async function unprocessedPartsOf(repository: string,): Promise<readonly string[]> {
  /**
   One line for each part whose newest result carries an error.
   */
  const answer = await runProgram({
    file: 'gh',
    args: [
      'api',
      `repos/${repository}/code-scanning/analyses?tool_name=CodeQL&ref=refs/heads/main&per_page=100`,
      '--jq',
      'group_by(.category) | map(max_by(.created_at)) | .[] | select(.error != "") | .category',
    ],
    cwd: process.cwd(),
    captureStdout: true,
  },);
  if (answer.status !== 0) throw new Error(`GitHub did not list the CodeQL results: gh ended with status ${String(answer.status,)}`,);
  return answer.stdout
    .split('\n',)
    .filter(function isPart(line: string,): boolean {
      return line !== '';
    },);
}

await runStep(async function failWhileAFindingIsOpen(): Promise<void> {
  /**
   The repository whose findings are counted.
   */
  const repository = requiredEnvironment('GITHUB_REPOSITORY',);
  /**
   The parts whose findings are not the newest ones.
   */
  const unprocessed = await unprocessedPartsOf(repository,);
  for (const part of unprocessed)
    say(`::error::GitHub could not process the newest CodeQL result of ${part}, so its findings are the older ones. Start the scan again.`,);
  /**
   How many findings are open.
   */
  const open = await openFindingsOf(repository,);
  say(`Open CodeQL findings: ${String(open,)}`,);
  if (open > 0) {
    say(`::error::${String(open,)} CodeQL finding(s) are open. Repair each one, or dismiss it with a reason: https://github.com/${repository}/security/code-scanning?query=is%3Aopen+tool%3ACodeQL`,);
  }
  if ((open > 0) || (unprocessed.length > 0)) throw new StepExitError(1,);
},);
