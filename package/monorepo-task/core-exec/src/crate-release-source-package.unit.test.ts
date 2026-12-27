/**
 Exercises the source package of a library in the build job, through the step program `crate-release-archive-step.ts` as
 the workflow starts it: the matrix entry comes from the real planner, `tar` is the real one, and a stand-in `cargo`
 leaves the package where the real one does.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  copyFile,
  mkdir,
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

//region The program, one library and its stand-in cargo

/**
 The step program under test.
 */
const PROGRAM = join(
  import.meta.dirname,
  'crate-release-archive-step.ts',
);

/**
 The crate folder of these tests, below the checkout.
 */
const DIRECTORY = 'package/a/core-rust';

/**
 The version released.
 */
const VERSION = '1.0.0-alpha.1';

/**
 Folder cargo names after the crate and its version, in the package and in its file name.
 */
const STAGE = `a-${VERSION}`;

/**
 The sources of the planner that makes every matrix entry of a publish run from the crate registry.
 */
const PLANNER_SOURCES = new URL(
  '../../../crate-release/cli/src/',
  import.meta.url,
).href;

/**
 The step program of the release job.
 */
const RELEASE_PROGRAM = join(
  import.meta.dirname,
  'crate-github-release-step.ts',
);

/**
 Node source that reads a registry and prints the build and release matrix entries the detect job plans for an alpha of
 its crate `a`.
 */
const PLAN_SCRIPT = `
const [sources, registryText] = process.argv.slice(1);
const { parseCrateRegistry } = await import(sources + 'crate-registry.ts');
const { planPublish } = await import(sources + 'publish-plan.ts');
const plan = await planPublish({
  registry: parseCrateRegistry(registryText),
  detection: {
    crates: new Map([['a', { shouldPublish: true, version: '${VERSION}', goesToCratesIo: false, beforeVersion: '' }]]),
    failedCrates: [],
  },
  dryRun: false,
  tagExists: async () => ({ found: true, value: false }),
  repositoryFiles: { filesOf: () => ({ pinFiles: [], lockDirectories: [] }) },
});
process.stdout.write(JSON.stringify([...plan.builds, ...plan.alphaReleases]));
`;

/**
 The files of a complete source package, below its folder.
 */
const COMPLETE = [
  'Cargo.toml',
  'README.md',
  'LICENSES/LGPL-3.0-or-later.txt',
  'LICENSES/GPL-3.0-or-later.txt',
  'src/lib.rs',
] as const;

/**
 The two matrix entries the detect job plans for the library: the build of its source package, and its release.

 @param fixture - The disposable runner

 @returns The planned entries

 @example
 ```ts
 await plannedEntries(fixture,);
 ```
 */
async function plannedEntries(fixture: StepFixture,): Promise<{
  readonly build: Readonly<Record<string, unknown>>;
  readonly release: Readonly<Record<string, unknown>>;
}> {
  /**
   What the planner printed.
   */
  const run = await fixture.run({
    command: [
      process.execPath,
      '--input-type=module-typescript',
      '--eval',
      PLAN_SCRIPT,
      PLANNER_SOURCES,
      JSON.stringify({
        a: {
          crateDir: DIRECTORY,
          scope: 'a',
          githubRelease: { sourcePackage: true, },
        },
      },),
    ],
    env: {},
  },);
  expect(run.status,).toBe(0,);
  /**
   The entries of the plan: one build and one release.
   */
  const entries = JSON.parse(run.stdout,) as readonly Readonly<Record<string, unknown>>[];
  expect(entries,).toHaveLength(2,);
  const [build = {}, release = {},] = entries;
  return {
    build,
    release,
  };
}

/**
 Runs one subcommand with the planned entry.

 @param fixture - The disposable runner

 @param step - Subcommand

 @param env - More environment variables

 @returns What the step left

 @example
 ```ts
 await runSourceStep({ fixture, step: 'package', },);
 ```
 */
async function runSourceStep(
  {
    fixture,
    step,
    env = {},
  }: {
    readonly fixture: StepFixture;
    readonly step: string;
    readonly env?: Readonly<Record<string, string>>;
  },
): Promise<StepRun> {
  /**
   The entry the detect job planned for the build.
   */
  const { build, } = await plannedEntries(fixture,);
  return await fixture.run({
    command: [
      process.execPath,
      PROGRAM,
      step,
    ],
    env: {
      LEG: JSON.stringify(build,),
      ...env,
    },
  },);
}

/**
 Writes the crate folder and a stand-in `cargo` that records its call and packs the given files as `cargo package` does,
 into `target/package` below the folder it runs in.

 @param fixture - The disposable runner

 @param members - Paths the package holds, below the folder it is unpacked into

 @example
 ```ts
 await writeLibrary({ fixture, members: ['a-1.0.0/Cargo.toml',], },);
 ```
 */
async function writeLibrary(
  {
    fixture,
    members,
  }: {
    readonly fixture: StepFixture;
    readonly members: readonly string[];
  },
): Promise<void> {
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
      'README.md',
    ),
    'readme\n',
  );
  await fixture.writeProgram({
    name: 'cargo',
    source: `
const { execFileSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
fs.appendFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'cargo.jsonl'), JSON.stringify({ args: process.argv.slice(2), cwd: process.cwd() }) + '\\n');
for (const member of ${JSON.stringify(members,)}) {
  const file = path.join('target/staged', member);
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, member);
}
fs.mkdirSync('target/package', { recursive: true });
execFileSync('/usr/bin/tar', ['--create', '--gzip', '--file', path.resolve('target/package/${STAGE}.crate'), '--directory', 'target/staged', ...fs.readdirSync('target/staged')]);
`,
  },);
}

/**
 Packs a library and verifies what came out, as the job does with the path the first step put in its outputs.

 @param members - Paths the package holds

 @returns The verify step's end

 @example
 ```ts
 await verifiedWith(['a-1.0.0/Cargo.toml',],);
 ```
 */
async function verifiedWith(members: readonly string[],): Promise<StepRun> {
  await using fixture = await createStepFixture();
  await writeLibrary({
    fixture,
    members,
  },);
  expect((await runSourceStep({
    fixture,
    step: 'package',
  },)).status,).toBe(0,);
  return await runSourceStep({
    fixture,
    step: 'verify',
    env: { ARCHIVE_PATH: `dist/${STAGE}.crate`, },
  },);
}

/**
 The complete package's members with the folder they are in.
 */
const COMPLETE_MEMBERS: readonly string[] = COMPLETE.map(function belowStage(name,) {
  return `${STAGE}/${name}`;
},);

//endregion The program, one library and its stand-in cargo

await describe({
  name: 'the source package of a library',
  children: [
    it({
      name: 'is packed by cargo in the crate folder, without a compile and without a lock file, and named in the outputs',
      fn: async () => {
        await using fixture = await createStepFixture();
        await writeLibrary({
          fixture,
          members: COMPLETE_MEMBERS,
        },);
        const run = await runSourceStep({
          fixture,
          step: 'package',
        },);
        expect(run.status,).toBe(0,);
        /**
         The one call cargo got.
         */
        const recorded = await readFile(
          join(
            fixture.records,
            'cargo.jsonl',
          ),
          'utf8',
        );
        expect(JSON.parse(recorded,),).toEqual({
          args: [
            'package',
            '--no-verify',
            '--exclude-lockfile',
          ],
          cwd: join(
            fixture.checkout,
            DIRECTORY,
          ),
        },);
        expect(run.githubOutput,).toContain(`archive_path=dist/${STAGE}.crate\n`,);
      },
    },),
    it({
      name: 'passes the check when it holds the manifest, the README and the license texts',
      fn: async () => {
        const run = await verifiedWith(COMPLETE_MEMBERS,);
        expect(run.stderr,).toBe('',);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain(`holds the source of ${STAGE}`,);
      },
    },),
    ...COMPLETE.filter(function isChecked(name,) {
      return name !== 'src/lib.rs';
    },)
      .map(function withoutOne(missing,) {
        return it({
          name: `is refused without ${missing}`,
          fn: async () => {
            const run = await verifiedWith(COMPLETE_MEMBERS.filter(function isKept(member,) {
              return member !== `${STAGE}/${missing}`;
            },),);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(`holds no ${missing}`,);
          },
        },);
      },),
    it({
      name: 'is released with its checksums file in one call, under the tag and the words the detect job planned',
      fn: async () => {
        await using fixture = await createStepFixture();
        await writeLibrary({
          fixture,
          members: COMPLETE_MEMBERS,
        },);
        expect((await runSourceStep({
          fixture,
          step: 'package',
        },)).status,).toBe(0,);
        await fixture.writeProgram({
          name: 'gh',
          source: `
require('node:fs').appendFileSync(require('node:path').join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'gh.jsonl'), JSON.stringify(process.argv.slice(2)) + '\\n');
`,
        },);
        /**
         Where the release job's download steps put what the other jobs uploaded.
         */
        const assets = join(
          fixture.runnerTemp,
          'assets',
        );
        /**
         Folder of the publish job's record.
         */
        const published = join(
          fixture.runnerTemp,
          'published',
        );
        await Promise.all([
          assets,
          published,
        ].map(async function make(folder,) {
          await mkdir(
            folder,
            { recursive: true, },
          );
        },),);
        await copyFile(
          join(
            fixture.checkout,
            'dist',
            `${STAGE}.crate`,
          ),
          join(
            assets,
            `${STAGE}.crate`,
          ),
        );
        await writeFile(
          join(
            published,
            'a',
          ),
          `${VERSION}\n`,
        );
        /**
         The entry the detect job planned for the release.
         */
        const { release, } = await plannedEntries(fixture,);
        for (const step of [
          'refuse-unready',
          'checksums',
          'create',
        ]) {
          /**
           How the step ended.
           */
          // oxlint-disable-next-line eslint/no-await-in-loop -- the steps of one job run one after another.
          const run = await fixture.run({
            command: [
              process.execPath,
              RELEASE_PROGRAM,
              step,
            ],
            env: {
              LEG: JSON.stringify(release,),
              ASSETS: assets,
              PUBLISHED: published,
              TESTED: join(
                fixture.runnerTemp,
                'tested-record',
              ),
              GITHUB_SHA: 'abc',
              SHA: 'abc',
              REPO: 'o/r',
            },
          },);
          expect(run.status,).toBe(0,);
        }
        /**
         What `gh` was asked, one line a call.
         */
        const asked = (await readFile(
          join(
            fixture.records,
            'gh.jsonl',
          ),
          'utf8',
        )).trimEnd()
          .split('\n',);
        expect(asked,).toHaveLength(1,);
        /**
         The words of the one call.
         */
        const words = JSON.parse(asked[0] ?? '[]',) as readonly string[];
        expect(words.slice(
          0,
          5,
        ),).toEqual([
          'release',
          'create',
          `a-v${VERSION}`,
          join(
            assets,
            `a-${VERSION}-sha256sums.txt`,
          ),
          join(
            assets,
            `${STAGE}.crate`,
          ),
        ],);
        expect(words,).toContain(release.notes,);
      },
    },),
    it({
      name: 'is refused with anything beside its folder',
      fn: async () => {
        const run = await verifiedWith([
          ...COMPLETE_MEMBERS,
          'elsewhere/file',
        ],);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('holds elsewhere beside its folder',);
      },
    },),
  ],
},);
