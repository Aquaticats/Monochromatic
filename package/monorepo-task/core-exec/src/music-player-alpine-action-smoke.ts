/**
 The smoke-test and release-build steps of `.github/actions/music-player-alpine/action.yml`.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';

import {
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import {
  boundsOf,
  podmanOrEnd,
} from './music-player-alpine-action-podman.ts';
import { wordsOf, } from './music-player-release-action-support.ts';

/**
 Runs the smoke test in the Alpine smoke image, the "Smoke test (app inside the nested compositor)" step.

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await runAlpineSmokeTest();
 ```
 */
export async function runAlpineSmokeTest(): Promise<void> {
  /**
   The runner temporary folder.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   The checked-out workspace root.
   */
  const workspace = requiredEnvironment('GITHUB_WORKSPACE',);
  /**
   The CPU count the smoke container receives.
   */
  const buildCpus = requiredEnvironment('BUILD_CPUS',);
  /**
   Extra container options as the shell's unquoted variable gives them.
   */
  const extra = wordsOf(requiredEnvironment('CONTAINER_EXTRA_OPTIONS',),);
  await runProgramOrEnd({
    file: 'mkdir',
    args: [
      '--parents',
      `${runnerTemp}/smoke-out`,
    ],
    cwd: process.cwd(),
  },);
  await podmanOrEnd([
    'run',
    '--rm',
    '--memory=4g',
    `--cpus=${buildCpus}`,
    ...extra,
    '--security-opt',
    'label=disable',
    '--volume',
    `${runnerTemp}/bin/music-player:/opt/music-player/music-player:ro`,
    '--volume',
    `${runnerTemp}/bin/nws:/opt/music-player/nws:ro`,
    '--volume',
    `${workspace}/package/music-player/desktop-app/fixture:/opt/music-player/fixture:ro`,
    '--volume',
    `${runnerTemp}/smoke-out:/tmp/smoke-out`,
    'music-player-alpine-smoke',
    'music-player-smoke',
  ],);
}

/**
 Builds the release binary with fresh cargo and target directories in the Alpine image, the "Build the release binary in
 the Alpine image" step.

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await buildAlpineReleaseBinary();
 ```
 */
export async function buildAlpineReleaseBinary(): Promise<void> {
  /**
   The build bounds and extra option words.
   */
  const bounds = boundsOf();
  /**
   The runner temporary folder that holds the fresh registry and target directories.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   The checked-out workspace root.
   */
  const workspace = requiredEnvironment('GITHUB_WORKSPACE',);
  /**
   The notices path relative to the workspace root.
   */
  const notices = requiredEnvironment('NOTICES',);
  await runProgramOrEnd({
    file: 'mkdir',
    args: [
      '--parents',
      `${runnerTemp}/cargo`,
      `${runnerTemp}/target`,
    ],
    cwd: process.cwd(),
  },);
  await podmanOrEnd([
    'run',
    '--rm',
    `--memory=${bounds.memory}`,
    `--cpus=${bounds.cpus}`,
    ...bounds.extra,
    '--security-opt',
    'label=disable',
    '--volume',
    `${workspace}/package/music-player:/src:ro`,
    '--volume',
    `${runnerTemp}/cargo:/cargo`,
    '--volume',
    `${runnerTemp}/target:/target`,
    '--volume',
    `${workspace}/${notices}:/notices/THIRD-PARTY-LICENSES.txt:ro`,
    '--env',
    'CARGO_HOME=/cargo',
    '--env',
    'CARGO_TARGET_DIR=/target',
    '--env',
    'SLINT_ENABLE_EXPERIMENTAL_FEATURES=internal-types',
    '--env',
    'MUSIC_PLAYER_THIRD_PARTY_LICENSES=/notices/THIRD-PARTY-LICENSES.txt',
    '--env',
    'MUSIC_PLAYER_REQUIRE_THIRD_PARTY_LICENSES=true',
    '--workdir',
    '/src/desktop-app',
    'music-player-alpine-build',
    'cargo',
    'build',
    '--release',
    '--locked',
    '--features',
    'alsa-fallback',
  ],);
  await runProgramOrEnd({
    file: 'ls',
    args: [
      '-l',
      `${runnerTemp}/target/release/music-player`,
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'du',
    args: [
      '--summarize',
      '--human-readable',
      `${runnerTemp}/cargo`,
      `${runnerTemp}/target`,
    ],
    cwd: process.cwd(),
  },);
}

/**
 Whether one line of the notices text starts with the crate name and a version digit, as `grep --extended-regexp
 "^CRATE [0-9]"` checks.

 @param text - Whole notices file text

 @param crate - Crate name to look for

 @returns True when a line begins with `crate` and a space followed by a digit

 @example
 ```ts
 const named = noticesNameCrate({ text: 'slint 1.18.1\n', crate: 'slint', },); // true
 ```
 */
function noticesNameCrate(
  {
    text,
    crate,
  }: {
    readonly text: string;
    readonly crate: string;
  },
): boolean {
  /**
   The line prefix a crate entry has.
   */
  const prefix = `${crate} `;
  for (const line of text.split('\n',)) {
    if (!line.startsWith(prefix,))
      continue;
    /**
     The character after the crate name and space.
     */
    const next = line[prefix.length] ?? '';
    if (('0' <= next) && (next <= '9'))
      return true;
  }
  return false;
}

/**
 Checks the release binary's version, embedded notices and named crates in the Alpine runtime image, the "Smoke test the
 binary in the runtime image (--version)" step.

 @throws {@link StepExitError} With the failing command's status or 1 when a check failed

 @example
 ```ts
 await smokeTestAlpineRuntimeBinary();
 ```
 */
export async function smokeTestAlpineRuntimeBinary(): Promise<void> {
  /**
   The runner temporary folder.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   The CPU count the runtime container receives.
   */
  const buildCpus = requiredEnvironment('BUILD_CPUS',);
  /**
   Extra container options as the shell's unquoted variable gives them.
   */
  const extra = wordsOf(requiredEnvironment('CONTAINER_EXTRA_OPTIONS',),);
  /**
   The product version the binary must print.
   */
  const version = requiredEnvironment('VERSION',);
  /**
   The notices path relative to the repository root.
   */
  const notices = requiredEnvironment('NOTICES',);
  /**
   Arguments shared by both runtime container runs.
   */
  const runArgs = [
    'run',
    '--rm',
    '--memory=4g',
    `--cpus=${buildCpus}`,
    ...extra,
    '--security-opt',
    'label=disable',
    '--volume',
    `${runnerTemp}/target/release/music-player:/usr/local/bin/music-player:ro`,
    'music-player-alpine-runtime',
    'music-player',
  ];
  /**
   What `music-player --version` printed.
   */
  const versionRun = await runProgram({
    file: 'podman',
    args: [
      ...runArgs,
      '--version',
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (versionRun.status !== 0)
    throw new StepExitError(versionRun.status,);
  /**
   The version line with the trailing newlines `$(...)` removes.
   */
  const out = withoutTrailingLineBreaks(versionRun.stdout,);
  say(out,);
  if (out !== `music-player ${version}`) {
    say(`::error::Expected 'music-player ${version}' from --version, got '${out}'.`,);
    throw new StepExitError(1,);
  }
  /**
   Where `--licenses` output is written for the byte comparison.
   */
  const licensesPath = `${runnerTemp}/licenses.txt`;
  /**
   The `--licenses` container run, whose standard output is written to the comparison file.
   */
  const licensesRun = await runProgram({
    file: 'podman',
    args: [
      ...runArgs,
      '--licenses',
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (licensesRun.status !== 0)
    throw new StepExitError(licensesRun.status,);
  await writeFile(
    licensesPath,
    licensesRun.stdout,
    'utf8',
  );
  /**
   The status of the byte-for-byte comparison with the notices job's file.
   */
  const comparison = await runProgram({
    file: 'cmp',
    args: [
      notices,
      licensesPath,
    ],
    cwd: process.cwd(),
  },);
  if (comparison.status !== 0) {
    say('::error::music-player --licenses does not print the notices the notices job wrote.',);
    throw new StepExitError(1,);
  }
  /**
   The notices text, read for the crate name checks.
   */
  const licenses = await readFile(
    licensesPath,
    'utf8',
  );
  for (const crate of [
    'slint',
    'symphonia',
    'twox-hash',
    'turso_core',
    'cpal',
    'alsa',
  ]) {
    if (!noticesNameCrate({
      text: licenses,
      crate,
    },)) {
      say(`::error::The license notices printed by --licenses do not name the crate ${crate}.`,);
      throw new StepExitError(1,);
    }
  }
}
