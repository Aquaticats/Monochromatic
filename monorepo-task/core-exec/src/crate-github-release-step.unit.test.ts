/**
 Exercises the release job's step program `crate-github-release-step.ts` through subprocesses, as the workflow starts it:
 the real `sha256sum` and `ls`, and a stand-in `gh` that records what it is asked. No release is created.

 Every release here is immutable, so a missing file, an extra file or a missing checksums file could not be mended
 afterwards, and each is refused before `gh release create` runs.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { createHash, } from 'node:crypto';
import {
  mkdir,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import {
  createStepFixture,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';
import { readIfPresent, } from './github-actions-step-fixture-process.ts';

//region The program, one release and its stand-in

/**
 The step program under test.
 */
const PROGRAM = join(
  import.meta.dirname,
  'crate-github-release-step.ts',
);

/**
 The archives of the release of these tests, in the order its checksums file lists them: the `.tar.gz` before the
 `.zip`, which is not their name order.
 */
const ARCHIVES = [
  'a-1.0.0-x86_64-unknown-linux-gnu.tar.gz',
  'a-1.0.0-aarch64-pc-windows-msvc.zip',
] as const;

/**
 The checksums file of the release.
 */
const CHECKSUMS = 'a-1.0.0-sha256sums.txt';

/**
 A matrix entry as the detect job plans it for a release.

 @param changes - Fields a test sets differently

 @returns The entry

 @example
 ```ts
 releaseLeg({},);
 ```
 */
function releaseLeg(changes: Readonly<Record<string, unknown>> = {},): Readonly<Record<string, unknown>> {
  return {
    crate: 'a',
    version: '1.0.0',
    tag: 'a-v1.0.0',
    title: 'a v1.0.0',
    notes: 'a v1.0.0. Notes.',
    archives: ARCHIVES,
    checksumsFile: CHECKSUMS,
    requiresPublishPass: true,
    speedCheck: '',
    notTestedBecause: '',
    alpha: false,
    requiresTestPass: true,
    requiresSpeedPass: false,
    toCratesIo: false,
    ...changes,
  };
}

/**
 Writes the downloaded archives into the assets folder.

 @param fixture - The disposable runner

 @param names - Files to write, each holding its own name

 @returns The folder

 @example
 ```ts
 await writeAssets({ fixture, names: ARCHIVES, },);
 ```
 */
async function writeAssets(
  {
    fixture,
    names,
  }: {
    readonly fixture: StepFixture;
    readonly names: readonly string[];
  },
): Promise<string> {
  /**
   Where the download step puts the archives.
   */
  const assets = join(
    fixture.runnerTemp,
    'assets',
  );
  await mkdir(
    assets,
    { recursive: true, },
  );
  await Promise.all(names.map(async function put(name,) {
    await writeFile(
      join(
        assets,
        name,
      ),
      name,
    );
  },),);
  return assets;
}

/**
 Runs one subcommand.

 @param fixture - The disposable runner

 @param step - Subcommand

 @param leg - Matrix entry

 @param env - More environment variables

 @returns What the step left

 @example
 ```ts
 await runReleaseStep({ fixture, step: 'checksums', leg: releaseLeg(), },);
 ```
 */
async function runReleaseStep(
  {
    fixture,
    step,
    leg,
    env = {},
  }: {
    readonly fixture: StepFixture;
    readonly step: string;
    readonly leg: Readonly<Record<string, unknown>>;
    readonly env?: Readonly<Record<string, string>>;
  },
): Promise<StepRun> {
  await fixture.writeProgram({
    name: 'gh',
    source: `
const fs = require('node:fs');
const path = require('node:path');
fs.appendFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'gh.jsonl'), JSON.stringify(process.argv.slice(2)) + '\\n');
if (process.argv[2] === 'api') process.stdout.write((process.env.FAKE_BRANCH_HEAD ?? '') + '\\n');
`,
  },);
  // The crate's tests passed on the commit of these runs; `crate-publish-test-step.unit.test.ts` covers the refusals
  // without that.
  await mkdir(
    join(
      fixture.runnerTemp,
      'tested-record',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      fixture.runnerTemp,
      'tested-record/a',
    ),
    'abc\npassed\n',
  );
  return await fixture.run({
    command: [
      process.execPath,
      PROGRAM,
      step,
    ],
    env: {
      LEG: JSON.stringify(leg,),
      TESTED: join(
        fixture.runnerTemp,
        'tested-record',
      ),
      GITHUB_SHA: 'abc',
      ASSETS: join(
        fixture.runnerTemp,
        'assets',
      ),
      PUBLISHED: join(
        fixture.runnerTemp,
        'published',
      ),
      SHA: 'abc',
      REPO: 'o/r',
      ...env,
    },
  },);
}

/**
 The line `sha256sum` prints for a file whose text is its name.

 @param name - File name

 @returns The digest, two spaces and the name

 @example
 ```ts
 sumLine('a',);
 ```
 */
function sumLine(name: string,): string {
  return `${createHash('sha256',)
    .update(name,)
    .digest('hex',)}  ${name}\n`;
}

/**
 Whether `gh` was run.

 @param fixture - The disposable runner

 @returns The record text, empty when `gh` never ran

 @example
 ```ts
 await ghCalls(fixture,);
 ```
 */
async function ghCalls(fixture: StepFixture,): Promise<string> {
  return await readIfPresent(join(
    fixture.records,
    'gh.jsonl',
  ),);
}

//endregion The program, one release and its stand-in

await describe({
  name: 'crate GitHub release step program',
  children: [
    describe({
      name: 'refuse-unready',
      children: [
        it({
          name: 'refuses a crate whose publish job left no record, and passes it with one',
          fn: async () => {
            await using fixture = await createStepFixture();
            const refused = await runReleaseStep({
              fixture,
              step: 'refuse-unready',
              leg: releaseLeg(),
            },);
            expect(refused.status,).toBe(1,);
            expect(refused.stderr,).toContain('only after its publish job passed',);
            await mkdir(
              join(
                fixture.runnerTemp,
                'published',
              ),
              { recursive: true, },
            );
            await writeFile(
              join(
                fixture.runnerTemp,
                'published/a',
              ),
              '1.0.0\n',
            );
            const passed = await runReleaseStep({
              fixture,
              step: 'refuse-unready',
              leg: releaseLeg(),
            },);
            expect(passed.status,).toBe(0,);
          },
        },),
        it({
          name: 'refuses a crate whose speed tests left no record, and passes it with the record of the run commit',
          fn: async () => {
            await using fixture = await createStepFixture();
            const refused = await runReleaseStep({
              fixture,
              step: 'refuse-unready',
              leg: releaseLeg({
                requiresPublishPass: false,
                requiresSpeedPass: true,
              },),
              env: { SPEED_TESTED: join(
                fixture.runnerTemp,
                'speed-record',
              ), },
            },);
            expect(refused.status,).toBe(1,);
            expect(refused.stderr,).toContain('only after its speed tests passed in this run',);
            await mkdir(
              join(
                fixture.runnerTemp,
                'speed-record',
              ),
              { recursive: true, },
            );
            await writeFile(
              join(
                fixture.runnerTemp,
                'speed-record/a',
              ),
              'abc\npassed\n',
            );
            const passed = await runReleaseStep({
              fixture,
              step: 'refuse-unready',
              leg: releaseLeg({
                requiresPublishPass: false,
                requiresSpeedPass: true,
              },),
              env: { SPEED_TESTED: join(
                fixture.runnerTemp,
                'speed-record',
              ), },
            },);
            expect(passed.status,).toBe(0,);
          },
        },),
        it({
          name: 'asks for no record where the release does not wait for the publish job',
          fn: async () => {
            await using fixture = await createStepFixture();
            const run = await runReleaseStep({
              fixture,
              step: 'refuse-unready',
              leg: releaseLeg({ requiresPublishPass: false, },),
            },);
            expect(run.status,).toBe(0,);
          },
        },),
        ...[
          {
            result: 'success',
            status: 0,
          },
          {
            result: 'failure',
            status: 1,
          },
          {
            result: 'skipped',
            status: 1,
          },
          {
            result: '',
            status: 1,
          },
        ].map(function speedCase({
          result,
          status,
        },) {
          return it({
            name: `ends with status ${String(status,)} for a speed check that ended "${result}"`,
            fn: async () => {
              await using fixture = await createStepFixture();
              const run = await runReleaseStep({
                fixture,
                step: 'refuse-unready',
                leg: releaseLeg({
                  requiresPublishPass: false,
                  speedCheck: 'async-prompt-speed',
                },),
                env: { SPEED_CHECK_RESULT: result, },
              },);
              expect(run.status,).toBe(status,);
            },
          },);
        },),
      ],
    },),
    describe({
      name: 'checksums',
      children: [
        it({
          name: 'writes sha256sum\'s lines for every archive in the planned order',
          fn: async () => {
            await using fixture = await createStepFixture();
            const assets = await writeAssets({
              fixture,
              names: ARCHIVES,
            },);
            const run = await runReleaseStep({
              fixture,
              step: 'checksums',
              leg: releaseLeg(),
            },);
            expect(run.status,).toBe(0,);
            expect(await readFile(
              join(
                assets,
                CHECKSUMS,
              ),
              'utf8',
            ),).toBe(ARCHIVES.map(sumLine,)
              .join('',),);
          },
        },),
        it({
          name: 'refuses a release with a missing archive, and writes no file',
          fn: async () => {
            await using fixture = await createStepFixture();
            const assets = await writeAssets({
              fixture,
              names: [ARCHIVES[0],],
            },);
            const run = await runReleaseStep({
              fixture,
              step: 'checksums',
              leg: releaseLeg(),
            },);
            expect(run.status,).toBe(1,);
            // The step's own refusal, which comes before `sha256sum` could write lines for the archives it has.
            expect(run.stderr,).toContain(`The archive ${ARCHIVES[1]} is missing from`,);
            expect(await readdir(assets,),).toEqual([ARCHIVES[0],],);
          },
        },),
        it({
          name: 'refuses a file that is no archive of this release',
          fn: async () => {
            await using fixture = await createStepFixture();
            await writeAssets({
              fixture,
              names: [
                ...ARCHIVES,
                'b-1.0.0.tar.gz',
              ],
            },);
            const run = await runReleaseStep({
              fixture,
              step: 'checksums',
              leg: releaseLeg(),
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('b-1.0.0.tar.gz',);
          },
        },),
      ],
    },),
    describe({
      name: 'create',
      children: [
        it({
          name: 'creates the release with every file in one call, the checksums file among them',
          fn: async () => {
            await using fixture = await createStepFixture();
            const assets = await writeAssets({
              fixture,
              names: ARCHIVES,
            },);
            await runReleaseStep({
              fixture,
              step: 'checksums',
              leg: releaseLeg(),
            },);
            const run = await runReleaseStep({
              fixture,
              step: 'create',
              leg: releaseLeg(),
            },);
            expect(run.status,).toBe(0,);
            const asked = await ghCalls(fixture,);
            const calls: unknown = JSON.parse(asked,);
            expect(calls,).toEqual([
              'release',
              'create',
              'a-v1.0.0',
              ...[
                ...ARCHIVES,
                CHECKSUMS,
              ].toSorted()
                .map(function pathOf(name,) {
                  return join(
                    assets,
                    name,
                  );
                },),
              '--repo',
              'o/r',
              '--title',
              'a v1.0.0',
              '--notes',
              'a v1.0.0. Notes.',
              '--target',
              'abc',
            ],);
          },
        },),
        ...[
          {
            when: 'still points at the commit of the run',
            head: 'abc',
            status: 0,
          },
          {
            when: 'points at another commit, so the version was dispatched again',
            head: 'def',
            status: 1,
          },
        ].map(function releaseBranchCase({
          when,
          head,
          status,
        },) {
          return it({
            name: `${status === 0 ? 'creates the release' : 'creates no release'} from a release branch that ${when}`,
            fn: async () => {
              await using fixture = await createStepFixture();
              await writeAssets({
                fixture,
                names: ARCHIVES,
              },);
              await runReleaseStep({
                fixture,
                step: 'checksums',
                leg: releaseLeg(),
              },);
              const run = await runReleaseStep({
                fixture,
                step: 'create',
                leg: releaseLeg(),
                env: {
                  GITHUB_REF: 'refs/heads/release/a-1.0.0',
                  GITHUB_REPOSITORY: 'o/r',
                  FAKE_BRANCH_HEAD: head,
                },
              },);
              expect(run.status,).toBe(status,);
              const asked = await ghCalls(fixture,);
              expect(asked,).toContain('repos/o/r/git/ref/heads/release/a-1.0.0',);
              expect(asked.includes('"release","create"',),).toBe(status === 0,);
            },
          },);
        },),
        it({
          name: 'creates nothing while the checksums file is not written, because an immutable release cannot take it later',
          fn: async () => {
            await using fixture = await createStepFixture();
            await writeAssets({
              fixture,
              names: ARCHIVES,
            },);
            const run = await runReleaseStep({
              fixture,
              step: 'create',
              leg: releaseLeg(),
            },);
            expect(run.status,).toBe(1,);
            expect(await ghCalls(fixture,),).toBe('',);
          },
        },),
      ],
    },),
  ],
},);
