/**
 Exercises `npm-publish-build.ts`, the build step of `.github/workflows/npm-publish.yml`'s pack job, as the workflow runs it.

 `pants` is a stand-in: it lists the targets of a scenario for `peek`, in the shape Pants 2.34.0 printed them on 2026-12-24
 (an `address` and a `target_type`), records each call and ends as the scenario says. The packages are made up, so nothing of
 the repository is built.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import { createStepFixture, } from './github-actions-step-fixture.ts';
import type { StepRun, } from './github-actions-step-fixture-types.ts';
import {
  callsOf,
  runStepProgram,
  writeRecorder,
} from './recording-stand-in-programs-fixture.ts';

/**
 Body of the stand-in `pants`, which sees its arguments as `args`.
 */
const STAND_IN_PANTS = `
const scenario = JSON.parse(fs.readFileSync(process.env.FAKE_PANTS_SCENARIO, 'utf8'));
if (args.includes('peek')) {
  if (scenario.peekStatus) process.exit(scenario.peekStatus);
  process.stdout.write(scenario.printed ?? JSON.stringify(scenario.targets));
  process.exit(0);
}
process.exit(scenario.buildStatus ?? 0);
`;

/**
 What the made-up run differs in.
 */
type Scenario = {
  readonly targets?: readonly { readonly address: string; readonly target_type: string; }[];
  readonly printed?: string;
  readonly peekStatus?: number;
  readonly buildStatus?: number;
  readonly env?: Readonly<Record<string, string>>;
};

/**
 The calls the stand-in got.
 */
type Built = StepRun & { readonly calls: readonly unknown[]; };

/**
 Targets of a package with a build.
 */
const WITH_A_BUILD = [
  { address: 'package/a/b:build', target_type: 'adhoc_tool', },
  { address: 'package/a/b:test.unit', target_type: 'adhoc_tool', },
] as const;

/**
 Runs the step on a made-up repository that holds `package/a/b/BUILD`.

 @param scenario - what differs from a package with a build that builds

 @returns what the step left and how `pants` was called
 */
async function build(scenario: Scenario,): Promise<Built> {
  await using fixture = await createStepFixture();
  const buildFile = join(fixture.checkout, 'package', 'a', 'b', 'BUILD',);
  await mkdir(dirname(buildFile,), { recursive: true, },);
  await writeFile(buildFile, '',);
  await writeRecorder({
    fixture,
    name: 'pants',
    body: STAND_IN_PANTS,
  },);
  const scenarioPath = join(fixture.root, 'pants-scenario.json',);
  await writeFile(scenarioPath, JSON.stringify({ targets: WITH_A_BUILD, ...scenario, },),);
  const run = await runStepProgram({
    fixture,
    program: 'npm-publish-build.ts',
    env: {
      FAKE_PANTS_SCENARIO: scenarioPath,
      NPM_PACKAGE: 'a/b',
      ...scenario.env,
    },
  },);
  return {
    ...run,
    calls: await callsOf({ fixture, name: 'pants', },),
  };
}

/**
 The call that asks Pants for the package's targets, as far as its end says which folder.
 */
function asksForTargetsOf(call: unknown,): readonly string[] {
  return (call as readonly string[]).slice(-3,);
}

await describe({
  name: 'npm-publish-build.ts',
  children: [
    it({
      name: 'builds a package that declares a build, through its build target',
      fn: async () => {
        const run = await build({},);
        expect(run.status,).toBe(0,);
        expect(run.calls,).toHaveLength(2,);
        expect(asksForTargetsOf(run.calls[0],),).toEqual(['peek', '--exclude-defaults', 'package/a/b:',],);
        expect(run.calls[1],).toEqual(['--no-pantsd', 'export-codegen', '//package/a/b:build',],);
      },
    },),
    it({
      name: 'builds nothing for a package without a build and says why',
      fn: async () => {
        const run = await build({
          targets: [{ address: 'package/a/b:test.unit', target_type: 'adhoc_tool', },],
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toBe('package/a/b declares no build target, so its files are packed as they are.\n',);
        expect(run.calls,).toHaveLength(1,);
      },
    },),
    it({
      name: 'ends with the status Pants gives a build that failed',
      fn: async () => {
        const run = await build({ buildStatus: 3, },);
        expect(run.status,).toBe(3,);
      },
    },),
    it({
      name: 'ends with the status Pants gives when it cannot list the targets, and builds nothing',
      fn: async () => {
        const run = await build({ peekStatus: 4, },);
        expect(run.status,).toBe(4,);
        expect(run.calls,).toHaveLength(1,);
      },
    },),
    it({
      name: 'fails when Pants prints something else than targets',
      fn: async () => {
        const run = await build({ printed: '{"address":"package/a/b:build"}', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('pants peek printed no list of targets for package/a/b',);
        expect(run.calls,).toHaveLength(1,);
      },
    },),
    it({
      name: 'refuses a name that is no package folder before asking Pants anything',
      fn: async () => {
        const run = await build({ env: { NPM_PACKAGE: '../b', }, },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('is no package',);
        expect(run.calls,).toEqual([],);
      },
    },),
  ],
},);
