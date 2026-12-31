#!/usr/bin/env node

/**
 Prints the packages whose tests a branch's changes reach beyond the packages it changes, by the check chooser's own
 selection, and the GitHub command that tests each under only the checks that took it.

 Run from the branch's worktree:

 ```sh
 node package/monorepo-task/core-exec/src/packages-beyond-a-branch-change.ts
 ```

 @module
 */

import {
  otherPackagesReachedOf,
  type ReachedPackages,
} from './ci-push-checks-other-packages-reached.ts';
import {
  run,
} from './land-a-branch-running-a-program.ts';

//region Naming the other packages reached

/**
 The checks that test packages or crates, in the order a command names them.
 */
const TEST_CHECK_IDS: readonly string[] = [
  'rust-tests',
  'package-tests',
  'browser-tests',
  'windows-firewall-tests',
  'windows-crate-tests',
];

/**
 The packages one group of checks takes, and those checks in the order a command names them.
 */
type LineGroup = {
  readonly checks: readonly string[];
  readonly packages: readonly string[];
};

/**
 The one line naming the other packages reached and the GitHub command for each group of packages the same checks took.

 @param branch - the branch name the GitHub dispatch runs from

 @param reached - each check that reached other packages, with its package folders

 @returns the line, or an empty string when no other package is reached

 @example
 ```ts
 lineOfOtherPackages({ branch: 'feature', reached: [{ check: 'rust-tests', packages: ['package/a/core'] }] });
 ```
 */
export function lineOfOtherPackages({
  branch,
  reached,
}: {
  readonly branch: string;
  readonly reached: readonly ReachedPackages[];
},): string {
  /**
   The checks that took each reached package folder.
   */
  const checksOf = new Map<string, Set<string>>();
  for (const entry of reached) {
    for (const folder of entry.packages) {
      /**
       The checks that took this folder so far.
       */
      const checks = checksOf.get(folder,) ?? new Set<string>();
      checks.add(entry.check,);
      checksOf.set(
        folder,
        checks,
      );
    }
  }
  if (checksOf.size === 0) return '';
  /**
   The reached folders, ordered.
   */
  const folders = [...checksOf.keys(),].toSorted(function byFolder(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
  /**
   The folders grouped by the checks that took them.
   */
  const groups = new Map<string, LineGroup>();
  for (const folder of folders) {
    /**
     The checks that took this folder, in command order.
     */
    const checks = TEST_CHECK_IDS.filter(function isTaker(id: string,): boolean {
      return checksOf.get(folder,)
        ?.has(id,)
        ?? false;
    },);
    /**
     What names this group of checks.
     */
    const key = checks.join(' ',);
    /**
     The group already held for these checks, if any.
     */
    const held = groups.get(key,);
    groups.set(
      key,
      {
        checks,
        packages: [
          ...held?.packages ?? [],
          folder,
        ],
      },
    );
  }
  /**
   Each reached folder with the checks that took it.
   */
  const named = folders.map(function nameOf(folder: string,): string {
    /**
     The checks that took this folder, in command order.
     */
    const checks = TEST_CHECK_IDS.filter(function isTaker(id: string,): boolean {
      return checksOf.get(folder,)
        ?.has(id,)
        ?? false;
    },)
      .join(' ',);
    return `${folder} (${checks})`;
  },)
    .join(', ',);
  /**
   One GitHub command for each group of packages the same checks took.
   */
  const commands = [...groups.values(),].toSorted(function byFirstPackage(
    left: LineGroup,
    right: LineGroup,
  ): number {
    return (left.packages[0] ?? '')
      .localeCompare(right.packages[0] ?? '',);
  },)
    .map(function commandOf(group: LineGroup,): string {
      /**
       The checks named in this command.
       */
      const checks = group.checks
        .join(' ',);
      /**
       The packages named in this command.
       */
      const packages = group.packages
        .join(' ',);
      return `gh workflow run push-checks.yml --ref ${branch} --field checks='${checks}' --field packages='${packages}'`;
    },)
    .join('; ',);
  return `other packages reached: ${named}; ${commands}`;
}

/**
 The line a branch's landing prints, or an empty string when its changes reach no package beyond its own.

 @param worktree - the branch's worktree

 @param branch - the branch name

 @param environment - the environment every program gets

 @returns the line, or an empty string

 @example
 ```ts
 await otherPackagesReachedLineOf({ worktree: '/r', branch: 'feature', environment: process.env });
 ```
 */
export async function otherPackagesReachedLineOf({
  worktree,
  branch,
  environment,
}: {
  readonly worktree: string;
  readonly branch: string;
  readonly environment: NodeJS.ProcessEnv;
},): Promise<string> {
  return lineOfOtherPackages({
    branch,
    reached: await otherPackagesReachedOf({
      worktree,
      environment,
    },),
  },);
}

//endregion Naming the other packages reached

if (import.meta.main) {
  /**
   The branch's worktree, which the command runs in.
   */
  const worktree = process.cwd();
  /**
   What Git answered for the branch name.
   */
  const answer = await run({
    program: 'git',
    args: [
      'rev-parse',
      '--abbrev-ref',
      'HEAD',
    ],
    cwd: worktree,
    environment: process.env,
  },);
  if (answer.exitStatus !== 0) {
    /**
     Git's refusal text.
     */
    const stderr = answer.stderr
      .trim();
    throw new Error(`git could not name the branch: ${stderr}`,);
  }
  /**
   The branch's checked-out branch name.
   */
  const branch = answer.stdout
    .trim();
  /**
   The line to print, or an empty string.
   */
  const line = await otherPackagesReachedLineOf({
    worktree,
    branch,
    environment: process.env,
  },);
  if (line !== '') console.log(line,);
}
