#!/usr/bin/env node

/**
 The "Add the dependent version bumps to the version pull request" step of `.github/workflows/npm-release.yml`: runs the
 dependent version bump policy, commits the result on the version pull request's branch, and pushes it, unless nothing
 changed.

 The step's commands are the ones the workflow's bash step ran, now as one Node program so the workflow shell rules read
 one command. Imports only `node:` modules and sibling files that do, because the workflow runs it with the runner's Node
 and the tools the job installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/npm-release-dependent-bumps.ts
 ```
 */

import {
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  runStep,
  StepExitError,
} from './github-actions-step-support.ts';

//region Constants

/**
 The Pants target that writes the dependent version bumps the plan asks for.
 */
const VERSION_DEPENDENTS_TARGET = '//:changeset.version_dependents';

/**
 Prefix of the branch the changesets action opened for this version.
 */
const VERSION_BRANCH_PREFIX = 'changeset-release/';

/**
 Author name of the commit the step makes, the bot that opened the pull request.
 */
const COMMIT_AUTHOR_NAME = 'github-actions[bot]';

/**
 Author address of the commit the step makes, which GitHub attributes to the bot.
 */
const COMMIT_AUTHOR_EMAIL = '41898282+github-actions[bot]@users.noreply.github.com';

/**
 Commit message of the dependent version bumps, which changesets itself does not write.
 */
const COMMIT_MESSAGE = 'chore(*): ripple dependent versions';

/**
 Status `git diff --cached --quiet` ends with when there is a difference to commit.
 */
const DIFF_FOUND_STATUS = 1;

//endregion Constants

//region The step

/**
 Runs the dependent version bump step: computes the bumps, commits them when the working tree changed, and pushes the
 version branch.

 @throws {@link StepExitError} With the failing program's own status when one fails, and with status 1 when the
 environment names no version branch

 @example
 ```ts
 await addDependentBumps({ cwd: process.cwd(), refName: 'main', },);
 ```
 */
async function addDependentBumps(
  {
    cwd,
    refName,
  }: {
    readonly cwd: string;
    readonly refName: string;
  },
): Promise<void> {
  /**
   The version pull request's branch, which the changesets action named after the ref.
   */
  const versionBranch = `${VERSION_BRANCH_PREFIX}${refName}`;
  await runProgramOrEnd({
    file: 'pants',
    args: [
      '--no-pantsd',
      'export-codegen',
      VERSION_DEPENDENTS_TARGET,
    ],
    cwd,
  },);
  await runProgramOrEnd({
    file: 'git',
    args: [
      'fetch',
      'origin',
      versionBranch,
    ],
    cwd,
  },);
  await runProgramOrEnd({
    file: 'git',
    args: [
      'reset',
      '--mixed',
      'FETCH_HEAD',
    ],
    cwd,
  },);
  await runProgramOrEnd({
    file: 'git',
    args: [
      'add',
      '--all',
    ],
    cwd,
  },);
  /**
   What the staged-diff question left; status 0 means nothing is staged.
   */
  const stagedDiff = await runProgram({
    file: 'git',
    args: [
      'diff',
      '--cached',
      '--quiet',
    ],
    cwd,
  },);
  if (stagedDiff.status === 0)
    return;
  if (stagedDiff.status !== DIFF_FOUND_STATUS)
    throw new StepExitError(stagedDiff.status,);
  await runProgramOrEnd({
    file: 'git',
    args: [
      '-c',
      `user.name=${COMMIT_AUTHOR_NAME}`,
      '-c',
      `user.email=${COMMIT_AUTHOR_EMAIL}`,
      'commit',
      '-m',
      COMMIT_MESSAGE,
    ],
    cwd,
  },);
  await runProgramOrEnd({
    file: 'git',
    args: [
      'push',
      'origin',
      `HEAD:${versionBranch}`,
    ],
    cwd,
  },);
}

//endregion The step

if (import.meta.main) {
  await runStep(async function runDependentBumps(): Promise<void> {
    await addDependentBumps({
      cwd: process.cwd(),
      refName: requiredEnvironment('GITHUB_REF_NAME',),
    },);
  },);
}
