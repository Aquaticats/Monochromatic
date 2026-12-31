/**
 Checks that `.github/workflows/music-player-tests-on-windows-and-mac.yml` runs the desktop player's Windows and macOS
 tests through the shared composite actions, with no copy of their steps, and that the caches name the kind of machine.

 The workflow, action and cache YAML are read as text, because a workflow is checked as the runner reads it. The test
 holds the two jobs, the triggers, the permissions, the concurrency and the shared action calls, and it fails when a
 test command or a test step from either action is copied into the workflow file.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { createReleaseStepFixture, } from './music-player-release-step-fixture.ts';

/**
 The workflow under test.
 */
const WORKFLOW_PATH = '.github/workflows/music-player-tests-on-windows-and-mac.yml';

/**
 The push-checks workflow that calls it at night.
 */
const PUSH_CHECKS_WORKFLOW_PATH = '.github/workflows/push-checks.yml';

/**
 The composite action the release and this workflow both call.
 */
const DESKTOP_ACTION_PATH = '.github/actions/music-player-desktop/action.yml';

/**
 The Windows test action the desktop action calls.
 */
const WINDOWS_ACTION_PATH = '.github/actions/music-player-windows-tests/action.yml';

/**
 Reads a repository file relative to the package folder.

 @param path - Repository-relative path

 @returns The file text
 */
async function repositoryText(path: string,): Promise<string> {
  return await readFile(
    new URL(`../../../../${path}`, import.meta.url,),
    'utf8',
  );
}

/**
 How many spaces start a line.

 @param line - One line

 @returns The count of leading spaces
 */
function indentOf(line: string,): number {
  return line.length - line.trimStart()
    .length;
}

/**
 One job's identifier and lines.

 @param lines - Workflow lines

 @returns Each job under `jobs:`
 */
function jobsOf(lines: readonly string[],): readonly {
  readonly id: string;
  readonly lines: readonly string[];
}[] {
  const start = lines.indexOf('jobs:',);
  if (start === (-1))
    return [];
  const jobs: {
    readonly id: string;
    readonly lines: string[];
  }[] = [];
  for (const line of lines.slice(start + 1,)) {
    if ((line.trim() !== '') && (indentOf(line,) === 0))
      break;
    const trimmed = line.trim();
    if ((indentOf(line,) === 2) && trimmed.endsWith(':',) && (!trimmed.startsWith('#',))) {
      jobs.push({ id: trimmed.slice(0, -1,), lines: [], },);
      continue;
    }
    jobs.at(-1,)
      ?.lines.push(line,);
  }
  return jobs;
}

/**
 The text of one step, from its `- name:` line to the next step.

 @param source - Workflow or action text

 @param name - Step name

 @returns The step's lines joined into one line, or the empty string when absent
 */
function stepTextOf(source: string, name: string,): string {
  const lines = source.split('\n',);
  const start = lines.findIndex(function isStep(line: string,): boolean {
    return line.trim() === `- name: ${name}`;
  },);
  if (start === (-1))
    return '';
  const end = lines.findIndex(function nextStep(line: string, index: number,): boolean {
    return (index > start) && line.trim()
      .startsWith('- name:',);
  },);
  return lines.slice(
    start,
    end === (-1) ? lines.length : end,
  )
    .join(' ',);
}

/**
 The workflow text.
 */
const WORKFLOW = await repositoryText(WORKFLOW_PATH,);

/**
 The push-checks workflow text.
 */
const PUSH_CHECKS_WORKFLOW = await repositoryText(PUSH_CHECKS_WORKFLOW_PATH,);

/**
 The desktop action's text.
 */
const DESKTOP_ACTION = await repositoryText(DESKTOP_ACTION_PATH,);

/**
 The Windows test action's text.
 */
const WINDOWS_ACTION = await repositoryText(WINDOWS_ACTION_PATH,);

/**
 The workflow's lines.
 */
const LINES = WORKFLOW.split('\n',);

/**
 The jobs of the workflow, in file order.
 */
const JOBS = jobsOf(LINES,);

/**
 The job identifiers the workflow must hold, in file order.
 */
const JOB_IDS = [
  'windows-x64',
  'macos-arm64',
] as const;

/**
 Whether a job holds a command that runs the desktop tests itself rather than through a shared action.

 @param job - One job

 @returns The copied test steps found in the job
 */
function copiedTestStepsOf(job: {
  readonly id: string;
  readonly lines: readonly string[];
},): readonly string[] {
  const text = job.lines.join('\n',);
  const forbidden = [
    'cargo nextest',
    'install-nextest',
    'music-player-desktop-action.ts',
    'music-player-windows-tests-action.ts',
    'actions/cache/restore',
    'actions/cache/save',
  ];
  return forbidden.filter(function isPresent(token: string,): boolean {
    return text.includes(token,);
  },)
    .map(function named(token: string,): string {
      return `${job.id}: ${token}`;
    },);
}

/**
 A platform's facts without the machine, which differs between a release and this workflow on Windows.

 @param platform - What an action is told of a platform

 @returns The same facts, the runner left out

 @example
 ```ts
 withoutRunner({ os: 'macos', runner: 'a-machine', }); // { os: 'macos' }
 ```
 */
function withoutRunner(platform: Readonly<Record<string, string>>,): Readonly<Record<string, string>> {
  return Object.fromEntries(Object.entries(platform,)
    .filter(function isNoRunner([key,],): boolean {
      return key !== 'runner';
    },),);
}

/**
 The runner label each job takes on GitHub's machines: windows-2025 for Windows and macos-15, GitHub's arm64 Mac, for
 macOS. The Mac label is GitHub's standard arm64 macOS runner (3 M1 cores, 7 GB, free for public repositories; the
 GitHub-hosted runners reference read 2026-12-31).
 */
const GITHUB_RUNNER_OF_JOB = new Map<string, string>([
  ['windows-x64', 'windows-2025',],
  ['macos-arm64', 'macos-15',],
]);

/**
 The Namespace runner label each job takes while the repository variable does not send it to GitHub's machines.
 */
const NAMESPACE_RUNNER_OF_JOB = new Map<string, string>([
  ['windows-x64', 'nscloud-windows-2022-amd64-8x16',],
  ['macos-arm64', 'nscloud-macos-sequoia-arm64-6x14',],
]);

/**
 The condition that sends a job to GitHub's machine: Windows also asks the machines input, while the Mac asks the
 repository variable alone.
 */
const GITHUB_CONDITION_OF_JOB = new Map<string, string>([
  ['windows-x64', "(inputs.machines == 'github') || (vars.PUSH_CHECKS_ON_GITHUB_MACHINES == 'true')",],
  ['macos-arm64', "vars.PUSH_CHECKS_ON_GITHUB_MACHINES == 'true'",],
]);

/**
 The step condition that leaves the Mac job out of an unattended night while PUSH_CHECKS_ON_GITHUB_MACHINES is true, so a
 job that would wait hours for GitHub's Mac is never started there.
 */
const MAC_NIGHT_SKIP = "(inputs.machines == 'github' && github.event_name == 'schedule' && vars.PUSH_CHECKS_ON_GITHUB_MACHINES == 'true')";

/**
 What the workflow writes for the machine of one job: the expression that chooses GitHub's machine or Namespace's.

 @param id - the job

 @returns the expression as the workflow holds it

 @example
 ```ts
 writtenRunnerOf('macos-arm64'); // "${{ (vars.PUSH_CHECKS_ON_GITHUB_MACHINES == 'true') && 'macos-15' || 'nscloud-macos-sequoia-arm64-6x14' }}"
 ```
 */
function writtenRunnerOf(id: string,): string {
  const github = GITHUB_RUNNER_OF_JOB.get(id,) ?? '';
  const namespace = NAMESPACE_RUNNER_OF_JOB.get(id,) ?? '';
  const condition = GITHUB_CONDITION_OF_JOB.get(id,) ?? '';
  return `\${{ (${condition}) && '${github}' || '${namespace}' }}`;
}

/**
 The platform JSON template of one job, expression left in place.

 @param job - One job

 @returns The JSON text with the runner expression unresolved
 */
function platformTemplateOf(job: {
  readonly id: string;
  readonly lines: readonly string[];
},): string {
  const at = job.lines.findIndex(function isPlatform(line: string,): boolean {
    return line.trim()
      .startsWith('platform:',);
  },);
  if (at === (-1)) return '';
  const value = (job.lines[at] ?? '').trim();
  if (value.startsWith('platform: \'',)) {
    return value.slice(
      'platform: \''.length,
      value.lastIndexOf('\'',),
    );
  }
  return (job.lines[at + 1] ?? '').trim();
}

/**
 What the release's plan hands to the desktop action, one entry for each target built outside a container.

 @returns The platforms, as the check chooser program writes them

 @example
 ```ts
 const released = await releasePlatforms();
 ```
 */
async function releasePlatforms(): Promise<readonly Readonly<Record<string, string>>[]> {
  await using fixture = await createReleaseStepFixture();
  await fixture.answerGit({ changed: [], },);
  const run = await fixture.run({
    program: join(import.meta.dirname, 'music-player-release-plan.ts',),
    env: {
      PLATFORMS: 'all',
      DRY_RUN: 'true',
      SHOULD_BUILD: 'true',
      REF: 'refs/heads/ci/proof-run',
      BASE_SHA: '',
      REPO_URL: 'https://example.invalid/owner/repository',
      VERSION: '0.1.15',
    },
  },);
  if (run.status !== 0)
    throw new Error(`The check chooser program failed: ${run.stderr}`,);
  /**
   The jobs of the matrix, each with the platforms it builds as JSON text.
   */
  const legs = JSON.parse(run.outputs.desktop_matrix ?? '[]',) as readonly Readonly<Record<string, string>>[];
  return legs.flatMap(function platformsOf(leg,): readonly Readonly<Record<string, string>>[] {
    return [leg.primary, leg.gnu,].filter(function isThere(text,): text is string {
      return text !== undefined;
    },)
      .map(function parsed(text,): Readonly<Record<string, string>> {
        return JSON.parse(text,) as Readonly<Record<string, string>>;
      },);
  },);
}

await describe({
  name: 'music-player tests on Windows and Mac workflow wiring',
  children: [
    describe({
      name: 'the workflow triggers and rights',
      children: [
        it({
          name: 'is started by hand for any branch and callable by another workflow, with no push trigger left',
          fn: async function triggers() {
            expect(WORKFLOW,).toContain('  workflow_dispatch:',);
            expect(WORKFLOW,).toContain('  workflow_call:',);
            expect(WORKFLOW,).not.toContain('  push:',);
          },
        },),
        it({
          name: 'reads contents only and names no secret',
          fn: async function permissionsAndSecrets() {
            const permissionsAt = LINES.indexOf('permissions:',);
            expect(permissionsAt,).toBeGreaterThan(-1,);
            expect(LINES[permissionsAt + 1]?.trim(),).toBe('contents: read',);
            expect(WORKFLOW,).not.toContain('secrets.',);
          },
        },),
        it({
          name: 'ends an older run of the same branch when a new one starts',
          fn: async function concurrency() {
            expect(WORKFLOW,).toContain(`  group: music-player-tests-on-windows-and-mac-\${{ github.ref }}`,);
            expect(WORKFLOW,).toContain('  cancel-in-progress: true',);
          },
        },),
      ],
    },),

    describe({
      name: 'the two jobs',
      children: [
        it({
          name: 'are the Windows x64 and macOS jobs side by side',
          fn: async function jobIds() {
            expect(JOBS.map(function idOf(job,) {
              return job.id;
            },),).toStrictEqual([...JOB_IDS,],);
          },
        },),
        it({
          name: 'ask PUSH_CHECKS_ON_GITHUB_MACHINES in every job\'s runner, job name and platform input, and skip the Mac on the nightly schedule',
          fn: async function runners() {
            expect(WORKFLOW.split('default: namespace',).length - 1,).toBe(2,);
            for (const job of JOBS) {
              const text = job.lines.join('\n',);
              expect(GITHUB_RUNNER_OF_JOB.get(job.id,),).toBeDefined();
              expect(NAMESPACE_RUNNER_OF_JOB.get(job.id,),).toBeDefined();
              expect(job.lines,).toContain(`    runs-on: ${writtenRunnerOf(job.id,)}`,);
              expect(text,).toContain(`    name: Desktop ${job.id === 'windows-x64' ? 'Windows' : 'macOS'} tests (${writtenRunnerOf(job.id,)})`,);
              expect(text,).toContain(writtenRunnerOf(job.id,),);
              expect(text,).toContain('timeout-minutes: 45',);
              expect(platformTemplateOf(job,),).toContain(writtenRunnerOf(job.id,),);
              expect(text,).toContain("vars.PUSH_CHECKS_ON_GITHUB_MACHINES == 'true'",);
            }
            const mac = JOBS.find(function isMac(job,) {
              return job.id === 'macos-arm64';
            },);
            expect(mac?.lines,).toContain(`    if: \${{ !${MAC_NIGHT_SKIP} }}`,);
            expect(mac?.lines.join('\n',),).not.toContain('-intel');
            expect(PUSH_CHECKS_WORKFLOW,).toContain('uses: ./.github/workflows/music-player-tests-on-windows-and-mac.yml');
            expect(PUSH_CHECKS_WORKFLOW,).toContain('machines: github');
          },
        },),
        it({
          name: 'names no Namespace machine in a job of the workflow without asking PUSH_CHECKS_ON_GITHUB_MACHINES',
          fn: async function everyNamespaceMachineAsksTheVariable() {
            for (const job of JOBS) {
              const text = job.lines.join('\n',);
              if (!text.includes('nscloud-',)) continue;
              expect({ job: job.id, asked: text.includes("vars.PUSH_CHECKS_ON_GITHUB_MACHINES == 'true'"), },)
                .toStrictEqual({ job: job.id, asked: true, },);
            }
          },
        },),
        it({
          name: 'call the shared desktop action with tests_only, and copy none of its test steps',
          fn: async function sharedActions() {
            for (const job of JOBS) {
              const text = job.lines.join('\n',);
              expect(text,).toContain('uses: ./.github/actions/music-player-desktop',);
              expect(text,).toContain("tests_only: 'true'",);
              expect(copiedTestStepsOf(job,),).toStrictEqual([],);
            }
            expect(DESKTOP_ACTION,).toContain('uses: ./.github/actions/music-player-windows-tests',);
            expect(DESKTOP_ACTION,).toContain('  tests_only:',);
          },
        },),
        it({
          name: 'hand on what the release hands on for each platform, and only the machine differs',
          fn: async function platformsAreTheReleases() {
            const released = await releasePlatforms();
            for (const job of JOBS) {
              const github = GITHUB_RUNNER_OF_JOB.get(job.id,) ?? '';
              const namespace = NAMESPACE_RUNNER_OF_JOB.get(job.id,) ?? '';
              const template = platformTemplateOf(job,);
              expect(template,).toContain(writtenRunnerOf(job.id,),);
              for (const runner of [namespace, github,]) {
                const handed = JSON.parse(template.replace(
                  writtenRunnerOf(job.id,),
                  runner,
                ),) as Readonly<Record<string, string>>;
                expect(handed.runner,).toBe(runner,);
                expect(released.map(withoutRunner,),).toContainEqual(withoutRunner(handed,),);
              }
            }
          },
        },),
        it({
          name: 'teach Windows to write long paths before its checkout',
          fn: async function windowsLongPaths() {
            const windows = JOBS.find(function isWindows(job,) {
              return job.id === 'windows-x64';
            },);
            const lines = windows?.lines ?? [];
            const longPaths = lines.findIndex(function isLongPaths(line: string,): boolean {
              return line.includes('git config --global core.longpaths true',);
            },);
            const checkout = lines.findIndex(function isCheckout(line: string,): boolean {
              return line.includes('uses: actions/checkout@',);
            },);
            expect(longPaths,).toBeGreaterThan(-1,);
            expect(checkout,).toBeGreaterThan(longPaths,);
          },
        },),
      ],
    },),

    describe({
      name: 'the action input for tests alone',
      children: [
        it({
          name: 'runs the release build and package steps only when tests_only is not true',
          fn: async function releaseStepsGated() {
            for (const name of [
              'Build the desktop binary',
              'Smoke test the binary (--version)',
              'Package (Linux tarball)',
              'Package (Windows executable and setup)',
              'Package (macOS disk image)',
              'Upload asset as workflow artifact',
              'Clear the Windows test target directory',
              'Clear the macOS test target directory',
            ]) expect(stepTextOf(DESKTOP_ACTION, name,),).toContain("inputs.tests_only != 'true'",);
          },
        },),
        it({
          name: 'keeps the Windows tests through the shared Windows tests action',
          fn: async function windowsTestsShared() {
            expect(stepTextOf(DESKTOP_ACTION, 'Run Windows tests before release compilation',),)
              .toContain('uses: ./.github/actions/music-player-windows-tests',);
          },
        },),
        it({
          name: 'runs Clippy on the macOS code in the tests-only path, in the target directory the tests built',
          fn: async function macClippyTestsOnly() {
            const macClippy = stepTextOf(DESKTOP_ACTION, 'Run Clippy on the macOS code (tests only)',);
            expect(macClippy,).toContain(`fromJSON(inputs.platform).os == 'macos'`,);
            expect(macClippy,).not.toContain('windows',);
            expect(macClippy,).toContain(`inputs.alpha != 'true'`,);
            expect(macClippy,).toContain(`inputs.tests_only == 'true'`,);
            expect(macClippy,).toContain('working-directory: package/music-player/desktop-app',);
            expect(macClippy,).toContain(' rustup component add clippy ',);
            expect(macClippy,).toContain(' cargo clippy --locked --target "$TARGET" --all-targets -- -D warnings',);
            expect(DESKTOP_ACTION.indexOf('Run the tests of the packages the app is built from (macOS, tests only)'),)
              .toBeLessThan(DESKTOP_ACTION.indexOf('Run Clippy on the macOS code (tests only)'),);
            expect(DESKTOP_ACTION.indexOf('Run Clippy on the macOS code (tests only)'),)
              .toBeLessThan(DESKTOP_ACTION.indexOf('Prune this package\'s own artifacts from the macOS test cache'),);
          },
        },),
        it({
          name: 'runs every package the app is built from after the app tests, only in the tests-only path, on both systems',
          fn: async function appPackageTests() {
            expect(WINDOWS_ACTION,).toContain('  tests_only:',);
            expect(stepTextOf(DESKTOP_ACTION, 'Run Windows tests before release compilation',),)
              .toContain(`tests_only: \${{ inputs.tests_only }}`,);
            const windowsTests = stepTextOf(WINDOWS_ACTION, 'Run the tests (cargo nextest)',);
            const windowsPackages = stepTextOf(WINDOWS_ACTION, 'Run the tests of the packages the app is built from (Windows)',);
            expect(windowsTests,).not.toContain('test-app-packages',);
            expect(windowsPackages,).toContain('music-player-windows-tests-action.ts test-app-packages',);
            expect(windowsPackages,).toContain(`inputs.tests_only == 'true'`,);
            expect(WINDOWS_ACTION.indexOf('Run the tests (cargo nextest)'),)
              .toBeLessThan(WINDOWS_ACTION.indexOf('Run the tests of the packages the app is built from (Windows)'));
            const macTests = stepTextOf(DESKTOP_ACTION, 'Run macOS tests before release compilation',);
            const macPackages = stepTextOf(DESKTOP_ACTION, 'Run the tests of the packages the app is built from (macOS, tests only)',);
            expect(macTests,).not.toContain('test-app-packages',);
            expect(macPackages,).toContain('music-player-desktop-action.ts test-app-packages',);
            expect(macPackages,).toContain(`inputs.tests_only == 'true'`,);
            expect(macPackages,).toContain(`inputs.alpha != 'true'`,);
            expect(DESKTOP_ACTION.indexOf('Run macOS tests before release compilation'),)
              .toBeLessThan(DESKTOP_ACTION.indexOf('Run the tests of the packages the app is built from (macOS, tests only)'));
          },
        },),
      ],
    },),

    describe({
      name: 'the caches',
      children: [
        it({
          name: 'name the machine kind in the Windows test cache key and restore prefix',
          fn: async function windowsCacheMachine() {
            const lines = WINDOWS_ACTION.split('\n',);
            const key = lines.find(function isKey(line: string,): boolean {
              return line.trim()
                .startsWith('key: mp-win-v1-',);
            },) ?? '';
            expect(key,).toContain(`\${{ fromJSON(inputs.platform).runner }}`,);
            const restore = lines.find(function isRestore(line: string,): boolean {
              return line.trim()
                .startsWith('mp-win-v1-',);
            },) ?? '';
            expect(restore,).toContain(`\${{ fromJSON(inputs.platform).runner }}`,);
            for (const job of JOBS) {
              if (job.id !== 'windows-x64') continue;
              const template = platformTemplateOf(job,);
              for (const runner of [GITHUB_RUNNER_OF_JOB.get(job.id,), NAMESPACE_RUNNER_OF_JOB.get(job.id,),]) {
                expect(template,).toContain(runner);
              }
            }
          },
        },),
        it({
          name: 'name the machine kind in the macOS test cache key and restore prefix',
          fn: async function macTestsCacheMachine() {
            const lines = DESKTOP_ACTION.split('\n',);
            const key = lines.find(function isKey(line: string,): boolean {
              return line.trim()
                .startsWith('key: mp-mac-v1-',);
            },) ?? '';
            expect(key,).toContain(`\${{ fromJSON(inputs.platform).runner }}`,);
            const restore = lines.find(function isRestore(line: string,): boolean {
              return line.trim()
                .startsWith('mp-mac-v1-',);
            },) ?? '';
            expect(restore,).toContain(`\${{ fromJSON(inputs.platform).runner }}`,);
            expect(DESKTOP_ACTION,).toContain(`key: mp-mac-v1-\${{ runner.os }}-\${{ runner.arch }}-\${{ fromJSON(inputs.platform).target }}-\${{ fromJSON(inputs.platform).runner }}-`);
          },
        },),
      ],
    },),
  ],
},);
