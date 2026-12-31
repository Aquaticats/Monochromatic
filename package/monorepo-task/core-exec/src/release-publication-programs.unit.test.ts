/**
 Exercises the step programs of a release's last two jobs: `write-release-checksums.ts`, `write-ide-release-notes.ts`
 and `create-github-pre-release.ts`, and the notes and word quoting they use, as built.

 `gh` is a stand-in that records its arguments, so nothing is released and no network is reached; `sha256sum`, `cmp`,
 `diff` and `ls` are the real ones, and the quoting is compared with what bash's own `printf %q` writes.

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
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  browserSelectorReleaseNotes,
  compilersSentence,
  ideReleaseNotes,
  shellWordAsPrintfQ,
  systemMonitorReleaseNotes,
} from '../dist/final/node/testing-release-step-programs.mjs';
import { createStepFixture, } from './github-actions-step-fixture.ts';
import type { StepFixture, } from './github-actions-step-fixture-types.ts';
import {
  callsOf,
  runStepProgram,
  writeRecorder,
} from './recording-stand-in-programs-fixture.ts';

/**
 The files of the fixture's release.
 */
const FILES: Readonly<Record<string, string>> = {
  'ide-1.2.3-linux-arm64.tar.gz': 'arm64 archive\n',
  'ide-1.2.3-linux-x64.tar.gz': 'x64 archive\n',
  'ide-1.2.3-third-party-licenses.txt': 'notices\n',
};

/**
 The first character code of printable ASCII, the space.
 */
const FIRST_PRINTABLE_CODE = 32;

/**
 How many printable ASCII characters follow it, the space included.
 */
const PRINTABLE_ASCII_COUNT = 95;

/**
 What the dry run or release is made from.
 */
const RELEASE: Readonly<Record<string, string>> = {
  REF: 'refs/heads/main',
  REPO: 'owner/repository',
  TAG: 'ide-v1.2.3',
  SHA: '0'.repeat(40,),
  TITLE: 'Monochromatic IDE 1.2.3 (pre-release)',
};

/**
 Writes files below the checkout.

 @param fixture - The disposable runner

 @param files - Each file's path below the checkout and its text

 @example
 ```ts
 await putFiles({ fixture, files: { 'assets/a': 'b', }, },);
 ```
 */
async function putFiles(
  {
    fixture,
    files,
  }: {
    readonly fixture: StepFixture;
    readonly files: Readonly<Record<string, string>>;
  },
): Promise<void> {
  await Promise.all(Object.entries(files,)
    .map(async function put([path, text,]: readonly [
      string,
      string,
    ],): Promise<void> {
      await mkdir(
        dirname(join(
          fixture.checkout,
          path,
        ),),
        { recursive: true, },
      );
      await writeFile(
        join(
          fixture.checkout,
          path,
        ),
        text,
      );
    },),);
}

/**
 The files of the release as they are downloaded into one folder.

 @returns Paths below the checkout and their texts

 @example
 ```ts
 await putFiles({ fixture, files: downloaded(), },);
 ```
 */
function downloaded(): Readonly<Record<string, string>> {
  return Object.fromEntries(Object.entries(FILES,)
    .map(function underAssets([name, text,]: readonly [
      string,
      string,
    ],) {
      return [
        `assets/${name}`,
        text,
      ];
    },),);
}

/**
 Runs the checksums step.

 @param options - Files to write and whether the other notices are compared

 @returns What the step left and the checksums file

 @example
 ```ts
 const { run, sums, } = await runChecksums({ files: downloaded(), },);
 ```
 */
async function runChecksums(
  {
    files,
    copy = '',
    message = '',
  }: {
    readonly files: Readonly<Record<string, string>>;
    readonly copy?: string;
    readonly message?: string;
  },
) {
  await using fixture = await createStepFixture();
  await putFiles({
    fixture,
    files,
  },);
  const run = await runStepProgram({
    fixture,
    program: 'write-release-checksums.ts',
    args: Object.keys(FILES,),
    env: {
      IDENTICAL_COPY: copy,
      ...(message === '' ? {} : { IDENTICAL_COPY_MESSAGE: message, }),
    },
  },);
  return {
    run,
    sums: run.status === 0 ? await readFile(
      join(
        fixture.checkout,
        'checksums',
        'SHA256SUMS',
      ),
      'utf8',
    ) : '',
  };
}

/**
 Runs the release creation with a stand-in `gh`.

 @param options - Whether it is a dry run, the ref, and how `gh` answers

 @returns What the step left and the calls of `gh`

 @example
 ```ts
 const { run, calls, } = await runCreate({ dryRun: 'true', },);
 ```
 */
async function runCreate(
  {
    dryRun,
    ref = 'refs/heads/main',
    tagStatus = 1,
    createStatus = 0,
    files = downloaded(),
  }: {
    readonly dryRun: string;
    readonly ref?: string;
    readonly tagStatus?: number;
    readonly createStatus?: number;
    readonly files?: Readonly<Record<string, string>>;
  },
) {
  await using fixture = await createStepFixture();
  await mkdir(
    join(
      fixture.checkout,
      'assets',
    ),
    { recursive: true, },
  );
  await putFiles({
    fixture,
    files,
  },);
  await writeRecorder({
    fixture,
    name: 'gh',
    body: `process.exitCode = args[0] === 'api' ? ${String(tagStatus,)} : ${String(createStatus,)};`,
  },);
  const run = await runStepProgram({
    fixture,
    program: 'create-github-pre-release.ts',
    env: {
      ...RELEASE,
      REF: ref,
      DRY_RUN: dryRun,
    },
  },);
  return {
    run,
    calls: await callsOf({
      fixture,
      name: 'gh',
    },),
  };
}

/**
 The arguments of the one call that creates the fixture's release.
 */
const CREATE_ARGUMENTS: readonly string[] = [
  'release',
  'create',
  'ide-v1.2.3',
  ...Object.keys(FILES,)
    .map(function path(name: string,) {
      return `assets/${name}`;
    },),
  '--repo',
  'owner/repository',
  '--title',
  'Monochromatic IDE 1.2.3 (pre-release)',
  '--notes-file',
  'notes.md',
  '--target',
  '0'.repeat(40,),
  '--prerelease',
];

await describe({
  name: 'release publication programs',
  children: [
    describe({
      name: 'write-release-checksums',
      children: [
        it({
          name: 'writes one sha256sum line per named file, in byte order, and prints them',
          fn: async function writes() {
            const { run, sums, } = await runChecksums({ files: downloaded(), },);
            expect(run.status,).toBe(0,);
            expect(sums,).toBe(Object.entries(FILES,)
              .map(function line([name, text,]: readonly [
                string,
                string,
              ],) {
                return `${createHash('sha256',)
                  .update(text,)
                  .digest('hex',)}  ${name}\n`;
              },)
              .join('',),);
            expect(run.stdout,).toBe(sums,);
          },
        },),
        it({
          name: 'leaves a hidden file out, as the release would',
          fn: async function hidden() {
            const { run, } = await runChecksums({
              files: {
                ...downloaded(),
                'assets/.hidden': 'x',
              },
            },);
            expect(run.status,).toBe(0,);
          },
        },),
        ...[
          [
            'a file nobody named',
            {
              ...downloaded(),
              'assets/extra.txt': 'x',
            },
            '> extra.txt',
          ] as const,
          [
            'a missing file',
            { 'assets/ide-1.2.3-linux-x64.tar.gz': 'x64 archive\n', },
            '< ide-1.2.3-linux-arm64.tar.gz',
          ] as const,
        ].map(function otherSet([title, files, shown,],) {
          return it({
            name: `refuses ${title} and shows the difference`,
            fn: async function refuses() {
              const { run, } = await runChecksums({ files, },);
              expect(run.status,).toBe(1,);
              expect(run.stdout,).toContain('::error::Unexpected asset set.',);
              expect(run.stdout,).toContain(shown,);
            },
          },);
        },),
        it({
          name: 'passes another copy with the same bytes and refuses one that differs, with the message given',
          fn: async function copies() {
            const copy = 'notices-arm64/ide-1.2.3-third-party-licenses.txt';
            const same = await runChecksums({
              files: {
                ...downloaded(),
                [copy]: 'notices\n',
              },
              copy,
            },);
            expect(same.run.status,).toBe(0,);
            const other = await runChecksums({
              files: {
                ...downloaded(),
                [copy]: 'other notices\n',
              },
              copy,
              message: '::error::The two executables print other notices.',
            },);
            expect(other.run.status,).toBe(1,);
            expect(other.run.stdout,).toContain('::error::The two executables print other notices.\n',);
          },
        },),
      ],
    },),
    describe({
      name: ideReleaseNotes.name,
      children: [
        it({
          name: 'fills every placeholder and takes each value as it is',
          fn: async function fills() {
            const notes = ideReleaseNotes({
              version: '1.2.3',
              sha: 'commit',
              runUrl: 'https://example.invalid/run',
              tag: 'ide-v1.2.3',
              repository: 'owner/repository',
              // Made-up boundary input: what sed or String.replace would read as a pattern.
              rustc: 'rustc $& 1',
            },);
            expect(notes.startsWith('Monochromatic IDE 1.2.3, a **pre-release**.',),).toBe(true,);
            expect(notes,).toContain('Built by CI from commit commit ([workflow run](https://example.invalid/run)) with rustc $& 1. Source: [ide-v1.2.3](https://github.com/owner/repository/tree/ide-v1.2.3).',);
            expect(notes,).not.toContain('@',);
            expect(notes.endsWith('sha256sum --check --ignore-missing SHA256SUMS\n```\n',),).toBe(true,);
          },
        },),
        it({
          name: 'names both compilers only when the legs differ',
          fn: async function compilers() {
            expect(compilersSentence({
              x64: 'rustc 1',
              arm64: 'rustc 1',
            },),).toBe('rustc 1',);
            expect(compilersSentence({
              x64: 'rustc 1',
              arm64: 'rustc 2',
            },),).toBe('rustc 1 (x86_64) and rustc 2 (arm64)',);
          },
        },),
      ],
    },),
    describe({
      name: systemMonitorReleaseNotes.name,
      children: [
        it({
          name: 'fills every placeholder, puts the Slint badge before Downloads, and links the untested section at the tag',
          fn: async function fills() {
            const notes = systemMonitorReleaseNotes({
              version: '1.2.3',
              sha: 'commit',
              runUrl: 'https://example.invalid/run',
              tag: 'system-monitor-v1.2.3',
              repository: 'owner/repository',
            },);
            expect(notes.startsWith('Monochromatic System Monitor 1.2.3, a **pre-release**.',),).toBe(true,);
            const badge = '[![#MadeWithSlint](https://raw.githubusercontent.com/slint-ui/slint/7577a165d15b7a097789cb7c417691ed3f8c1bcf/logo/MadeWithSlint-logo-whitebg.png)](https://slint.dev)';
            expect(notes,).toContain(badge,);
            expect(notes.indexOf(badge,),).toBeLessThan(notes.indexOf('## Downloads',),);
            expect(notes,).toContain('LGPL-3.0-or-later',);
            expect(notes,).toContain('Slint Royalty-free Desktop, Mobile, and Web Applications License, version 2.0',);
            expect(notes,).toContain('Nobody has started the ARM64 build on real hardware.',);
            expect(notes,).toContain('https://github.com/owner/repository/blob/system-monitor-v1.2.3/package/system-monitor/app/README.md#what-is-not-tested',);
            expect(notes,).not.toContain('@',);
            expect(notes.endsWith('sha256sum --check --ignore-missing SHA256SUMS\n```\n',),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: browserSelectorReleaseNotes.name,
      children: [
        it({
          name: 'fills every placeholder, names the archive and what INSTALL.txt needs, and says pre-release',
          fn: async function fills() {
            const notes = browserSelectorReleaseNotes({
              version: '1.2.3',
              sha: 'commit',
              runUrl: 'https://example.invalid/run',
              tag: 'browser-selector-v1.2.3',
              repository: 'owner/repository',
            },);
            expect(notes.startsWith('Browser Selector 1.2.3, a **pre-release**',),).toBe(true,);
            expect(notes,).toContain('Slint picker for links and local web pages on Linux',);
            expect(notes,).toContain('opens one window per request',);
            expect(notes,).toContain('browser-selector-1.2.3-linux-x64.tar.gz',);
            expect(notes,).toContain('browser-selector-1.2.3-linux-arm64.tar.gz',);
            expect(notes,).toContain('browser-selector-1.2.3-third-party-licenses.txt',);
            expect(notes,).toContain('monochromatic-browser-selector-file-pages-holder',);
            expect(notes,).toContain('monochromatic.browser-selector.desktop',);
            expect(notes,).toContain('glibc 2.39 or newer',);
            expect(notes,).toContain('libgio-2.0.so.0',);
            expect(notes,).toContain('libglib-2.0.so.0',);
            expect(notes,).toContain('libgobject-2.0.so.0',);
            expect(notes,).toContain('libsqlite3.so.0',);
            expect(notes,).toContain('libfontconfig.so.1',);
            expect(notes,).toContain('./monochromatic-browser-selector /path/to/page.html',);
            expect(notes,).toContain('three programs must stay side by side',);
            expect(notes,).toContain('gh attestation verify <file> --repo owner/repository',);
            expect(notes,).not.toContain('--licenses',);
            expect(notes,).not.toContain('@',);
            expect(notes.endsWith('sha256sum --check --ignore-missing SHA256SUMS\n```\n',),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: 'write-browser-selector-release-notes',
      children: [
        it({
          name: 'writes and prints notes.md from the run values',
          fn: async function step() {
            await using fixture = await createStepFixture();
            const env = {
              VERSION: '1.2.3',
              SHA: 'commit',
              RUN_URL: 'https://example.invalid/run',
              TAG: 'browser-selector-v1.2.3',
              REPO: 'owner/repository',
            };
            const without = await runStepProgram({
              fixture,
              program: 'write-browser-selector-release-notes.ts',
              env: {},
            },);
            expect(without.status,).toBe(1,);
            const run = await runStepProgram({
              fixture,
              program: 'write-browser-selector-release-notes.ts',
              env,
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('browser-selector-1.2.3-linux-x64.tar.gz',);
            expect(await readFile(
              join(
                fixture.checkout,
                'notes.md',
              ),
              'utf8',
            ),).toBe(run.stdout,);
          },
        },),
      ],
    },),
    describe({
      name: 'write-system-monitor-release-notes',
      children: [
        it({
          name: 'writes and prints notes.md from the run values',
          fn: async function step() {
            await using fixture = await createStepFixture();
            const env = {
              VERSION: '1.2.3',
              SHA: 'commit',
              RUN_URL: 'https://example.invalid/run',
              TAG: 'system-monitor-v1.2.3',
              REPO: 'owner/repository',
            };
            const without = await runStepProgram({
              fixture,
              program: 'write-system-monitor-release-notes.ts',
              env: {},
            },);
            expect(without.status,).toBe(1,);
            const run = await runStepProgram({
              fixture,
              program: 'write-system-monitor-release-notes.ts',
              env,
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('Nobody has started the ARM64 build on real hardware.',);
            expect(await readFile(
              join(
                fixture.checkout,
                'notes.md',
              ),
              'utf8',
            ),).toBe(run.stdout,);
          },
        },),
      ],
    },),
    describe({
      name: 'write-ide-release-notes',
      children: [
        it({
          name: 'writes and prints notes.md from the downloaded compiler lines, and fails without one',
          fn: async function step() {
            await using fixture = await createStepFixture();
            const env = {
              VERSION: '1.2.3',
              SHA: 'commit',
              RUN_URL: 'https://example.invalid/run',
              TAG: 'ide-v1.2.3',
              REPO: 'owner/repository',
            };
            await putFiles({
              fixture,
              files: { 'toolchain/rustc-x64.txt': 'rustc 1\n', },
            },);
            const without = await runStepProgram({
              fixture,
              program: 'write-ide-release-notes.ts',
              env,
            },);
            expect(without.status,).toBe(1,);
            expect(without.stderr,).toContain('::error::toolchain/rustc-arm64.txt could not be read',);
            await putFiles({
              fixture,
              files: { 'toolchain/rustc-arm64.txt': 'rustc 2\n', },
            },);
            const run = await runStepProgram({
              fixture,
              program: 'write-ide-release-notes.ts',
              env,
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('with rustc 1 (x86_64) and rustc 2 (arm64). Source:',);
            expect(await readFile(
              join(
                fixture.checkout,
                'notes.md',
              ),
              'utf8',
            ),).toBe(run.stdout,);
          },
        },),
      ],
    },),
    describe({
      name: 'create-github-pre-release',
      children: [
        it({
          name: 'prints the command of a dry run and calls gh not at all',
          fn: async function dryRun() {
            const { run, calls, } = await runCreate({
              dryRun: 'true',
              ref: 'refs/heads/ci/proof-run',
            },);
            expect(run.status,).toBe(0,);
            expect(calls,).toEqual([],);
            expect(run.stdout,).toContain(`tag: ide-v1.2.3\nassets:\n${Object.keys(FILES,)
              .join('\n',)}\nDRY RUN, would run: gh release create ide-v1.2.3 assets/`,);
            expect(run.stdout,).toContain(String.raw`--title Monochromatic\ IDE\ 1.2.3\ \(pre-release\) --notes-file notes.md`,);
          },
        },),
        it({
          name: 'prints every file of the folder in byte order, a checksums file first, in the line it prints',
          fn: async function wholeLine() {
            const { run, } = await runCreate({
              dryRun: 'true',
              files: {
                ...downloaded(),
                'assets/SHA256SUMS': 'sums\n',
              },
            },);
            const files = [
              'SHA256SUMS',
              ...Object.keys(FILES,),
            ].map(function path(name: string,) {
              return `assets/${name}`;
            },);
            expect(run.stdout,).toContain(`DRY RUN, would run: gh release create ide-v1.2.3 ${files.join(' ',)} --repo owner/repository --title Monochromatic\\ IDE\\ 1.2.3\\ \\(pre-release\\) --notes-file notes.md --target ${'0'.repeat(40,)} --prerelease\n`,);
          },
        },),
        it({
          name: 'creates the release from main with every file in one call, after asking for the tag',
          fn: async function releases() {
            const { run, calls, } = await runCreate({ dryRun: 'false', },);
            expect(run.status,).toBe(0,);
            expect(calls,).toEqual([
              [
                'api',
                'repos/owner/repository/git/ref/tags/ide-v1.2.3',
              ],
              CREATE_ARGUMENTS,
            ],);
          },
        },),
        it({
          name: 'leaves a tag that exists now alone and succeeds',
          fn: async function tagExists() {
            const { run, calls, } = await runCreate({
              dryRun: 'false',
              tagStatus: 0,
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('::notice::Tag ide-v1.2.3 exists now; leaving it alone.',);
            expect(calls.length,).toBe(1,);
          },
        },),
        it({
          name: 'refuses a real release from a branch before it asks gh anything',
          fn: async function branch() {
            const { run, calls, } = await runCreate({
              dryRun: 'false',
              ref: 'refs/heads/ci/proof-run',
            },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain('::error::A real release runs only from main, not refs/heads/ci/proof-run.',);
            expect(calls,).toEqual([],);
          },
        },),
        it({
          name: 'ends with the status of a creation that fails',
          fn: async function failedCreation() {
            const { run, } = await runCreate({
              dryRun: 'false',
              createStatus: 4,
            },);
            expect(run.status,).toBe(4,);
          },
        },),
        it({
          name: 'refuses a dry-run value that is neither true nor false, before it asks gh anything',
          fn: async function unknownDryRun() {
            const { run, calls, } = await runCreate({ dryRun: '', },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain("::error::DRY_RUN is '', not true or false",);
            expect(calls,).toEqual([],);
          },
        },),
        it({
          name: 'refuses to create a release without any file',
          fn: async function noFile() {
            const { run, calls, } = await runCreate({
              dryRun: 'true',
              files: {},
            },);
            expect(run.status,).toBe(1,);
            expect(calls,).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: shellWordAsPrintfQ.name,
      children: [
        '',
        'plain-word_1.2.3/x',
        'Monochromatic IDE 1.2.3 (pre-release)',
        '#comment',
        'a#b',
        '~home',
        'a~b',
        'a:~b',
        'a=~b',
        'a,b;c&d|e<f>g',
        '$(command) `backtick` $variable',
        String.raw`quote's "double" back\slash`,
        'glob*?[x]{y}!^',
        'line\nbreak',
        'tab\there\r',
        'escape\u001Bbell\u0007delete\u007Fother\u0001',
        'quote\' and\nline',
        'ünïcode ✓',
      ].map(function likeBash(word: string,) {
        return it({
          name: `writes ${JSON.stringify(word,)} as bash does`,
          fn: async function compares() {
            await using fixture = await createStepFixture();
            const bash = await fixture.run({
              command: [
                'bash',
                '-c',
                'printf %q "$1"',
                'bash',
                word,
              ],
              env: { LC_ALL: 'C.UTF-8', },
            },);
            expect(shellWordAsPrintfQ(word,),).toBe(bash.stdout,);
          },
        },);
      },),
    },),
    describe({
      name: 'every printable ASCII character',
      children: [
        it({
          name: 'is written as bash writes it, alone and at the start, the middle and the end of a word',
          fn: async function everyPrintable() {
            await using fixture = await createStepFixture();
            const words = Array.from(
              { length: PRINTABLE_ASCII_COUNT, },
              function characterAt(
                _unused: unknown,
                index: number,
              ) {
                return String.fromCodePoint(FIRST_PRINTABLE_CODE + index,);
              },
            )
              .flatMap(function placed(character: string,) {
                return [
                  character,
                  `${character}a`,
                  `a${character}b`,
                  `a${character}`,
                ];
              },);
            const bash = await fixture.run({
              command: [
                'bash',
                '-c',
                String.raw`for word in "$@"; do printf "%q\n" "$word"; done`,
                'bash',
                ...words,
              ],
              env: { LC_ALL: 'C.UTF-8', },
            },);
            expect(words.map(function quoted(word: string,) {
              return shellWordAsPrintfQ(word,);
            },),).toEqual(bash.stdout
              .split('\n',)
              .slice(
              0,
              words.length,
              ),);
          },
        },),
      ],
    },),
  ],
},);
