#!/usr/bin/env node

/**
 The last job of `.github/workflows/codeql.yml`: ends red while a CodeQL finding is open on `main`, so that GitHub's
 e-mail about the failed run tells the owner of each new one
 (`doc/decision/codeql-runs-once-a-week-and-only-looks-for-real-attackers.md`).

 The run's log is public and the findings are not, so it says how many are open and where to read them, and nothing about
 what they are.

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

await runStep(async function failWhileAFindingIsOpen(): Promise<void> {
  /**
   The repository whose findings are counted.
   */
  const repository = requiredEnvironment('GITHUB_REPOSITORY',);
  /**
   How many findings are open.
   */
  const open = await openFindingsOf(repository,);
  say(`Open CodeQL findings: ${String(open,)}`,);
  if (open > 0) {
    say(`::error::${String(open,)} CodeQL finding(s) are open. Repair each one, or dismiss it with a reason: https://github.com/${repository}/security/code-scanning?query=is%3Aopen+tool%3ACodeQL`,);
    throw new StepExitError(1,);
  }
},);
