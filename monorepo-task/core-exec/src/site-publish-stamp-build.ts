#!/usr/bin/env node

/**
 The "Stamp the commit and the build id, then check the commit out" step of `.github/workflows/site-publish.yml`.

 The commit to publish must be the full lowercase hex hash of a commit on `origin/main`. Only a commit that passed both
 checks is checked out, so the input is never used before it is checked. The build id is stamped here and nowhere else,
 from one read of one clock: the manifest, the release and every check carry the string this step writes.

 Reads `INPUT_COMMIT` and appends `commit` and `build` to `GITHUB_OUTPUT`. Runs in a checkout that holds the whole
 history. The step runs this file as the commit the run was dispatched on holds it, before it checks the other commit
 out.

 Imports only `node:` modules and sibling files that do, because the step runs before dependencies are installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/site-publish-stamp-build.ts
 ```
 */

import {
  appendToRunnerFile,
  runProgram,
  runStep,
  say,
} from './github-actions-step-support.ts';
import {
  FULL_COMMIT_DIGITS,
  siteBuildId,
} from './site-publish-build-id.ts';

/**
 The branch a published commit must be on, as the checkout fetched it.
 */
const PUBLISHED_REF = 'origin/main';

/* oxlint-disable no-restricted-syntax/no-regex -- one anchored class of a fixed count over one environment value, linear. */
/**
 The shape of the commit input: a full hash and nothing else, so it can never be read as an option of `git`.
 */
const COMMIT_PATTERN = /^[0-9a-f]{40}$/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/**
 Runs `git` and refuses the publish with what `git` said when it does not answer 0.

 @param args - Arguments of `git`

 @param refusal - What the step says, from the status `git` ended with

 @throws {@link Error} When `git` does not answer 0, with the refusal and what `git` printed to standard error
 */
async function gitOrRefuse(
  {
    args,
    refusal,
  }: {
    readonly args: readonly string[];
    readonly refusal: (status: number,) => string;
  },
): Promise<void> {
  /**
   What `git` answered, both streams kept out of the log.
   */
  const answer = await runProgram({
    file: 'git',
    args,
    captureStdout: true,
    captureStderr: true,
    cwd: process.cwd(),
  },);
  if (answer.status !== 0) {
    /**
     What `git` printed about it.
     */
    const said = answer.stderr
      .trim();
    throw new Error(`${refusal(answer.status,)}: ${said}`,);
  }
}

await runStep(async function stampSiteBuild(): Promise<void> {
  /**
   The commit the run was asked to publish.
   */
  const commit = process.env
    .INPUT_COMMIT
    ?? '';
  if (!COMMIT_PATTERN.test(commit,)) {
    throw new Error(
      `The commit input is not a full ${FULL_COMMIT_DIGITS}-digit lowercase hex hash: '${commit}'. Pass the commit as \`git rev-parse\` prints it, and nothing was built.`,
    );
  }
  await gitOrRefuse({
    args: [
      'merge-base',
      '--is-ancestor',
      commit,
      PUBLISHED_REF,
    ],
    refusal: function notOnThePublishedRef(status: number,): string {
      return `git merge-base --is-ancestor ${commit} ${PUBLISHED_REF} answered ${status}, so this commit is not on ${PUBLISHED_REF} and nothing was built`;
    },
  },);
  await gitOrRefuse({
    args: [
      'checkout',
      '--detach',
      commit,
    ],
    refusal: function notCheckedOut(status: number,): string {
      return `git checkout --detach ${commit} answered ${status}, so the commit to publish could not be checked out and nothing was built`;
    },
  },);
  /**
   The id of this publish.
   */
  const build = siteBuildId({
    commit,
    at: new Date(),
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `commit=${commit}\nbuild=${build}\n`,
  },);
  say(`build ${build}`,);
},);
