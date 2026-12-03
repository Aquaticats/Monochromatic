#!/usr/bin/env node

/**
 The "Stamp the commit and the build id" step of `.github/workflows/site-publish.yml`.

 It refuses a commit that is not a full lowercase hex hash of a commit `origin/main` holds, and stamps the one string the
 manifest, the release and every check carry: the UTC creation time with dots between its fields, then the commit's first
 twelve hex characters. `systemd-sysupdate` orders versions with `strverscmp_improved`, so the date fields order by date
 and the suffix only breaks a tie inside one second
 (package/ssg/aquati.cat/DESIGN.site-update-of-2026-12.md, Part 3, "The workflow").

 Reads `INPUT_COMMIT` and `GITHUB_OUTPUT` from the environment, and appends `commit` and `build` to the runner file the
 second one names. Imports `node:` modules only, because the job runs it before any dependency is installed.

 @example
 ```bash
 INPUT_COMMIT=4f3a1b2c9d0e4f3a1b2c9d0e4f3a1b2c9d0e4f3a GITHUB_OUTPUT=/tmp/out \
   node package/ssg/aquati.cat/src/publish-steps/stamp-build-id.ts
 ```
 */

import { spawnSync, } from 'node:child_process';
import { appendFileSync, } from 'node:fs';

/**
 Hex digits of a full Git commit hash.
 */
const FULL_COMMIT_DIGITS = 40;

/**
 Hex digits of the commit the build id's suffix carries.
 */
const BUILD_COMMIT_DIGITS = 12;

/**
 A full lowercase hex commit hash, and nothing else.
 */
const FULL_COMMIT_PATTERN = new RegExp(`^[0-9a-f]{${String(FULL_COMMIT_DIGITS,)}}$`,);

/**
 The ref the dispatched commit has to be an ancestor of, which is the branch this workflow publishes from.
 */
const PUBLISHED_REF = 'origin/main';

/**
 Reads a variable the runner sets for every step.

 @param name - Environment variable name

 @returns Its value

 @throws Error When the variable is absent, naming the step's environment
 */
function requiredEnvironment(name: string,): string {
  const value = process.env[name];
  if (value === undefined || value === '')
    throw new Error(
      `The environment variable ${name} is unset, and this step cannot run without it. Set it in the env block of the workflow step that runs this program; GitHub itself sets only the GITHUB_* and RUNNER_* names.`,
    );
  return value;
}

/**
 Ends the step when the commit is not an ancestor of the published branch.

 @param commit - The full hash the dispatch named

 @throws Error When `git merge-base --is-ancestor` answers anything but zero, naming what `git` said
 */
function assertOnPublishedRef(commit: string,): void {
  const answer = spawnSync(
    'git',
    ['merge-base', '--is-ancestor', commit, PUBLISHED_REF,],
    { encoding: 'utf8', },
  );
  if (answer.status === 0)
    return;
  const detail = (answer.stderr ?? '').trim();
  throw new Error(
    `git merge-base --is-ancestor ${commit} ${PUBLISHED_REF} did not answer zero (${String(answer.status,)}; ${answer.error === undefined ? 'no spawn fault' : String(answer.error,)}), so this commit is not on ${PUBLISHED_REF} and nothing was built. git said: ${detail === '' ? 'nothing' : detail}`,
  );
}

/**
 A UTC clock field padded to the two digits a build id spells it with.

 @param value - The field, from a `getUTC*` accessor

 @returns The field as two digits

 @example
 ```ts
 twoDigits(4,);
 // => '04'
 ```
 */
function twoDigits(value: number,): string {
  return String(value,).padStart(2, '0',);
}

/**
 The build id this publish carries, from the current UTC time and the commit's first twelve hex digits.

 The fields are the ones `date --utc +%Y.%m.%d.%H%M%S` prints, so a reader who knows that command knows this string.

 @param commit - The full hash the dispatch named

 @returns The build id, for example `2026.12.03.041500-4f3a1b2c9d0e`

 @example
 ```ts
 buildId('4f3a1b2c9d0e4f3a1b2c9d0e4f3a1b2c9d0e4f3a',);
 // => the UTC stamp of the day, then '-4f3a1b2c9d0e'
 ```
 */
function buildId(commit: string,): string {
  const now = new Date();
  const date = [
    String(now.getUTCFullYear(),),
    twoDigits(now.getUTCMonth() + 1,),
    twoDigits(now.getUTCDate(),),
  ].join('.',);
  const time = [
    twoDigits(now.getUTCHours(),),
    twoDigits(now.getUTCMinutes(),),
    twoDigits(now.getUTCSeconds(),),
  ].join('',);
  return `${date}.${time}-${commit.slice(0, BUILD_COMMIT_DIGITS,)}`;
}

/**
 Checks the input, and writes the two outputs every later job reads.

 @throws Error When the commit is not a full hash, or is not on the published branch
 */
function stamp(): void {
  const commit = requiredEnvironment('INPUT_COMMIT',);
  if (!FULL_COMMIT_PATTERN.test(commit,)) {
    throw new Error(
      `The commit input is not a full ${String(FULL_COMMIT_DIGITS,)}-digit lowercase hex hash: '${commit}'. Pass the commit as \`git rev-parse\` prints it, and nothing was built.`,
    );
  }
  assertOnPublishedRef(commit,);
  const build = buildId(commit,);
  appendFileSync(
    requiredEnvironment('GITHUB_OUTPUT',),
    `commit=${commit}\nbuild=${build}\n`,
  );
  console.log(`commit ${commit}`,);
  console.log(`build ${build}`,);
}

stamp();
