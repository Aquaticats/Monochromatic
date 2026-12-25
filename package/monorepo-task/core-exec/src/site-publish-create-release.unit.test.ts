/**
 The release step of `.github/workflows/site-publish.yml` as built: `site-publish-create-release.ts` run on a disposable
 runner with a built site in its checkout.

 `tar` and `sha256sum` are the real ones behind stand-ins that record how they were started; `gpg` and `gh` are
 stand-ins that record their arguments and what reached them on standard input or in the environment, so nothing is
 signed or released. The secrets are made up.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import spawn from 'nano-spawn';
import { createHash, } from 'node:crypto';
import {
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  BUILD_COMMIT_DIGITS,
  FULL_COMMIT_DIGITS,
} from '../dist/final/node/testing-release-step-programs.mjs';
import { createStepFixture, } from './github-actions-step-fixture.ts';
import type { StepFixture, } from './github-actions-step-fixture-types.ts';
import {
  callsOf,
  runStepProgram,
  writeRecorder,
} from './recording-stand-in-programs-fixture.ts';

/**
 Stands for a download that brought no site manifest.
 */
const NO_MANIFEST: unique symbol = Symbol('download without site-build.json',);

/**
 The commit of the fixture's build.
 */
const COMMIT = 'c'.repeat(FULL_COMMIT_DIGITS,);

/**
 The build id the fixture's build was stamped with.
 */
const BUILD = `2026.01.02.030405-${COMMIT.slice(0, BUILD_COMMIT_DIGITS,)}`;

/**
 A build id of another publish of the same commit.
 */
const OTHER_BUILD = `2027.01.02.030405-${COMMIT.slice(0, BUILD_COMMIT_DIGITS,)}`;

/**
 The archive the release of {@link BUILD} carries.
 */
const ARCHIVE = `aquati.cat_${BUILD}.tar`;

/**
 Where the built site lies below the checkout.
 */
const DIST = 'package/ssg/aquati.cat/dist';

/**
 The made-up secrets, none of which may ever be an argument of a program.
 */
const SECRETS = {
  GH_TOKEN: 'made-up-builds-repository-token',
  SITE_BUILDS_GPG_KEY: 'made-up-armoured-signing-key',
  SITE_BUILDS_GPG_PASSPHRASE: 'made-up-passphrase-of-the-key',
} as const;

/**
 The variables of the step as the workflow and the runner set them.
 */
const STEP_VARIABLES: Readonly<Record<string, string>> = {
  ...SECRETS,
  BUILD,
  COMMIT,
  GITHUB_SERVER_URL: 'https://github.invalid',
  GITHUB_REPOSITORY: 'owner/repository',
  GITHUB_RUN_ID: 'run-number',
};

/**
 The programs the step starts, in the order it starts them.
 */
const PROGRAMS = [
  'tar',
  'sha256sum',
  'gpg',
  'gh',
] as const;

/**
 A program of the step.
 */
type Program = typeof PROGRAMS[number];

/**
 Body of the stand-in `gpg`: keeps what reached standard input, writes the signature file it is asked for, and fails
 when told to for this operation.
 */
const GPG_BODY = `
const operation = args.includes('--import') ? 'import' : 'sign';
const input = fs.readFileSync(0, 'utf8');
fs.appendFileSync(path.join(process.env.FAKE_RECORD_DIRECTORY, 'gpg-input.jsonl'), JSON.stringify(input) + '\\n');
if (process.env.FAKE_GPG_FAILS === operation) { process.exit(2); }
if (operation === 'sign') { fs.writeFileSync(args[args.indexOf('--output') + 1], 'made-up signature'); }
`;

/**
 Body of the stand-in `gh`: keeps the token the environment gave it, and fails when told to.
 */
const GH_BODY = `
fs.appendFileSync(path.join(process.env.FAKE_RECORD_DIRECTORY, 'gh-token.jsonl'), JSON.stringify(process.env.GH_TOKEN ?? '') + '\\n');
process.exit(Number(process.env.FAKE_GH_STATUS ?? 0));
`;

/**
 Body of a stand-in that records and then runs the real program.

 @param real - Path of the real program

 @returns The body
 */
function passThroughBody(real: string,): string {
  return `
if (process.env.FAKE_FAILS === path.basename(${JSON.stringify(real,)})) { process.exit(2); }
const ran = require('node:child_process').spawnSync(${JSON.stringify(real,)}, args, { stdio: 'inherit' });
process.exit(ran.status ?? 1);
`;
}

/**
 Puts the built site into the checkout and the stand-ins on `PATH`.

 @param fixture - The disposable runner

 @param manifest - Text of `site-build.json`, or {@link NO_MANIFEST} to leave it out
 */
async function prepare(
  {
    fixture,
    manifest,
  }: {
    readonly fixture: StepFixture;
    readonly manifest: string | typeof NO_MANIFEST;
  },
): Promise<void> {
  /**
   The site's files, each path below the built site with its text.
   */
  const files: Readonly<Record<string, string>> = {
    'index.html': '<!doctype html>',
    'client/index.js': 'the bundle',
    'about.html': 'about',
    ...(manifest === NO_MANIFEST ? {} : { 'site-build.json': manifest, }),
  };
  await Promise.all(Object.entries(files,)
    .map(async function put([path, text,]: readonly [
      string,
      string,
    ],): Promise<void> {
      /**
       Where the file goes.
       */
      const target = join(
        fixture.checkout,
        DIST,
        path,
      );
      await mkdir(
        dirname(target,),
        { recursive: true, },
      );
      await writeFile(
        target,
        text,
      );
    },),);
  await Promise.all([
    writeRecorder({
      fixture,
      name: 'tar',
      body: passThroughBody('/usr/bin/tar',),
    },),
    writeRecorder({
      fixture,
      name: 'sha256sum',
      body: passThroughBody('/usr/bin/sha256sum',),
    },),
    writeRecorder({
      fixture,
      name: 'gpg',
      body: GPG_BODY,
    },),
    writeRecorder({
      fixture,
      name: 'gh',
      body: GH_BODY,
    },),
  ],);
}

/**
 Reads the lines a stand-in kept.

 @param fixture - The disposable runner

 @param name - Record file without its ending

 @returns One value per line
 */
async function recorded(
  {
    fixture,
    name,
  }: {
    readonly fixture: StepFixture;
    readonly name: string;
  },
): Promise<readonly unknown[]> {
  return await callsOf({
    fixture,
    name,
  },);
}

/**
 Runs the step for one set of variables and one manifest.

 @param env - Variables that differ from the step's usual ones

 @param manifest - Text of `site-build.json`, or {@link NO_MANIFEST} to leave it out

 @param beforeRun - Extra preparation of the runner, whose answer is added to the step's variables

 @returns What the step left, every program's calls, and the files the step wrote
 */
async function release(
  {
    env = {},
    manifest = JSON.stringify({ build: BUILD, },),
    beforeRun,
  }: {
    readonly env?: Readonly<Record<string, string>>;
    readonly manifest?: string | typeof NO_MANIFEST;
    readonly beforeRun?: (fixture: StepFixture,) => Promise<Readonly<Record<string, string>>>;
  } = {},
) {
  await using fixture = await createStepFixture();
  await prepare({
    fixture,
    manifest,
  },);
  /**
   Variables the extra preparation asks for.
   */
  const prepared = beforeRun === undefined ? {} : await beforeRun(fixture,);
  /**
   What the step left.
   */
  const run = await runStepProgram({
    fixture,
    program: 'site-publish-create-release.ts',
    env: {
      ...STEP_VARIABLES,
      ...env,
      ...prepared,
    },
  },);
  /**
   Each program's name with its calls.
   */
  const callsByProgram = await Promise.all(PROGRAMS.map(async function callsOfProgram(name: Program,) {
    return [
      name,
      await callsOf({
        fixture,
        name,
      },),
    ] as const;
  },),);
  /**
   The calls of each program.
   */
  const calls = Object.fromEntries(callsByProgram,) as Readonly<Record<Program, readonly (readonly string[])[]>>;
  /**
   What reached `gpg` on standard input and `gh` in its environment.
   */
  const [gpgInput, ghTokens,] = await Promise.all([
    recorded({
      fixture,
      name: 'gpg-input',
    },),
    recorded({
      fixture,
      name: 'gh-token',
    },),
  ],);
  /**
   A file of the checkout, or nothing when the step did not write it.
   */
  async function written(path: string,): Promise<string> {
    try {
      return await readFile(
        join(
          fixture.checkout,
          path,
        ),
        'utf8',
      );
    }
    catch (error) {
      if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT'))
        return '';
      throw error;
    }
  }
  /**
   The archive's members as `tar` lists them, and its own checksum.
   */
  const archive = run.status === 0
    ? {
      listing: (await spawn(
        '/usr/bin/tar',
        [
          '--list',
          '--verbose',
          '--numeric-owner',
          '--file',
          join(
            fixture.checkout,
            ARCHIVE,
          ),
        ],
      )).stdout,
      sha256: createHash('sha256',)
        .update(await readFile(join(
          fixture.checkout,
          ARCHIVE,
        ),),)
        .digest('hex',),
    }
    : {
      listing: '',
      sha256: '',
    };
  return {
    run,
    calls,
    gpgInput,
    ghTokens,
    archive,
    notes: await written('notes.md',),
    checksums: await written('SHA256SUMS',),
    signature: await written('SHA256SUMS.gpg',),
  };
}

/**
 Each release the step must not make, with what its refusal says.
 */
const REFUSED: readonly {
  readonly label: string;
  readonly env?: Readonly<Record<string, string>>;
  readonly manifest?: string | typeof NO_MANIFEST;
  readonly says: string;
}[] = [
  {
    label: 'a build id that is empty',
    env: { BUILD: '', },
    says: 'is not the shape the build job stamps',
  },
  {
    label: 'a build id of another shape',
    env: { BUILD: `2026.1.2.030405-${COMMIT.slice(0, BUILD_COMMIT_DIGITS,)}`, },
    says: 'is not the shape the build job stamps',
  },
  {
    label: 'a build id followed by a line break',
    env: { BUILD: `${BUILD}\n`, },
    says: 'is not the shape the build job stamps',
  },
  {
    label: 'a commit shorter than a full hash',
    env: { COMMIT: COMMIT.slice(0, BUILD_COMMIT_DIGITS,), },
    says: `is not a full ${FULL_COMMIT_DIGITS}-digit lowercase hex hash`,
  },
  {
    label: 'a build id that ends with another commit',
    env: { COMMIT: 'd'.repeat(FULL_COMMIT_DIGITS,), },
    says: 'so the release would name two different builds',
  },
  {
    label: 'a download without the site manifest',
    manifest: NO_MANIFEST,
    says: 'is not there, so the downloaded artifact is not the tree the build job uploaded',
  },
  {
    label: 'a downloaded tree of another build',
    manifest: JSON.stringify({ build: OTHER_BUILD, },),
    says: `names build ${OTHER_BUILD} and this run stamped ${BUILD}`,
  },
  {
    label: 'a manifest that names no build',
    manifest: '{}',
    says: `names build undefined and this run stamped ${BUILD}`,
  },
  {
    label: 'a manifest that is not JSON',
    manifest: 'not json',
    says: 'SyntaxError',
  },
];

/**
 Each program of the release that can fail, with the variable that makes it fail and how many calls of `gh` follow.
 */
const FAILING: readonly {
  readonly label: string;
  readonly env: Readonly<Record<string, string>>;
  readonly says: string;
  readonly ghCalls: number;
}[] = [
  {
    label: 'tar',
    env: { FAKE_FAILS: 'tar', },
    says: 'tar --create',
    ghCalls: 0,
  },
  {
    label: 'sha256sum',
    env: { FAKE_FAILS: 'sha256sum', },
    says: `sha256sum --binary ${ARCHIVE} answered 2`,
    ghCalls: 0,
  },
  {
    label: 'the import of the key',
    env: { FAKE_GPG_FAILS: 'import', },
    says: 'gpg --batch --yes --import answered 2',
    ghCalls: 0,
  },
  {
    label: 'the signature',
    env: { FAKE_GPG_FAILS: 'sign', },
    says: '--detach-sign --output SHA256SUMS.gpg SHA256SUMS answered 2',
    ghCalls: 0,
  },
  {
    label: 'gh release create',
    env: { FAKE_GH_STATUS: '1', },
    says: 'gh release create',
    ghCalls: 1,
  },
];

await describe({
  name: 'the release step',
  children: [
    it({
      name: 'makes one release with the archive of the whole site, its checksum and the signature, secrets never on a command line',
      fn: async () => {
        /**
         What the step left.
         */
        const made = await release();
        expect(made.run.stderr,).toBe('',);
        expect(made.run.status,).toBe(0,);
        expect(made.run.stdout,).toBe(
          `Released ${BUILD} into Aquaticats/aquati.cat-builds with ${ARCHIVE}, SHA256SUMS and SHA256SUMS.gpg.\n`,
        );
        expect(made.calls.tar,).toEqual([[
          '--create',
          '--file',
          ARCHIVE,
          `--directory=${DIST}`,
          '--sort=name',
          '--owner=0',
          '--group=0',
          '--numeric-owner',
          '.',
        ],],);
        expect(made.calls.sha256sum,).toEqual([[
          '--binary',
          ARCHIVE,
        ],],);
        expect(made.calls.gpg,).toEqual([
          [
            '--batch',
            '--yes',
            '--import',
          ],
          [
            '--batch',
            '--yes',
            '--pinentry-mode=loopback',
            '--passphrase-fd=0',
            '--detach-sign',
            '--output',
            'SHA256SUMS.gpg',
            'SHA256SUMS',
          ],
        ],);
        expect(made.calls.gh,).toEqual([[
          'release',
          'create',
          BUILD,
          ARCHIVE,
          'SHA256SUMS',
          'SHA256SUMS.gpg',
          '--repo',
          'Aquaticats/aquati.cat-builds',
          '--title',
          `aquati.cat ${BUILD}`,
          '--notes-file',
          'notes.md',
          '--latest',
        ],],);
        expect(made.gpgInput,).toEqual([
          SECRETS.SITE_BUILDS_GPG_KEY,
          SECRETS.SITE_BUILDS_GPG_PASSPHRASE,
        ],);
        expect(made.ghTokens,).toEqual([SECRETS.GH_TOKEN,],);
        /**
         Every argument of every program the step started.
         */
        const words = PROGRAMS.flatMap(function argumentsOf(name: Program,) {
          return made.calls[name].flat();
        },);
        for (const secret of Object.values(SECRETS,)) {
          expect(words.some(function holds(word: string,) {
            return word.includes(secret,);
          },),).toBe(false,);
        }
        expect(made.notes,).toBe([
          `aquati.cat ${BUILD}`,
          '',
          `Commit: ${COMMIT}`,
          'Sweep report: https://github.invalid/owner/repository/actions/runs/run-number',
          '',
          `Assets: ${ARCHIVE} (the whole dist/, compression companions included), SHA256SUMS, SHA256SUMS.gpg.`,
          'The archive names its members in sorted order with a fixed owner, so the same tree always packs the same archive.',
          '',
        ].join('\n',),);
        expect(made.checksums,).toBe(`${made.archive.sha256} *${ARCHIVE}\n`,);
        expect(made.signature,).toBe('made-up signature',);
        /**
         The members of the archive in the order it holds them, each with its owner and group.
         */
        const members = made.archive
          .listing
          .trim()
          .split('\n',)
          .map(function ownerAndName(line: string,) {
            /**
             The columns of one line of `tar --list --verbose`.
             */
            const columns = line.split(' ',)
              .filter(function written(column: string,) {
                return column !== '';
              },);
            return `${columns[1] ?? ''} ${columns.at(-1,) ?? ''}`;
          },);
        expect(members,).toEqual([
          '0/0 ./',
          '0/0 ./about.html',
          '0/0 ./client/',
          '0/0 ./client/index.js',
          '0/0 ./index.html',
          '0/0 ./site-build.json',
        ],);
      },
    },),
    ...REFUSED.map(function refused({
      label,
      env = {},
      manifest,
      says,
    },) {
      return it({
        name: `refuses ${label} and starts no program`,
        fn: async () => {
          /**
           What the step left.
           */
          const made = await release({
            env,
            ...(manifest === undefined ? {} : { manifest, }),
          },);
          expect(made.run.status,).toBe(1,);
          expect(made.run.stderr,).toContain(says,);
          expect(made.calls,).toEqual({
            tar: [],
            sha256sum: [],
            gpg: [],
            gh: [],
          },);
        },
      },);
    },),
    ...FAILING.map(function failed({
      label,
      env,
      says,
      ghCalls,
    },) {
      return it({
        name: `releases nothing when ${label} fails`,
        fn: async () => {
          /**
           What the step left.
           */
          const made = await release({ env, },);
          expect(made.run.status,).toBe(1,);
          expect(made.run.stderr,).toContain(says,);
          expect(made.run.stderr,).toContain('Nothing was released',);
          expect(made.run.stdout,).toBe('',);
          expect(made.calls.gh,).toHaveLength(ghCalls,);
        },
      },);
    },),
    it({
      name: 'releases nothing when a program of the release cannot be started',
      fn: async () => {
        /**
         What the step left on a `PATH` that holds the stand-ins alone, `gpg` taken away.
         */
        const made = await release({
          beforeRun: async function takeGpgAway(fixture: StepFixture,): Promise<Readonly<Record<string, string>>> {
            /**
             The folder of the stand-ins.
             */
            const programs = join(
              fixture.root,
              'programs',
            );
            await rm(join(
              programs,
              'gpg',
            ),);
            return { PATH: programs, };
          },
        },);
        expect(made.run.status,).toBe(1,);
        expect(made.run.stderr,).toContain('The release step could not start gpg: ENOENT. Nothing was released.',);
        expect(made.calls.gh,).toEqual([],);
      },
    },),
  ],
},);
