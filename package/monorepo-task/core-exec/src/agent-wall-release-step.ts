#!/usr/bin/env node

/**
 The step program of `.github/workflows/agent-wall-release.yml`, one subcommand per long step:

 - `test`: runs the release and its extracted adapters with loopback providers in the test container, with the job's
   bounds, and reads the program's version into the container's `/build/version`.
 - `export`: copies the version and the archive out of the container, removes the container, checks the version's form,
   writes it to the step's outputs and writes `SHA256SUMS` beside the archive.
 - `publish`: creates the GitHub pre-release with the archive, its checksum and the release notes.

 Reads `BUILD_MEMORY`, `BUILD_CPUS`, `CONTAINER_EXTRA_OPTIONS`, `RUNNER_TEMP`, `VERSION`, `GITHUB_SERVER_URL`,
 `GITHUB_REPOSITORY` and `GITHUB_SHA`, and `gh` reads `GH_TOKEN`.

 Imports only `node:` modules and sibling files that do, because the archive and publish jobs run it on the runner's own
 Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/agent-wall-release-step.ts test
 ```
 */

import { mkdir, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  appendToRunnerFile,
  failWith,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  runStep,
  StepExitError,
} from './github-actions-step-support.ts';
import { runProgramIntoFileOrEnd, } from './run-program-into-file.ts';
import { wordsOf, } from './shell-word-splitting.ts';

//region Constants

/**
 The image the test container runs.
 */
const IMAGE_NAME = 'agent-wall-release';

/**
 The name the test container keeps after it exits, so the export step copies its files out and removes it.
 */
const CONTAINER_NAME = 'wall';

/**
 The release archive's file name inside the container and in the published files.
 */
const ARCHIVE_NAME = 'agent-wall-linux-x86_64.tar.gz';

/**
 The file that holds the program's version line, below the runner temporary folder.
 */
const VERSION_FILE_NAME = 'version';

/**
 The checksums file's name, beside the archive.
 */
const CHECKSUMS_FILE_NAME = 'SHA256SUMS';

/**
 Where the program prints its version inside the test container.
 */
const CONTAINER_VERSION_PATH = '/build/version';

/**
 Where the test builds the release archive inside the test container.
 */
const CONTAINER_ARCHIVE_PATH = `/build/${ARCHIVE_NAME}`;

/**
 The label every release version ends with, after the three numbers.
 */
const ALPHA_LABEL = 'alpha.';

/**
 The commands the test container runs, with `-e` stopping at the first failure.
 */
const TEST_SCRIPT = [
  'node tests/isolated.ts --release',
  '/build/release/aw --version > /build/version',
  'echo "memory.peak=$(cat /sys/fs/cgroup/memory.peak 2>/dev/null || echo unavailable)"',
].join('\n',);

//endregion Constants

//region Reading the version line

/**
 Whether a character is an ASCII digit.

 @param character - The character to test

 @returns True for one of `0` to `9`

 @example
 ```ts
 const digit = isAsciiDigit('7',); // true
 ```
 */
function isAsciiDigit(character: string,): boolean {
  return ('0' <= character) && (character <= '9');
}

/**
 Where a run of ASCII digits that starts at an index ends.

 @param text - Text to scan

 @param start - Index the run starts at

 @returns Index just past the last digit, which is `start` when no digit stands there

 @example
 ```ts
 const end = digitsEnd({ text: '12x', start: 0, },); // 2
 ```
 */
function digitsEnd(
  {
    text,
    start,
  }: {
    readonly text: string;
    readonly start: number;
  },
): number {
  for (let index = start; index < text.length; index += 1) {
    if (!isAsciiDigit(text[index] ?? '',))
      return index;
  }
  return text.length;
}

/**
 Whether a version has the form `X.Y.Z-alpha.N` with one or more ASCII digits in each part, the form the shell checked
 with `^[0-9]+\.[0-9]+\.[0-9]+-alpha\.[0-9]+$`.

 @param version - Version text the version file gave

 @returns True when the whole text has that form

 @example
 ```ts
 const valid = isReleaseVersion('0.1.0-alpha.1',); // true
 ```
 */
function isReleaseVersion(version: string,): boolean {
  /**
   Index just past the first run of digits.
   */
  const firstEnd = digitsEnd({
    text: version,
    start: 0,
  },);
  if ((firstEnd === 0) || (version[firstEnd] !== '.'))
    return false;
  /**
   Index the second run of digits starts at.
   */
  const secondStart = firstEnd + 1;
  /**
   Index just past the second run of digits.
   */
  const secondEnd = digitsEnd({
    text: version,
    start: secondStart,
  },);
  if ((secondEnd === secondStart) || (version[secondEnd] !== '.'))
    return false;
  /**
   Index the third run of digits starts at.
   */
  const thirdStart = secondEnd + 1;
  /**
   Index just past the third run of digits.
   */
  const thirdEnd = digitsEnd({
    text: version,
    start: thirdStart,
  },);
  if ((thirdEnd === thirdStart) || (version[thirdEnd] !== '-'))
    return false;
  /**
   Index the `alpha.` label starts at, just after the hyphen.
   */
  const labelStart = thirdEnd + 1;
  if (!version.startsWith(
    ALPHA_LABEL,
    labelStart,
  ))
    return false;
  /**
   Index the final run of digits starts at.
   */
  const fourthStart = labelStart + ALPHA_LABEL.length;
  /**
   Index just past the final run of digits.
   */
  const fourthEnd = digitsEnd({
    text: version,
    start: fourthStart,
  },);
  return (fourthEnd > fourthStart) && (fourthEnd === version.length);
}

/**
 Drops the line breaks at the end of captured output, as `$(...)` does, leaving any carriage return in place.

 @param text - Captured output

 @returns The text without its trailing line feeds

 @example
 ```ts
 const version = withoutTrailingNewlines('1.2.3-alpha.1\n',); // '1.2.3-alpha.1'
 ```
 */
function withoutTrailingNewlines(text: string,): string {
  for (let end = text.length; end > 0; end -= 1) {
    if (text[end - 1] !== '\n')
      return text.slice(
        0,
        end,
      );
  }
  return '';
}

//endregion Reading the version line

//region The three steps

/**
 Runs the test container with the job's bounds, keeping it for the export step.

 @throws {@link StepExitError} With the container's status when it fails

 @example
 ```ts
 await testRelease();
 ```
 */
async function testRelease(): Promise<void> {
  await runProgramOrEnd({
    file: 'docker',
    args: [
      'run',
      '--init',
      '--name',
      CONTAINER_NAME,
      '--network=none',
      '--cap-drop=ALL',
      `--memory=${requiredEnvironment('BUILD_MEMORY',)}`,
      `--cpus=${requiredEnvironment('BUILD_CPUS',)}`,
      ...wordsOf(requiredEnvironment('CONTAINER_EXTRA_OPTIONS',),),
      '--blkio-weight=10',
      '--security-opt=no-new-privileges',
      IMAGE_NAME,
      'bash',
      '-ec',
      TEST_SCRIPT,
    ],
    cwd: process.cwd(),
  },);
}

/**
 Copies the version and the archive out of the test container, removes the container, checks the version, writes it to
 the step's outputs and writes `SHA256SUMS` beside the archive.

 @throws {@link StepExitError} With the failing program's status, or 1 for a version of another form

 @example
 ```ts
 await exportArchive();
 ```
 */
async function exportArchive(): Promise<void> {
  /**
   The runner temporary folder.
   */
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  /**
   The folder the archive and its checksums file go into.
   */
  const publish = join(
    runnerTemp,
    'publish',
  );
  await mkdir(
    publish,
    { recursive: true, },
  );
  /**
   The file the container's version line is copied to.
   */
  const versionFile = join(
    runnerTemp,
    VERSION_FILE_NAME,
  );
  await runProgramOrEnd({
    file: 'docker',
    args: [
      'cp',
      `${CONTAINER_NAME}:${CONTAINER_VERSION_PATH}`,
      versionFile,
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'docker',
    args: [
      'cp',
      `${CONTAINER_NAME}:${CONTAINER_ARCHIVE_PATH}`,
      `${publish}/`,
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'docker',
    args: [
      'rm',
      CONTAINER_NAME,
    ],
    cwd: process.cwd(),
  },);
  /**
   What `sed` printed from the version file.
   */
  const printed = await runProgram({
    file: 'sed',
    args: [
      '-n',
      's/^aw //p',
      versionFile,
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (printed.status !== 0)
    throw new StepExitError(printed.status,);
  /**
   The version text without trailing line feeds, as a shell command substitution gives it.
   */
  const version = withoutTrailingNewlines(printed.stdout,);
  if (!isReleaseVersion(version,)) {
    failWith({
      message: `::error::The version line ${JSON.stringify(version,)} from ${versionFile} is not of the form X.Y.Z-alpha.N, so no archive is published. Check what /build/release/aw --version printed in the test container.`,
      status: 1,
    },);
  }
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `version=${version}\n`,
  },);
  await runProgramIntoFileOrEnd({
    file: 'sha256sum',
    args: [ARCHIVE_NAME,],
    outputFile: join(
      publish,
      CHECKSUMS_FILE_NAME,
    ),
    cwd: publish,
  },);
}

/**
 The release notes of the agent wall pre-release, with the link to the source folder of this commit.

 @param guide - URL of the checkout's `package/agent-wall/cli` folder at this commit

 @returns The notes text

 @example
 ```ts
 const notes = publishNotes('https://github.com/owner/repo/tree/sha/package/agent-wall/cli',);
 ```
 */
function publishNotes(guide: string,): string {
  return [
    'A newest-first Linux inbox for Claude Code, Codex, Pi and Antigravity CLI.',
    '',
    `Extract the archive and put its \`bin\` directory on PATH. See the [recordings and commands](${guide}) and [adapter setup](${guide}/hosts).`,
    '',
    'Only a direct mention requests a wake. Codex needs the owning app server socket. Antigravity checks at its next model call. Journal collection is opt-in.',
  ].join('\n',);
}

/**
 Creates the GitHub pre-release with the tested archive, its checksums file and the notes.

 @throws {@link StepExitError} With `gh`'s status when it fails

 @example
 ```ts
 await publishRelease();
 ```
 */
async function publishRelease(): Promise<void> {
  /**
   The version the archive job exported.
   */
  const version = requiredEnvironment('VERSION',);
  /**
   Owner and repository name of the release.
   */
  const repository = requiredEnvironment('GITHUB_REPOSITORY',);
  /**
   The GitHub server's URL, without a trailing slash.
   */
  const serverUrl = requiredEnvironment('GITHUB_SERVER_URL',);
  /**
   The commit the release's archive was tested at.
   */
  const sha = requiredEnvironment('GITHUB_SHA',);
  /**
   The link to this commit's `package/agent-wall/cli` folder that the notes carry.
   */
  const guide = `${serverUrl}/${repository}/tree/${sha}/package/agent-wall/cli`;
  await runProgramOrEnd({
    file: 'gh',
    args: [
      'release',
      'create',
      `agent-wall-v${version}`,
      '--repo',
      repository,
      '--target',
      sha,
      '--title',
      `Agent wall ${version}`,
      '--prerelease',
      '--latest=false',
      '--notes',
      publishNotes(guide,),
      ARCHIVE_NAME,
      CHECKSUMS_FILE_NAME,
    ],
    cwd: process.cwd(),
  },);
}

//endregion The three steps

/**
 The subcommands of this program, one per long step of the workflow.
 */
const STEPS: Readonly<Record<string, () => Promise<void>>> = {
  test: async function testStep(): Promise<void> {
    await testRelease();
  },
  'export': async function exportStep(): Promise<void> {
    await exportArchive();
  },
  publish: async function publishStep(): Promise<void> {
    await publishRelease();
  },
};

await runStep(async function agentWallReleaseStep(): Promise<void> {
  /**
   The subcommand the workflow passes.
   */
  const name = process.argv[2]
    ?? '';
  /**
   The work of that subcommand, when the name is one of the steps.
   */
  const work = Object.hasOwn(
    STEPS,
    name,
  )
    ? STEPS[name]
    : undefined;
  if (work === undefined) {
    failWith({
      message: `::error::agent-wall-release-step.ts takes one of the subcommands ${Object.keys(STEPS,)
        .join(', ',)}, not '${name}'. Name one in the step's run line.`,
      status: 1,
    },);
  }
  await work();
},);
