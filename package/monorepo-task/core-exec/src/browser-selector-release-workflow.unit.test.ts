/**
 Holds `.github/workflows/browser-selector-release.yml` to the release this repository makes of the Browser Selector:
 one run on Linux x64 and Linux arm64 that tests, builds, packages, attests and publishes it as a GitHub pre-release
 tagged `browser-selector-v<version>`, without the approval job the system monitor needs.

 The workflow is parsed as the runner reads it, and the product entry is read from the built step program.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { parse, } from 'yaml';

import { releasedProductNamed, } from '../dist/final/node/testing-release-step-programs.mjs';

/**
 The repository root.
 */
const CHECKOUT = join(import.meta.dirname, '../../../..',);

/**
 One step of a workflow.
 */
type Step = {
  readonly id?: string;
  readonly name?: string;
  readonly uses?: string;
  readonly run?: string;
  readonly if?: string;
  readonly env?: Readonly<Record<string, string>>;
  readonly with?: Readonly<Record<string, unknown>>;
};

/**
 One job of a workflow.
 */
type Job = {
  readonly needs?: string | readonly string[];
  readonly if?: string;
  readonly permissions?: Permissions;
  readonly 'runs-on'?: unknown;
  readonly 'timeout-minutes'?: number;
  readonly env?: Readonly<Record<string, string>>;
  readonly strategy?: {
    readonly 'fail-fast'?: boolean;
    readonly matrix?: {
      readonly include?: readonly Readonly<Record<string, unknown>>[];
    };
  };
  readonly steps?: readonly Step[];
};

/**
 The rights of a workflow or job.
 */
type Permissions = Readonly<Record<string, string>> | string;

/**
 The `push:` trigger of the workflow.
 */
type PushTrigger = {
  readonly branches?: readonly string[];
  readonly paths?: readonly string[];
};

/**
 The `workflow_dispatch:` trigger of the workflow.
 */
type DispatchTrigger = {
  readonly inputs?: Readonly<Record<string, Readonly<Record<string, unknown>>>>;
};

/**
 The triggers of the workflow.
 */
type On = {
  readonly push?: PushTrigger;
  readonly workflow_dispatch?: DispatchTrigger;
};

/**
 One workflow file.
 */
type Workflow = {
  readonly on?: On;
  readonly permissions?: Permissions;
  readonly jobs?: Readonly<Record<string, Job>>;
};

/**
 Reads the Browser Selector release workflow.

 @returns Its text and parsed workflow

 @example
 ```ts
 const { workflow, } = await readReleaseWorkflow();
 ```
 */
async function readReleaseWorkflow(): Promise<{
  readonly text: string;
  readonly workflow: Workflow;
}> {
  /**
   The workflow's text.
   */
  const text = await readFile(
    join(
      CHECKOUT,
      '.github',
      'workflows',
      'browser-selector-release.yml',
    ),
    'utf8',
  );
  /**
   The parsed workflow.
   */
  const workflow = parse(text,) as Workflow;
  return {
    text,
    workflow,
  };
}

/**
 The jobs a job waits for.

 @param job - The job

 @returns Each needed job

 @example
 ```ts
 needsOf({ needs: ['detect',], }); // ['detect']
 ```
 */
function needsOf(job: Job,): readonly string[] {
  return [job.needs ?? [],].flat();
}

await describe({
  name: 'the Browser Selector release workflow',
  children: [
    it({
      name: 'starts on a version bump of its manifest on main or a dry-run dispatch that defaults to true',
      fn: async function trigger() {
        const { workflow, } = await readReleaseWorkflow();
        const on = workflow.on ?? {};
        const push = on.push ?? {};
        expect(push.branches,).toEqual(['main',],);
        expect(push.paths,).toEqual(['package/browser-selector/desktop-app/Cargo.toml',],);
        const dispatch = on.workflow_dispatch ?? {};
        const dryRun = dispatch.inputs?.['dry-run'] ?? {};
        expect(dryRun.type,).toBe('boolean',);
        expect(dryRun.default,).toBe(true,);
      },
    },),
    it({
      name: 'gives only release the right to write contents and attests nothing in a dry run',
      fn: async function rights() {
        const { workflow, } = await readReleaseWorkflow();
        const jobs = workflow.jobs ?? {};
        expect(workflow.permissions,).toEqual({},);
        for (const id of ['detect', 'tests', 'build',]) {
          expect(jobs[id]?.permissions,).toEqual({ contents: 'read', },);
        }
        expect(jobs.checksums?.permissions,).toEqual({
          contents: 'read',
          'id-token': 'write',
          attestations: 'write',
        },);
        expect(jobs.release?.permissions,).toEqual({ contents: 'write', },);
        expect(Object.keys(jobs,),).not.toContain('checked',);
      },
    },),
    it({
      name: 'detects the browser-selector-v tag from its manifest',
      fn: async function detectTag() {
        const { workflow, } = await readReleaseWorkflow();
        const detectJob = workflow.jobs?.detect ?? {};
        const step = detectJob.steps?.find(function runsDetect(candidate: Step,): boolean {
          return (candidate.run ?? '').includes('detect-release-from-cargo-version.ts',);
        },);
        expect(detectJob.needs,).toBeUndefined();
        expect(step?.env?.MANIFEST,).toBe('package/browser-selector/desktop-app/Cargo.toml',);
        expect(step?.env?.TAG_PREFIX,).toBe('browser-selector-v',);
        expect(detectJob.steps?.some(function takesCopy(candidate: Step,): boolean {
          return (candidate.uses ?? '').startsWith('actions/cache/restore@',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'runs the product\'s Rust tests through the shared action on both architectures',
      fn: async function ownTests() {
        const { workflow, } = await readReleaseWorkflow();
        const testsJob = workflow.jobs?.tests ?? {};
        const action = testsJob.steps?.find(function usesTests(candidate: Step,): boolean {
          return candidate.uses === './.github/actions/release-rust-tests';
        },);
        expect(action?.with?.product,).toBe('browser-selector',);
        expect(releasedProductNamed('browser-selector',).crateRoots,).toEqual(['package/browser-selector/desktop-app',],);
        expect((testsJob.strategy?.matrix?.include ?? [])
          .map(function archOf(entry: Readonly<Record<string, unknown>>,): unknown {
            return entry.arch;
          },),).toEqual(['x64', 'arm64',],);
      },
    },),
    it({
      name: 'builds each architecture on Ubuntu 24.04 and checks every released program and the archive',
      fn: async function builds() {
        const { workflow, } = await readReleaseWorkflow();
        const buildJob = workflow.jobs?.build ?? {};
        expect((buildJob.strategy?.matrix?.include ?? [])
          .map(function runnerOf(entry: Readonly<Record<string, unknown>>,): unknown {
            return [entry.arch, entry.runner, entry.machine,];
          },),).toEqual([
            ['x64', 'ubuntu-24.04', 'x86_64',],
            ['arm64', 'ubuntu-24.04-arm', 'aarch64',],
          ],);
        const steps = buildJob.steps ?? [];
        const runs = steps.map(function runOf(step: Step,): string {
          return step.run ?? '';
        },);
        const noticesAt = steps.findIndex(function writesNotices(step: Step,): boolean {
          return (step.run ?? '').includes('//package/browser-selector/desktop-app:notices');
        },);
        const packagesAt = steps.findIndex(function packagesArchive(step: Step,): boolean {
          return (step.run ?? '').includes('browser-selector-release-archive.ts package');
        },);
        const checksAt = steps.findIndex(function checksArchive(step: Step,): boolean {
          return (step.run ?? '').includes('browser-selector-release-archive.ts check');
        },);
        expect(noticesAt,).toBeGreaterThanOrEqual(0,);
        expect(packagesAt,).toBeGreaterThan(noticesAt,);
        expect(checksAt,).toBeGreaterThan(packagesAt,);
        expect(buildJob.env?.PROGRAM_DIR,).toBe('package/browser-selector/desktop-app/target/release',);
        expect(runs.some(function unchanged(text: string,): boolean {
          return text.includes('check-tracked-files-unchanged.ts')
            && text.includes('package/browser-selector/desktop-app/Cargo.lock');
        },),).toBe(true,);
        const versionSteps = steps.filter(function checksVersion(step: Step,): boolean {
          return (step.run ?? '').includes('check-program-version-line.ts');
        },);
        expect(versionSteps.map(function expectedOf(step: Step,): string {
          return step.env?.EXPECTED_VERSION_LINE ?? '';
        },),).toEqual([
          `monochromatic-browser-selector \${{ needs.detect.outputs.version }}`,
          `monochromatic-browser-selector-server \${{ needs.detect.outputs.version }}`,
          `monochromatic-browser-selector-file-pages-holder \${{ needs.detect.outputs.version }}`,
        ],);
        expect(steps.some(function uploadsNotices(step: Step,): boolean {
          return (step.uses?.startsWith('actions/upload-artifact@',) === true)
            && (step.with?.name === 'asset-third-party-licenses')
            && (step.with?.path
              === `\${{ runner.temp }}/browser-selector-assets/browser-selector-\${{ needs.detect.outputs.version }}-third-party-licenses.txt`);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'writes the checksums of the three assets, compares both notices files, attests only a real release and publishes one pre-release',
      fn: async function publishes() {
        const { workflow, } = await readReleaseWorkflow();
        const jobs = workflow.jobs ?? {};
        const checksums = jobs.checksums ?? {};
        const sums = checksums.steps?.find(function writesSums(step: Step,): boolean {
          return (step.run ?? '').includes('write-release-checksums.ts');
        },);
        expect(sums?.run,).toContain(`"browser-selector-\${VERSION}-linux-arm64.tar.gz"`,);
        expect(sums?.run,).toContain(`"browser-selector-\${VERSION}-linux-x64.tar.gz"`,);
        expect(sums?.run,).toContain(`"browser-selector-\${VERSION}-third-party-licenses.txt"`,);
        expect(sums?.env?.IDENTICAL_COPY,).toBe(
          `notices-arm64/browser-selector-\${{ needs.detect.outputs.version }}-third-party-licenses.txt`,
        );
        const attest = checksums.steps?.find(function attests(step: Step,): boolean {
          return (step.uses ?? '').startsWith('actions/attest-build-provenance@',);
        },);
        expect(attest?.if,).toContain("needs.detect.outputs.dry_run == 'false'",);
        const release = jobs.release ?? {};
        const notes = release.steps?.find(function writesNotes(step: Step,): boolean {
          return (step.run ?? '').includes('write-browser-selector-release-notes.ts');
        },);
        const create = release.steps?.find(function createsRelease(step: Step,): boolean {
          return (step.run ?? '').includes('create-github-pre-release.ts');
        },);
        expect(notes,).toBeDefined();
        expect(create?.env?.TITLE,).toBe(
          `Browser Selector \${{ needs.detect.outputs.version }} (pre-release)`,
        );
      },
    },),
    it({
      name: 'gives each job the model\'s time limit and says no run of this workflow exists yet',
      fn: async function limits() {
        const { workflow, text, } = await readReleaseWorkflow();
        const jobLimits: Record<string, unknown> = {};
        for (const [id, job] of Object.entries(workflow.jobs ?? {},)) {
          jobLimits[id] = job['timeout-minutes'];
        }
        expect(jobLimits,).toStrictEqual({
          detect: 10,
          tests: 120,
          build: 120,
          checksums: 10,
          release: 15,
        },);
        expect(text,).toContain('No run of this workflow exists yet',);
      },
    },),
  ],
},);
