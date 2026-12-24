/**
 Exercises the steps of the Music Player release job that create a release: `music-player-release-publish.ts` is run as
 the workflow runs it, and the notes text and the quoting are read from the built entry point.

 `gh` is a stand-in that records its arguments; `sha256sum`, `tar` and `ls` are the machine's own, and `bash` is asked
 how it quotes a word.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { createHash, } from 'node:crypto';
import {
  copyFile,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  alpineBranchOf,
  bashQuotedWord,
  CHECKSUMS_RELEASE_FILE,
  PLATFORMS,
  releaseFilesOf,
  releaseNotes,
} from '../dist/final/node/testing-music-player-release.mjs';

import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import { collect, } from './github-actions-step-fixture-process.ts';
import {
  createStepFixture,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

//region The program and the values of one run

/**
 The step program under test.
 */
const PROGRAM = join(import.meta.dirname, 'music-player-release-publish.ts',);

/**
 The product version of the run.
 */
const VERSION = '0.1.21';

/**
 The tag of that version.
 */
const TAG = `music-player-v${VERSION}`;

/**
 The repository of the run.
 */
const REPOSITORY = 'owner/repository';

/**
 The environment of the release job.
 */
const JOB = {
  VERSION,
  TAG,
  REPO: REPOSITORY,
  SHA: 'the-commit',
  REF: 'refs/heads/main',
  RUN_URL: 'https://example.invalid/runs/1',
  DRY_RUN: 'true',
  EXPECTED_ANDROID_CERT_SHA256: 'project-release-certificate-digest',
};

/**
 Names of the files of a release of every platform, the checksums file included, in byte order.
 */
const EVERY_FILE = [
  ...releaseFilesOf({ platforms: PLATFORMS, version: VERSION, },),
  CHECKSUMS_RELEASE_FILE,
].toSorted();

/**
 Writes a file of the fixture's checkout, making its folder.

 @param fixture - The disposable runner
 @param path - Path under the checkout
 @param text - Contents

 @example
 ```ts
 await put({ fixture, path: 'a/b', text: 'c', },);
 ```
 */
async function put(
  {
    fixture,
    path,
    text,
  }: {
    readonly fixture: StepFixture;
    readonly path: string;
    readonly text: string;
  },
): Promise<void> {
  const full = join(fixture.checkout, path,);
  await mkdir(dirname(full,), { recursive: true, },);
  await writeFile(full, text,);
}

/**
 Writes a musl archive whose `INSTALL.txt` holds a line, where the release job downloads it.

 @param fixture - The disposable runner
 @param arch - Architecture word of the archive name
 @param line - Text of `INSTALL.txt`

 @example
 ```ts
 await putArchive({ fixture, arch: 'x64', line: 'Needs Alpine 3.25 or newer (musl).', },);
 ```
 */
async function putArchive(
  {
    fixture,
    arch,
    line,
  }: {
    readonly fixture: StepFixture;
    readonly arch: string;
    readonly line: string;
  },
): Promise<void> {
  const stage = `music-player-${VERSION}-linux-musl-${arch}`;
  const archive = await fixture.makeArchive({
    name: `${stage}.tar.gz`,
    top: stage,
    members: { 'INSTALL.txt': `\n${line}\n`, },
  },);
  await mkdir(join(fixture.checkout, 'assets',), { recursive: true, },);
  await copyFile(archive.path, join(fixture.checkout, 'assets', `${stage}.tar.gz`,),);
}

/**
 Runs one subcommand in a fixture a test has prepared.

 @param fixture - The disposable runner
 @param step - Subcommand name
 @param env - Changes to the job's environment

 @returns What the step left

 @example
 ```ts
 const run = await publish({ fixture, step: 'write-notes', },);
 ```
 */
async function publish(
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
  return await fixture.run({
    command: [process.execPath, PROGRAM, step,],
    env: { ...JOB, ...env, },
  },);
}

/**
 Writes a stand-in `gh`, which records each call and answers the tag lookup.

 @param fixture - The disposable runner
 @param tagExists - Whether the lookup finds the tag

 @example
 ```ts
 await writeGh({ fixture, tagExists: false, },);
 ```
 */
async function writeGh(
  {
    fixture,
    tagExists,
  }: {
    readonly fixture: StepFixture;
    readonly tagExists: boolean;
  },
): Promise<void> {
  await fixture.writeProgram({
    name: 'gh',
    source: `
const fs = require('node:fs');
const path = require('node:path');
const argv = process.argv.slice(2);
fs.appendFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'gh.jsonl'), JSON.stringify(argv) + '\\n');
if (argv[0] === 'api') process.exit(${tagExists ? 0 : 1});
`,
  },);
}

/**
 The calls a stand-in `gh` recorded.

 @param fixture - The disposable runner

 @returns One argument vector per call

 @example
 ```ts
 const calls = await ghCalls(fixture,);
 ```
 */
async function ghCalls(fixture: StepFixture,): Promise<readonly (readonly string[])[]> {
  const run = await collect({
    command: ['cat', join(fixture.records, 'gh.jsonl',),],
    env: {},
    cwd: fixture.checkout,
  },);
  return run.stdout.split('\n',)
    .filter(function isCall(line: string,) {
      return line !== '';
    },)
    .map(function parse(line: string,) {
      return JSON.parse(line,) as readonly string[];
    },);
}

/**
 Writes the downloaded release files and the checksums file over them.

 @param fixture - The disposable runner

 @example
 ```ts
 await putRelease(fixture,);
 ```
 */
async function putRelease(fixture: StepFixture,): Promise<void> {
  const files = releaseFilesOf({ platforms: PLATFORMS, version: VERSION, },);
  const sums = files.map(function lineOf(name: string,) {
    return `${createHash('sha256',).update(`contents of ${name}`,).digest('hex',)}  ${name}\n`;
  },).join('',);
  await Promise.all([
    ...files.map(async function write(name: string,) {
      await put({ fixture, path: `assets/${name}`, text: `contents of ${name}`, },);
    },),
    put({ fixture, path: `assets/${CHECKSUMS_RELEASE_FILE}`, text: sums, },),
  ],);
}

//endregion The program and the values of one run

await describe({
  name: 'music player release publishing',
  children: [
    //region Checksums

    describe({
      name: 'verify-checksums',
      children: [
        it({
          name: 'accepts downloaded files that are what the checksums file records',
          fn: async function accepts() {
            await using fixture = await createStepFixture();
            await putRelease(fixture,);
            const run = await publish({ fixture, step: 'verify-checksums', },);
            expect(run.stderr,).toBe('',);
            expect(run.status,).toBe(0,);
          },
        },),
        it({
          name: 'refuses a changed file, naming the line that differs',
          fn: async function changed() {
            await using fixture = await createStepFixture();
            await putRelease(fixture,);
            const name = `music-player-${VERSION}-linux-x64.tar.gz`;
            await put({ fixture, path: `assets/${name}`, text: 'other bytes', },);
            const run = await publish({ fixture, step: 'verify-checksums', },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('::error::The release files do not match SHA256SUMS: line ',);
            expect(run.stderr,).toContain(name,);
          },
        },),
        it({
          name: 'refuses a file the checksums file does not list',
          fn: async function extra() {
            await using fixture = await createStepFixture();
            await putRelease(fixture,);
            await put({ fixture, path: `assets/music-player-${VERSION}-zzz`, text: 'extra', },);
            const run = await publish({ fixture, step: 'verify-checksums', },);
            expect(run.status,).toBe(1,);
          },
        },),
        it({
          name: 'refuses a folder with no release file',
          fn: async function empty() {
            await using fixture = await createStepFixture();
            await put({ fixture, path: `assets/${CHECKSUMS_RELEASE_FILE}`, text: '', },);
            const run = await publish({ fixture, step: 'verify-checksums', },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('holds no music-player-* file',);
          },
        },),
      ],
    },),

    //endregion Checksums

    //region Notes

    describe({
      name: 'release notes',
      children: [
        it({
          name: 'name every file a release of every platform holds, so a new file cannot go unexplained',
          fn: async function everyFile() {
            const notes = releaseNotes({
              values: { version: VERSION, alpineBranch: '3.25', sha: JOB.SHA, runUrl: JOB.RUN_URL, tag: TAG, repository: REPOSITORY, certificate: JOB.EXPECTED_ANDROID_CERT_SHA256, },
              changelog: '',
            },);
            for (const name of EVERY_FILE)
              expect(notes,).toContain(name,);
          },
        },),
        it({
          name: 'read the Alpine release only from whole lines of that form',
          fn: async function alpine() {
            expect(alpineBranchOf('Run it.\nNeeds Alpine 3.25 or newer (musl libc).\n',),).toBe('3.25',);
            expect(alpineBranchOf('Needs Alpine edge or newer (musl).',),).toBe('',);
            expect(alpineBranchOf('It Needs Alpine 3.25 or newer (musl).',),).toBe('',);
          },
        },),
        it({
          name: 'are written with the run\'s values, the Alpine release of the archives and the changelog as it is',
          fn: async function writes() {
            await using fixture = await createStepFixture();
            const changelog = '## Since 0.1.20\n\n- keeps $& and @VERSION@ as written\n';
            await put({ fixture, path: `package/music-player/changelog/${VERSION}.md`, text: changelog, },);
            await putArchive({ fixture, arch: 'x64', line: 'Needs Alpine 3.25 or newer (musl libc).', },);
            await putArchive({ fixture, arch: 'arm64', line: 'Needs Alpine 3.25 or newer (musl libc).', },);
            const run = await publish({ fixture, step: 'write-notes', env: { DRY_RUN: 'false', }, },);
            expect(run.status,).toBe(0,);
            const notes = await readFile(join(fixture.checkout, 'notes.md',), 'utf8',);
            expect(run.stdout,).toBe(notes,);
            expect(notes,).toContain(`${changelog}\n## Downloads`,);
            expect(notes,).toContain('for Alpine 3.25 or newer',);
            expect(notes,).toContain(`Built by CI from commit ${JOB.SHA} ([workflow run](${JOB.RUN_URL}))`,);
            // Outside the changelog, no placeholder is left: the notes text has no other use for the sign.
            expect(notes.replace(changelog, '',),).not.toContain('@',);
          },
        },),
        it({
          name: 'say so for a dry run that built no musl archive and has no changelog yet',
          fn: async function dryRun() {
            await using fixture = await createStepFixture();
            await mkdir(join(fixture.checkout, 'assets',),);
            const run = await publish({ fixture, step: 'write-notes', },);
            expect(run.status,).toBe(0,);
            const notes = await readFile(join(fixture.checkout, 'notes.md',), 'utf8',);
            expect(notes,).toContain('(no Alpine archive in this run)',);
          },
        },),
        it({
          name: 'are not written for a real release whose changelog entry holds no text',
          fn: async function blank() {
            await using fixture = await createStepFixture();
            await mkdir(join(fixture.checkout, 'assets',),);
            await put({ fixture, path: `package/music-player/changelog/${VERSION}.md`, text: ' \n\n', },);
            const run = await publish({ fixture, step: 'write-notes', env: { DRY_RUN: 'false', }, },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(`${VERSION}.md holds no text`,);
          },
        },),
        it({
          name: 'are refused when the two musl archives name different releases',
          fn: async function mismatch() {
            await using fixture = await createStepFixture();
            await putArchive({ fixture, arch: 'x64', line: 'Needs Alpine 3.25 or newer (musl libc).', },);
            await putArchive({ fixture, arch: 'arm64', line: 'Needs Alpine 3.24 or newer (musl libc).', },);
            const run = await publish({ fixture, step: 'write-notes', },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain(`The INSTALL.txt of music-player-${VERSION}-linux-musl-arm64.tar.gz names Alpine '3.24'`,);
          },
        },),
      ],
    },),

    //endregion Notes

    //region Creating the release

    describe({
      name: 'create-release',
      children: [
        it({
          name: 'prints the command of a dry run, every file attached, and calls gh not at all',
          fn: async function dryRun() {
            await using fixture = await createStepFixture();
            await putRelease(fixture,);
            await writeGh({ fixture, tagExists: false, },);
            const run = await publish({ fixture, step: 'create-release', env: { REF: 'refs/heads/branch', }, },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain(`DRY RUN, would run: gh release create ${TAG} ${EVERY_FILE.map(function pathOf(name: string,) {
              return `assets/${name}`;
            },)
              .join(' ',)} --repo ${REPOSITORY} --title Music\\ Player\\ ${VERSION}\\ \\(pre-release\\) --notes-file notes.md --target ${JOB.SHA} --prerelease\n`,);
            expect(await ghCalls(fixture,),).toEqual([],);
          },
        },),
        it({
          name: 'creates the pre-release with every file in one call on main',
          fn: async function creates() {
            await using fixture = await createStepFixture();
            await putRelease(fixture,);
            await writeGh({ fixture, tagExists: false, },);
            const run = await publish({ fixture, step: 'create-release', env: { DRY_RUN: 'false', }, },);
            expect(run.status,).toBe(0,);
            expect(await ghCalls(fixture,),).toEqual([
              ['api', `repos/${REPOSITORY}/git/ref/tags/${TAG}`,],
              [
                'release',
                'create',
                TAG,
                ...EVERY_FILE.map(function pathOf(name: string,) {
                  return `assets/${name}`;
                },),
                '--repo',
                REPOSITORY,
                '--title',
                `Music Player ${VERSION} (pre-release)`,
                '--notes-file',
                'notes.md',
                '--target',
                JOB.SHA,
                '--prerelease',
              ],
            ],);
          },
        },),
        it({
          name: 'leaves a tag that exists by now alone',
          fn: async function tagExists() {
            await using fixture = await createStepFixture();
            await putRelease(fixture,);
            await writeGh({ fixture, tagExists: true, },);
            const run = await publish({ fixture, step: 'create-release', env: { DRY_RUN: 'false', }, },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain(`::notice::Tag ${TAG} exists now; leaving it alone.`,);
            expect((await ghCalls(fixture,)).length,).toBe(1,);
          },
        },),
        ...([
          ['a real run off main', { DRY_RUN: 'false', REF: 'refs/heads/branch', }, '::error::A real release runs only from main, not refs/heads/branch.',],
          ['a DRY_RUN that is neither true nor false', { DRY_RUN: '', }, '::error::DRY_RUN is "", not true or false.',],
        ] as const).map(function refusal([label, env, message,]) {
          return it({
            name: `refuses ${label} and calls gh not at all`,
            fn: async function refuses() {
              await using fixture = await createStepFixture();
              await putRelease(fixture,);
              await writeGh({ fixture, tagExists: false, },);
              const run = await publish({ fixture, step: 'create-release', env, },);
              expect(run.status,).toBe(1,);
              expect(`${run.stdout}${run.stderr}`,).toContain(message,);
              expect(await ghCalls(fixture,),).toEqual([],);
            },
          },);
        },),
      ],
    },),
    describe({
      name: bashQuotedWord.name,
      children: [
        it({
          name: 'quotes every printable ASCII character, at the start of a word and inside it, as bash does',
          fn: async function likeBash() {
            const printable = Array.from({ length: 95, }, function characterAt(_unused: unknown, index: number,) {
              return String.fromCodePoint(32 + index,);
            },);
            const words = [
              '',
              'Music Player 0.1.21 (pre-release)',
              ...printable.flatMap(function forms(character: string,) {
                return [`${character}a`, `a${character}b`,];
              },),
            ];
            const run = await collect({
              command: ['bash', '-c', String.raw`for word in "$@"; do printf "%q\n" "$word"; done`, 'bash', ...words,],
              env: { PATH: '/usr/bin:/bin', LANG: 'C.UTF-8', },
              cwd: '/',
            },);
            expect(words.map(function quoted(word: string,) {
              return bashQuotedWord(word,);
            },),).toEqual(run.stdout.split('\n',).slice(0, words.length,),);
          },
        },),
        it({
          name: 'refuses a control character',
          fn: async function control() {
            expect(function quoteLineBreak() {
              bashQuotedWord('a\nb',);
            },).toThrow('control character',);
          },
        },),
      ],
    },),

    //endregion Creating the release

    it({
      name: 'refuses a step it does not know, naming the ones it does',
      fn: async function unknownStep() {
        await using fixture = await createStepFixture();
        const run = await publish({ fixture, step: 'publish', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('Unknown step "publish". This program runs one of: verify-checksums, write-notes, create-release.',);
      },
    },),
  ],
},);
