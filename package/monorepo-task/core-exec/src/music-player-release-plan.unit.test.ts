/**
 Exercises the platform selection of `.github/workflows/music-player-release.yml` through the step program the workflow
 runs, `music-player-release-plan.ts`, and through the decision module it publishes.

 The rules under test are the owner's decision of 2026-12-06 (`doc/planning/where-ci-wastes-runs-cache-and-checkout-time-measured-2026-12-06.md`,
 round two, "Touched only"): a dry-run dispatch builds only the platforms it names, a change to a shared input builds
 every platform, and a real release builds every platform or is refused. What the step publishes is compared as text,
 because the workflow reads the outputs as text.

 `git` is a stand-in (`music-player-release-step-fixture.ts`), so no test here claims what real Git prints; what it checks
 is which Git commands the step runs and what it decides from their answers.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { join, } from 'node:path';

import {
  createReleaseStepFixture,
  type GitAnswers,
  type ReleaseStepRun,
} from './music-player-release-step-fixture.ts';

//region The program under test and the environment of a run

/**
 The step program the workflow runs.
 */
const PROGRAM = join(import.meta.dirname, 'music-player-release-plan.ts',);

/**
 The version the detect job read, which every release file name carries.
 */
const VERSION = '0.1.15';

/**
 The ref a real release and a dispatch from `main` run on, whose tree a release publishes.
 */
const MAIN_REF = 'refs/heads/main';

/**
 The ref of a branch a dry run is dispatched from.
 */
const BRANCH_REF = 'refs/heads/ci/proof-run';

/**
 The identifiers every platform of this workflow has, in the order the release lists them.
 */
const EVERY_PLATFORM = [
  'linux-x64',
  'linux-arm64',
  'macos-arm64',
  'windows-x64',
  'windows-x64-gnu',
  'windows-arm64',
  'linux-musl-x64',
  'linux-musl-arm64',
  'linux-flatpak-x64',
  'android',
];

/**
 Runs the step program with the environment the workflow's step sets.

 @param platforms - The dispatch input's text
 @param dryRun - Whether the run only proves the release
 @param ref - The ref the run was started from
 @param shouldBuild - Whether the run builds anything at all
 @param answers - What the stand-in `git` answers

 @returns what the program left behind

 @example
 ```ts
 const run = await runPlan({ platforms: 'android', dryRun: true, ref: 'refs/heads/main', },);
 ```
 */
async function runPlan(
  {
    platforms,
    dryRun,
    ref,
    shouldBuild = true,
    answers = {},
    onGitHubMachines,
  }: {
    readonly platforms: string;
    readonly dryRun: boolean;
    readonly ref: string;
    readonly shouldBuild?: boolean;
    readonly answers?: GitAnswers;
    readonly onGitHubMachines?: boolean;
  },
): Promise<ReleaseStepRun> {
  await using fixture = await createReleaseStepFixture();
  await fixture.answerGit(answers,);
  return await fixture.run({
    program: PROGRAM,
    env: {
      PLATFORMS: platforms,
      DRY_RUN: String(dryRun,),
      SHOULD_BUILD: String(shouldBuild,),
      REF: ref,
      BASE_SHA: '',
      REPO_URL: 'https://example.invalid/owner/repository',
      VERSION,
      ...(onGitHubMachines === undefined ? {} : { PUSH_CHECKS_ON_GITHUB_MACHINES: String(onGitHubMachines), }),
    },
  },);
}

/**
 The platform names an output holds when the step wrote it as `,a,b,`.

 @param run - What the step left behind

 @returns the names between the commas

 @example
 ```ts
 const ids = selectedOf(run,);
 ```
 */
function selectedOf(run: ReleaseStepRun,): readonly string[] {
  return (run.outputs.platforms ?? '').split(',',)
    .filter(function notEmpty(name: string,): boolean {
      return name !== '';
    },);
}

/**
 One matrix the step published, parsed as the workflow's `fromJSON` reads it.

 @param run - What the step left behind

 @param output - Name of the matrix output

 @returns the matrix legs

 @example
 ```ts
 const legs = matrixOf(run, 'desktop_matrix',);
 ```
 */
function matrixOf(run: ReleaseStepRun, output: string,): readonly Record<string, string>[] {
  return JSON.parse(run.outputs[output] ?? 'null',) as readonly Record<string, string>[];
}

/**
 The release files the step's plan promised, read from the summary page the step wrote.

 @param run - What the step left behind

 @returns one line per summary line that names a file

 @example
 ```ts
 const files = summaryLinesOf(run,);
 ```
 */
function summaryLinesOf(run: ReleaseStepRun,): readonly string[] {
  return run.summary.split('\n',)
    .filter(function notEmpty(line: string,): boolean {
      return line !== '';
    },);
}

//endregion The program under test and the environment of a run

await describe({
  name: 'music-player release platform plan',
  children: [
    //region What a request names

    describe({
      name: 'the platforms input',
      children: [
        ...([
          ['all', EVERY_PLATFORM,],
          ['linux-x64', ['linux-x64',],],
          ['linux-x64,windows-arm64', ['linux-x64', 'windows-arm64',],],
          [' Linux-X64 , android ', ['linux-x64', 'android',],],
          ['linux-x64,linux-x64', ['linux-x64',],],
        ] as const).map(function accepts([text, expected,]: readonly [string, readonly string[]]) {
          return it({
            name: `builds exactly what "${text}" names`,
            fn: async function buildsNamed() {
              const run = await runPlan({ platforms: text, dryRun: true, ref: BRANCH_REF, },);
              expect(run.status,).toBe(0,);
              expect(selectedOf(run,),).toEqual(expected,);
            },
          },);
        },),
        it({
          name: 'is every platform when the step is given no input at all, which is the input\'s own default',
          fn: async function defaultsToEveryPlatform() {
            const run = await runPlan({ platforms: '', dryRun: true, ref: BRANCH_REF, },);
            expect(run.status,).toBe(0,);
            expect(selectedOf(run,),).toEqual(EVERY_PLATFORM,);
          },
        },),
        it({
          name: 'refuses an empty list, naming every platform the workflow builds',
          fn: async function refusesEmpty() {
            const run = await runPlan({ platforms: ' , ', dryRun: true, ref: 'refs/heads/main', },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('::error::The platforms input is empty. Name at least one platform, or "all": linux-x64, linux-arm64',);
            expect(run.outputs,).toEqual({},);
          },
        },),
        it({
          name: 'refuses a name this workflow does not build, so a misspelt platform cannot pass in a dry run',
          fn: async function refusesUnknown() {
            const run = await runPlan({ platforms: 'linux-x64,macos-x64', dryRun: true, ref: 'refs/heads/main', },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('::error::The platforms input names "macos-x64", which this workflow does not build.',);
          },
        },),
        it({
          name: 'refuses "all" mixed with other names, rather than guessing which was meant',
          fn: async function refusesMixedAll() {
            const run = await runPlan({ platforms: 'all,android', dryRun: true, ref: 'refs/heads/main', },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('::error::The platforms input mixes "all" with other names.',);
          },
        },),
      ],
    },),

    //endregion What a request names

    //region A real release

    describe({
      name: 'a real release',
      children: [
        it({
          name: 'builds every platform when it names none',
          fn: async function buildsEveryPlatform() {
            const run = await runPlan({ platforms: 'all', dryRun: false, ref: 'refs/heads/main', },);
            expect(run.status,).toBe(0,);
            expect(selectedOf(run,),).toEqual(EVERY_PLATFORM,);
          },
        },),
        it({
          name: 'builds every platform on main, whatever a dry run there names, because main\'s tree is what a release publishes',
          fn: async function everyPlatformOnMain() {
            const run = await runPlan({ platforms: 'android', dryRun: true, ref: 'refs/heads/main', },);
            expect(run.status,).toBe(0,);
            expect(selectedOf(run,),).toEqual(EVERY_PLATFORM,);
            expect(run.stdout,)
              .toContain('This run is on main, whose tree a real release publishes, so it builds every platform:');
          },
        },),
        it({
          name: 'is refused when it names a subset, because a release is immutable and cannot take a platform later',
          fn: async function refusesSubset() {
            const run = await runPlan({ platforms: 'android', dryRun: false, ref: 'refs/heads/main', },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('::error::A real release builds every platform, and this run was asked for 1 of 10: android.',);
            expect(run.outputs,).toEqual({},);
          },
        },),
        it({
          name: 'reads no branch and runs no git command, because it builds every platform whatever changed',
          fn: async function runsNoGit() {
            const run = await runPlan({ platforms: 'all', dryRun: false, ref: 'refs/heads/main', },);
            expect(run.status,).toBe(0,);
            expect(run.gitCalls,).toEqual([],);
          },
        },),
      ],
    },),

    //endregion A real release

    //region A dry run of a branch

    describe({
      name: 'a dry run on a branch',
      children: [
        it({
          name: 'builds the platforms it names when the change touches none of them',
          fn: async function buildsRequested() {
            const run = await runPlan({
              platforms: 'android',
              dryRun: true,
              ref: 'refs/heads/ci/proof-run',
              answers: { changed: ['doc/decision/music-player-releases.md',], },
            },);
            expect(run.status,).toBe(0,);
            expect(selectedOf(run,),).toEqual(['android',],);
          },
        },),
        it({
          name: 'says which platforms the change reaches that the run does not build, and warns about them',
          fn: async function warnsUnbuilt() {
            const run = await runPlan({
              platforms: 'linux-x64',
              dryRun: true,
              ref: 'refs/heads/ci/proof-run',
              answers: { changed: ['package/music-player/android-app/rust/src/lib.rs',], },
            },);
            expect(run.status,).toBe(0,);
            expect(selectedOf(run,),).toEqual(['linux-x64',],);
            expect(run.stdout,)
              .toContain('::warning title=Platforms the change reaches are not built::This run does not build android',);
          },
        },),
        it({
          name: 'fetches main once and compares its tree with this commit, in a checkout made with fetch-depth 2',
          fn: async function comparesTwoTrees() {
            const run = await runPlan({
              platforms: 'linux-x64',
              dryRun: true,
              ref: 'refs/heads/ci/proof-run',
              answers: { changed: ['package/music-player/android-app/app/build.gradle.kts',], },
            },);
            expect(run.status,).toBe(0,);
            expect(run.gitCalls,).toEqual([
              [
                'fetch',
                '--no-tags',
                '--depth=1',
                'https://example.invalid/owner/repository',
                '+refs/heads/main:refs/remotes/origin/main',
              ],
              [
                'diff',
                '--name-only',
                '--no-renames',
                '-z',
                'refs/remotes/origin/main',
                'HEAD',
                '--',
              ],
            ],);
          },
        },),
        it({
          name: 'reads the push event\'s own before commit when it is in the checkout, and fetches nothing',
          fn: async function readsBefore() {
            await using fixture = await createReleaseStepFixture();
            await fixture.answerGit({ changed: [], },);
            const run = await fixture.run({
              program: PROGRAM,
              env: {
                PLATFORMS: 'linux-x64',
                DRY_RUN: 'true',
                SHOULD_BUILD: 'true',
                REF: 'refs/heads/ci/proof-run',
                BASE_SHA: '1111111111111111111111111111111111111111',
                REPO_URL: 'https://example.invalid/owner/repository',
                VERSION,
              },
            },);
            expect(run.status,).toBe(0,);
            expect(run.gitCalls,).toEqual([
              ['cat-file', '-e', '1111111111111111111111111111111111111111^{commit}',],
              ['diff', '--name-only', '--no-renames', '-z', '1111111111111111111111111111111111111111', 'HEAD', '--',],
            ],);
          },
        },),
        it({
          name: 'fetches main when the before commit is not in the shallow checkout',
          fn: async function fetchesWhenBeforeIsAbsent() {
            await using fixture = await createReleaseStepFixture();
            await fixture.answerGit({ catFile: 1, changed: [], },);
            const run = await fixture.run({
              program: PROGRAM,
              env: {
                PLATFORMS: 'linux-x64',
                DRY_RUN: 'true',
                SHOULD_BUILD: 'true',
                REF: 'refs/heads/ci/proof-run',
                BASE_SHA: '2222222222222222222222222222222222222222',
                REPO_URL: 'https://example.invalid/owner/repository',
                VERSION,
              },
            },);
            expect(run.status,).toBe(0,);
            expect(run.gitCalls,).toEqual([
              ['cat-file', '-e', '2222222222222222222222222222222222222222^{commit}',],
              ['fetch', '--no-tags', '--depth=1', 'https://example.invalid/owner/repository', '+refs/heads/main:refs/remotes/origin/main',],
              ['diff', '--name-only', '--no-renames', '-z', 'refs/remotes/origin/main', 'HEAD', '--',],
            ],);
          },
        },),
        it({
          name: 'fails rather than proving a subset it cannot justify when the comparison fails',
          fn: async function failsOnDiff() {
            const run = await runPlan({
              platforms: 'android',
              dryRun: true,
              ref: 'refs/heads/ci/proof-run',
              answers: { diff: 128, },
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('::error::git diff --name-only --no-renames -z refs/remotes/origin/main HEAD -- failed, so this run cannot tell what the branch changed.',);
            expect(run.outputs,).toEqual({},);
          },
        },),
        it({
          name: 'fails rather than proving a subset it cannot justify when main cannot be fetched',
          fn: async function failsOnFetch() {
            const run = await runPlan({
              platforms: 'android',
              dryRun: true,
              ref: 'refs/heads/ci/proof-run',
              answers: { fetch: 128, },
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('::error::git fetch --no-tags --depth=1 https://example.invalid/owner/repository +refs/heads/main:refs/remotes/origin/main failed',);
          },
        },),
      ],
    },),

    //endregion A dry run of a branch

    //region A shared input

    describe({
      name: 'a shared input the change touched on a branch',
      children: [
        ...([
          'chromapm.lock.json',
          'pnpm-lock.yaml',
          'pnpm-workspace.yaml',
          'package.json',
          'rust-catalog.toml',
          '.cargo/config.toml',
          '.github/workflows/music-player-release.yml',
          '.github/actions/pants-setup/action.yml',
          'package/monorepo-task/core-exec/src/music-player-release-plan.ts',
        ]).map(function widens(path: string,) {
          return it({
            name: `builds every platform for ${path}, and says why`,
            fn: async function widensToEveryPlatform() {
              const run = await runPlan({
                platforms: 'android',
                dryRun: true,
                ref: 'refs/heads/ci/proof-run',
                answers: { changed: [path,], },
              },);
              expect(run.status,).toBe(0,);
              expect(selectedOf(run,),).toEqual(EVERY_PLATFORM,);
              expect(run.stdout,)
                .toContain('::notice title=Every platform is built::A shared input changed, and every platform\'s build reads it:');
              expect(run.stdout,)
                .toContain(path,);
            },
          },);
        },),
        it({
          name: "builds the named platforms for another Rust package's lock file, and says no input is known to read it",
          fn: async function foreignLock() {
            const run = await runPlan({
              platforms: 'android',
              dryRun: true,
              ref: 'refs/heads/ci/proof-run',
              answers: { changed: ['package/pnpm-shadow/cli/Cargo.lock',], },
            },);
            expect(run.status,).toBe(0,);
            expect(selectedOf(run,),).toEqual(['android',],);
            expect(run.stdout,)
              .toContain('::notice title=Changed paths no platform is known to read::');
            expect(run.stdout,)
              .toContain('package/pnpm-shadow/cli/Cargo.lock',);
          },
        },),
        it({
          name: "warns that the desktop platforms read the music player's own lock file, which the run does not build",
          fn: async function ownLock() {
            const run = await runPlan({
              platforms: 'android',
              dryRun: true,
              ref: 'refs/heads/ci/proof-run',
              answers: { changed: ['package/music-player/desktop-app/Cargo.lock',], },
            },);
            expect(run.status,).toBe(0,);
            expect(selectedOf(run,),).toEqual(['android',],);
            expect(run.stdout,)
              .toContain('::warning title=Platforms the change reaches are not built::This run does not build linux-x64');
          },
        },),
        it({
          name: 'names a changed path no platform is known to read, so a list that never learned about it is visible',
          fn: async function reportsUnclaimed() {
            const run = await runPlan({
              platforms: 'android',
              dryRun: true,
              ref: 'refs/heads/ci/proof-run',
              answers: { changed: ['doc/decision/music-player-releases.md',], },
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,)
              .toContain('::notice title=Changed paths no platform is known to read::doc/decision/music-player-releases.md.');
          },
        },),
        it({
          name: 'does not widen a real release that already builds every platform, and prints no widening notice',
          fn: async function noWideningNotice() {
            const run = await runPlan({
              platforms: 'all',
              dryRun: false,
              ref: 'refs/heads/main',
              answers: { changed: ['chromapm.lock.json',], },
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).not.toContain('Every platform is built');
          },
        },),
      ],
    },),

    //endregion A shared input

    //region The matrices and switches the jobs read

    describe({
      name: 'the published outputs',
      children: [
        it({
          name: 'gives every matrix job one leg per selected runner, carrying the runner and target its build reads',
          fn: async function matricesOfSubset() {
            const run = await runPlan({
              platforms: 'linux-arm64,android',
              dryRun: true,
              ref: BRANCH_REF,
            },);
            expect(run.status,).toBe(0,);
            expect(matrixOf(run, 'desktop_matrix',),).toEqual([
              {
                runner: 'ubuntu-24.04-arm',
                primary: JSON.stringify({
                  os: 'linux',
                  arch: 'arm64',
                  target: 'aarch64-unknown-linux-gnu',
                  runner: 'ubuntu-24.04-arm',
                },),
              },
            ],);
          },
        },),
        it({
          name: 'publishes the Linux x64 glibc leg on its own, out of the desktop matrix',
          fn: async function linuxX64LegOfItsOwn() {
            const run = await runPlan({
              platforms: 'linux-x64',
              dryRun: true,
              ref: BRANCH_REF,
            },);
            expect(run.status,).toBe(0,);
            expect(JSON.parse(run.outputs.linux_x64_leg ?? 'null',),).toEqual({
              os: 'linux',
              arch: 'x64',
              target: 'x86_64-unknown-linux-gnu',
              runner: 'ubuntu-24.04',
            },);
            expect(matrixOf(run, 'desktop_matrix',),).toEqual([{ runner: 'ubuntu-24.04', },],);
            expect(run.outputs.build_linux_x64,).toBe('true',);
            expect(run.outputs.build_desktop,).toBe('false',);
          },
        },),
        it({
          name: 'never publishes an empty matrix, because GitHub refuses one before a job\'s condition can skip it',
          fn: async function neverEmpty() {
            const run = await runPlan({ platforms: 'android', dryRun: true, ref: BRANCH_REF, },);
            expect(matrixOf(run, 'desktop_matrix',),).toEqual([{ runner: 'ubuntu-24.04', },],);
          },
        },),
        it({
          name: 'selects GNU alone with its Windows toolchain and tests',
          fn: async function windowsLegs() {
            const run = await runPlan({
              platforms: 'windows-x64-gnu',
              dryRun: true,
              ref: BRANCH_REF,
            },);
            expect(run.status,).toBe(0,);
            const legs = matrixOf(run, 'desktop_matrix',);
            expect(legs.length,).toBe(1,);
            expect(legs[0]?.primary,).toBeUndefined();
            expect(JSON.parse(legs[0]?.gnu ?? 'null',),).toEqual(
              {
                os: 'windows',
                arch: 'x64-gnu',
                name: 'gnu-x64-ucrt64',
                runner: 'windows-2025',
                target: 'x86_64-pc-windows-gnu',
                flavor: 'gnu',
                msystem: 'UCRT64',
                'msys-dir': 'ucrt64',
              },
            );
          },
        },),
        it({
          name: 'switches off every job whose platforms are unselected, and the desktop notices with them',
          fn: async function switchesOfAndroidOnly() {
            const run = await runPlan({ platforms: 'android', dryRun: true, ref: BRANCH_REF, },);
            expect(run.status,).toBe(0,);
            expect(run.outputs.build_desktop,).toBe('false',);
            expect(run.outputs.build_linux_x64,).toBe('false',);
            expect(run.outputs.build_flatpak,).toBe('false',);
            expect(run.outputs.desktop_notices,).toBe('false',);
            expect(run.outputs.build_android,).toBe('true',);
          },
        },),
        it({
          name: 'runs the Flatpak job and writes the desktop notices for it, with no desktop job',
          fn: async function switchesOfFlatpak() {
            const run = await runPlan({ platforms: 'linux-flatpak-x64', dryRun: true, ref: BRANCH_REF, },);
            expect(run.status,).toBe(0,);
            expect(run.outputs.build_desktop,).toBe('false',);
            expect(run.outputs.build_flatpak,).toBe('true',);
            expect(run.outputs.desktop_notices,).toBe('true',);
            expect(run.outputs.build_android,).toBe('false',);
          },
        },),
        it({
          name: 'runs Alpine alone on the requested CPU',
          fn: async function switchesOfMusl() {
            const run = await runPlan({ platforms: 'linux-musl-arm64', dryRun: true, ref: BRANCH_REF, },);
            expect(run.outputs.build_desktop,).toBe('true',);
            const legs = matrixOf(run, 'desktop_matrix',);
            expect(legs.length,).toBe(1,);
            expect(legs[0]?.primary,).toBeUndefined();
            expect(legs[0]?.alpine,).toContain('aarch64-alpine-linux-musl',);
            expect(run.outputs.build_android,).toBe('false',);
          },
        },),
        it({
          name: 'runs one leg per host with both toolchains where selected',
          fn: async function groupsPlatforms() {
            const run = await runPlan({ platforms: 'all', dryRun: true, ref: BRANCH_REF, },);
            const legs = matrixOf(run, 'desktop_matrix',);
            expect(legs.length,).toBe(5,);
            const entries = legs.map(function describeHost(leg,) {
              return [leg.runner, Object.keys(leg,).toSorted(),];
            },);
            expect(Object.fromEntries(entries,),).toEqual({
              'nscloud-macos-sequoia-arm64-6x14': ['primary', 'runner',],
              'ubuntu-24.04': ['alpine', 'runner',],
              'ubuntu-24.04-arm': ['alpine', 'primary', 'runner',],
              'windows-11-arm': ['primary', 'runner',],
              'windows-2025': ['gnu', 'primary', 'runner',],
            },);
          },
        },),
        it({
          name: 'moves the Mac leg to GitHub\'s arm64 macos-15 while PUSH_CHECKS_ON_GITHUB_MACHINES is true, so a release starts no Namespace machine',
          fn: async function macOnGitHubWhileTheVariableIsTrue() {
            const run = await runPlan({
              platforms: 'all',
              dryRun: true,
              ref: BRANCH_REF,
              onGitHubMachines: true,
            },);
            expect(run.status,).toBe(0,);
            const legs = matrixOf(run, 'desktop_matrix',);
            const mac = legs.find(function isMac(leg,) {
              return (leg.primary ?? '').includes('aarch64-apple-darwin',);
            },);
            expect(mac?.runner,).toBe('macos-15',);
            const macPrimary = JSON.parse(mac?.primary ?? '{}',) as Readonly<Record<string, string>>;
            expect(macPrimary.runner,).toBe('macos-15',);
            expect(JSON.stringify(legs,),).not.toContain('nscloud-',);
            expect(run.outputs.desktop_matrix,).not.toContain('nscloud-',);
          },
        },),
        it({
          name: 'writes the plan into the run summary, so a reader sees the selection after the log scrolls away',
          fn: async function summary() {
            const run = await runPlan({
              platforms: 'android',
              dryRun: true,
              ref: 'refs/heads/ci/proof-run',
              answers: { changed: ['chromapm.lock.json',], },
            },);
            expect(summaryLinesOf(run,)[0],).toBe('### Platforms this run builds (dry run)',);
            expect(run.summary,)
              .toContain('- every platform, because a shared input changed: chromapm.lock.json');
          },
        },),
        it({
          name: 'builds nothing and runs no git command when the run has nothing to build',
          fn: async function nothingToBuild() {
            const run = await runPlan({
              platforms: 'android',
              dryRun: false,
              ref: MAIN_REF,
              shouldBuild: false,
            },);
            expect(run.status,).toBe(0,);
            expect(run.gitCalls,).toEqual([],);
            expect(run.stdout,).toContain('Skipping the platform announcement',);
          },
        },),
      ],
    },),

    //endregion The matrices and switches the jobs read
  ],
},);
