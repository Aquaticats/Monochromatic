/**
 Exercises the publish job's step program `crate-publish-step.ts` through subprocesses, as the composite action starts
 it, with stand-ins for `curl`, `cargo` and `rustc`. No request leaves the machine and nothing is uploaded.

 The stand-in `curl` prints the body to standard output, as `curl` does without `--output`, which the fixture's own
 stand-in does not.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { execFileSync, } from 'node:child_process';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import {
  createStepFixture,
  type CurlRule,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';
import { readIfPresent, } from './github-actions-step-fixture-process.ts';

//region The program and its stand-ins

/**
 The step program under test.
 */
const PROGRAM = join(
  import.meta.dirname,
  'crate-publish-step.ts',
);

/**
 The crate folder of these tests, below the checkout.
 */
const DIRECTORY = 'package/a/cli';

/**
 Stand-in `cargo`: records its arguments and the folder it ran in.
 */
const FAKE_CARGO = `
const fs = require('node:fs');
const path = require('node:path');
fs.appendFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'cargo.jsonl'), JSON.stringify({ args: process.argv.slice(2), cwd: process.cwd() }) + '\\n');
`;

/**
 Longest any one of these tests may run: each starts one step, and a step that waited for something that never comes
 would otherwise wait half an hour.
 */
const TEST_TIMEOUT_MILLISECONDS = 60_000;

/**
 Stand-in `curl` that answers with the first rule whose text the address contains: the body on standard output for a
 status below 400, `curl`'s own status 22 for one above, and 6 when no rule matches.

 @param rules - The answers

 @returns The script source

 @example
 ```ts
 curlAnswering([],);
 ```
 */
function curlAnswering(rules: readonly FileCurlRule[],): string {
  return `
const fs = require('node:fs');
const url = process.argv.at(-1);
const rule = ${JSON.stringify(rules,)}.find((candidate) => url.includes(candidate.urlIncludes));
if (rule === undefined) process.exit(6);
if (rule.status >= 400) process.exit(22);
const output = process.argv.indexOf('--output');
if (output === -1) process.stdout.write(rule.body ?? '');
else fs.writeFileSync(process.argv[output + 1], Buffer.from(rule.fileBase64 ?? '', 'base64'));
`;
}

/**
 An answer that may be a file's bytes, which the stand-in writes where \`--output\` says.
 */
type FileCurlRule = CurlRule & {
  readonly fileBase64?: string;
};

/**
 A matrix entry as the detect job plans it for a publish job.

 @param changes - Fields a test sets differently

 @returns The entry

 @example
 ```ts
 publishLeg({},);
 ```
 */
function publishLeg(changes: Readonly<Record<string, unknown>> = {},): Readonly<Record<string, unknown>> {
  return {
    crate: 'a',
    version: '1.0.0',
    directory: DIRECTORY,
    toCratesIo: true,
    publishCache: '',
    systemPackages: [],
    locked: false,
    waitsFor: [],
    recordsPass: true,
    notTestedBecause: '',
    alpha: false,
    requiresTestPass: false,
    requiresSpeedPass: false,
    ...changes,
  };
}

/**
 Runs one subcommand in a fresh runner that has the crate folder and the stand-in `cargo`.

 @param options - The step, the entry, what `curl` answers and the manifest text

 @returns The runner and what the step left

 @example
 ```ts
 await runPublishStep({ fixture, step: 'publish', leg: publishLeg(), rules: [], },);
 ```
 */
async function runPublishStep(
  {
    fixture,
    step,
    leg,
    rules = [],
    env = {},
  }: {
    readonly fixture: StepFixture;
    readonly step: string;
    readonly leg: Readonly<Record<string, unknown>>;
    readonly rules?: readonly FileCurlRule[];
    readonly env?: Readonly<Record<string, string>>;
  },
): Promise<StepRun> {
  await mkdir(
    join(
      fixture.checkout,
      DIRECTORY,
    ),
    { recursive: true, },
  );
  await fixture.writeProgram({
    name: 'cargo',
    source: FAKE_CARGO,
  },);
  await fixture.writeProgram({
    name: 'curl',
    source: curlAnswering(rules,),
  },);
  return await fixture.run({
    command: [
      process.execPath,
      PROGRAM,
      step,
    ],
    env: {
      LEG: JSON.stringify(leg,),
      ...env,
    },
  },);
}

/**
 The arguments of every `cargo` run of a runner.

 @param fixture - The disposable runner

 @returns One argument list per run, none when cargo never ran

 @example
 ```ts
 await cargoRuns(fixture,);
 ```
 */
async function cargoRuns(fixture: StepFixture,): Promise<readonly (readonly string[])[]> {
  /**
   The record text, empty when cargo never ran.
   */
  const text = await readIfPresent(join(
    fixture.records,
    'cargo.jsonl',
  ),);
  return text.split('\n',)
    .filter(function isLine(line,) {
      return line !== '';
    },)
    .map(function parse(line,) {
      return (JSON.parse(line,) as { readonly args: readonly string[]; }).args;
    },);
}

/**
 The commit of the runs below, and another one.
 */
const RUN_COMMIT = 'a'.repeat(40,);
const OTHER_COMMIT = 'c'.repeat(40,);

/**
 What a run on the release branch of crate `a` 1.0.0 has in its environment.
 */
const RELEASE_RUN = {
  GITHUB_REF: 'refs/heads/release/a-1.0.0',
  GITHUB_SHA: RUN_COMMIT,
  GITHUB_REPOSITORY: 'o/r',
};

/**
 Stand-in `gh` that records its arguments and answers the read of a branch with one commit, or fails.

 @param head - commit the branch is at, empty for a read that fails

 @returns The script source
 */
function ghAnsweringBranch(head: string,): string {
  return `
const fs = require('node:fs');
const path = require('node:path');
fs.appendFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'gh.jsonl'), JSON.stringify(process.argv.slice(2)) + '\\n');
if (${JSON.stringify(head,)} === '') process.exit(1);
process.stdout.write(${JSON.stringify(head,)} + '\\n');
`;
}

/**
 The published `.crate` of crate `a` 1.0.0, as `static.crates.io` serves it.

 @param fixture - The disposable runner

 @param commit - commit its vcs record names, empty for a crate without the record

 @returns The answer of the download
 */
async function publishedCrate(
  {
    fixture,
    commit,
  }: {
    readonly fixture: StepFixture;
    readonly commit: string;
  },
): Promise<FileCurlRule> {
  const staging = join(
    fixture.runnerTemp,
    'published-crate',
  );
  await mkdir(
    join(
      staging,
      'a-1.0.0',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      staging,
      'a-1.0.0',
      commit === '' ? 'Cargo.toml' : '.cargo_vcs_info.json',
    ),
    JSON.stringify({ git: { sha1: commit, }, },),
  );
  const archive = join(
    fixture.runnerTemp,
    'a-1.0.0.crate',
  );
  execFileSync(
    'tar',
    ['--create', '--gzip', '--file', archive, '--directory', staging, 'a-1.0.0',],
  );
  return {
    urlIncludes: 'static.crates.io/crates/a/a-1.0.0.crate',
    status: 200,
    fileBase64: (await readFile(archive,)).toString('base64',),
  };
}

//endregion The program and its stand-ins

await describe({
  name: 'crate publish step program',
  timeout: TEST_TIMEOUT_MILLISECONDS,
  children: [
    describe({
      name: 'require-tested',
      children: [
        it({
          name: 'refuses a crate whose speed tests left no record, and passes it with the record of the run commit',
          fn: async () => {
            await using fixture = await createStepFixture();
            await mkdir(
              join(
                fixture.runnerTemp,
                'tested',
              ),
              { recursive: true, },
            );
            await writeFile(
              join(
                fixture.runnerTemp,
                'tested/a',
              ),
              'abc\npassed\n',
            );
            const refused = await runPublishStep({
              fixture,
              step: 'require-tested',
              leg: publishLeg({
                requiresTestPass: true,
                requiresSpeedPass: true,
              },),
              env: {
                TESTED: join(
                  fixture.runnerTemp,
                  'tested',
                ),
                SPEED_TESTED: join(
                  fixture.runnerTemp,
                  'speed-record',
                ),
                GITHUB_SHA: 'abc',
              },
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
            const passed = await runPublishStep({
              fixture,
              step: 'require-tested',
              leg: publishLeg({
                requiresTestPass: true,
                requiresSpeedPass: true,
              },),
              env: {
                TESTED: join(
                  fixture.runnerTemp,
                  'tested',
                ),
                SPEED_TESTED: join(
                  fixture.runnerTemp,
                  'speed-record',
                ),
                GITHUB_SHA: 'abc',
              },
            },);
            expect(passed.status,).toBe(0,);
          },
        },),
      ],
    },),
    describe({
      name: 'publish',
      children: [
        it({
          name: 'uploads nothing for a version crates.io already holds, and says so',
          fn: async () => {
            await using fixture = await createStepFixture();
            const run = await runPublishStep({
              fixture,
              step: 'publish',
              leg: publishLeg(),
              rules: [{
                urlIncludes: 'crates.io/api/v1/crates/a/1.0.0',
                status: 200,
              },],
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('::notice::a 1.0.0 already on crates.io; skipping publish.',);
            expect(await cargoRuns(fixture,),).toEqual([],);
          },
        },),
        ...[
          {
            name: 'uploads the packaged crate without packaging it again for an absent version',
            locked: false,
            args: ['publish', '--no-verify',],
          },
          {
            name: 'uploads with --locked where the entry asks, as the Git wrapper does',
            locked: true,
            args: ['publish', '--locked', '--no-verify',],
          },
        ].map(function uploadCase({
          name,
          locked,
          args,
        },) {
          return it({
            name,
            fn: async () => {
              await using fixture = await createStepFixture();
              const run = await runPublishStep({
                fixture,
                step: 'publish',
                leg: publishLeg({ locked, },),
                rules: [{
                  urlIncludes: 'crates.io/api/v1/crates/a/1.0.0',
                  status: 404,
                },],
              },);
              expect(run.status,).toBe(0,);
              expect(await cargoRuns(fixture,),).toEqual([args,],);
            },
          },);
        },),
      ],
    },),
    describe({
      name: 'publish from a release branch',
      children: [
        it({
          name: 'uploads while the release branch still points at the commit of the run, which it reads first',
          fn: async () => {
            await using fixture = await createStepFixture();
            await fixture.writeProgram({
              name: 'gh',
              source: ghAnsweringBranch(RUN_COMMIT,),
            },);
            const run = await runPublishStep({
              fixture,
              step: 'publish',
              leg: publishLeg(),
              rules: [{
                urlIncludes: 'crates.io/api/v1/crates/a/1.0.0',
                status: 404,
              },],
              env: RELEASE_RUN,
            },);
            expect(run.status,).toBe(0,);
            expect(await cargoRuns(fixture,),).toEqual([['publish', '--no-verify',],],);
            /**
             What the step asked GitHub.
             */
            const asked = await readIfPresent(join(
              fixture.records,
              'gh.jsonl',
            ),);
            expect(asked,).toContain('repos/o/r/git/ref/heads/release/a-1.0.0',);
          },
        },),
        ...[
          {
            when: 'the release branch points at another commit',
            head: OTHER_COMMIT,
          },
          {
            when: 'the release branch cannot be read, as after it was deleted',
            head: '',
          },
        ].map(function movedCase({
          when,
          head,
        },) {
          return it({
            name: `uploads nothing when ${when}`,
            fn: async () => {
              await using fixture = await createStepFixture();
              await fixture.writeProgram({
                name: 'gh',
                source: ghAnsweringBranch(head,),
              },);
              const run = await runPublishStep({
                fixture,
                step: 'publish',
                leg: publishLeg(),
                rules: [{
                  urlIncludes: 'crates.io/api/v1/crates/a/1.0.0',
                  status: 404,
                },],
                env: RELEASE_RUN,
              },);
              expect(run.status,).toBe(1,);
              expect(run.stderr,).toContain('a 1.0.0 is not uploaded',);
              expect(await cargoRuns(fixture,),).toEqual([],);
            },
          },);
        },),
        it({
          name: 'passes over a version crates.io holds when its .crate was packaged from the commit of the run',
          fn: async () => {
            await using fixture = await createStepFixture();
            const run = await runPublishStep({
              fixture,
              step: 'publish',
              leg: publishLeg(),
              rules: [
                await publishedCrate({
                  fixture,
                  commit: RUN_COMMIT,
                },),
                {
                  urlIncludes: 'crates.io/api/v1/crates/a/1.0.0',
                  status: 200,
                },
              ],
              env: RELEASE_RUN,
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('already on crates.io',);
            expect(await cargoRuns(fixture,),).toEqual([],);
          },
        },),
        ...[
          {
            when: 'another commit',
            commit: OTHER_COMMIT,
            said: OTHER_COMMIT,
          },
          {
            when: 'no commit at all',
            commit: '',
            said: 'records no commit',
          },
        ].map(function otherSourceCase({
          when,
          commit,
          said,
        },) {
          return it({
            name: `fails when the .crate crates.io holds was packaged from ${when}`,
            fn: async () => {
              await using fixture = await createStepFixture();
              const run = await runPublishStep({
                fixture,
                step: 'publish',
                leg: publishLeg(),
                rules: [
                  await publishedCrate({
                    fixture,
                    commit,
                  },),
                  {
                    urlIncludes: 'crates.io/api/v1/crates/a/1.0.0',
                    status: 200,
                  },
                ],
                env: RELEASE_RUN,
              },);
              expect(run.status,).toBe(1,);
              expect(run.stderr,).toContain(said,);
              expect(await cargoRuns(fixture,),).toEqual([],);
            },
          },);
        },),
        it({
          name: 'fails when the published .crate cannot be downloaded, because its source cannot be told then',
          fn: async () => {
            await using fixture = await createStepFixture();
            const run = await runPublishStep({
              fixture,
              step: 'publish',
              leg: publishLeg(),
              rules: [
                {
                  urlIncludes: 'static.crates.io',
                  status: 503,
                },
                {
                  urlIncludes: 'crates.io/api/v1/crates/a/1.0.0',
                  status: 200,
                },
              ],
              env: RELEASE_RUN,
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('could not be downloaded',);
          },
        },),
      ],
    },),
    describe({
      name: 'package and publish-dry-run',
      children: [
        it({
          name: 'package and rehearse in the crate folder, with --locked where the entry asks',
          fn: async () => {
            await using fixture = await createStepFixture();
            await runPublishStep({
              fixture,
              step: 'package',
              leg: publishLeg({ locked: true, },),
            },);
            await runPublishStep({
              fixture,
              step: 'publish-dry-run',
              leg: publishLeg(),
            },);
            expect(await cargoRuns(fixture,),).toEqual([
              ['package', '--locked',],
              ['publish', '--dry-run', '--no-verify',],
            ],);
          },
        },),
      ],
    },),
    describe({
      name: 'wait-for-dependencies',
      children: [
        it({
          name: 'goes on once the index lists the exact version the manifest requires',
          fn: async () => {
            await using fixture = await createStepFixture();
            await mkdir(
              join(
                fixture.checkout,
                DIRECTORY,
              ),
              { recursive: true, },
            );
            await writeFile(
              join(
                fixture.checkout,
                DIRECTORY,
                'Cargo.toml',
              ),
              'forbidden-strings = { path = "../../forbidden-strings/cli", version = "=0.7.0" }\n',
            );
            const run = await runPublishStep({
              fixture,
              step: 'wait-for-dependencies',
              leg: publishLeg({ waitsFor: ['forbidden-strings',], },),
              rules: [{
                urlIncludes: 'index.crates.io/fo/rb/forbidden-strings',
                status: 200,
                body: '{"name":"forbidden-strings","vers":"0.7.0"}\n',
              },],
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toBe('forbidden-strings 0.7.0 is in the crates.io index.\n',);
          },
        },),
        it({
          name: 'refuses a manifest that requires no version of the awaited crate',
          fn: async () => {
            await using fixture = await createStepFixture();
            await mkdir(
              join(
                fixture.checkout,
                DIRECTORY,
              ),
              { recursive: true, },
            );
            await writeFile(
              join(
                fixture.checkout,
                DIRECTORY,
                'Cargo.toml',
              ),
              '[package]\n',
            );
            const run = await runPublishStep({
              fixture,
              step: 'wait-for-dependencies',
              leg: publishLeg({ waitsFor: ['forbidden-strings',], },),
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('No forbidden-strings version requirement found in Cargo.toml.',);
          },
        },),
      ],
    },),
    describe({
      name: 'toolchain-cache-id',
      children: [
        it({
          name: 'names the runner image and the compiler commit for the cache key',
          fn: async () => {
            await using fixture = await createStepFixture();
            await fixture.writeProgram({
              name: 'rustc',
              source: 'console.log("rustc 1.99.1-nightly\\nbinary: rustc\\ncommit-hash: 0123abc\\ncommit-date: 2026-12-01");\n',
            },);
            const run = await runPublishStep({
              fixture,
              step: 'toolchain-cache-id',
              leg: publishLeg(),
              env: { ImageOS: 'ubuntu24', },
            },);
            expect(run.status,).toBe(0,);
            expect(run.githubOutput,).toBe('id=ubuntu24-0123abc\n',);
          },
        },),
      ],
    },),
    describe({
      name: 'record-passed',
      children: [
        it({
          name: 'writes the file the release job asks for, named after the crate',
          fn: async () => {
            await using fixture = await createStepFixture();
            const run = await runPublishStep({
              fixture,
              step: 'record-passed',
              leg: publishLeg(),
            },);
            expect(run.status,).toBe(0,);
            expect(await readFile(
              join(
                fixture.runnerTemp,
                'published/a',
              ),
              'utf8',
            ),).toBe('1.0.0\n',);
          },
        },),
      ],
    },),
    describe({
      name: 'report-cache',
      children: [
        it({
          name: 'ends with status 0 when cargo\'s folders are not there',
          fn: async () => {
            await using fixture = await createStepFixture();
            const run = await runPublishStep({
              fixture,
              step: 'report-cache',
              leg: publishLeg(),
            },);
            expect(run.status,).toBe(0,);
          },
        },),
      ],
    },),
  ],
},);
