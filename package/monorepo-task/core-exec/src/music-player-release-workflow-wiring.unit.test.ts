/**
 Checks that `.github/workflows/music-player-release.yml` takes its platform selection from the tested programs and from
 nowhere else: every matrix job expands its legs from the `detect` job's plan, every job this selection decides reads its
 own switch, the job that checks the assets runs the program that writes them, and a shortened run cannot reach the
 release.

 The workflow is read as text, because a workflow is checked exactly as the runner reads it. The plan's own output names
 and platform names are taken from the program, run the way the workflow runs it, so a rename in the program and a stale
 name in the workflow fail here.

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

//region The workflow and the plan it reads

/**
 The workflow under test.
 */
const WORKFLOW_PATH = '.github/workflows/music-player-release.yml';

/**
 The step program the detect job runs to decide the platforms.
 */
const PLAN_PROGRAM = join(import.meta.dirname, 'music-player-release-plan.ts',);

/**
 Lines of the workflow.
 */
const LINES: readonly string[] = (await readFile(
  new URL(`../../../../${WORKFLOW_PATH}`, import.meta.url,),
  'utf8',
)).split('\n',);

/**
 How many spaces start a line.
 
 @param line - One line of the workflow
 
 @returns the number of leading spaces
 
 @example
 ```ts
 const depth = indentOf('    steps:',); // 4
 ```
 */
function indentOf(line: string,): number {
  return line.length - line.trimStart()
    .length;
}

/**
 One job of the workflow: its identifier and its lines.
 */
type Job = {
  /**
   The job identifier, which is the key under `jobs:`.
   */
  readonly id: string;
  /**
   The job's lines, without the line that opens it.
   */
  readonly lines: string[];
};

/**
 The jobs of the workflow, in file order.

 @param lines - Lines of the workflow

 @returns one entry per key at two spaces of indentation under `jobs:`

 @example
 ```ts
 const jobs = jobsOf(LINES,);
 ```
 */
function jobsOf(lines: readonly string[],): readonly Job[] {
  const start = lines.indexOf('jobs:',);
  if (start === (-1))
    return [];
  const jobs: Job[] = [];
  for (const line of lines.slice(start + 1,)) {
    if ((line.trim() !== '') && (indentOf(line,) === 0))
      break;
    const trimmed = line.trim();
    if ((indentOf(line,) === 2) && trimmed.endsWith(':',) && (!trimmed.startsWith('#',))) {
      jobs.push({ id: trimmed.slice(0, -1,), lines: [], },);
      continue;
    }
    const open = jobs.at(-1,);
    if (open !== undefined)
      open.lines.push(line,);
  }
  return jobs;
}

/**
 One job of the workflow by identifier.

 @param id - Job identifier

 @returns the job

 @throws {@link Error} When the workflow holds no such job

 @example
 ```ts
 const build = jobOf('build-desktop',);
 ```
 */
function jobOf(id: string,): Job {
  const job = jobsOf(LINES,)
    .find(function isJob(candidate: Job,): boolean {
      return candidate.id === id;
    },);
  if (job === undefined)
    throw new Error(`The workflow holds no job named ${id}.`,);
  return job;
}

/**
 The text of a job without its comments and blank lines, joined into one line, so a phrase split across lines is found.

 @param id - Job identifier

 @returns the job's text

 @example
 ```ts
 const text = flattened('checksums',);
 ```
 */
function flattened(id: string,): string {
  return jobOf(id,).lines
    .filter(function notComment(line: string,): boolean {
      return (line.trim() !== '') && (!line.trim()
        .startsWith('#',));
    },)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .join(' ',);
}

/**
 What the plan program published for a dry run of every platform, which is every output name and leg the workflow may
 read.

 @returns the outputs the step wrote and the matrices it wrote them for

 @example
 ```ts
 const plan = await publishedPlan();
 ```
 */
async function publishedPlan(): Promise<{
  readonly outputs: Readonly<Record<string, string>>;
  readonly legs: readonly Record<string, string>[];
}> {
  await using fixture = await createReleaseStepFixture();
  await fixture.answerGit({ changed: [], },);
  const run = await fixture.run({
    program: PLAN_PROGRAM,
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
    throw new Error(`The plan program failed: ${run.stderr}`,);
  return {
    outputs: run.outputs,
    legs: (JSON.parse(run.outputs.desktop_matrix ?? '[]',) as readonly Record<string, string>[]),
  };
}

/**
 The plan the workflow's step produced.
 */
const PLAN = await publishedPlan();

/**
 The jobs whose runners one platform switch decides, with the name of that switch.
 */
const SWITCHED_JOBS: readonly (readonly [string, string])[] = [
  ['build-flatpak', 'build_flatpak',],
  ['build-android', 'build_android',],
];

/**
 The matrix jobs, each with the output its legs come from and the switch that skips it.
 */
const MATRIX_JOBS: readonly (readonly [string, string, string])[] = [
  ['build-desktop', 'desktop_matrix', 'build_desktop',],
];

/**
 The step programs that take the step's name as their argument.
 */
const STEP_PROGRAMS = [
  'music-player-android-job.ts',
  'music-player-flatpak-job.ts',
  'music-player-release-publish.ts',
] as const;

/**
 The step names the workflow passes to a program.

 @param program - File name of the step program

 @returns One name per step of the workflow that runs the program

 @example
 ```ts
 const names = stepsAskedOf('music-player-release-publish.ts',);
 ```
 */
function stepsAskedOf(program: string,): readonly string[] {
  const command = `run: node package/monorepo-task/core-exec/src/${program} `;
  return LINES.flatMap(function stepNameOf(line: string,): readonly string[] {
    const trimmed = line.trim();
    return trimmed.startsWith(command,) ? [trimmed.slice(command.length,),] : [];
  },);
}

/**
 The step names a program knows, read from what it answers when it is given none.

 @param program - File name of the step program

 @returns The names it lists

 @example
 ```ts
 const names = await stepsOf('music-player-release-publish.ts',);
 ```
 */
async function stepsOf(program: string,): Promise<readonly string[]> {
  await using fixture = await createReleaseStepFixture();
  const run = await fixture.run({
    program: join(import.meta.dirname, program,),
    env: {},
  },);
  const list = run.stderr.slice(
    run.stderr.indexOf('one of: ',) + 'one of: '.length,
    run.stderr.lastIndexOf('.',),
  );
  return list.split(', ',);
}

/**
 One step of a YAML file by its `- name:` line and its lines until the next step.

 @param source - The workflow or action text

 @param name - The step name

 @returns The step's lines joined into one line, or the empty string when no step has that name

 @example
 ```ts
 const condition = stepTextOf(source, 'Run macOS tests before release compilation');
 ```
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
 Reads one action's YAML text.

 @param name - The action folder under `.github/actions`

 @returns The action text

 @example
 ```ts
 const text = await actionTextOf('music-player-desktop');
 ```
 */
async function actionTextOf(name: string,): Promise<string> {
  return await readFile(
    new URL(`../../../../.github/actions/${name}/action.yml`, import.meta.url,),
    'utf8',
  );
}

//endregion The workflow and the plan it reads

await describe({
  name: 'music-player release workflow wiring',
  children: [
    //region The job that decides

    describe({
      name: 'the detect job',
      children: [
        it({
          name: 'publishes every output the plan program writes, so no job reads a name the plan does not have',
          fn: async function publishesPlan() {
            for (const name of Object.keys(PLAN.outputs,)) {
              expect(jobOf('detect',).lines.join('\n',),)
                .toContain(`${name}: \${{ steps.platforms.outputs.${name} }}`,);
            }
          },
        },),
        it({
          name: 'runs the plan program, and is the only place a platform list is decided',
          fn: async function runsPlanProgram() {
            expect(flattened('detect',),)
              .toContain('run: node package/monorepo-task/core-exec/src/music-player-release-plan.ts',);
          },
        },),
        it({
          name: 'reads the dispatch input from the event, which is empty on a push',
          fn: async function readsInput() {
            expect(flattened('detect',),).toContain(`PLATFORMS: \${{ github.event.inputs.platforms }}`,);
          },
        },),
      ],
    },),

    //endregion The job that decides

    //region The declared input

    describe({
      name: 'the platforms dispatch input',
      children: [
        it({
          name: 'exists, defaults to all, and names every platform the program knows',
          fn: async function inputDeclared() {
            const text = LINES.join('\n',);
            expect(text,).toContain('      platforms:',);
            expect(text,).toContain('        default: all',);
            for (const name of ['android', 'linux-x64', 'linux-musl-arm64', 'windows-x64-gnu',]) {
              expect(text,).toContain(name,);
            }
          },
        },),
        it({
          name: 'is a string, so a list of platforms can be named',
          fn: async function inputIsString() {
            const at = LINES.indexOf('      platforms:',);
            const block = LINES.slice(at, at + 8,);
            expect(block,).toContain('        type: string',);
          },
        },),
      ],
    },),

    //endregion The declared input

    //region The matrix jobs

    describe({
      name: 'the matrix jobs',
      children: [
        ...MATRIX_JOBS.map(function matrix([job, output, switchName,]: readonly [string, string, string]) {
          return it({
            name: `${job} expands its legs from ${output} and is switched by ${switchName}`,
            fn: async function matrixWired() {
              expect(flattened(job,),)
                .toContain(`include: \${{ fromJSON(needs.detect.outputs.${output}) }}`,);
              expect(flattened(job,),)
                .toContain(`needs.detect.outputs.${switchName} == 'true'`,);
            },
          },);
        },),
        it({
          name: 'holds no platform list of its own any more, so the program is the one source of a runner label',
          fn: async function noInlineLegs() {
            expect(flattened('build-desktop',),).not.toContain('include: -',);
            expect(flattened('build-desktop',),).not.toContain('ubuntu-24.04-arm arch',);
          },
        },),
        it({
          name: 'gives the desktop job a leg of the plan that names the runner the workflow schedules it on',
          fn: async function legRunners() {
            const desktop = flattened('build-desktop',);
            expect(desktop,).toContain(`runs-on: \${{ matrix.runner }}`,);
            expect(PLAN.legs.map(function runnerOf(leg,) {
              return leg.runner;
            },),).toContain('macos-15',);
          },
        },),
      ],
    },),

    it({
      name: 'shares a checkout for notices and each desktop runner, with no detached test jobs',
      fn: async function sharedCheckout() {
        expect(flattened('detect',),).toContain('uses: ./.github/actions/music-player-notices',);
        const desktop = flattened('build-desktop',);
        expect(desktop.split('uses: actions/checkout@',).length,).toBe(2,);
        for (const slot of ['primary', 'gnu', 'alpine',]) {
          expect(desktop,).toContain(`if: \${{ matrix.${slot} != '' }}`,);
        }
        expect(jobsOf(LINES,).map(function jobName(job,) {
          return job.id;
        },),).toEqual(['detect', 'proof', 'speed', 'build-desktop', 'build-flatpak', 'build-android', 'android-fresh-runner', 'checksums', 'release', 'publish-flatpak', 'verify-published',],);
      },
    },),

    it({
      name: 'keeps the Alpine and MinGW release compiles off the restored test registries',
      fn: async function isolatedRegistries() {
        const alpine = await readFile(
          new URL('../../../../.github/actions/music-player-alpine/action.yml', import.meta.url,),
          'utf8',
        );
        const native = await readFile(
          new URL('../../../../.github/actions/music-player-desktop/action.yml', import.meta.url,),
          'utf8',
        );
        const alpineSmoke = await readFile(
          new URL('music-player-alpine-action-smoke.ts', import.meta.url,),
          'utf8',
        );
        const nativeBuild = await readFile(
          new URL('music-player-desktop-action-build.ts', import.meta.url,),
          'utf8',
        );
        expect(alpine,).toContain('music-player-alpine-action.ts build-release',);
        expect(alpineSmoke,).toContain('runnerTemp}/cargo:/cargo',);
        expect(alpineSmoke,).not.toContain('CI_CACHE',);
        expect(native,).toContain('music-player-desktop-action.ts build-binary',);
        expect(nativeBuild,).toContain('release-gnu-cargo',);
        expect(nativeBuild,).toContain('CARGO_HOME',);
        expect(nativeBuild.indexOf('gnuCargoHome({ app, },)',),)
          .toBeLessThan(nativeBuild.indexOf("file: 'cargo'",),);
      },
    },),

    //endregion The matrix jobs

    //region The jobs with no matrix

    describe({
      name: 'the jobs with no matrix',
      children: [
        ...SWITCHED_JOBS.map(function single([job, switchName,]: readonly [string, string]) {
          return it({
            name: `${job} runs only when ${switchName} says so`,
            fn: async function switched() {
              expect(flattened(job,),)
                .toContain(`needs.detect.outputs.${switchName} == 'true'`,);
            },
          },);
        },),
        it({
          name: 'gives the Flatpak signing secret only to main',
          fn: async function flatpakSecretOnMain() {
            expect(flattened('build-flatpak',),).toContain(
              'FLATPAK_GPG_PRIVATE_KEY: 
            );
            expect(flattened('build-flatpak',),).not.toContain(
              'FLATPAK_GPG_PRIVATE_KEY: 
            );
          },
        },),
      ],
    },),

    //endregion The jobs with no matrix

    //region The steps the workflow asks its programs for

    describe({
      name: 'the step programs with one subcommand per step',
      children: STEP_PROGRAMS.map(function wired(program: string,) {
        return it({
          name: `${program} has every step the workflow names, and the workflow runs every step it has`,
          // A step of main only, such as the cache trim, never runs on a branch: a misspelt name would first fail there.
          fn: async function stepsMatch() {
            expect(stepsAskedOf(program,).toSorted(),).toEqual((await stepsOf(program,)).toSorted(),);
          },
        },);
      },),
    },),

    //endregion The steps the workflow asks its programs for

    //region The two jobs that decide whether a release happens

    describe({
      name: 'the asset checks',
      children: [
        it({
          name: 'runs the checksums program over every job of the run, even when a job it needs was skipped',
          fn: async function checksumsWired() {
            const checksums = flattened('checksums',);
            expect(checksums,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-checksums.ts',);
            expect(checksums,).toContain('needs: [detect, proof, build-desktop, build-flatpak, build-android, android-fresh-runner]',);
            expect(checksums,).toContain("needs.proof.result == 'success'",);
            expect(checksums,).toContain('!cancelled()',);
            expect(checksums,).toContain(`PLATFORMS: \${{ needs.detect.outputs.platforms }}`,);
          },
        },),
        it({
          name: 'only uploads a verified Android build and reuses every step on a fresh runner',
          fn: async function freshRunner() {
            const primary = flattened('build-android',);
            const replacement = flattened('android-fresh-runner',);
            expect(primary,).toContain('steps: &android-steps',);
            expect(primary,).toContain('steps.notices.outputs.fresh_runner || steps.assemble.outputs.fresh_runner',);
            expect(primary,).toContain("steps.notices.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.assemble.outcome == 'success' && steps.assemble.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.pkg.outcome == 'success' }} uses: actions/upload-artifact@",);
            expect(replacement,).toContain("needs.build-android.outputs.fresh_runner == 'true'",);
            expect(replacement,).toContain('steps: *android-steps',);
          },
        },),
        it({
          name: 'no longer holds the twelve file names of the old all-platform list',
          fn: async function noHardcodedAssets() {
            expect(LINES.join('\n',),).not.toContain(`music-player-\${VERSION}-windows-x64.exe`,);
            expect(LINES.join('\n',),).not.toContain('sha256sum -- *',);
          },
        },),
        it({
          name: 'checks the release job\'s own download before the release is created',
          fn: async function releaseWired() {
            const release = jobOf('release',);
            const lines = release.lines.join('\n',);
            const check = lines.indexOf('run: node package/monorepo-task/core-exec/src/music-player-release-attached-files.ts',);
            const create = lines.indexOf('run: node package/monorepo-task/core-exec/src/create-github-pre-release.ts',);
            expect(check,).toBeGreaterThan(-1,);
            expect(create,).toBeGreaterThan(-1,);
            const verify = lines.indexOf('music-player-release-publish.ts verify-checksums',);
            const notes = lines.indexOf('music-player-release-publish.ts write-notes',);
            expect(check,).toBeLessThan(verify,);
            expect(verify,).toBeLessThan(notes,);
            expect(notes,).toBeLessThan(create,);
            expect(lines,).toContain('needs.checksums.result == \'success\'',);
          },
        },),
        it({
          name: 'requires the desktop and Flatpak jobs to pass before publishing even with complete assets',
          fn: async function platformTestsGatePublication() {
            const release = flattened('release',);
            expect(release,).toContain('needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',);
            expect(release,).toContain('!cancelled() && !failure()',);
            expect(release,).toContain(
              "needs.detect.outputs.dry_run == 'true' || " +
                "(needs.build-desktop.result == 'success' && needs.build-flatpak.result == 'success')",
            );
          },
        },),
        it({
          name: 'calls the reusable speed workflow beside the builds and needs it before publishing',
          fn: async function speedGatesPublication() {
            const speed = flattened('speed',);
            expect(speed,).toContain("needs.detect.outputs.should_build == 'true' && needs.detect.outputs.alpha != 'true'",);
            expect(speed,).toContain('uses: ./.github/workflows/music-player-speed.yml',);
            expect(flattened('release',),).toContain(
              'needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',
            );
          },
        },),
        it({
          name: 'runs the limits profile of the desktop tests in a release build in the speed workflow',
          fn: async function speedWorkflowRunsLimits() {
            const workflow = await readFile(
              new URL('../../../../.github/workflows/music-player-speed.yml', import.meta.url,),
              'utf8',
            );
            expect(workflow,).toContain('  workflow_call:',);
            expect(workflow,).toContain('  workflow_dispatch:',);
            expect(workflow,).not.toContain('  push:',);
            expect(workflow,).toContain('working-directory: package/music-player/desktop-app',);
            expect(workflow,).toContain(
              'run: cargo nextest run --profile limits --release --locked --no-capture --no-fail-fast',
            );
          },
        },),
        it({
          name: 'checks the repository out before any step runs a program from it, in every job',
          fn: async function checkoutBeforeRepositoryPrograms() {
            const jobsThatRunAProgramUncheckedOut = jobsOf(LINES,)
              .filter(function checksOutTooLateOrNever(job: Job,): boolean {
                const program = job.lines.findIndex(function runsARepositoryProgram(line: string,): boolean {
                  return line.includes('node package/',);
                },);
                const checkout = job.lines.findIndex(function checksOut(line: string,): boolean {
                  return line.includes('uses: actions/checkout@',);
                },);
                return (program !== (-1)) && ((checkout === (-1)) || (checkout > program));
              },)
              .map(function idOf(job: Job,): string {
                return job.id;
              },);
            expect(jobsThatRunAProgramUncheckedOut,).toEqual([],);
          },
        },),
      ],
    },),

    //endregion The two jobs that decide whether a release happens

    //region An alpha leaves out the long gates

    describe({
      name: 'an alpha release',
      children: [
        it({
          name: 'hands on that this run is an alpha from detect to every job',
          fn: async function detectHandsOnAlpha() {
            expect(jobOf('detect',).lines.join('\n',),).toContain('alpha: 
            expect(jobOf('build-desktop',).lines.join('\n',),)
              .toContain('alpha: 
          },
        },),
        it({
          name: 'leaves out the proof job and speed checks, and the jobs that need them tolerate the skipped results',
          fn: async function proofLeftOut() {
            expect(flattened('proof',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(flattened('build-android',),).toContain("needs.detect.outputs.alpha == 'true' || needs.proof.result == 'success'",);
            expect(flattened('build-android',),).toContain('!cancelled() && !failure()',);
            expect(flattened('checksums',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.speed.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.speed.result == 'skipped'))",);
          },
        },),
        it({
          name: 'leaves out the Flatpak tests, bundle start, repository publish and public release check',
          fn: async function flatpakLeftOut() {
            expect(stepTextOf(LINES.join('\n',), "Run the package's tests inside the Flatpak runtime",),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(stepTextOf(LINES.join('\n',), 'Start the built bundle in a throwaway installation',),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('publish-flatpak',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('verify-published',),).toContain("needs.publish-flatpak.result != 'skipped'",);
          },
        }),
        it({
          name: 'leaves out the desktop test and smoke test steps through the action input',
          fn: async function desktopTestStepsLeftOut() {
            const text = await actionTextOf('music-player-desktop',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test steps.",);
            for (const name of [
              'Run Windows tests before release compilation',
              'Clear the Windows test target directory',
              'Install cargo-nextest (macOS)',
              'Run macOS tests before release compilation',
              'Check that no test wrote the configuration folder (macOS)',
              'Clear the macOS test target directory',
              'Smoke test the binary (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
        it({
          name: 'leaves out the Alpine test, smoke test and cache steps through the action input',
          fn: async function alpineTestStepsLeftOut() {
            const text = await actionTextOf('music-player-alpine',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test and smoke test steps.",);
            for (const name of [
              'Restore the cargo and target caches',
              'Show what the cache restored',
              'Unit tests (cargo nextest)',
              'Build the app',
              'Build the nested compositor from this repository',
              'Stage the binaries for the smoke test',
              'Trim the caches to the dependencies',
              'Save the cargo and target caches',
              'Smoke test (app inside the nested compositor)',
              'Smoke test the binary in the runtime image (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
      ],
    },),

    //endregion An alpha leaves out the long gates

    //region The job that tries the public release

    describe({
      name: 'the job that tries the published release',
      children: [
        it({
          name: 'runs after a real release, also when its Flatpak repository could not be published, and never on a dry run',
          fn: async function publishedReleaseGate() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('needs: [detect, release, publish-flatpak]',);
            expect(verify,).toContain("needs.detect.outputs.dry_run == 'false'",);
            expect(verify,).toContain("needs.release.result == 'success'",);
            expect(verify,).toContain("needs.publish-flatpak.result != 'skipped'",);
            expect(verify,).toContain('!cancelled()',);
          },
        },),
        it({
          name: 'has read-only rights to contents and attestations and runs the one check program',
          fn: async function publishedReleaseStep() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('runs-on: ubuntu-24.04',);
            expect(verify,).toContain('permissions: contents: read attestations: read',);
            expect(verify,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-public-check.ts',);
          },
        },),
        it({
          name: 'is the last job of the workflow',
          fn: async function publishedReleaseLast() {
            expect(jobsOf(LINES,).at(-1)?.id,).toBe('verify-published',);
          },
        },),
      ],
    },),

    //endregion The job that tries the public release
  ],
},);
 + "{{ github.ref == 'refs/heads/main' && secrets.MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY || '' }}",
            );
            expect(flattened('build-flatpak',),).not.toContain(
              String.raw`FLATPAK_GPG_PRIVATE_KEY: ${{ secrets.MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY }}`,
            );
          },
        },),
      ],
    },),

    //endregion The jobs with no matrix

    //region The steps the workflow asks its programs for

    describe({
      name: 'the step programs with one subcommand per step',
      children: STEP_PROGRAMS.map(function wired(program: string,) {
        return it({
          name: `${program} has every step the workflow names, and the workflow runs every step it has`,
          // A step of main only, such as the cache trim, never runs on a branch: a misspelt name would first fail there.
          fn: async function stepsMatch() {
            expect(stepsAskedOf(program,).toSorted(),).toEqual((await stepsOf(program,)).toSorted(),);
          },
        },);
      },),
    },),

    //endregion The steps the workflow asks its programs for

    //region The two jobs that decide whether a release happens

    describe({
      name: 'the asset checks',
      children: [
        it({
          name: 'runs the checksums program over every job of the run, even when a job it needs was skipped',
          fn: async function checksumsWired() {
            const checksums = flattened('checksums',);
            expect(checksums,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-checksums.ts',);
            expect(checksums,).toContain('needs: [detect, proof, build-desktop, build-flatpak, build-android, android-fresh-runner]',);
            expect(checksums,).toContain("needs.proof.result == 'success'",);
            expect(checksums,).toContain('!cancelled()',);
            expect(checksums,).toContain(`PLATFORMS: \${{ needs.detect.outputs.platforms }}`,);
          },
        },),
        it({
          name: 'only uploads a verified Android build and reuses every step on a fresh runner',
          fn: async function freshRunner() {
            const primary = flattened('build-android',);
            const replacement = flattened('android-fresh-runner',);
            expect(primary,).toContain('steps: &android-steps',);
            expect(primary,).toContain('steps.notices.outputs.fresh_runner || steps.assemble.outputs.fresh_runner',);
            expect(primary,).toContain("steps.notices.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.assemble.outcome == 'success' && steps.assemble.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.pkg.outcome == 'success' }} uses: actions/upload-artifact@",);
            expect(replacement,).toContain("needs.build-android.outputs.fresh_runner == 'true'",);
            expect(replacement,).toContain('steps: *android-steps',);
          },
        },),
        it({
          name: 'no longer holds the twelve file names of the old all-platform list',
          fn: async function noHardcodedAssets() {
            expect(LINES.join('\n',),).not.toContain(`music-player-\${VERSION}-windows-x64.exe`,);
            expect(LINES.join('\n',),).not.toContain('sha256sum -- *',);
          },
        },),
        it({
          name: 'checks the release job\'s own download before the release is created',
          fn: async function releaseWired() {
            const release = jobOf('release',);
            const lines = release.lines.join('\n',);
            const check = lines.indexOf('run: node package/monorepo-task/core-exec/src/music-player-release-attached-files.ts',);
            const create = lines.indexOf('run: node package/monorepo-task/core-exec/src/create-github-pre-release.ts',);
            expect(check,).toBeGreaterThan(-1,);
            expect(create,).toBeGreaterThan(-1,);
            const verify = lines.indexOf('music-player-release-publish.ts verify-checksums',);
            const notes = lines.indexOf('music-player-release-publish.ts write-notes',);
            expect(check,).toBeLessThan(verify,);
            expect(verify,).toBeLessThan(notes,);
            expect(notes,).toBeLessThan(create,);
            expect(lines,).toContain('needs.checksums.result == \'success\'',);
          },
        },),
        it({
          name: 'requires the desktop and Flatpak jobs to pass before publishing even with complete assets',
          fn: async function platformTestsGatePublication() {
            const release = flattened('release',);
            expect(release,).toContain('needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',);
            expect(release,).toContain('!cancelled() && !failure()',);
            expect(release,).toContain(
              "needs.detect.outputs.dry_run == 'true' || " +
                "(needs.build-desktop.result == 'success' && needs.build-flatpak.result == 'success')",
            );
          },
        },),
        it({
          name: 'calls the reusable speed workflow beside the builds and needs it before publishing',
          fn: async function speedGatesPublication() {
            const speed = flattened('speed',);
            expect(speed,).toContain("needs.detect.outputs.should_build == 'true' && needs.detect.outputs.alpha != 'true'",);
            expect(speed,).toContain('uses: ./.github/workflows/music-player-speed.yml',);
            expect(flattened('release',),).toContain(
              'needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',
            );
          },
        },),
        it({
          name: 'runs the limits profile of the desktop tests in a release build in the speed workflow',
          fn: async function speedWorkflowRunsLimits() {
            const workflow = await readFile(
              new URL('../../../../.github/workflows/music-player-speed.yml', import.meta.url,),
              'utf8',
            );
            expect(workflow,).toContain('  workflow_call:',);
            expect(workflow,).toContain('  workflow_dispatch:',);
            expect(workflow,).not.toContain('  push:',);
            expect(workflow,).toContain('working-directory: package/music-player/desktop-app',);
            expect(workflow,).toContain(
              'run: cargo nextest run --profile limits --release --locked --no-capture --no-fail-fast',
            );
          },
        },),
        it({
          name: 'checks the repository out before any step runs a program from it, in every job',
          fn: async function checkoutBeforeRepositoryPrograms() {
            const jobsThatRunAProgramUncheckedOut = jobsOf(LINES,)
              .filter(function checksOutTooLateOrNever(job: Job,): boolean {
                const program = job.lines.findIndex(function runsARepositoryProgram(line: string,): boolean {
                  return line.includes('node package/',);
                },);
                const checkout = job.lines.findIndex(function checksOut(line: string,): boolean {
                  return line.includes('uses: actions/checkout@',);
                },);
                return (program !== (-1)) && ((checkout === (-1)) || (checkout > program));
              },)
              .map(function idOf(job: Job,): string {
                return job.id;
              },);
            expect(jobsThatRunAProgramUncheckedOut,).toEqual([],);
          },
        },),
      ],
    },),

    //endregion The two jobs that decide whether a release happens

    //region An alpha leaves out the long gates

    describe({
      name: 'an alpha release',
      children: [
        it({
          name: 'hands on that this run is an alpha from detect to every job',
          fn: async function detectHandsOnAlpha() {
            expect(jobOf('detect',).lines.join('\n',),).toContain(String.raw`alpha: ${{ steps.detect.outputs.alpha }}`,);
            expect(jobOf('build-desktop',).lines.join('\n',),)
              .toContain(String.raw`alpha: ${{ needs.detect.outputs.alpha }}`,);
          },
        },),
        it({
          name: 'leaves out the proof job and speed checks, and the jobs that need them tolerate the skipped results',
          fn: async function proofLeftOut() {
            expect(flattened('proof',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(flattened('build-android',),).toContain("needs.detect.outputs.alpha == 'true' || needs.proof.result == 'success'",);
            expect(flattened('build-android',),).toContain('!cancelled() && !failure()',);
            expect(flattened('checksums',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.speed.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.speed.result == 'skipped'))",);
          },
        },),
        it({
          name: 'leaves out the Flatpak tests, bundle start, repository publish and public release check',
          fn: async function flatpakLeftOut() {
            expect(stepTextOf(LINES.join('\n',), "Run the package's tests inside the Flatpak runtime",),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(stepTextOf(LINES.join('\n',), 'Start the built bundle in a throwaway installation',),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('publish-flatpak',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('verify-published',),).toContain("needs.publish-flatpak.result != 'skipped'",);
          },
        }),
        it({
          name: 'leaves out the desktop test and smoke test steps through the action input',
          fn: async function desktopTestStepsLeftOut() {
            const text = await actionTextOf('music-player-desktop',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test steps.",);
            for (const name of [
              'Run Windows tests before release compilation',
              'Clear the Windows test target directory',
              'Install cargo-nextest (macOS)',
              'Run macOS tests before release compilation',
              'Check that no test wrote the configuration folder (macOS)',
              'Clear the macOS test target directory',
              'Smoke test the binary (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
        it({
          name: 'leaves out the Alpine test, smoke test and cache steps through the action input',
          fn: async function alpineTestStepsLeftOut() {
            const text = await actionTextOf('music-player-alpine',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test and smoke test steps.",);
            for (const name of [
              'Restore the cargo and target caches',
              'Show what the cache restored',
              'Unit tests (cargo nextest)',
              'Build the app',
              'Build the nested compositor from this repository',
              'Stage the binaries for the smoke test',
              'Trim the caches to the dependencies',
              'Save the cargo and target caches',
              'Smoke test (app inside the nested compositor)',
              'Smoke test the binary in the runtime image (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
      ],
    },),

    //endregion An alpha leaves out the long gates

    //region The job that tries the public release

    describe({
      name: 'the job that tries the published release',
      children: [
        it({
          name: 'runs after a real release, also when its Flatpak repository could not be published, and never on a dry run',
          fn: async function publishedReleaseGate() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('needs: [detect, release, publish-flatpak]',);
            expect(verify,).toContain("needs.detect.outputs.dry_run == 'false'",);
            expect(verify,).toContain("needs.release.result == 'success'",);
            expect(verify,).toContain("needs.publish-flatpak.result != 'skipped'",);
            expect(verify,).toContain('!cancelled()',);
          },
        },),
        it({
          name: 'has read-only rights to contents and attestations and runs the one check program',
          fn: async function publishedReleaseStep() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('runs-on: ubuntu-24.04',);
            expect(verify,).toContain('permissions: contents: read attestations: read',);
            expect(verify,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-public-check.ts',);
          },
        },),
        it({
          name: 'is the last job of the workflow',
          fn: async function publishedReleaseLast() {
            expect(jobsOf(LINES,).at(-1)?.id,).toBe('verify-published',);
          },
        },),
      ],
    },),

    //endregion The job that tries the public release
  ],
},);
 + '{{ secrets.MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY }}',
            );
          },
        },),
      ],
    },),

    //endregion The jobs with no matrix

    //region The steps the workflow asks its programs for

    describe({
      name: 'the step programs with one subcommand per step',
      children: STEP_PROGRAMS.map(function wired(program: string,) {
        return it({
          name: `${program} has every step the workflow names, and the workflow runs every step it has`,
          // A step of main only, such as the cache trim, never runs on a branch: a misspelt name would first fail there.
          fn: async function stepsMatch() {
            expect(stepsAskedOf(program,).toSorted(),).toEqual((await stepsOf(program,)).toSorted(),);
          },
        },);
      },),
    },),

    //endregion The steps the workflow asks its programs for

    //region The two jobs that decide whether a release happens

    describe({
      name: 'the asset checks',
      children: [
        it({
          name: 'runs the checksums program over every job of the run, even when a job it needs was skipped',
          fn: async function checksumsWired() {
            const checksums = flattened('checksums',);
            expect(checksums,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-checksums.ts',);
            expect(checksums,).toContain('needs: [detect, proof, build-desktop, build-flatpak, build-android, android-fresh-runner]',);
            expect(checksums,).toContain("needs.proof.result == 'success'",);
            expect(checksums,).toContain('!cancelled()',);
            expect(checksums,).toContain(`PLATFORMS: \${{ needs.detect.outputs.platforms }}`,);
          },
        },),
        it({
          name: 'only uploads a verified Android build and reuses every step on a fresh runner',
          fn: async function freshRunner() {
            const primary = flattened('build-android',);
            const replacement = flattened('android-fresh-runner',);
            expect(primary,).toContain('steps: &android-steps',);
            expect(primary,).toContain('steps.notices.outputs.fresh_runner || steps.assemble.outputs.fresh_runner',);
            expect(primary,).toContain("steps.notices.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.assemble.outcome == 'success' && steps.assemble.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.pkg.outcome == 'success' }} uses: actions/upload-artifact@",);
            expect(replacement,).toContain("needs.build-android.outputs.fresh_runner == 'true'",);
            expect(replacement,).toContain('steps: *android-steps',);
          },
        },),
        it({
          name: 'no longer holds the twelve file names of the old all-platform list',
          fn: async function noHardcodedAssets() {
            expect(LINES.join('\n',),).not.toContain(`music-player-\${VERSION}-windows-x64.exe`,);
            expect(LINES.join('\n',),).not.toContain('sha256sum -- *',);
          },
        },),
        it({
          name: 'checks the release job\'s own download before the release is created',
          fn: async function releaseWired() {
            const release = jobOf('release',);
            const lines = release.lines.join('\n',);
            const check = lines.indexOf('run: node package/monorepo-task/core-exec/src/music-player-release-attached-files.ts',);
            const create = lines.indexOf('run: node package/monorepo-task/core-exec/src/create-github-pre-release.ts',);
            expect(check,).toBeGreaterThan(-1,);
            expect(create,).toBeGreaterThan(-1,);
            const verify = lines.indexOf('music-player-release-publish.ts verify-checksums',);
            const notes = lines.indexOf('music-player-release-publish.ts write-notes',);
            expect(check,).toBeLessThan(verify,);
            expect(verify,).toBeLessThan(notes,);
            expect(notes,).toBeLessThan(create,);
            expect(lines,).toContain('needs.checksums.result == \'success\'',);
          },
        },),
        it({
          name: 'requires the desktop and Flatpak jobs to pass before publishing even with complete assets',
          fn: async function platformTestsGatePublication() {
            const release = flattened('release',);
            expect(release,).toContain('needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',);
            expect(release,).toContain('!cancelled() && !failure()',);
            expect(release,).toContain(
              "needs.detect.outputs.dry_run == 'true' || " +
                "(needs.build-desktop.result == 'success' && needs.build-flatpak.result == 'success')",
            );
          },
        },),
        it({
          name: 'calls the reusable speed workflow beside the builds and needs it before publishing',
          fn: async function speedGatesPublication() {
            const speed = flattened('speed',);
            expect(speed,).toContain("needs.detect.outputs.should_build == 'true' && needs.detect.outputs.alpha != 'true'",);
            expect(speed,).toContain('uses: ./.github/workflows/music-player-speed.yml',);
            expect(flattened('release',),).toContain(
              'needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',
            );
          },
        },),
        it({
          name: 'runs the limits profile of the desktop tests in a release build in the speed workflow',
          fn: async function speedWorkflowRunsLimits() {
            const workflow = await readFile(
              new URL('../../../../.github/workflows/music-player-speed.yml', import.meta.url,),
              'utf8',
            );
            expect(workflow,).toContain('  workflow_call:',);
            expect(workflow,).toContain('  workflow_dispatch:',);
            expect(workflow,).not.toContain('  push:',);
            expect(workflow,).toContain('working-directory: package/music-player/desktop-app',);
            expect(workflow,).toContain(
              'run: cargo nextest run --profile limits --release --locked --no-capture --no-fail-fast',
            );
          },
        },),
        it({
          name: 'checks the repository out before any step runs a program from it, in every job',
          fn: async function checkoutBeforeRepositoryPrograms() {
            const jobsThatRunAProgramUncheckedOut = jobsOf(LINES,)
              .filter(function checksOutTooLateOrNever(job: Job,): boolean {
                const program = job.lines.findIndex(function runsARepositoryProgram(line: string,): boolean {
                  return line.includes('node package/',);
                },);
                const checkout = job.lines.findIndex(function checksOut(line: string,): boolean {
                  return line.includes('uses: actions/checkout@',);
                },);
                return (program !== (-1)) && ((checkout === (-1)) || (checkout > program));
              },)
              .map(function idOf(job: Job,): string {
                return job.id;
              },);
            expect(jobsThatRunAProgramUncheckedOut,).toEqual([],);
          },
        },),
      ],
    },),

    //endregion The two jobs that decide whether a release happens

    //region An alpha leaves out the long gates

    describe({
      name: 'an alpha release',
      children: [
        it({
          name: 'hands on that this run is an alpha from detect to every job',
          fn: async function detectHandsOnAlpha() {
            expect(jobOf('detect',).lines.join('\n',),).toContain(String.raw`alpha: ${{ steps.detect.outputs.alpha }}`,);
            expect(jobOf('build-desktop',).lines.join('\n',),)
              .toContain(String.raw`alpha: ${{ needs.detect.outputs.alpha }}`,);
          },
        },),
        it({
          name: 'leaves out the proof job and speed checks, and the jobs that need them tolerate the skipped results',
          fn: async function proofLeftOut() {
            expect(flattened('proof',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(flattened('build-android',),).toContain("needs.detect.outputs.alpha == 'true' || needs.proof.result == 'success'",);
            expect(flattened('build-android',),).toContain('!cancelled() && !failure()',);
            expect(flattened('checksums',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.speed.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.speed.result == 'skipped'))",);
          },
        },),
        it({
          name: 'leaves out the Flatpak tests, bundle start, repository publish and public release check',
          fn: async function flatpakLeftOut() {
            expect(stepTextOf(LINES.join('\n',), "Run the package's tests inside the Flatpak runtime",),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(stepTextOf(LINES.join('\n',), 'Start the built bundle in a throwaway installation',),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('publish-flatpak',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('verify-published',),).toContain("needs.publish-flatpak.result != 'skipped'",);
          },
        }),
        it({
          name: 'leaves out the desktop test and smoke test steps through the action input',
          fn: async function desktopTestStepsLeftOut() {
            const text = await actionTextOf('music-player-desktop',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test steps.",);
            for (const name of [
              'Run Windows tests before release compilation',
              'Clear the Windows test target directory',
              'Install cargo-nextest (macOS)',
              'Run macOS tests before release compilation',
              'Check that no test wrote the configuration folder (macOS)',
              'Clear the macOS test target directory',
              'Smoke test the binary (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
        it({
          name: 'leaves out the Alpine test, smoke test and cache steps through the action input',
          fn: async function alpineTestStepsLeftOut() {
            const text = await actionTextOf('music-player-alpine',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test and smoke test steps.",);
            for (const name of [
              'Restore the cargo and target caches',
              'Show what the cache restored',
              'Unit tests (cargo nextest)',
              'Build the app',
              'Build the nested compositor from this repository',
              'Stage the binaries for the smoke test',
              'Trim the caches to the dependencies',
              'Save the cargo and target caches',
              'Smoke test (app inside the nested compositor)',
              'Smoke test the binary in the runtime image (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
      ],
    },),

    //endregion An alpha leaves out the long gates

    //region The job that tries the public release

    describe({
      name: 'the job that tries the published release',
      children: [
        it({
          name: 'runs after a real release, also when its Flatpak repository could not be published, and never on a dry run',
          fn: async function publishedReleaseGate() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('needs: [detect, release, publish-flatpak]',);
            expect(verify,).toContain("needs.detect.outputs.dry_run == 'false'",);
            expect(verify,).toContain("needs.release.result == 'success'",);
            expect(verify,).toContain("needs.publish-flatpak.result != 'skipped'",);
            expect(verify,).toContain('!cancelled()',);
          },
        },),
        it({
          name: 'has read-only rights to contents and attestations and runs the one check program',
          fn: async function publishedReleaseStep() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('runs-on: ubuntu-24.04',);
            expect(verify,).toContain('permissions: contents: read attestations: read',);
            expect(verify,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-public-check.ts',);
          },
        },),
        it({
          name: 'is the last job of the workflow',
          fn: async function publishedReleaseLast() {
            expect(jobsOf(LINES,).at(-1)?.id,).toBe('verify-published',);
          },
        },),
      ],
    },),

    //endregion The job that tries the public release
  ],
},);
 + "{{ github.ref == 'refs/heads/main' && secrets.MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY || '' }}",
            );
            expect(flattened('build-flatpak',),).not.toContain(
              String.raw`FLATPAK_GPG_PRIVATE_KEY: ${{ secrets.MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY }}`,
            );
          },
        },),
      ],
    },),

    //endregion The jobs with no matrix

    //region The steps the workflow asks its programs for

    describe({
      name: 'the step programs with one subcommand per step',
      children: STEP_PROGRAMS.map(function wired(program: string,) {
        return it({
          name: `${program} has every step the workflow names, and the workflow runs every step it has`,
          // A step of main only, such as the cache trim, never runs on a branch: a misspelt name would first fail there.
          fn: async function stepsMatch() {
            expect(stepsAskedOf(program,).toSorted(),).toEqual((await stepsOf(program,)).toSorted(),);
          },
        },);
      },),
    },),

    //endregion The steps the workflow asks its programs for

    //region The two jobs that decide whether a release happens

    describe({
      name: 'the asset checks',
      children: [
        it({
          name: 'runs the checksums program over every job of the run, even when a job it needs was skipped',
          fn: async function checksumsWired() {
            const checksums = flattened('checksums',);
            expect(checksums,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-checksums.ts',);
            expect(checksums,).toContain('needs: [detect, proof, build-desktop, build-flatpak, build-android, android-fresh-runner]',);
            expect(checksums,).toContain("needs.proof.result == 'success'",);
            expect(checksums,).toContain('!cancelled()',);
            expect(checksums,).toContain(`PLATFORMS: \${{ needs.detect.outputs.platforms }}`,);
          },
        },),
        it({
          name: 'only uploads a verified Android build and reuses every step on a fresh runner',
          fn: async function freshRunner() {
            const primary = flattened('build-android',);
            const replacement = flattened('android-fresh-runner',);
            expect(primary,).toContain('steps: &android-steps',);
            expect(primary,).toContain('steps.notices.outputs.fresh_runner || steps.assemble.outputs.fresh_runner',);
            expect(primary,).toContain("steps.notices.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.assemble.outcome == 'success' && steps.assemble.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.pkg.outcome == 'success' }} uses: actions/upload-artifact@",);
            expect(replacement,).toContain("needs.build-android.outputs.fresh_runner == 'true'",);
            expect(replacement,).toContain('steps: *android-steps',);
          },
        },),
        it({
          name: 'no longer holds the twelve file names of the old all-platform list',
          fn: async function noHardcodedAssets() {
            expect(LINES.join('\n',),).not.toContain(`music-player-\${VERSION}-windows-x64.exe`,);
            expect(LINES.join('\n',),).not.toContain('sha256sum -- *',);
          },
        },),
        it({
          name: 'checks the release job\'s own download before the release is created',
          fn: async function releaseWired() {
            const release = jobOf('release',);
            const lines = release.lines.join('\n',);
            const check = lines.indexOf('run: node package/monorepo-task/core-exec/src/music-player-release-attached-files.ts',);
            const create = lines.indexOf('run: node package/monorepo-task/core-exec/src/create-github-pre-release.ts',);
            expect(check,).toBeGreaterThan(-1,);
            expect(create,).toBeGreaterThan(-1,);
            const verify = lines.indexOf('music-player-release-publish.ts verify-checksums',);
            const notes = lines.indexOf('music-player-release-publish.ts write-notes',);
            expect(check,).toBeLessThan(verify,);
            expect(verify,).toBeLessThan(notes,);
            expect(notes,).toBeLessThan(create,);
            expect(lines,).toContain('needs.checksums.result == \'success\'',);
          },
        },),
        it({
          name: 'requires the desktop and Flatpak jobs to pass before publishing even with complete assets',
          fn: async function platformTestsGatePublication() {
            const release = flattened('release',);
            expect(release,).toContain('needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',);
            expect(release,).toContain('!cancelled() && !failure()',);
            expect(release,).toContain(
              "needs.detect.outputs.dry_run == 'true' || " +
                "(needs.build-desktop.result == 'success' && needs.build-flatpak.result == 'success')",
            );
          },
        },),
        it({
          name: 'calls the reusable speed workflow beside the builds and needs it before publishing',
          fn: async function speedGatesPublication() {
            const speed = flattened('speed',);
            expect(speed,).toContain("needs.detect.outputs.should_build == 'true' && needs.detect.outputs.alpha != 'true'",);
            expect(speed,).toContain('uses: ./.github/workflows/music-player-speed.yml',);
            expect(flattened('release',),).toContain(
              'needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',
            );
          },
        },),
        it({
          name: 'runs the limits profile of the desktop tests in a release build in the speed workflow',
          fn: async function speedWorkflowRunsLimits() {
            const workflow = await readFile(
              new URL('../../../../.github/workflows/music-player-speed.yml', import.meta.url,),
              'utf8',
            );
            expect(workflow,).toContain('  workflow_call:',);
            expect(workflow,).toContain('  workflow_dispatch:',);
            expect(workflow,).not.toContain('  push:',);
            expect(workflow,).toContain('working-directory: package/music-player/desktop-app',);
            expect(workflow,).toContain(
              'run: cargo nextest run --profile limits --release --locked --no-capture --no-fail-fast',
            );
          },
        },),
        it({
          name: 'checks the repository out before any step runs a program from it, in every job',
          fn: async function checkoutBeforeRepositoryPrograms() {
            const jobsThatRunAProgramUncheckedOut = jobsOf(LINES,)
              .filter(function checksOutTooLateOrNever(job: Job,): boolean {
                const program = job.lines.findIndex(function runsARepositoryProgram(line: string,): boolean {
                  return line.includes('node package/',);
                },);
                const checkout = job.lines.findIndex(function checksOut(line: string,): boolean {
                  return line.includes('uses: actions/checkout@',);
                },);
                return (program !== (-1)) && ((checkout === (-1)) || (checkout > program));
              },)
              .map(function idOf(job: Job,): string {
                return job.id;
              },);
            expect(jobsThatRunAProgramUncheckedOut,).toEqual([],);
          },
        },),
      ],
    },),

    //endregion The two jobs that decide whether a release happens

    //region An alpha leaves out the long gates

    describe({
      name: 'an alpha release',
      children: [
        it({
          name: 'hands on that this run is an alpha from detect to every job',
          fn: async function detectHandsOnAlpha() {
            expect(jobOf('detect',).lines.join('\n',),).toContain(String.raw`alpha: ${{ steps.detect.outputs.alpha }}`,);
            expect(jobOf('build-desktop',).lines.join('\n',),)
              .toContain(String.raw`alpha: ${{ needs.detect.outputs.alpha }}`,);
          },
        },),
        it({
          name: 'leaves out the proof job and speed checks, and the jobs that need them tolerate the skipped results',
          fn: async function proofLeftOut() {
            expect(flattened('proof',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(flattened('build-android',),).toContain("needs.detect.outputs.alpha == 'true' || needs.proof.result == 'success'",);
            expect(flattened('build-android',),).toContain('!cancelled() && !failure()',);
            expect(flattened('checksums',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.speed.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.speed.result == 'skipped'))",);
          },
        },),
        it({
          name: 'leaves out the Flatpak tests, bundle start, repository publish and public release check',
          fn: async function flatpakLeftOut() {
            expect(stepTextOf(LINES.join('\n',), "Run the package's tests inside the Flatpak runtime",),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(stepTextOf(LINES.join('\n',), 'Start the built bundle in a throwaway installation',),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('publish-flatpak',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('verify-published',),).toContain("needs.publish-flatpak.result != 'skipped'",);
          },
        }),
        it({
          name: 'leaves out the desktop test and smoke test steps through the action input',
          fn: async function desktopTestStepsLeftOut() {
            const text = await actionTextOf('music-player-desktop',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test steps.",);
            for (const name of [
              'Run Windows tests before release compilation',
              'Clear the Windows test target directory',
              'Install cargo-nextest (macOS)',
              'Run macOS tests before release compilation',
              'Check that no test wrote the configuration folder (macOS)',
              'Clear the macOS test target directory',
              'Smoke test the binary (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
        it({
          name: 'leaves out the Alpine test, smoke test and cache steps through the action input',
          fn: async function alpineTestStepsLeftOut() {
            const text = await actionTextOf('music-player-alpine',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test and smoke test steps.",);
            for (const name of [
              'Restore the cargo and target caches',
              'Show what the cache restored',
              'Unit tests (cargo nextest)',
              'Build the app',
              'Build the nested compositor from this repository',
              'Stage the binaries for the smoke test',
              'Trim the caches to the dependencies',
              'Save the cargo and target caches',
              'Smoke test (app inside the nested compositor)',
              'Smoke test the binary in the runtime image (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
      ],
    },),

    //endregion An alpha leaves out the long gates

    //region The job that tries the public release

    describe({
      name: 'the job that tries the published release',
      children: [
        it({
          name: 'runs after a real release, also when its Flatpak repository could not be published, and never on a dry run',
          fn: async function publishedReleaseGate() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('needs: [detect, release, publish-flatpak]',);
            expect(verify,).toContain("needs.detect.outputs.dry_run == 'false'",);
            expect(verify,).toContain("needs.release.result == 'success'",);
            expect(verify,).toContain("needs.publish-flatpak.result != 'skipped'",);
            expect(verify,).toContain('!cancelled()',);
          },
        },),
        it({
          name: 'has read-only rights to contents and attestations and runs the one check program',
          fn: async function publishedReleaseStep() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('runs-on: ubuntu-24.04',);
            expect(verify,).toContain('permissions: contents: read attestations: read',);
            expect(verify,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-public-check.ts',);
          },
        },),
        it({
          name: 'is the last job of the workflow',
          fn: async function publishedReleaseLast() {
            expect(jobsOf(LINES,).at(-1)?.id,).toBe('verify-published',);
          },
        },),
      ],
    },),

    //endregion The job that tries the public release
  ],
},);
 + '{{ steps.detect.outputs.alpha }}',);
            expect(jobOf('build-desktop',).lines.join('\n',),)
              .toContain(String.raw`alpha: ${{ needs.detect.outputs.alpha }}`,);
          },
        },),
        it({
          name: 'leaves out the proof job and speed checks, and the jobs that need them tolerate the skipped results',
          fn: async function proofLeftOut() {
            expect(flattened('proof',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(flattened('build-android',),).toContain("needs.detect.outputs.alpha == 'true' || needs.proof.result == 'success'",);
            expect(flattened('build-android',),).toContain('!cancelled() && !failure()',);
            expect(flattened('checksums',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.speed.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.speed.result == 'skipped'))",);
          },
        },),
        it({
          name: 'leaves out the Flatpak tests, bundle start, repository publish and public release check',
          fn: async function flatpakLeftOut() {
            expect(stepTextOf(LINES.join('\n',), "Run the package's tests inside the Flatpak runtime",),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(stepTextOf(LINES.join('\n',), 'Start the built bundle in a throwaway installation',),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('publish-flatpak',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('verify-published',),).toContain("needs.publish-flatpak.result != 'skipped'",);
          },
        }),
        it({
          name: 'leaves out the desktop test and smoke test steps through the action input',
          fn: async function desktopTestStepsLeftOut() {
            const text = await actionTextOf('music-player-desktop',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test steps.",);
            for (const name of [
              'Run Windows tests before release compilation',
              'Clear the Windows test target directory',
              'Install cargo-nextest (macOS)',
              'Run macOS tests before release compilation',
              'Check that no test wrote the configuration folder (macOS)',
              'Clear the macOS test target directory',
              'Smoke test the binary (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
        it({
          name: 'leaves out the Alpine test, smoke test and cache steps through the action input',
          fn: async function alpineTestStepsLeftOut() {
            const text = await actionTextOf('music-player-alpine',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test and smoke test steps.",);
            for (const name of [
              'Restore the cargo and target caches',
              'Show what the cache restored',
              'Unit tests (cargo nextest)',
              'Build the app',
              'Build the nested compositor from this repository',
              'Stage the binaries for the smoke test',
              'Trim the caches to the dependencies',
              'Save the cargo and target caches',
              'Smoke test (app inside the nested compositor)',
              'Smoke test the binary in the runtime image (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
      ],
    },),

    //endregion An alpha leaves out the long gates

    //region The job that tries the public release

    describe({
      name: 'the job that tries the published release',
      children: [
        it({
          name: 'runs after a real release, also when its Flatpak repository could not be published, and never on a dry run',
          fn: async function publishedReleaseGate() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('needs: [detect, release, publish-flatpak]',);
            expect(verify,).toContain("needs.detect.outputs.dry_run == 'false'",);
            expect(verify,).toContain("needs.release.result == 'success'",);
            expect(verify,).toContain("needs.publish-flatpak.result != 'skipped'",);
            expect(verify,).toContain('!cancelled()',);
          },
        },),
        it({
          name: 'has read-only rights to contents and attestations and runs the one check program',
          fn: async function publishedReleaseStep() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('runs-on: ubuntu-24.04',);
            expect(verify,).toContain('permissions: contents: read attestations: read',);
            expect(verify,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-public-check.ts',);
          },
        },),
        it({
          name: 'is the last job of the workflow',
          fn: async function publishedReleaseLast() {
            expect(jobsOf(LINES,).at(-1)?.id,).toBe('verify-published',);
          },
        },),
      ],
    },),

    //endregion The job that tries the public release
  ],
},);
 + "{{ github.ref == 'refs/heads/main' && secrets.MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY || '' }}",
            );
            expect(flattened('build-flatpak',),).not.toContain(
              String.raw`FLATPAK_GPG_PRIVATE_KEY: ${{ secrets.MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY }}`,
            );
          },
        },),
      ],
    },),

    //endregion The jobs with no matrix

    //region The steps the workflow asks its programs for

    describe({
      name: 'the step programs with one subcommand per step',
      children: STEP_PROGRAMS.map(function wired(program: string,) {
        return it({
          name: `${program} has every step the workflow names, and the workflow runs every step it has`,
          // A step of main only, such as the cache trim, never runs on a branch: a misspelt name would first fail there.
          fn: async function stepsMatch() {
            expect(stepsAskedOf(program,).toSorted(),).toEqual((await stepsOf(program,)).toSorted(),);
          },
        },);
      },),
    },),

    //endregion The steps the workflow asks its programs for

    //region The two jobs that decide whether a release happens

    describe({
      name: 'the asset checks',
      children: [
        it({
          name: 'runs the checksums program over every job of the run, even when a job it needs was skipped',
          fn: async function checksumsWired() {
            const checksums = flattened('checksums',);
            expect(checksums,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-checksums.ts',);
            expect(checksums,).toContain('needs: [detect, proof, build-desktop, build-flatpak, build-android, android-fresh-runner]',);
            expect(checksums,).toContain("needs.proof.result == 'success'",);
            expect(checksums,).toContain('!cancelled()',);
            expect(checksums,).toContain(`PLATFORMS: \${{ needs.detect.outputs.platforms }}`,);
          },
        },),
        it({
          name: 'only uploads a verified Android build and reuses every step on a fresh runner',
          fn: async function freshRunner() {
            const primary = flattened('build-android',);
            const replacement = flattened('android-fresh-runner',);
            expect(primary,).toContain('steps: &android-steps',);
            expect(primary,).toContain('steps.notices.outputs.fresh_runner || steps.assemble.outputs.fresh_runner',);
            expect(primary,).toContain("steps.notices.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.assemble.outcome == 'success' && steps.assemble.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.pkg.outcome == 'success' }} uses: actions/upload-artifact@",);
            expect(replacement,).toContain("needs.build-android.outputs.fresh_runner == 'true'",);
            expect(replacement,).toContain('steps: *android-steps',);
          },
        },),
        it({
          name: 'no longer holds the twelve file names of the old all-platform list',
          fn: async function noHardcodedAssets() {
            expect(LINES.join('\n',),).not.toContain(`music-player-\${VERSION}-windows-x64.exe`,);
            expect(LINES.join('\n',),).not.toContain('sha256sum -- *',);
          },
        },),
        it({
          name: 'checks the release job\'s own download before the release is created',
          fn: async function releaseWired() {
            const release = jobOf('release',);
            const lines = release.lines.join('\n',);
            const check = lines.indexOf('run: node package/monorepo-task/core-exec/src/music-player-release-attached-files.ts',);
            const create = lines.indexOf('run: node package/monorepo-task/core-exec/src/create-github-pre-release.ts',);
            expect(check,).toBeGreaterThan(-1,);
            expect(create,).toBeGreaterThan(-1,);
            const verify = lines.indexOf('music-player-release-publish.ts verify-checksums',);
            const notes = lines.indexOf('music-player-release-publish.ts write-notes',);
            expect(check,).toBeLessThan(verify,);
            expect(verify,).toBeLessThan(notes,);
            expect(notes,).toBeLessThan(create,);
            expect(lines,).toContain('needs.checksums.result == \'success\'',);
          },
        },),
        it({
          name: 'requires the desktop and Flatpak jobs to pass before publishing even with complete assets',
          fn: async function platformTestsGatePublication() {
            const release = flattened('release',);
            expect(release,).toContain('needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',);
            expect(release,).toContain('!cancelled() && !failure()',);
            expect(release,).toContain(
              "needs.detect.outputs.dry_run == 'true' || " +
                "(needs.build-desktop.result == 'success' && needs.build-flatpak.result == 'success')",
            );
          },
        },),
        it({
          name: 'calls the reusable speed workflow beside the builds and needs it before publishing',
          fn: async function speedGatesPublication() {
            const speed = flattened('speed',);
            expect(speed,).toContain("needs.detect.outputs.should_build == 'true' && needs.detect.outputs.alpha != 'true'",);
            expect(speed,).toContain('uses: ./.github/workflows/music-player-speed.yml',);
            expect(flattened('release',),).toContain(
              'needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',
            );
          },
        },),
        it({
          name: 'runs the limits profile of the desktop tests in a release build in the speed workflow',
          fn: async function speedWorkflowRunsLimits() {
            const workflow = await readFile(
              new URL('../../../../.github/workflows/music-player-speed.yml', import.meta.url,),
              'utf8',
            );
            expect(workflow,).toContain('  workflow_call:',);
            expect(workflow,).toContain('  workflow_dispatch:',);
            expect(workflow,).not.toContain('  push:',);
            expect(workflow,).toContain('working-directory: package/music-player/desktop-app',);
            expect(workflow,).toContain(
              'run: cargo nextest run --profile limits --release --locked --no-capture --no-fail-fast',
            );
          },
        },),
        it({
          name: 'checks the repository out before any step runs a program from it, in every job',
          fn: async function checkoutBeforeRepositoryPrograms() {
            const jobsThatRunAProgramUncheckedOut = jobsOf(LINES,)
              .filter(function checksOutTooLateOrNever(job: Job,): boolean {
                const program = job.lines.findIndex(function runsARepositoryProgram(line: string,): boolean {
                  return line.includes('node package/',);
                },);
                const checkout = job.lines.findIndex(function checksOut(line: string,): boolean {
                  return line.includes('uses: actions/checkout@',);
                },);
                return (program !== (-1)) && ((checkout === (-1)) || (checkout > program));
              },)
              .map(function idOf(job: Job,): string {
                return job.id;
              },);
            expect(jobsThatRunAProgramUncheckedOut,).toEqual([],);
          },
        },),
      ],
    },),

    //endregion The two jobs that decide whether a release happens

    //region An alpha leaves out the long gates

    describe({
      name: 'an alpha release',
      children: [
        it({
          name: 'hands on that this run is an alpha from detect to every job',
          fn: async function detectHandsOnAlpha() {
            expect(jobOf('detect',).lines.join('\n',),).toContain(String.raw`alpha: ${{ steps.detect.outputs.alpha }}`,);
            expect(jobOf('build-desktop',).lines.join('\n',),)
              .toContain(String.raw`alpha: ${{ needs.detect.outputs.alpha }}`,);
          },
        },),
        it({
          name: 'leaves out the proof job and speed checks, and the jobs that need them tolerate the skipped results',
          fn: async function proofLeftOut() {
            expect(flattened('proof',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(flattened('build-android',),).toContain("needs.detect.outputs.alpha == 'true' || needs.proof.result == 'success'",);
            expect(flattened('build-android',),).toContain('!cancelled() && !failure()',);
            expect(flattened('checksums',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.speed.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.speed.result == 'skipped'))",);
          },
        },),
        it({
          name: 'leaves out the Flatpak tests, bundle start, repository publish and public release check',
          fn: async function flatpakLeftOut() {
            expect(stepTextOf(LINES.join('\n',), "Run the package's tests inside the Flatpak runtime",),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(stepTextOf(LINES.join('\n',), 'Start the built bundle in a throwaway installation',),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('publish-flatpak',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('verify-published',),).toContain("needs.publish-flatpak.result != 'skipped'",);
          },
        }),
        it({
          name: 'leaves out the desktop test and smoke test steps through the action input',
          fn: async function desktopTestStepsLeftOut() {
            const text = await actionTextOf('music-player-desktop',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test steps.",);
            for (const name of [
              'Run Windows tests before release compilation',
              'Clear the Windows test target directory',
              'Install cargo-nextest (macOS)',
              'Run macOS tests before release compilation',
              'Check that no test wrote the configuration folder (macOS)',
              'Clear the macOS test target directory',
              'Smoke test the binary (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
        it({
          name: 'leaves out the Alpine test, smoke test and cache steps through the action input',
          fn: async function alpineTestStepsLeftOut() {
            const text = await actionTextOf('music-player-alpine',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test and smoke test steps.",);
            for (const name of [
              'Restore the cargo and target caches',
              'Show what the cache restored',
              'Unit tests (cargo nextest)',
              'Build the app',
              'Build the nested compositor from this repository',
              'Stage the binaries for the smoke test',
              'Trim the caches to the dependencies',
              'Save the cargo and target caches',
              'Smoke test (app inside the nested compositor)',
              'Smoke test the binary in the runtime image (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
      ],
    },),

    //endregion An alpha leaves out the long gates

    //region The job that tries the public release

    describe({
      name: 'the job that tries the published release',
      children: [
        it({
          name: 'runs after a real release, also when its Flatpak repository could not be published, and never on a dry run',
          fn: async function publishedReleaseGate() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('needs: [detect, release, publish-flatpak]',);
            expect(verify,).toContain("needs.detect.outputs.dry_run == 'false'",);
            expect(verify,).toContain("needs.release.result == 'success'",);
            expect(verify,).toContain("needs.publish-flatpak.result != 'skipped'",);
            expect(verify,).toContain('!cancelled()',);
          },
        },),
        it({
          name: 'has read-only rights to contents and attestations and runs the one check program',
          fn: async function publishedReleaseStep() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('runs-on: ubuntu-24.04',);
            expect(verify,).toContain('permissions: contents: read attestations: read',);
            expect(verify,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-public-check.ts',);
          },
        },),
        it({
          name: 'is the last job of the workflow',
          fn: async function publishedReleaseLast() {
            expect(jobsOf(LINES,).at(-1)?.id,).toBe('verify-published',);
          },
        },),
      ],
    },),

    //endregion The job that tries the public release
  ],
},);
 + '{{ secrets.MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY }}',
            );
          },
        },),
      ],
    },),

    //endregion The jobs with no matrix

    //region The steps the workflow asks its programs for

    describe({
      name: 'the step programs with one subcommand per step',
      children: STEP_PROGRAMS.map(function wired(program: string,) {
        return it({
          name: `${program} has every step the workflow names, and the workflow runs every step it has`,
          // A step of main only, such as the cache trim, never runs on a branch: a misspelt name would first fail there.
          fn: async function stepsMatch() {
            expect(stepsAskedOf(program,).toSorted(),).toEqual((await stepsOf(program,)).toSorted(),);
          },
        },);
      },),
    },),

    //endregion The steps the workflow asks its programs for

    //region The two jobs that decide whether a release happens

    describe({
      name: 'the asset checks',
      children: [
        it({
          name: 'runs the checksums program over every job of the run, even when a job it needs was skipped',
          fn: async function checksumsWired() {
            const checksums = flattened('checksums',);
            expect(checksums,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-checksums.ts',);
            expect(checksums,).toContain('needs: [detect, proof, build-desktop, build-flatpak, build-android, android-fresh-runner]',);
            expect(checksums,).toContain("needs.proof.result == 'success'",);
            expect(checksums,).toContain('!cancelled()',);
            expect(checksums,).toContain(`PLATFORMS: \${{ needs.detect.outputs.platforms }}`,);
          },
        },),
        it({
          name: 'only uploads a verified Android build and reuses every step on a fresh runner',
          fn: async function freshRunner() {
            const primary = flattened('build-android',);
            const replacement = flattened('android-fresh-runner',);
            expect(primary,).toContain('steps: &android-steps',);
            expect(primary,).toContain('steps.notices.outputs.fresh_runner || steps.assemble.outputs.fresh_runner',);
            expect(primary,).toContain("steps.notices.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.assemble.outcome == 'success' && steps.assemble.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.pkg.outcome == 'success' }} uses: actions/upload-artifact@",);
            expect(replacement,).toContain("needs.build-android.outputs.fresh_runner == 'true'",);
            expect(replacement,).toContain('steps: *android-steps',);
          },
        },),
        it({
          name: 'no longer holds the twelve file names of the old all-platform list',
          fn: async function noHardcodedAssets() {
            expect(LINES.join('\n',),).not.toContain(`music-player-\${VERSION}-windows-x64.exe`,);
            expect(LINES.join('\n',),).not.toContain('sha256sum -- *',);
          },
        },),
        it({
          name: 'checks the release job\'s own download before the release is created',
          fn: async function releaseWired() {
            const release = jobOf('release',);
            const lines = release.lines.join('\n',);
            const check = lines.indexOf('run: node package/monorepo-task/core-exec/src/music-player-release-attached-files.ts',);
            const create = lines.indexOf('run: node package/monorepo-task/core-exec/src/create-github-pre-release.ts',);
            expect(check,).toBeGreaterThan(-1,);
            expect(create,).toBeGreaterThan(-1,);
            const verify = lines.indexOf('music-player-release-publish.ts verify-checksums',);
            const notes = lines.indexOf('music-player-release-publish.ts write-notes',);
            expect(check,).toBeLessThan(verify,);
            expect(verify,).toBeLessThan(notes,);
            expect(notes,).toBeLessThan(create,);
            expect(lines,).toContain('needs.checksums.result == \'success\'',);
          },
        },),
        it({
          name: 'requires the desktop and Flatpak jobs to pass before publishing even with complete assets',
          fn: async function platformTestsGatePublication() {
            const release = flattened('release',);
            expect(release,).toContain('needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',);
            expect(release,).toContain('!cancelled() && !failure()',);
            expect(release,).toContain(
              "needs.detect.outputs.dry_run == 'true' || " +
                "(needs.build-desktop.result == 'success' && needs.build-flatpak.result == 'success')",
            );
          },
        },),
        it({
          name: 'calls the reusable speed workflow beside the builds and needs it before publishing',
          fn: async function speedGatesPublication() {
            const speed = flattened('speed',);
            expect(speed,).toContain("needs.detect.outputs.should_build == 'true' && needs.detect.outputs.alpha != 'true'",);
            expect(speed,).toContain('uses: ./.github/workflows/music-player-speed.yml',);
            expect(flattened('release',),).toContain(
              'needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',
            );
          },
        },),
        it({
          name: 'runs the limits profile of the desktop tests in a release build in the speed workflow',
          fn: async function speedWorkflowRunsLimits() {
            const workflow = await readFile(
              new URL('../../../../.github/workflows/music-player-speed.yml', import.meta.url,),
              'utf8',
            );
            expect(workflow,).toContain('  workflow_call:',);
            expect(workflow,).toContain('  workflow_dispatch:',);
            expect(workflow,).not.toContain('  push:',);
            expect(workflow,).toContain('working-directory: package/music-player/desktop-app',);
            expect(workflow,).toContain(
              'run: cargo nextest run --profile limits --release --locked --no-capture --no-fail-fast',
            );
          },
        },),
        it({
          name: 'checks the repository out before any step runs a program from it, in every job',
          fn: async function checkoutBeforeRepositoryPrograms() {
            const jobsThatRunAProgramUncheckedOut = jobsOf(LINES,)
              .filter(function checksOutTooLateOrNever(job: Job,): boolean {
                const program = job.lines.findIndex(function runsARepositoryProgram(line: string,): boolean {
                  return line.includes('node package/',);
                },);
                const checkout = job.lines.findIndex(function checksOut(line: string,): boolean {
                  return line.includes('uses: actions/checkout@',);
                },);
                return (program !== (-1)) && ((checkout === (-1)) || (checkout > program));
              },)
              .map(function idOf(job: Job,): string {
                return job.id;
              },);
            expect(jobsThatRunAProgramUncheckedOut,).toEqual([],);
          },
        },),
      ],
    },),

    //endregion The two jobs that decide whether a release happens

    //region An alpha leaves out the long gates

    describe({
      name: 'an alpha release',
      children: [
        it({
          name: 'hands on that this run is an alpha from detect to every job',
          fn: async function detectHandsOnAlpha() {
            expect(jobOf('detect',).lines.join('\n',),).toContain(String.raw`alpha: ${{ steps.detect.outputs.alpha }}`,);
            expect(jobOf('build-desktop',).lines.join('\n',),)
              .toContain(String.raw`alpha: ${{ needs.detect.outputs.alpha }}`,);
          },
        },),
        it({
          name: 'leaves out the proof job and speed checks, and the jobs that need them tolerate the skipped results',
          fn: async function proofLeftOut() {
            expect(flattened('proof',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(flattened('build-android',),).toContain("needs.detect.outputs.alpha == 'true' || needs.proof.result == 'success'",);
            expect(flattened('build-android',),).toContain('!cancelled() && !failure()',);
            expect(flattened('checksums',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.speed.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.speed.result == 'skipped'))",);
          },
        },),
        it({
          name: 'leaves out the Flatpak tests, bundle start, repository publish and public release check',
          fn: async function flatpakLeftOut() {
            expect(stepTextOf(LINES.join('\n',), "Run the package's tests inside the Flatpak runtime",),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(stepTextOf(LINES.join('\n',), 'Start the built bundle in a throwaway installation',),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('publish-flatpak',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('verify-published',),).toContain("needs.publish-flatpak.result != 'skipped'",);
          },
        }),
        it({
          name: 'leaves out the desktop test and smoke test steps through the action input',
          fn: async function desktopTestStepsLeftOut() {
            const text = await actionTextOf('music-player-desktop',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test steps.",);
            for (const name of [
              'Run Windows tests before release compilation',
              'Clear the Windows test target directory',
              'Install cargo-nextest (macOS)',
              'Run macOS tests before release compilation',
              'Check that no test wrote the configuration folder (macOS)',
              'Clear the macOS test target directory',
              'Smoke test the binary (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
        it({
          name: 'leaves out the Alpine test, smoke test and cache steps through the action input',
          fn: async function alpineTestStepsLeftOut() {
            const text = await actionTextOf('music-player-alpine',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test and smoke test steps.",);
            for (const name of [
              'Restore the cargo and target caches',
              'Show what the cache restored',
              'Unit tests (cargo nextest)',
              'Build the app',
              'Build the nested compositor from this repository',
              'Stage the binaries for the smoke test',
              'Trim the caches to the dependencies',
              'Save the cargo and target caches',
              'Smoke test (app inside the nested compositor)',
              'Smoke test the binary in the runtime image (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
      ],
    },),

    //endregion An alpha leaves out the long gates

    //region The job that tries the public release

    describe({
      name: 'the job that tries the published release',
      children: [
        it({
          name: 'runs after a real release, also when its Flatpak repository could not be published, and never on a dry run',
          fn: async function publishedReleaseGate() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('needs: [detect, release, publish-flatpak]',);
            expect(verify,).toContain("needs.detect.outputs.dry_run == 'false'",);
            expect(verify,).toContain("needs.release.result == 'success'",);
            expect(verify,).toContain("needs.publish-flatpak.result != 'skipped'",);
            expect(verify,).toContain('!cancelled()',);
          },
        },),
        it({
          name: 'has read-only rights to contents and attestations and runs the one check program',
          fn: async function publishedReleaseStep() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('runs-on: ubuntu-24.04',);
            expect(verify,).toContain('permissions: contents: read attestations: read',);
            expect(verify,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-public-check.ts',);
          },
        },),
        it({
          name: 'is the last job of the workflow',
          fn: async function publishedReleaseLast() {
            expect(jobsOf(LINES,).at(-1)?.id,).toBe('verify-published',);
          },
        },),
      ],
    },),

    //endregion The job that tries the public release
  ],
},);
 + "{{ github.ref == 'refs/heads/main' && secrets.MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY || '' }}",
            );
            expect(flattened('build-flatpak',),).not.toContain(
              String.raw`FLATPAK_GPG_PRIVATE_KEY: ${{ secrets.MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY }}`,
            );
          },
        },),
      ],
    },),

    //endregion The jobs with no matrix

    //region The steps the workflow asks its programs for

    describe({
      name: 'the step programs with one subcommand per step',
      children: STEP_PROGRAMS.map(function wired(program: string,) {
        return it({
          name: `${program} has every step the workflow names, and the workflow runs every step it has`,
          // A step of main only, such as the cache trim, never runs on a branch: a misspelt name would first fail there.
          fn: async function stepsMatch() {
            expect(stepsAskedOf(program,).toSorted(),).toEqual((await stepsOf(program,)).toSorted(),);
          },
        },);
      },),
    },),

    //endregion The steps the workflow asks its programs for

    //region The two jobs that decide whether a release happens

    describe({
      name: 'the asset checks',
      children: [
        it({
          name: 'runs the checksums program over every job of the run, even when a job it needs was skipped',
          fn: async function checksumsWired() {
            const checksums = flattened('checksums',);
            expect(checksums,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-checksums.ts',);
            expect(checksums,).toContain('needs: [detect, proof, build-desktop, build-flatpak, build-android, android-fresh-runner]',);
            expect(checksums,).toContain("needs.proof.result == 'success'",);
            expect(checksums,).toContain('!cancelled()',);
            expect(checksums,).toContain(`PLATFORMS: \${{ needs.detect.outputs.platforms }}`,);
          },
        },),
        it({
          name: 'only uploads a verified Android build and reuses every step on a fresh runner',
          fn: async function freshRunner() {
            const primary = flattened('build-android',);
            const replacement = flattened('android-fresh-runner',);
            expect(primary,).toContain('steps: &android-steps',);
            expect(primary,).toContain('steps.notices.outputs.fresh_runner || steps.assemble.outputs.fresh_runner',);
            expect(primary,).toContain("steps.notices.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.assemble.outcome == 'success' && steps.assemble.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.pkg.outcome == 'success' }} uses: actions/upload-artifact@",);
            expect(replacement,).toContain("needs.build-android.outputs.fresh_runner == 'true'",);
            expect(replacement,).toContain('steps: *android-steps',);
          },
        },),
        it({
          name: 'no longer holds the twelve file names of the old all-platform list',
          fn: async function noHardcodedAssets() {
            expect(LINES.join('\n',),).not.toContain(`music-player-\${VERSION}-windows-x64.exe`,);
            expect(LINES.join('\n',),).not.toContain('sha256sum -- *',);
          },
        },),
        it({
          name: 'checks the release job\'s own download before the release is created',
          fn: async function releaseWired() {
            const release = jobOf('release',);
            const lines = release.lines.join('\n',);
            const check = lines.indexOf('run: node package/monorepo-task/core-exec/src/music-player-release-attached-files.ts',);
            const create = lines.indexOf('run: node package/monorepo-task/core-exec/src/create-github-pre-release.ts',);
            expect(check,).toBeGreaterThan(-1,);
            expect(create,).toBeGreaterThan(-1,);
            const verify = lines.indexOf('music-player-release-publish.ts verify-checksums',);
            const notes = lines.indexOf('music-player-release-publish.ts write-notes',);
            expect(check,).toBeLessThan(verify,);
            expect(verify,).toBeLessThan(notes,);
            expect(notes,).toBeLessThan(create,);
            expect(lines,).toContain('needs.checksums.result == \'success\'',);
          },
        },),
        it({
          name: 'requires the desktop and Flatpak jobs to pass before publishing even with complete assets',
          fn: async function platformTestsGatePublication() {
            const release = flattened('release',);
            expect(release,).toContain('needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',);
            expect(release,).toContain('!cancelled() && !failure()',);
            expect(release,).toContain(
              "needs.detect.outputs.dry_run == 'true' || " +
                "(needs.build-desktop.result == 'success' && needs.build-flatpak.result == 'success')",
            );
          },
        },),
        it({
          name: 'calls the reusable speed workflow beside the builds and needs it before publishing',
          fn: async function speedGatesPublication() {
            const speed = flattened('speed',);
            expect(speed,).toContain("needs.detect.outputs.should_build == 'true' && needs.detect.outputs.alpha != 'true'",);
            expect(speed,).toContain('uses: ./.github/workflows/music-player-speed.yml',);
            expect(flattened('release',),).toContain(
              'needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',
            );
          },
        },),
        it({
          name: 'runs the limits profile of the desktop tests in a release build in the speed workflow',
          fn: async function speedWorkflowRunsLimits() {
            const workflow = await readFile(
              new URL('../../../../.github/workflows/music-player-speed.yml', import.meta.url,),
              'utf8',
            );
            expect(workflow,).toContain('  workflow_call:',);
            expect(workflow,).toContain('  workflow_dispatch:',);
            expect(workflow,).not.toContain('  push:',);
            expect(workflow,).toContain('working-directory: package/music-player/desktop-app',);
            expect(workflow,).toContain(
              'run: cargo nextest run --profile limits --release --locked --no-capture --no-fail-fast',
            );
          },
        },),
        it({
          name: 'checks the repository out before any step runs a program from it, in every job',
          fn: async function checkoutBeforeRepositoryPrograms() {
            const jobsThatRunAProgramUncheckedOut = jobsOf(LINES,)
              .filter(function checksOutTooLateOrNever(job: Job,): boolean {
                const program = job.lines.findIndex(function runsARepositoryProgram(line: string,): boolean {
                  return line.includes('node package/',);
                },);
                const checkout = job.lines.findIndex(function checksOut(line: string,): boolean {
                  return line.includes('uses: actions/checkout@',);
                },);
                return (program !== (-1)) && ((checkout === (-1)) || (checkout > program));
              },)
              .map(function idOf(job: Job,): string {
                return job.id;
              },);
            expect(jobsThatRunAProgramUncheckedOut,).toEqual([],);
          },
        },),
      ],
    },),

    //endregion The two jobs that decide whether a release happens

    //region An alpha leaves out the long gates

    describe({
      name: 'an alpha release',
      children: [
        it({
          name: 'hands on that this run is an alpha from detect to every job',
          fn: async function detectHandsOnAlpha() {
            expect(jobOf('detect',).lines.join('\n',),).toContain(String.raw`alpha: ${{ steps.detect.outputs.alpha }}`,);
            expect(jobOf('build-desktop',).lines.join('\n',),)
              .toContain(String.raw`alpha: ${{ needs.detect.outputs.alpha }}`,);
          },
        },),
        it({
          name: 'leaves out the proof job and speed checks, and the jobs that need them tolerate the skipped results',
          fn: async function proofLeftOut() {
            expect(flattened('proof',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(flattened('build-android',),).toContain("needs.detect.outputs.alpha == 'true' || needs.proof.result == 'success'",);
            expect(flattened('build-android',),).toContain('!cancelled() && !failure()',);
            expect(flattened('checksums',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.speed.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.speed.result == 'skipped'))",);
          },
        },),
        it({
          name: 'leaves out the Flatpak tests, bundle start, repository publish and public release check',
          fn: async function flatpakLeftOut() {
            expect(stepTextOf(LINES.join('\n',), "Run the package's tests inside the Flatpak runtime",),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(stepTextOf(LINES.join('\n',), 'Start the built bundle in a throwaway installation',),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('publish-flatpak',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('verify-published',),).toContain("needs.publish-flatpak.result != 'skipped'",);
          },
        }),
        it({
          name: 'leaves out the desktop test and smoke test steps through the action input',
          fn: async function desktopTestStepsLeftOut() {
            const text = await actionTextOf('music-player-desktop',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test steps.",);
            for (const name of [
              'Run Windows tests before release compilation',
              'Clear the Windows test target directory',
              'Install cargo-nextest (macOS)',
              'Run macOS tests before release compilation',
              'Check that no test wrote the configuration folder (macOS)',
              'Clear the macOS test target directory',
              'Smoke test the binary (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
        it({
          name: 'leaves out the Alpine test, smoke test and cache steps through the action input',
          fn: async function alpineTestStepsLeftOut() {
            const text = await actionTextOf('music-player-alpine',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test and smoke test steps.",);
            for (const name of [
              'Restore the cargo and target caches',
              'Show what the cache restored',
              'Unit tests (cargo nextest)',
              'Build the app',
              'Build the nested compositor from this repository',
              'Stage the binaries for the smoke test',
              'Trim the caches to the dependencies',
              'Save the cargo and target caches',
              'Smoke test (app inside the nested compositor)',
              'Smoke test the binary in the runtime image (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
      ],
    },),

    //endregion An alpha leaves out the long gates

    //region The job that tries the public release

    describe({
      name: 'the job that tries the published release',
      children: [
        it({
          name: 'runs after a real release, also when its Flatpak repository could not be published, and never on a dry run',
          fn: async function publishedReleaseGate() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('needs: [detect, release, publish-flatpak]',);
            expect(verify,).toContain("needs.detect.outputs.dry_run == 'false'",);
            expect(verify,).toContain("needs.release.result == 'success'",);
            expect(verify,).toContain("needs.publish-flatpak.result != 'skipped'",);
            expect(verify,).toContain('!cancelled()',);
          },
        },),
        it({
          name: 'has read-only rights to contents and attestations and runs the one check program',
          fn: async function publishedReleaseStep() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('runs-on: ubuntu-24.04',);
            expect(verify,).toContain('permissions: contents: read attestations: read',);
            expect(verify,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-public-check.ts',);
          },
        },),
        it({
          name: 'is the last job of the workflow',
          fn: async function publishedReleaseLast() {
            expect(jobsOf(LINES,).at(-1)?.id,).toBe('verify-published',);
          },
        },),
      ],
    },),

    //endregion The job that tries the public release
  ],
},);
 + '{{ needs.detect.outputs.alpha }}',);
          },
        },),
        it({
          name: 'leaves out the proof job and speed checks, and the jobs that need them tolerate the skipped results',
          fn: async function proofLeftOut() {
            expect(flattened('proof',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(flattened('build-android',),).toContain("needs.detect.outputs.alpha == 'true' || needs.proof.result == 'success'",);
            expect(flattened('build-android',),).toContain('!cancelled() && !failure()',);
            expect(flattened('checksums',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.speed.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.speed.result == 'skipped'))",);
          },
        },),
        it({
          name: 'leaves out the Flatpak tests, bundle start, repository publish and public release check',
          fn: async function flatpakLeftOut() {
            expect(stepTextOf(LINES.join('\n',), "Run the package's tests inside the Flatpak runtime",),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(stepTextOf(LINES.join('\n',), 'Start the built bundle in a throwaway installation',),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('publish-flatpak',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('verify-published',),).toContain("needs.publish-flatpak.result != 'skipped'",);
          },
        }),
        it({
          name: 'leaves out the desktop test and smoke test steps through the action input',
          fn: async function desktopTestStepsLeftOut() {
            const text = await actionTextOf('music-player-desktop',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test steps.",);
            for (const name of [
              'Run Windows tests before release compilation',
              'Clear the Windows test target directory',
              'Install cargo-nextest (macOS)',
              'Run macOS tests before release compilation',
              'Check that no test wrote the configuration folder (macOS)',
              'Clear the macOS test target directory',
              'Smoke test the binary (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
        it({
          name: 'leaves out the Alpine test, smoke test and cache steps through the action input',
          fn: async function alpineTestStepsLeftOut() {
            const text = await actionTextOf('music-player-alpine',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test and smoke test steps.",);
            for (const name of [
              'Restore the cargo and target caches',
              'Show what the cache restored',
              'Unit tests (cargo nextest)',
              'Build the app',
              'Build the nested compositor from this repository',
              'Stage the binaries for the smoke test',
              'Trim the caches to the dependencies',
              'Save the cargo and target caches',
              'Smoke test (app inside the nested compositor)',
              'Smoke test the binary in the runtime image (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
      ],
    },),

    //endregion An alpha leaves out the long gates

    //region The job that tries the public release

    describe({
      name: 'the job that tries the published release',
      children: [
        it({
          name: 'runs after a real release, also when its Flatpak repository could not be published, and never on a dry run',
          fn: async function publishedReleaseGate() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('needs: [detect, release, publish-flatpak]',);
            expect(verify,).toContain("needs.detect.outputs.dry_run == 'false'",);
            expect(verify,).toContain("needs.release.result == 'success'",);
            expect(verify,).toContain("needs.publish-flatpak.result != 'skipped'",);
            expect(verify,).toContain('!cancelled()',);
          },
        },),
        it({
          name: 'has read-only rights to contents and attestations and runs the one check program',
          fn: async function publishedReleaseStep() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('runs-on: ubuntu-24.04',);
            expect(verify,).toContain('permissions: contents: read attestations: read',);
            expect(verify,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-public-check.ts',);
          },
        },),
        it({
          name: 'is the last job of the workflow',
          fn: async function publishedReleaseLast() {
            expect(jobsOf(LINES,).at(-1)?.id,).toBe('verify-published',);
          },
        },),
      ],
    },),

    //endregion The job that tries the public release
  ],
},);
 + "{{ github.ref == 'refs/heads/main' && secrets.MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY || '' }}",
            );
            expect(flattened('build-flatpak',),).not.toContain(
              String.raw`FLATPAK_GPG_PRIVATE_KEY: ${{ secrets.MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY }}`,
            );
          },
        },),
      ],
    },),

    //endregion The jobs with no matrix

    //region The steps the workflow asks its programs for

    describe({
      name: 'the step programs with one subcommand per step',
      children: STEP_PROGRAMS.map(function wired(program: string,) {
        return it({
          name: `${program} has every step the workflow names, and the workflow runs every step it has`,
          // A step of main only, such as the cache trim, never runs on a branch: a misspelt name would first fail there.
          fn: async function stepsMatch() {
            expect(stepsAskedOf(program,).toSorted(),).toEqual((await stepsOf(program,)).toSorted(),);
          },
        },);
      },),
    },),

    //endregion The steps the workflow asks its programs for

    //region The two jobs that decide whether a release happens

    describe({
      name: 'the asset checks',
      children: [
        it({
          name: 'runs the checksums program over every job of the run, even when a job it needs was skipped',
          fn: async function checksumsWired() {
            const checksums = flattened('checksums',);
            expect(checksums,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-checksums.ts',);
            expect(checksums,).toContain('needs: [detect, proof, build-desktop, build-flatpak, build-android, android-fresh-runner]',);
            expect(checksums,).toContain("needs.proof.result == 'success'",);
            expect(checksums,).toContain('!cancelled()',);
            expect(checksums,).toContain(`PLATFORMS: \${{ needs.detect.outputs.platforms }}`,);
          },
        },),
        it({
          name: 'only uploads a verified Android build and reuses every step on a fresh runner',
          fn: async function freshRunner() {
            const primary = flattened('build-android',);
            const replacement = flattened('android-fresh-runner',);
            expect(primary,).toContain('steps: &android-steps',);
            expect(primary,).toContain('steps.notices.outputs.fresh_runner || steps.assemble.outputs.fresh_runner',);
            expect(primary,).toContain("steps.notices.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.assemble.outcome == 'success' && steps.assemble.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.pkg.outcome == 'success' }} uses: actions/upload-artifact@",);
            expect(replacement,).toContain("needs.build-android.outputs.fresh_runner == 'true'",);
            expect(replacement,).toContain('steps: *android-steps',);
          },
        },),
        it({
          name: 'no longer holds the twelve file names of the old all-platform list',
          fn: async function noHardcodedAssets() {
            expect(LINES.join('\n',),).not.toContain(`music-player-\${VERSION}-windows-x64.exe`,);
            expect(LINES.join('\n',),).not.toContain('sha256sum -- *',);
          },
        },),
        it({
          name: 'checks the release job\'s own download before the release is created',
          fn: async function releaseWired() {
            const release = jobOf('release',);
            const lines = release.lines.join('\n',);
            const check = lines.indexOf('run: node package/monorepo-task/core-exec/src/music-player-release-attached-files.ts',);
            const create = lines.indexOf('run: node package/monorepo-task/core-exec/src/create-github-pre-release.ts',);
            expect(check,).toBeGreaterThan(-1,);
            expect(create,).toBeGreaterThan(-1,);
            const verify = lines.indexOf('music-player-release-publish.ts verify-checksums',);
            const notes = lines.indexOf('music-player-release-publish.ts write-notes',);
            expect(check,).toBeLessThan(verify,);
            expect(verify,).toBeLessThan(notes,);
            expect(notes,).toBeLessThan(create,);
            expect(lines,).toContain('needs.checksums.result == \'success\'',);
          },
        },),
        it({
          name: 'requires the desktop and Flatpak jobs to pass before publishing even with complete assets',
          fn: async function platformTestsGatePublication() {
            const release = flattened('release',);
            expect(release,).toContain('needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',);
            expect(release,).toContain('!cancelled() && !failure()',);
            expect(release,).toContain(
              "needs.detect.outputs.dry_run == 'true' || " +
                "(needs.build-desktop.result == 'success' && needs.build-flatpak.result == 'success')",
            );
          },
        },),
        it({
          name: 'calls the reusable speed workflow beside the builds and needs it before publishing',
          fn: async function speedGatesPublication() {
            const speed = flattened('speed',);
            expect(speed,).toContain("needs.detect.outputs.should_build == 'true' && needs.detect.outputs.alpha != 'true'",);
            expect(speed,).toContain('uses: ./.github/workflows/music-player-speed.yml',);
            expect(flattened('release',),).toContain(
              'needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',
            );
          },
        },),
        it({
          name: 'runs the limits profile of the desktop tests in a release build in the speed workflow',
          fn: async function speedWorkflowRunsLimits() {
            const workflow = await readFile(
              new URL('../../../../.github/workflows/music-player-speed.yml', import.meta.url,),
              'utf8',
            );
            expect(workflow,).toContain('  workflow_call:',);
            expect(workflow,).toContain('  workflow_dispatch:',);
            expect(workflow,).not.toContain('  push:',);
            expect(workflow,).toContain('working-directory: package/music-player/desktop-app',);
            expect(workflow,).toContain(
              'run: cargo nextest run --profile limits --release --locked --no-capture --no-fail-fast',
            );
          },
        },),
        it({
          name: 'checks the repository out before any step runs a program from it, in every job',
          fn: async function checkoutBeforeRepositoryPrograms() {
            const jobsThatRunAProgramUncheckedOut = jobsOf(LINES,)
              .filter(function checksOutTooLateOrNever(job: Job,): boolean {
                const program = job.lines.findIndex(function runsARepositoryProgram(line: string,): boolean {
                  return line.includes('node package/',);
                },);
                const checkout = job.lines.findIndex(function checksOut(line: string,): boolean {
                  return line.includes('uses: actions/checkout@',);
                },);
                return (program !== (-1)) && ((checkout === (-1)) || (checkout > program));
              },)
              .map(function idOf(job: Job,): string {
                return job.id;
              },);
            expect(jobsThatRunAProgramUncheckedOut,).toEqual([],);
          },
        },),
      ],
    },),

    //endregion The two jobs that decide whether a release happens

    //region An alpha leaves out the long gates

    describe({
      name: 'an alpha release',
      children: [
        it({
          name: 'hands on that this run is an alpha from detect to every job',
          fn: async function detectHandsOnAlpha() {
            expect(jobOf('detect',).lines.join('\n',),).toContain(String.raw`alpha: ${{ steps.detect.outputs.alpha }}`,);
            expect(jobOf('build-desktop',).lines.join('\n',),)
              .toContain(String.raw`alpha: ${{ needs.detect.outputs.alpha }}`,);
          },
        },),
        it({
          name: 'leaves out the proof job and speed checks, and the jobs that need them tolerate the skipped results',
          fn: async function proofLeftOut() {
            expect(flattened('proof',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(flattened('build-android',),).toContain("needs.detect.outputs.alpha == 'true' || needs.proof.result == 'success'",);
            expect(flattened('build-android',),).toContain('!cancelled() && !failure()',);
            expect(flattened('checksums',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.speed.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.speed.result == 'skipped'))",);
          },
        },),
        it({
          name: 'leaves out the Flatpak tests, bundle start, repository publish and public release check',
          fn: async function flatpakLeftOut() {
            expect(stepTextOf(LINES.join('\n',), "Run the package's tests inside the Flatpak runtime",),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(stepTextOf(LINES.join('\n',), 'Start the built bundle in a throwaway installation',),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('publish-flatpak',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('verify-published',),).toContain("needs.publish-flatpak.result != 'skipped'",);
          },
        }),
        it({
          name: 'leaves out the desktop test and smoke test steps through the action input',
          fn: async function desktopTestStepsLeftOut() {
            const text = await actionTextOf('music-player-desktop',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test steps.",);
            for (const name of [
              'Run Windows tests before release compilation',
              'Clear the Windows test target directory',
              'Install cargo-nextest (macOS)',
              'Run macOS tests before release compilation',
              'Check that no test wrote the configuration folder (macOS)',
              'Clear the macOS test target directory',
              'Smoke test the binary (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
        it({
          name: 'leaves out the Alpine test, smoke test and cache steps through the action input',
          fn: async function alpineTestStepsLeftOut() {
            const text = await actionTextOf('music-player-alpine',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test and smoke test steps.",);
            for (const name of [
              'Restore the cargo and target caches',
              'Show what the cache restored',
              'Unit tests (cargo nextest)',
              'Build the app',
              'Build the nested compositor from this repository',
              'Stage the binaries for the smoke test',
              'Trim the caches to the dependencies',
              'Save the cargo and target caches',
              'Smoke test (app inside the nested compositor)',
              'Smoke test the binary in the runtime image (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
      ],
    },),

    //endregion An alpha leaves out the long gates

    //region The job that tries the public release

    describe({
      name: 'the job that tries the published release',
      children: [
        it({
          name: 'runs after a real release, also when its Flatpak repository could not be published, and never on a dry run',
          fn: async function publishedReleaseGate() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('needs: [detect, release, publish-flatpak]',);
            expect(verify,).toContain("needs.detect.outputs.dry_run == 'false'",);
            expect(verify,).toContain("needs.release.result == 'success'",);
            expect(verify,).toContain("needs.publish-flatpak.result != 'skipped'",);
            expect(verify,).toContain('!cancelled()',);
          },
        },),
        it({
          name: 'has read-only rights to contents and attestations and runs the one check program',
          fn: async function publishedReleaseStep() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('runs-on: ubuntu-24.04',);
            expect(verify,).toContain('permissions: contents: read attestations: read',);
            expect(verify,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-public-check.ts',);
          },
        },),
        it({
          name: 'is the last job of the workflow',
          fn: async function publishedReleaseLast() {
            expect(jobsOf(LINES,).at(-1)?.id,).toBe('verify-published',);
          },
        },),
      ],
    },),

    //endregion The job that tries the public release
  ],
},);
 + '{{ secrets.MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY }}',
            );
          },
        },),
      ],
    },),

    //endregion The jobs with no matrix

    //region The steps the workflow asks its programs for

    describe({
      name: 'the step programs with one subcommand per step',
      children: STEP_PROGRAMS.map(function wired(program: string,) {
        return it({
          name: `${program} has every step the workflow names, and the workflow runs every step it has`,
          // A step of main only, such as the cache trim, never runs on a branch: a misspelt name would first fail there.
          fn: async function stepsMatch() {
            expect(stepsAskedOf(program,).toSorted(),).toEqual((await stepsOf(program,)).toSorted(),);
          },
        },);
      },),
    },),

    //endregion The steps the workflow asks its programs for

    //region The two jobs that decide whether a release happens

    describe({
      name: 'the asset checks',
      children: [
        it({
          name: 'runs the checksums program over every job of the run, even when a job it needs was skipped',
          fn: async function checksumsWired() {
            const checksums = flattened('checksums',);
            expect(checksums,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-checksums.ts',);
            expect(checksums,).toContain('needs: [detect, proof, build-desktop, build-flatpak, build-android, android-fresh-runner]',);
            expect(checksums,).toContain("needs.proof.result == 'success'",);
            expect(checksums,).toContain('!cancelled()',);
            expect(checksums,).toContain(`PLATFORMS: \${{ needs.detect.outputs.platforms }}`,);
          },
        },),
        it({
          name: 'only uploads a verified Android build and reuses every step on a fresh runner',
          fn: async function freshRunner() {
            const primary = flattened('build-android',);
            const replacement = flattened('android-fresh-runner',);
            expect(primary,).toContain('steps: &android-steps',);
            expect(primary,).toContain('steps.notices.outputs.fresh_runner || steps.assemble.outputs.fresh_runner',);
            expect(primary,).toContain("steps.notices.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.assemble.outcome == 'success' && steps.assemble.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.pkg.outcome == 'success' }} uses: actions/upload-artifact@",);
            expect(replacement,).toContain("needs.build-android.outputs.fresh_runner == 'true'",);
            expect(replacement,).toContain('steps: *android-steps',);
          },
        },),
        it({
          name: 'no longer holds the twelve file names of the old all-platform list',
          fn: async function noHardcodedAssets() {
            expect(LINES.join('\n',),).not.toContain(`music-player-\${VERSION}-windows-x64.exe`,);
            expect(LINES.join('\n',),).not.toContain('sha256sum -- *',);
          },
        },),
        it({
          name: 'checks the release job\'s own download before the release is created',
          fn: async function releaseWired() {
            const release = jobOf('release',);
            const lines = release.lines.join('\n',);
            const check = lines.indexOf('run: node package/monorepo-task/core-exec/src/music-player-release-attached-files.ts',);
            const create = lines.indexOf('run: node package/monorepo-task/core-exec/src/create-github-pre-release.ts',);
            expect(check,).toBeGreaterThan(-1,);
            expect(create,).toBeGreaterThan(-1,);
            const verify = lines.indexOf('music-player-release-publish.ts verify-checksums',);
            const notes = lines.indexOf('music-player-release-publish.ts write-notes',);
            expect(check,).toBeLessThan(verify,);
            expect(verify,).toBeLessThan(notes,);
            expect(notes,).toBeLessThan(create,);
            expect(lines,).toContain('needs.checksums.result == \'success\'',);
          },
        },),
        it({
          name: 'requires the desktop and Flatpak jobs to pass before publishing even with complete assets',
          fn: async function platformTestsGatePublication() {
            const release = flattened('release',);
            expect(release,).toContain('needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',);
            expect(release,).toContain('!cancelled() && !failure()',);
            expect(release,).toContain(
              "needs.detect.outputs.dry_run == 'true' || " +
                "(needs.build-desktop.result == 'success' && needs.build-flatpak.result == 'success')",
            );
          },
        },),
        it({
          name: 'calls the reusable speed workflow beside the builds and needs it before publishing',
          fn: async function speedGatesPublication() {
            const speed = flattened('speed',);
            expect(speed,).toContain("needs.detect.outputs.should_build == 'true' && needs.detect.outputs.alpha != 'true'",);
            expect(speed,).toContain('uses: ./.github/workflows/music-player-speed.yml',);
            expect(flattened('release',),).toContain(
              'needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',
            );
          },
        },),
        it({
          name: 'runs the limits profile of the desktop tests in a release build in the speed workflow',
          fn: async function speedWorkflowRunsLimits() {
            const workflow = await readFile(
              new URL('../../../../.github/workflows/music-player-speed.yml', import.meta.url,),
              'utf8',
            );
            expect(workflow,).toContain('  workflow_call:',);
            expect(workflow,).toContain('  workflow_dispatch:',);
            expect(workflow,).not.toContain('  push:',);
            expect(workflow,).toContain('working-directory: package/music-player/desktop-app',);
            expect(workflow,).toContain(
              'run: cargo nextest run --profile limits --release --locked --no-capture --no-fail-fast',
            );
          },
        },),
        it({
          name: 'checks the repository out before any step runs a program from it, in every job',
          fn: async function checkoutBeforeRepositoryPrograms() {
            const jobsThatRunAProgramUncheckedOut = jobsOf(LINES,)
              .filter(function checksOutTooLateOrNever(job: Job,): boolean {
                const program = job.lines.findIndex(function runsARepositoryProgram(line: string,): boolean {
                  return line.includes('node package/',);
                },);
                const checkout = job.lines.findIndex(function checksOut(line: string,): boolean {
                  return line.includes('uses: actions/checkout@',);
                },);
                return (program !== (-1)) && ((checkout === (-1)) || (checkout > program));
              },)
              .map(function idOf(job: Job,): string {
                return job.id;
              },);
            expect(jobsThatRunAProgramUncheckedOut,).toEqual([],);
          },
        },),
      ],
    },),

    //endregion The two jobs that decide whether a release happens

    //region An alpha leaves out the long gates

    describe({
      name: 'an alpha release',
      children: [
        it({
          name: 'hands on that this run is an alpha from detect to every job',
          fn: async function detectHandsOnAlpha() {
            expect(jobOf('detect',).lines.join('\n',),).toContain(String.raw`alpha: ${{ steps.detect.outputs.alpha }}`,);
            expect(jobOf('build-desktop',).lines.join('\n',),)
              .toContain(String.raw`alpha: ${{ needs.detect.outputs.alpha }}`,);
          },
        },),
        it({
          name: 'leaves out the proof job and speed checks, and the jobs that need them tolerate the skipped results',
          fn: async function proofLeftOut() {
            expect(flattened('proof',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(flattened('build-android',),).toContain("needs.detect.outputs.alpha == 'true' || needs.proof.result == 'success'",);
            expect(flattened('build-android',),).toContain('!cancelled() && !failure()',);
            expect(flattened('checksums',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.speed.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.speed.result == 'skipped'))",);
          },
        },),
        it({
          name: 'leaves out the Flatpak tests, bundle start, repository publish and public release check',
          fn: async function flatpakLeftOut() {
            expect(stepTextOf(LINES.join('\n',), "Run the package's tests inside the Flatpak runtime",),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(stepTextOf(LINES.join('\n',), 'Start the built bundle in a throwaway installation',),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('publish-flatpak',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('verify-published',),).toContain("needs.publish-flatpak.result != 'skipped'",);
          },
        }),
        it({
          name: 'leaves out the desktop test and smoke test steps through the action input',
          fn: async function desktopTestStepsLeftOut() {
            const text = await actionTextOf('music-player-desktop',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test steps.",);
            for (const name of [
              'Run Windows tests before release compilation',
              'Clear the Windows test target directory',
              'Install cargo-nextest (macOS)',
              'Run macOS tests before release compilation',
              'Check that no test wrote the configuration folder (macOS)',
              'Clear the macOS test target directory',
              'Smoke test the binary (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
        it({
          name: 'leaves out the Alpine test, smoke test and cache steps through the action input',
          fn: async function alpineTestStepsLeftOut() {
            const text = await actionTextOf('music-player-alpine',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test and smoke test steps.",);
            for (const name of [
              'Restore the cargo and target caches',
              'Show what the cache restored',
              'Unit tests (cargo nextest)',
              'Build the app',
              'Build the nested compositor from this repository',
              'Stage the binaries for the smoke test',
              'Trim the caches to the dependencies',
              'Save the cargo and target caches',
              'Smoke test (app inside the nested compositor)',
              'Smoke test the binary in the runtime image (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
      ],
    },),

    //endregion An alpha leaves out the long gates

    //region The job that tries the public release

    describe({
      name: 'the job that tries the published release',
      children: [
        it({
          name: 'runs after a real release, also when its Flatpak repository could not be published, and never on a dry run',
          fn: async function publishedReleaseGate() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('needs: [detect, release, publish-flatpak]',);
            expect(verify,).toContain("needs.detect.outputs.dry_run == 'false'",);
            expect(verify,).toContain("needs.release.result == 'success'",);
            expect(verify,).toContain("needs.publish-flatpak.result != 'skipped'",);
            expect(verify,).toContain('!cancelled()',);
          },
        },),
        it({
          name: 'has read-only rights to contents and attestations and runs the one check program',
          fn: async function publishedReleaseStep() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('runs-on: ubuntu-24.04',);
            expect(verify,).toContain('permissions: contents: read attestations: read',);
            expect(verify,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-public-check.ts',);
          },
        },),
        it({
          name: 'is the last job of the workflow',
          fn: async function publishedReleaseLast() {
            expect(jobsOf(LINES,).at(-1)?.id,).toBe('verify-published',);
          },
        },),
      ],
    },),

    //endregion The job that tries the public release
  ],
},);
 + "{{ github.ref == 'refs/heads/main' && secrets.MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY || '' }}",
            );
            expect(flattened('build-flatpak',),).not.toContain(
              String.raw`FLATPAK_GPG_PRIVATE_KEY: ${{ secrets.MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY }}`,
            );
          },
        },),
      ],
    },),

    //endregion The jobs with no matrix

    //region The steps the workflow asks its programs for

    describe({
      name: 'the step programs with one subcommand per step',
      children: STEP_PROGRAMS.map(function wired(program: string,) {
        return it({
          name: `${program} has every step the workflow names, and the workflow runs every step it has`,
          // A step of main only, such as the cache trim, never runs on a branch: a misspelt name would first fail there.
          fn: async function stepsMatch() {
            expect(stepsAskedOf(program,).toSorted(),).toEqual((await stepsOf(program,)).toSorted(),);
          },
        },);
      },),
    },),

    //endregion The steps the workflow asks its programs for

    //region The two jobs that decide whether a release happens

    describe({
      name: 'the asset checks',
      children: [
        it({
          name: 'runs the checksums program over every job of the run, even when a job it needs was skipped',
          fn: async function checksumsWired() {
            const checksums = flattened('checksums',);
            expect(checksums,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-checksums.ts',);
            expect(checksums,).toContain('needs: [detect, proof, build-desktop, build-flatpak, build-android, android-fresh-runner]',);
            expect(checksums,).toContain("needs.proof.result == 'success'",);
            expect(checksums,).toContain('!cancelled()',);
            expect(checksums,).toContain(`PLATFORMS: \${{ needs.detect.outputs.platforms }}`,);
          },
        },),
        it({
          name: 'only uploads a verified Android build and reuses every step on a fresh runner',
          fn: async function freshRunner() {
            const primary = flattened('build-android',);
            const replacement = flattened('android-fresh-runner',);
            expect(primary,).toContain('steps: &android-steps',);
            expect(primary,).toContain('steps.notices.outputs.fresh_runner || steps.assemble.outputs.fresh_runner',);
            expect(primary,).toContain("steps.notices.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.assemble.outcome == 'success' && steps.assemble.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.pkg.outcome == 'success' }} uses: actions/upload-artifact@",);
            expect(replacement,).toContain("needs.build-android.outputs.fresh_runner == 'true'",);
            expect(replacement,).toContain('steps: *android-steps',);
          },
        },),
        it({
          name: 'no longer holds the twelve file names of the old all-platform list',
          fn: async function noHardcodedAssets() {
            expect(LINES.join('\n',),).not.toContain(`music-player-\${VERSION}-windows-x64.exe`,);
            expect(LINES.join('\n',),).not.toContain('sha256sum -- *',);
          },
        },),
        it({
          name: 'checks the release job\'s own download before the release is created',
          fn: async function releaseWired() {
            const release = jobOf('release',);
            const lines = release.lines.join('\n',);
            const check = lines.indexOf('run: node package/monorepo-task/core-exec/src/music-player-release-attached-files.ts',);
            const create = lines.indexOf('run: node package/monorepo-task/core-exec/src/create-github-pre-release.ts',);
            expect(check,).toBeGreaterThan(-1,);
            expect(create,).toBeGreaterThan(-1,);
            const verify = lines.indexOf('music-player-release-publish.ts verify-checksums',);
            const notes = lines.indexOf('music-player-release-publish.ts write-notes',);
            expect(check,).toBeLessThan(verify,);
            expect(verify,).toBeLessThan(notes,);
            expect(notes,).toBeLessThan(create,);
            expect(lines,).toContain('needs.checksums.result == \'success\'',);
          },
        },),
        it({
          name: 'requires the desktop and Flatpak jobs to pass before publishing even with complete assets',
          fn: async function platformTestsGatePublication() {
            const release = flattened('release',);
            expect(release,).toContain('needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',);
            expect(release,).toContain('!cancelled() && !failure()',);
            expect(release,).toContain(
              "needs.detect.outputs.dry_run == 'true' || " +
                "(needs.build-desktop.result == 'success' && needs.build-flatpak.result == 'success')",
            );
          },
        },),
        it({
          name: 'calls the reusable speed workflow beside the builds and needs it before publishing',
          fn: async function speedGatesPublication() {
            const speed = flattened('speed',);
            expect(speed,).toContain("needs.detect.outputs.should_build == 'true' && needs.detect.outputs.alpha != 'true'",);
            expect(speed,).toContain('uses: ./.github/workflows/music-player-speed.yml',);
            expect(flattened('release',),).toContain(
              'needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',
            );
          },
        },),
        it({
          name: 'runs the limits profile of the desktop tests in a release build in the speed workflow',
          fn: async function speedWorkflowRunsLimits() {
            const workflow = await readFile(
              new URL('../../../../.github/workflows/music-player-speed.yml', import.meta.url,),
              'utf8',
            );
            expect(workflow,).toContain('  workflow_call:',);
            expect(workflow,).toContain('  workflow_dispatch:',);
            expect(workflow,).not.toContain('  push:',);
            expect(workflow,).toContain('working-directory: package/music-player/desktop-app',);
            expect(workflow,).toContain(
              'run: cargo nextest run --profile limits --release --locked --no-capture --no-fail-fast',
            );
          },
        },),
        it({
          name: 'checks the repository out before any step runs a program from it, in every job',
          fn: async function checkoutBeforeRepositoryPrograms() {
            const jobsThatRunAProgramUncheckedOut = jobsOf(LINES,)
              .filter(function checksOutTooLateOrNever(job: Job,): boolean {
                const program = job.lines.findIndex(function runsARepositoryProgram(line: string,): boolean {
                  return line.includes('node package/',);
                },);
                const checkout = job.lines.findIndex(function checksOut(line: string,): boolean {
                  return line.includes('uses: actions/checkout@',);
                },);
                return (program !== (-1)) && ((checkout === (-1)) || (checkout > program));
              },)
              .map(function idOf(job: Job,): string {
                return job.id;
              },);
            expect(jobsThatRunAProgramUncheckedOut,).toEqual([],);
          },
        },),
      ],
    },),

    //endregion The two jobs that decide whether a release happens

    //region An alpha leaves out the long gates

    describe({
      name: 'an alpha release',
      children: [
        it({
          name: 'hands on that this run is an alpha from detect to every job',
          fn: async function detectHandsOnAlpha() {
            expect(jobOf('detect',).lines.join('\n',),).toContain(String.raw`alpha: ${{ steps.detect.outputs.alpha }}`,);
            expect(jobOf('build-desktop',).lines.join('\n',),)
              .toContain(String.raw`alpha: ${{ needs.detect.outputs.alpha }}`,);
          },
        },),
        it({
          name: 'leaves out the proof job and speed checks, and the jobs that need them tolerate the skipped results',
          fn: async function proofLeftOut() {
            expect(flattened('proof',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(flattened('build-android',),).toContain("needs.detect.outputs.alpha == 'true' || needs.proof.result == 'success'",);
            expect(flattened('build-android',),).toContain('!cancelled() && !failure()',);
            expect(flattened('checksums',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.speed.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.speed.result == 'skipped'))",);
          },
        },),
        it({
          name: 'leaves out the Flatpak tests, bundle start, repository publish and public release check',
          fn: async function flatpakLeftOut() {
            expect(stepTextOf(LINES.join('\n',), "Run the package's tests inside the Flatpak runtime",),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(stepTextOf(LINES.join('\n',), 'Start the built bundle in a throwaway installation',),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('publish-flatpak',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('verify-published',),).toContain("needs.publish-flatpak.result != 'skipped'",);
          },
        }),
        it({
          name: 'leaves out the desktop test and smoke test steps through the action input',
          fn: async function desktopTestStepsLeftOut() {
            const text = await actionTextOf('music-player-desktop',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test steps.",);
            for (const name of [
              'Run Windows tests before release compilation',
              'Clear the Windows test target directory',
              'Install cargo-nextest (macOS)',
              'Run macOS tests before release compilation',
              'Check that no test wrote the configuration folder (macOS)',
              'Clear the macOS test target directory',
              'Smoke test the binary (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
        it({
          name: 'leaves out the Alpine test, smoke test and cache steps through the action input',
          fn: async function alpineTestStepsLeftOut() {
            const text = await actionTextOf('music-player-alpine',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test and smoke test steps.",);
            for (const name of [
              'Restore the cargo and target caches',
              'Show what the cache restored',
              'Unit tests (cargo nextest)',
              'Build the app',
              'Build the nested compositor from this repository',
              'Stage the binaries for the smoke test',
              'Trim the caches to the dependencies',
              'Save the cargo and target caches',
              'Smoke test (app inside the nested compositor)',
              'Smoke test the binary in the runtime image (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
      ],
    },),

    //endregion An alpha leaves out the long gates

    //region The job that tries the public release

    describe({
      name: 'the job that tries the published release',
      children: [
        it({
          name: 'runs after a real release, also when its Flatpak repository could not be published, and never on a dry run',
          fn: async function publishedReleaseGate() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('needs: [detect, release, publish-flatpak]',);
            expect(verify,).toContain("needs.detect.outputs.dry_run == 'false'",);
            expect(verify,).toContain("needs.release.result == 'success'",);
            expect(verify,).toContain("needs.publish-flatpak.result != 'skipped'",);
            expect(verify,).toContain('!cancelled()',);
          },
        },),
        it({
          name: 'has read-only rights to contents and attestations and runs the one check program',
          fn: async function publishedReleaseStep() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('runs-on: ubuntu-24.04',);
            expect(verify,).toContain('permissions: contents: read attestations: read',);
            expect(verify,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-public-check.ts',);
          },
        },),
        it({
          name: 'is the last job of the workflow',
          fn: async function publishedReleaseLast() {
            expect(jobsOf(LINES,).at(-1)?.id,).toBe('verify-published',);
          },
        },),
      ],
    },),

    //endregion The job that tries the public release
  ],
},);
 + '{{ steps.detect.outputs.alpha }}',);
            expect(jobOf('build-desktop',).lines.join('\n',),)
              .toContain(String.raw`alpha: ${{ needs.detect.outputs.alpha }}`,);
          },
        },),
        it({
          name: 'leaves out the proof job and speed checks, and the jobs that need them tolerate the skipped results',
          fn: async function proofLeftOut() {
            expect(flattened('proof',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(flattened('build-android',),).toContain("needs.detect.outputs.alpha == 'true' || needs.proof.result == 'success'",);
            expect(flattened('build-android',),).toContain('!cancelled() && !failure()',);
            expect(flattened('checksums',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.speed.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.speed.result == 'skipped'))",);
          },
        },),
        it({
          name: 'leaves out the Flatpak tests, bundle start, repository publish and public release check',
          fn: async function flatpakLeftOut() {
            expect(stepTextOf(LINES.join('\n',), "Run the package's tests inside the Flatpak runtime",),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(stepTextOf(LINES.join('\n',), 'Start the built bundle in a throwaway installation',),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('publish-flatpak',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('verify-published',),).toContain("needs.publish-flatpak.result != 'skipped'",);
          },
        }),
        it({
          name: 'leaves out the desktop test and smoke test steps through the action input',
          fn: async function desktopTestStepsLeftOut() {
            const text = await actionTextOf('music-player-desktop',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test steps.",);
            for (const name of [
              'Run Windows tests before release compilation',
              'Clear the Windows test target directory',
              'Install cargo-nextest (macOS)',
              'Run macOS tests before release compilation',
              'Check that no test wrote the configuration folder (macOS)',
              'Clear the macOS test target directory',
              'Smoke test the binary (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
        it({
          name: 'leaves out the Alpine test, smoke test and cache steps through the action input',
          fn: async function alpineTestStepsLeftOut() {
            const text = await actionTextOf('music-player-alpine',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test and smoke test steps.",);
            for (const name of [
              'Restore the cargo and target caches',
              'Show what the cache restored',
              'Unit tests (cargo nextest)',
              'Build the app',
              'Build the nested compositor from this repository',
              'Stage the binaries for the smoke test',
              'Trim the caches to the dependencies',
              'Save the cargo and target caches',
              'Smoke test (app inside the nested compositor)',
              'Smoke test the binary in the runtime image (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
      ],
    },),

    //endregion An alpha leaves out the long gates

    //region The job that tries the public release

    describe({
      name: 'the job that tries the published release',
      children: [
        it({
          name: 'runs after a real release, also when its Flatpak repository could not be published, and never on a dry run',
          fn: async function publishedReleaseGate() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('needs: [detect, release, publish-flatpak]',);
            expect(verify,).toContain("needs.detect.outputs.dry_run == 'false'",);
            expect(verify,).toContain("needs.release.result == 'success'",);
            expect(verify,).toContain("needs.publish-flatpak.result != 'skipped'",);
            expect(verify,).toContain('!cancelled()',);
          },
        },),
        it({
          name: 'has read-only rights to contents and attestations and runs the one check program',
          fn: async function publishedReleaseStep() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('runs-on: ubuntu-24.04',);
            expect(verify,).toContain('permissions: contents: read attestations: read',);
            expect(verify,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-public-check.ts',);
          },
        },),
        it({
          name: 'is the last job of the workflow',
          fn: async function publishedReleaseLast() {
            expect(jobsOf(LINES,).at(-1)?.id,).toBe('verify-published',);
          },
        },),
      ],
    },),

    //endregion The job that tries the public release
  ],
},);
 + "{{ github.ref == 'refs/heads/main' && secrets.MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY || '' }}",
            );
            expect(flattened('build-flatpak',),).not.toContain(
              String.raw`FLATPAK_GPG_PRIVATE_KEY: ${{ secrets.MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY }}`,
            );
          },
        },),
      ],
    },),

    //endregion The jobs with no matrix

    //region The steps the workflow asks its programs for

    describe({
      name: 'the step programs with one subcommand per step',
      children: STEP_PROGRAMS.map(function wired(program: string,) {
        return it({
          name: `${program} has every step the workflow names, and the workflow runs every step it has`,
          // A step of main only, such as the cache trim, never runs on a branch: a misspelt name would first fail there.
          fn: async function stepsMatch() {
            expect(stepsAskedOf(program,).toSorted(),).toEqual((await stepsOf(program,)).toSorted(),);
          },
        },);
      },),
    },),

    //endregion The steps the workflow asks its programs for

    //region The two jobs that decide whether a release happens

    describe({
      name: 'the asset checks',
      children: [
        it({
          name: 'runs the checksums program over every job of the run, even when a job it needs was skipped',
          fn: async function checksumsWired() {
            const checksums = flattened('checksums',);
            expect(checksums,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-checksums.ts',);
            expect(checksums,).toContain('needs: [detect, proof, build-desktop, build-flatpak, build-android, android-fresh-runner]',);
            expect(checksums,).toContain("needs.proof.result == 'success'",);
            expect(checksums,).toContain('!cancelled()',);
            expect(checksums,).toContain(`PLATFORMS: \${{ needs.detect.outputs.platforms }}`,);
          },
        },),
        it({
          name: 'only uploads a verified Android build and reuses every step on a fresh runner',
          fn: async function freshRunner() {
            const primary = flattened('build-android',);
            const replacement = flattened('android-fresh-runner',);
            expect(primary,).toContain('steps: &android-steps',);
            expect(primary,).toContain('steps.notices.outputs.fresh_runner || steps.assemble.outputs.fresh_runner',);
            expect(primary,).toContain("steps.notices.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.assemble.outcome == 'success' && steps.assemble.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.pkg.outcome == 'success' }} uses: actions/upload-artifact@",);
            expect(replacement,).toContain("needs.build-android.outputs.fresh_runner == 'true'",);
            expect(replacement,).toContain('steps: *android-steps',);
          },
        },),
        it({
          name: 'no longer holds the twelve file names of the old all-platform list',
          fn: async function noHardcodedAssets() {
            expect(LINES.join('\n',),).not.toContain(`music-player-\${VERSION}-windows-x64.exe`,);
            expect(LINES.join('\n',),).not.toContain('sha256sum -- *',);
          },
        },),
        it({
          name: 'checks the release job\'s own download before the release is created',
          fn: async function releaseWired() {
            const release = jobOf('release',);
            const lines = release.lines.join('\n',);
            const check = lines.indexOf('run: node package/monorepo-task/core-exec/src/music-player-release-attached-files.ts',);
            const create = lines.indexOf('run: node package/monorepo-task/core-exec/src/create-github-pre-release.ts',);
            expect(check,).toBeGreaterThan(-1,);
            expect(create,).toBeGreaterThan(-1,);
            const verify = lines.indexOf('music-player-release-publish.ts verify-checksums',);
            const notes = lines.indexOf('music-player-release-publish.ts write-notes',);
            expect(check,).toBeLessThan(verify,);
            expect(verify,).toBeLessThan(notes,);
            expect(notes,).toBeLessThan(create,);
            expect(lines,).toContain('needs.checksums.result == \'success\'',);
          },
        },),
        it({
          name: 'requires the desktop and Flatpak jobs to pass before publishing even with complete assets',
          fn: async function platformTestsGatePublication() {
            const release = flattened('release',);
            expect(release,).toContain('needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',);
            expect(release,).toContain('!cancelled() && !failure()',);
            expect(release,).toContain(
              "needs.detect.outputs.dry_run == 'true' || " +
                "(needs.build-desktop.result == 'success' && needs.build-flatpak.result == 'success')",
            );
          },
        },),
        it({
          name: 'calls the reusable speed workflow beside the builds and needs it before publishing',
          fn: async function speedGatesPublication() {
            const speed = flattened('speed',);
            expect(speed,).toContain("needs.detect.outputs.should_build == 'true' && needs.detect.outputs.alpha != 'true'",);
            expect(speed,).toContain('uses: ./.github/workflows/music-player-speed.yml',);
            expect(flattened('release',),).toContain(
              'needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',
            );
          },
        },),
        it({
          name: 'runs the limits profile of the desktop tests in a release build in the speed workflow',
          fn: async function speedWorkflowRunsLimits() {
            const workflow = await readFile(
              new URL('../../../../.github/workflows/music-player-speed.yml', import.meta.url,),
              'utf8',
            );
            expect(workflow,).toContain('  workflow_call:',);
            expect(workflow,).toContain('  workflow_dispatch:',);
            expect(workflow,).not.toContain('  push:',);
            expect(workflow,).toContain('working-directory: package/music-player/desktop-app',);
            expect(workflow,).toContain(
              'run: cargo nextest run --profile limits --release --locked --no-capture --no-fail-fast',
            );
          },
        },),
        it({
          name: 'checks the repository out before any step runs a program from it, in every job',
          fn: async function checkoutBeforeRepositoryPrograms() {
            const jobsThatRunAProgramUncheckedOut = jobsOf(LINES,)
              .filter(function checksOutTooLateOrNever(job: Job,): boolean {
                const program = job.lines.findIndex(function runsARepositoryProgram(line: string,): boolean {
                  return line.includes('node package/',);
                },);
                const checkout = job.lines.findIndex(function checksOut(line: string,): boolean {
                  return line.includes('uses: actions/checkout@',);
                },);
                return (program !== (-1)) && ((checkout === (-1)) || (checkout > program));
              },)
              .map(function idOf(job: Job,): string {
                return job.id;
              },);
            expect(jobsThatRunAProgramUncheckedOut,).toEqual([],);
          },
        },),
      ],
    },),

    //endregion The two jobs that decide whether a release happens

    //region An alpha leaves out the long gates

    describe({
      name: 'an alpha release',
      children: [
        it({
          name: 'hands on that this run is an alpha from detect to every job',
          fn: async function detectHandsOnAlpha() {
            expect(jobOf('detect',).lines.join('\n',),).toContain(String.raw`alpha: ${{ steps.detect.outputs.alpha }}`,);
            expect(jobOf('build-desktop',).lines.join('\n',),)
              .toContain(String.raw`alpha: ${{ needs.detect.outputs.alpha }}`,);
          },
        },),
        it({
          name: 'leaves out the proof job and speed checks, and the jobs that need them tolerate the skipped results',
          fn: async function proofLeftOut() {
            expect(flattened('proof',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(flattened('build-android',),).toContain("needs.detect.outputs.alpha == 'true' || needs.proof.result == 'success'",);
            expect(flattened('build-android',),).toContain('!cancelled() && !failure()',);
            expect(flattened('checksums',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.speed.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.speed.result == 'skipped'))",);
          },
        },),
        it({
          name: 'leaves out the Flatpak tests, bundle start, repository publish and public release check',
          fn: async function flatpakLeftOut() {
            expect(stepTextOf(LINES.join('\n',), "Run the package's tests inside the Flatpak runtime",),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(stepTextOf(LINES.join('\n',), 'Start the built bundle in a throwaway installation',),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('publish-flatpak',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('verify-published',),).toContain("needs.publish-flatpak.result != 'skipped'",);
          },
        }),
        it({
          name: 'leaves out the desktop test and smoke test steps through the action input',
          fn: async function desktopTestStepsLeftOut() {
            const text = await actionTextOf('music-player-desktop',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test steps.",);
            for (const name of [
              'Run Windows tests before release compilation',
              'Clear the Windows test target directory',
              'Install cargo-nextest (macOS)',
              'Run macOS tests before release compilation',
              'Check that no test wrote the configuration folder (macOS)',
              'Clear the macOS test target directory',
              'Smoke test the binary (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
        it({
          name: 'leaves out the Alpine test, smoke test and cache steps through the action input',
          fn: async function alpineTestStepsLeftOut() {
            const text = await actionTextOf('music-player-alpine',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test and smoke test steps.",);
            for (const name of [
              'Restore the cargo and target caches',
              'Show what the cache restored',
              'Unit tests (cargo nextest)',
              'Build the app',
              'Build the nested compositor from this repository',
              'Stage the binaries for the smoke test',
              'Trim the caches to the dependencies',
              'Save the cargo and target caches',
              'Smoke test (app inside the nested compositor)',
              'Smoke test the binary in the runtime image (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
      ],
    },),

    //endregion An alpha leaves out the long gates

    //region The job that tries the public release

    describe({
      name: 'the job that tries the published release',
      children: [
        it({
          name: 'runs after a real release, also when its Flatpak repository could not be published, and never on a dry run',
          fn: async function publishedReleaseGate() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('needs: [detect, release, publish-flatpak]',);
            expect(verify,).toContain("needs.detect.outputs.dry_run == 'false'",);
            expect(verify,).toContain("needs.release.result == 'success'",);
            expect(verify,).toContain("needs.publish-flatpak.result != 'skipped'",);
            expect(verify,).toContain('!cancelled()',);
          },
        },),
        it({
          name: 'has read-only rights to contents and attestations and runs the one check program',
          fn: async function publishedReleaseStep() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('runs-on: ubuntu-24.04',);
            expect(verify,).toContain('permissions: contents: read attestations: read',);
            expect(verify,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-public-check.ts',);
          },
        },),
        it({
          name: 'is the last job of the workflow',
          fn: async function publishedReleaseLast() {
            expect(jobsOf(LINES,).at(-1)?.id,).toBe('verify-published',);
          },
        },),
      ],
    },),

    //endregion The job that tries the public release
  ],
},);
 + '{{ secrets.MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY }}',
            );
          },
        },),
      ],
    },),

    //endregion The jobs with no matrix

    //region The steps the workflow asks its programs for

    describe({
      name: 'the step programs with one subcommand per step',
      children: STEP_PROGRAMS.map(function wired(program: string,) {
        return it({
          name: `${program} has every step the workflow names, and the workflow runs every step it has`,
          // A step of main only, such as the cache trim, never runs on a branch: a misspelt name would first fail there.
          fn: async function stepsMatch() {
            expect(stepsAskedOf(program,).toSorted(),).toEqual((await stepsOf(program,)).toSorted(),);
          },
        },);
      },),
    },),

    //endregion The steps the workflow asks its programs for

    //region The two jobs that decide whether a release happens

    describe({
      name: 'the asset checks',
      children: [
        it({
          name: 'runs the checksums program over every job of the run, even when a job it needs was skipped',
          fn: async function checksumsWired() {
            const checksums = flattened('checksums',);
            expect(checksums,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-checksums.ts',);
            expect(checksums,).toContain('needs: [detect, proof, build-desktop, build-flatpak, build-android, android-fresh-runner]',);
            expect(checksums,).toContain("needs.proof.result == 'success'",);
            expect(checksums,).toContain('!cancelled()',);
            expect(checksums,).toContain(`PLATFORMS: \${{ needs.detect.outputs.platforms }}`,);
          },
        },),
        it({
          name: 'only uploads a verified Android build and reuses every step on a fresh runner',
          fn: async function freshRunner() {
            const primary = flattened('build-android',);
            const replacement = flattened('android-fresh-runner',);
            expect(primary,).toContain('steps: &android-steps',);
            expect(primary,).toContain('steps.notices.outputs.fresh_runner || steps.assemble.outputs.fresh_runner',);
            expect(primary,).toContain("steps.notices.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.assemble.outcome == 'success' && steps.assemble.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.pkg.outcome == 'success' }} uses: actions/upload-artifact@",);
            expect(replacement,).toContain("needs.build-android.outputs.fresh_runner == 'true'",);
            expect(replacement,).toContain('steps: *android-steps',);
          },
        },),
        it({
          name: 'no longer holds the twelve file names of the old all-platform list',
          fn: async function noHardcodedAssets() {
            expect(LINES.join('\n',),).not.toContain(`music-player-\${VERSION}-windows-x64.exe`,);
            expect(LINES.join('\n',),).not.toContain('sha256sum -- *',);
          },
        },),
        it({
          name: 'checks the release job\'s own download before the release is created',
          fn: async function releaseWired() {
            const release = jobOf('release',);
            const lines = release.lines.join('\n',);
            const check = lines.indexOf('run: node package/monorepo-task/core-exec/src/music-player-release-attached-files.ts',);
            const create = lines.indexOf('run: node package/monorepo-task/core-exec/src/create-github-pre-release.ts',);
            expect(check,).toBeGreaterThan(-1,);
            expect(create,).toBeGreaterThan(-1,);
            const verify = lines.indexOf('music-player-release-publish.ts verify-checksums',);
            const notes = lines.indexOf('music-player-release-publish.ts write-notes',);
            expect(check,).toBeLessThan(verify,);
            expect(verify,).toBeLessThan(notes,);
            expect(notes,).toBeLessThan(create,);
            expect(lines,).toContain('needs.checksums.result == \'success\'',);
          },
        },),
        it({
          name: 'requires the desktop and Flatpak jobs to pass before publishing even with complete assets',
          fn: async function platformTestsGatePublication() {
            const release = flattened('release',);
            expect(release,).toContain('needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',);
            expect(release,).toContain('!cancelled() && !failure()',);
            expect(release,).toContain(
              "needs.detect.outputs.dry_run == 'true' || " +
                "(needs.build-desktop.result == 'success' && needs.build-flatpak.result == 'success')",
            );
          },
        },),
        it({
          name: 'calls the reusable speed workflow beside the builds and needs it before publishing',
          fn: async function speedGatesPublication() {
            const speed = flattened('speed',);
            expect(speed,).toContain("needs.detect.outputs.should_build == 'true' && needs.detect.outputs.alpha != 'true'",);
            expect(speed,).toContain('uses: ./.github/workflows/music-player-speed.yml',);
            expect(flattened('release',),).toContain(
              'needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',
            );
          },
        },),
        it({
          name: 'runs the limits profile of the desktop tests in a release build in the speed workflow',
          fn: async function speedWorkflowRunsLimits() {
            const workflow = await readFile(
              new URL('../../../../.github/workflows/music-player-speed.yml', import.meta.url,),
              'utf8',
            );
            expect(workflow,).toContain('  workflow_call:',);
            expect(workflow,).toContain('  workflow_dispatch:',);
            expect(workflow,).not.toContain('  push:',);
            expect(workflow,).toContain('working-directory: package/music-player/desktop-app',);
            expect(workflow,).toContain(
              'run: cargo nextest run --profile limits --release --locked --no-capture --no-fail-fast',
            );
          },
        },),
        it({
          name: 'checks the repository out before any step runs a program from it, in every job',
          fn: async function checkoutBeforeRepositoryPrograms() {
            const jobsThatRunAProgramUncheckedOut = jobsOf(LINES,)
              .filter(function checksOutTooLateOrNever(job: Job,): boolean {
                const program = job.lines.findIndex(function runsARepositoryProgram(line: string,): boolean {
                  return line.includes('node package/',);
                },);
                const checkout = job.lines.findIndex(function checksOut(line: string,): boolean {
                  return line.includes('uses: actions/checkout@',);
                },);
                return (program !== (-1)) && ((checkout === (-1)) || (checkout > program));
              },)
              .map(function idOf(job: Job,): string {
                return job.id;
              },);
            expect(jobsThatRunAProgramUncheckedOut,).toEqual([],);
          },
        },),
      ],
    },),

    //endregion The two jobs that decide whether a release happens

    //region An alpha leaves out the long gates

    describe({
      name: 'an alpha release',
      children: [
        it({
          name: 'hands on that this run is an alpha from detect to every job',
          fn: async function detectHandsOnAlpha() {
            expect(jobOf('detect',).lines.join('\n',),).toContain(String.raw`alpha: ${{ steps.detect.outputs.alpha }}`,);
            expect(jobOf('build-desktop',).lines.join('\n',),)
              .toContain(String.raw`alpha: ${{ needs.detect.outputs.alpha }}`,);
          },
        },),
        it({
          name: 'leaves out the proof job and speed checks, and the jobs that need them tolerate the skipped results',
          fn: async function proofLeftOut() {
            expect(flattened('proof',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(flattened('build-android',),).toContain("needs.detect.outputs.alpha == 'true' || needs.proof.result == 'success'",);
            expect(flattened('build-android',),).toContain('!cancelled() && !failure()',);
            expect(flattened('checksums',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.speed.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.speed.result == 'skipped'))",);
          },
        },),
        it({
          name: 'leaves out the Flatpak tests, bundle start, repository publish and public release check',
          fn: async function flatpakLeftOut() {
            expect(stepTextOf(LINES.join('\n',), "Run the package's tests inside the Flatpak runtime",),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(stepTextOf(LINES.join('\n',), 'Start the built bundle in a throwaway installation',),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('publish-flatpak',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('verify-published',),).toContain("needs.publish-flatpak.result != 'skipped'",);
          },
        }),
        it({
          name: 'leaves out the desktop test and smoke test steps through the action input',
          fn: async function desktopTestStepsLeftOut() {
            const text = await actionTextOf('music-player-desktop',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test steps.",);
            for (const name of [
              'Run Windows tests before release compilation',
              'Clear the Windows test target directory',
              'Install cargo-nextest (macOS)',
              'Run macOS tests before release compilation',
              'Check that no test wrote the configuration folder (macOS)',
              'Clear the macOS test target directory',
              'Smoke test the binary (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
        it({
          name: 'leaves out the Alpine test, smoke test and cache steps through the action input',
          fn: async function alpineTestStepsLeftOut() {
            const text = await actionTextOf('music-player-alpine',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test and smoke test steps.",);
            for (const name of [
              'Restore the cargo and target caches',
              'Show what the cache restored',
              'Unit tests (cargo nextest)',
              'Build the app',
              'Build the nested compositor from this repository',
              'Stage the binaries for the smoke test',
              'Trim the caches to the dependencies',
              'Save the cargo and target caches',
              'Smoke test (app inside the nested compositor)',
              'Smoke test the binary in the runtime image (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
      ],
    },),

    //endregion An alpha leaves out the long gates

    //region The job that tries the public release

    describe({
      name: 'the job that tries the published release',
      children: [
        it({
          name: 'runs after a real release, also when its Flatpak repository could not be published, and never on a dry run',
          fn: async function publishedReleaseGate() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('needs: [detect, release, publish-flatpak]',);
            expect(verify,).toContain("needs.detect.outputs.dry_run == 'false'",);
            expect(verify,).toContain("needs.release.result == 'success'",);
            expect(verify,).toContain("needs.publish-flatpak.result != 'skipped'",);
            expect(verify,).toContain('!cancelled()',);
          },
        },),
        it({
          name: 'has read-only rights to contents and attestations and runs the one check program',
          fn: async function publishedReleaseStep() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('runs-on: ubuntu-24.04',);
            expect(verify,).toContain('permissions: contents: read attestations: read',);
            expect(verify,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-public-check.ts',);
          },
        },),
        it({
          name: 'is the last job of the workflow',
          fn: async function publishedReleaseLast() {
            expect(jobsOf(LINES,).at(-1)?.id,).toBe('verify-published',);
          },
        },),
      ],
    },),

    //endregion The job that tries the public release
  ],
},);
 + "{{ github.ref == 'refs/heads/main' && secrets.MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY || '' }}",
            );
            expect(flattened('build-flatpak',),).not.toContain(
              String.raw`FLATPAK_GPG_PRIVATE_KEY: ${{ secrets.MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY }}`,
            );
          },
        },),
      ],
    },),

    //endregion The jobs with no matrix

    //region The steps the workflow asks its programs for

    describe({
      name: 'the step programs with one subcommand per step',
      children: STEP_PROGRAMS.map(function wired(program: string,) {
        return it({
          name: `${program} has every step the workflow names, and the workflow runs every step it has`,
          // A step of main only, such as the cache trim, never runs on a branch: a misspelt name would first fail there.
          fn: async function stepsMatch() {
            expect(stepsAskedOf(program,).toSorted(),).toEqual((await stepsOf(program,)).toSorted(),);
          },
        },);
      },),
    },),

    //endregion The steps the workflow asks its programs for

    //region The two jobs that decide whether a release happens

    describe({
      name: 'the asset checks',
      children: [
        it({
          name: 'runs the checksums program over every job of the run, even when a job it needs was skipped',
          fn: async function checksumsWired() {
            const checksums = flattened('checksums',);
            expect(checksums,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-checksums.ts',);
            expect(checksums,).toContain('needs: [detect, proof, build-desktop, build-flatpak, build-android, android-fresh-runner]',);
            expect(checksums,).toContain("needs.proof.result == 'success'",);
            expect(checksums,).toContain('!cancelled()',);
            expect(checksums,).toContain(`PLATFORMS: \${{ needs.detect.outputs.platforms }}`,);
          },
        },),
        it({
          name: 'only uploads a verified Android build and reuses every step on a fresh runner',
          fn: async function freshRunner() {
            const primary = flattened('build-android',);
            const replacement = flattened('android-fresh-runner',);
            expect(primary,).toContain('steps: &android-steps',);
            expect(primary,).toContain('steps.notices.outputs.fresh_runner || steps.assemble.outputs.fresh_runner',);
            expect(primary,).toContain("steps.notices.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.assemble.outcome == 'success' && steps.assemble.outputs.fresh_runner != 'true'",);
            expect(primary,).toContain("steps.pkg.outcome == 'success' }} uses: actions/upload-artifact@",);
            expect(replacement,).toContain("needs.build-android.outputs.fresh_runner == 'true'",);
            expect(replacement,).toContain('steps: *android-steps',);
          },
        },),
        it({
          name: 'no longer holds the twelve file names of the old all-platform list',
          fn: async function noHardcodedAssets() {
            expect(LINES.join('\n',),).not.toContain(`music-player-\${VERSION}-windows-x64.exe`,);
            expect(LINES.join('\n',),).not.toContain('sha256sum -- *',);
          },
        },),
        it({
          name: 'checks the release job\'s own download before the release is created',
          fn: async function releaseWired() {
            const release = jobOf('release',);
            const lines = release.lines.join('\n',);
            const check = lines.indexOf('run: node package/monorepo-task/core-exec/src/music-player-release-attached-files.ts',);
            const create = lines.indexOf('run: node package/monorepo-task/core-exec/src/create-github-pre-release.ts',);
            expect(check,).toBeGreaterThan(-1,);
            expect(create,).toBeGreaterThan(-1,);
            const verify = lines.indexOf('music-player-release-publish.ts verify-checksums',);
            const notes = lines.indexOf('music-player-release-publish.ts write-notes',);
            expect(check,).toBeLessThan(verify,);
            expect(verify,).toBeLessThan(notes,);
            expect(notes,).toBeLessThan(create,);
            expect(lines,).toContain('needs.checksums.result == \'success\'',);
          },
        },),
        it({
          name: 'requires the desktop and Flatpak jobs to pass before publishing even with complete assets',
          fn: async function platformTestsGatePublication() {
            const release = flattened('release',);
            expect(release,).toContain('needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',);
            expect(release,).toContain('!cancelled() && !failure()',);
            expect(release,).toContain(
              "needs.detect.outputs.dry_run == 'true' || " +
                "(needs.build-desktop.result == 'success' && needs.build-flatpak.result == 'success')",
            );
          },
        },),
        it({
          name: 'calls the reusable speed workflow beside the builds and needs it before publishing',
          fn: async function speedGatesPublication() {
            const speed = flattened('speed',);
            expect(speed,).toContain("needs.detect.outputs.should_build == 'true' && needs.detect.outputs.alpha != 'true'",);
            expect(speed,).toContain('uses: ./.github/workflows/music-player-speed.yml',);
            expect(flattened('release',),).toContain(
              'needs: [detect, proof, checksums, build-desktop, build-flatpak, speed]',
            );
          },
        },),
        it({
          name: 'runs the limits profile of the desktop tests in a release build in the speed workflow',
          fn: async function speedWorkflowRunsLimits() {
            const workflow = await readFile(
              new URL('../../../../.github/workflows/music-player-speed.yml', import.meta.url,),
              'utf8',
            );
            expect(workflow,).toContain('  workflow_call:',);
            expect(workflow,).toContain('  workflow_dispatch:',);
            expect(workflow,).not.toContain('  push:',);
            expect(workflow,).toContain('working-directory: package/music-player/desktop-app',);
            expect(workflow,).toContain(
              'run: cargo nextest run --profile limits --release --locked --no-capture --no-fail-fast',
            );
          },
        },),
        it({
          name: 'checks the repository out before any step runs a program from it, in every job',
          fn: async function checkoutBeforeRepositoryPrograms() {
            const jobsThatRunAProgramUncheckedOut = jobsOf(LINES,)
              .filter(function checksOutTooLateOrNever(job: Job,): boolean {
                const program = job.lines.findIndex(function runsARepositoryProgram(line: string,): boolean {
                  return line.includes('node package/',);
                },);
                const checkout = job.lines.findIndex(function checksOut(line: string,): boolean {
                  return line.includes('uses: actions/checkout@',);
                },);
                return (program !== (-1)) && ((checkout === (-1)) || (checkout > program));
              },)
              .map(function idOf(job: Job,): string {
                return job.id;
              },);
            expect(jobsThatRunAProgramUncheckedOut,).toEqual([],);
          },
        },),
      ],
    },),

    //endregion The two jobs that decide whether a release happens

    //region An alpha leaves out the long gates

    describe({
      name: 'an alpha release',
      children: [
        it({
          name: 'hands on that this run is an alpha from detect to every job',
          fn: async function detectHandsOnAlpha() {
            expect(jobOf('detect',).lines.join('\n',),).toContain(String.raw`alpha: ${{ steps.detect.outputs.alpha }}`,);
            expect(jobOf('build-desktop',).lines.join('\n',),)
              .toContain(String.raw`alpha: ${{ needs.detect.outputs.alpha }}`,);
          },
        },),
        it({
          name: 'leaves out the proof job and speed checks, and the jobs that need them tolerate the skipped results',
          fn: async function proofLeftOut() {
            expect(flattened('proof',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('speed',),).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(flattened('build-android',),).toContain("needs.detect.outputs.alpha == 'true' || needs.proof.result == 'success'",);
            expect(flattened('build-android',),).toContain('!cancelled() && !failure()',);
            expect(flattened('checksums',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.proof.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.proof.result == 'skipped'))",);
            expect(flattened('release',),)
              .toContain("(needs.speed.result == 'success' || (needs.detect.outputs.alpha == 'true' && needs.speed.result == 'skipped'))",);
          },
        },),
        it({
          name: 'leaves out the Flatpak tests, bundle start, repository publish and public release check',
          fn: async function flatpakLeftOut() {
            expect(stepTextOf(LINES.join('\n',), "Run the package's tests inside the Flatpak runtime",),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(stepTextOf(LINES.join('\n',), 'Start the built bundle in a throwaway installation',),)
              .toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('publish-flatpak',),).toContain("needs.detect.outputs.alpha != 'true'",);
            expect(flattened('verify-published',),).toContain("needs.publish-flatpak.result != 'skipped'",);
          },
        }),
        it({
          name: 'leaves out the desktop test and smoke test steps through the action input',
          fn: async function desktopTestStepsLeftOut() {
            const text = await actionTextOf('music-player-desktop',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test steps.",);
            for (const name of [
              'Run Windows tests before release compilation',
              'Clear the Windows test target directory',
              'Install cargo-nextest (macOS)',
              'Run macOS tests before release compilation',
              'Check that no test wrote the configuration folder (macOS)',
              'Clear the macOS test target directory',
              'Smoke test the binary (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
        it({
          name: 'leaves out the Alpine test, smoke test and cache steps through the action input',
          fn: async function alpineTestStepsLeftOut() {
            const text = await actionTextOf('music-player-alpine',);
            expect(text,).toContain("description: Whether this run releases an alpha, which leaves out the test and smoke test steps.",);
            for (const name of [
              'Restore the cargo and target caches',
              'Show what the cache restored',
              'Unit tests (cargo nextest)',
              'Build the app',
              'Build the nested compositor from this repository',
              'Stage the binaries for the smoke test',
              'Trim the caches to the dependencies',
              'Save the cargo and target caches',
              'Smoke test (app inside the nested compositor)',
              'Smoke test the binary in the runtime image (--version)',
            ]) expect(stepTextOf(text, name,),).toContain("inputs.alpha != 'true'",);
          },
        },),
      ],
    },),

    //endregion An alpha leaves out the long gates

    //region The job that tries the public release

    describe({
      name: 'the job that tries the published release',
      children: [
        it({
          name: 'runs after a real release, also when its Flatpak repository could not be published, and never on a dry run',
          fn: async function publishedReleaseGate() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('needs: [detect, release, publish-flatpak]',);
            expect(verify,).toContain("needs.detect.outputs.dry_run == 'false'",);
            expect(verify,).toContain("needs.release.result == 'success'",);
            expect(verify,).toContain("needs.publish-flatpak.result != 'skipped'",);
            expect(verify,).toContain('!cancelled()',);
          },
        },),
        it({
          name: 'has read-only rights to contents and attestations and runs the one check program',
          fn: async function publishedReleaseStep() {
            const verify = flattened('verify-published',);
            expect(verify,).toContain('runs-on: ubuntu-24.04',);
            expect(verify,).toContain('permissions: contents: read attestations: read',);
            expect(verify,).toContain('run: node package/monorepo-task/core-exec/src/music-player-release-public-check.ts',);
          },
        },),
        it({
          name: 'is the last job of the workflow',
          fn: async function publishedReleaseLast() {
            expect(jobsOf(LINES,).at(-1)?.id,).toBe('verify-published',);
          },
        },),
      ],
    },),

    //endregion The job that tries the public release
  ],
},);
