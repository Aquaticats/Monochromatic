/**
 Checks that each of the four shadow tools' `release.wait` target requires what its release actually holds: the four
 Linux archives (gnu and static musl on x86_64 and aarch64), the checksums file, and for chromapm the macOS arm64 archive
 its release adds beside them.

 The shared wait command's default asset list names only the two gnu archives, so a target that leaves the list alone
 reports `PUBLISHED` for a release that never received a static musl archive or its checksums file. The four targets are
 therefore the only place that requires those assets for these crates, and the option that does it is one long argument
 list per file, easy to shorten by accident.

 The check reads the shipped `BUILD` files as text, because that is what Pants reads, and asserts the exact
 `--asset-template` values rather than that a name appears somewhere in the line. It runs no Pants, no node task and no
 network.

 @module
 */

import { readFile, } from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region The targets under test and the assets they must require

/**
 Target name of each shadow package's release wait task.
 */
const WAIT_TARGET_NAME = 'release.wait';

/**
 The four tools whose releases carry the Linux archives, as their package directories are named.
 */
const SHADOW_PACKAGES: readonly string[] = [
  'cargo-shadow',
  'chromapm',
  'pnpm-shadow',
  'search-shadow',
];

/**
 The Linux targets `cargo-publish.yml` builds an archive for and a release of these crates holds, as each archive's name
 carries them.

 `package/crate-release/cli/releasable-crates.json` lists the same four as the builds of every shadow release, which
 `cargo-publish.yml` builds and whose checksums file requires each of them.
 */
const LINUX_TARGETS: readonly string[] = [
  'x86_64-unknown-linux-gnu',
  'aarch64-unknown-linux-gnu',
  'x86_64-unknown-linux-musl',
  'aarch64-unknown-linux-musl',
];

/**
 Template of the checksums asset, which the release workflow writes beside the archives and which every one of these
 targets must require too.
 */
const CHECKSUMS_TEMPLATE = '{crate}-{version}-sha256sums.txt';

/**
 The macOS arm64 target `chromapm` releases an archive for, built on GitHub's arm64 macOS runner.
 */
const MACOS_TARGET = 'aarch64-apple-darwin';

/**
 The `--asset-template` values every one of the four targets must pass, in the order a report lists them.
 */
const EXPECTED_ASSET_TEMPLATES: readonly string[] = [
  ...LINUX_TARGETS.map(function archiveTemplate(target,) {
    return `{crate}-{version}-${target}.tar.gz`;
  },),
  CHECKSUMS_TEMPLATE,
];

/**
 The `--asset-template` values one package's target must pass: the four Linux archives and the checksums file, plus for
 `chromapm` the macOS arm64 archive its release carries beside them.
 */
function expectedAssetTemplatesFor(packageName: string,): readonly string[] {
  if (packageName !== 'chromapm')
    return EXPECTED_ASSET_TEMPLATES;
  return [
    ...EXPECTED_ASSET_TEMPLATES.slice(0, -1,),
    `{crate}-{version}-${MACOS_TARGET}.tar.gz`,
    CHECKSUMS_TEMPLATE,
  ];
}

//endregion

//region Reading a target out of a BUILD file

/**
 One shadow package's `BUILD` file and the words of the command its `release.wait` target runs.
 */
type ShadowWaitTask = {
  readonly packageName: string;
  readonly words: readonly string[];
};

/**
 Reads the command words of the `release.wait` target from one package `BUILD` file.

 The target passes the caller's own arguments on through a final `"$@"`, which is left out here.
 Single quotes keep the braces of a template from the shell and are no part of the word.

 @param packageName - the shadow package the file belongs to

 @param text - the `BUILD` file

 @returns the words after `exec`, or none when the file holds no such target with a command
 */
function waitTargetOf({ packageName, text, }: { readonly packageName: string; readonly text: string; },): ShadowWaitTask {
  /**
   The target file's lines.
   */
  const lines = text.split('\n',).map(function trimmed(line,) {
    return line.trim();
  },);
  /**
   The line that names the target.
   */
  const nameLine = lines.indexOf(`name="${WAIT_TARGET_NAME}",`,);
  if (nameLine === (-1)) return { packageName, words: [], };
  /**
   The target's lines after its name, up to its closing parenthesis.
   */
  const block = lines.slice(nameLine, lines.indexOf(')', nameLine,),);
  /**
   The line that holds the command.
   */
  const commandLine = block.find(function holdsCommand(line,) {
    return line.startsWith('command=',);
  },);
  if (commandLine === undefined) return { packageName, words: [], };
  /**
   The command as the shell receives it: the quoted text without the comma that ends the line.
   */
  const command = JSON.parse(commandLine.slice('command='.length, -1,),) as string;
  return {
    packageName,
    words: command.split(' ',)
      .filter(function isOwnWord(word,) {
        return (word !== 'exec') && (word !== '"$@"');
      },)
      .map(function withoutQuotes(word,) {
        return word.replaceAll("'", '',);
      },),
  };
}

/**
 The values of `--asset-template` in a target's words, in order.

 @param words - the target's words

 @returns one entry per occurrence, whether written as a pair or with an `=` sign

 @throws Error when `--asset-template` is the last word, which gives it no value
 */
function assetTemplatesOf(words: readonly string[],): readonly string[] {
  const templates: string[] = [];
  for (const [index, word,] of words.entries()) {
    if (word === '--asset-template') {
      const value = words[index + 1];
      if (value === undefined) throw new Error('--asset-template is the last word of the argument list',);
      templates.push(value,);
      continue;
    }
    if (word.startsWith('--asset-template=',)) {
      templates.push(word.slice('--asset-template='.length,),);
    }
  }
  return templates;
}

/**
 The four targets, read from the files that ship them.
 */
const SHADOW_WAIT_TASKS: readonly ShadowWaitTask[] = await Promise.all(SHADOW_PACKAGES.map(async function readTask(packageName,) {
  const text = await readFile(
    new URL(`../../../../package/${packageName}/cli/BUILD`, import.meta.url,),
    'utf8',
  );
  return waitTargetOf({ packageName, text, },);
},),);

//endregion

await describe({
  name: 'shadow release.wait targets',
  children: [
    it({
      name: 'are found in all four target files, so a target that lost its argument list cannot pass the checks below',
      fn: async function findsEveryTask() {
        const missing = SHADOW_WAIT_TASKS.filter(function hasNoWords(task,) {
          return task.words.length === 0;
        },).map(function name(task,) {
          return task.packageName;
        },);
        expect(missing,).toEqual([],);
      },
    },),
    it({
      name: 'start with the shared await command for their own crate, so the options read below are the ones it receives',
      fn: async function runsTheAwaitCommand() {
        const wrong = SHADOW_WAIT_TASKS.filter(function namesAnotherCrate(task,) {
          const expected = [
            'node',
            '../../crate-release/cli/bin/await-release.ts',
            '--crate',
            `monochromatic-${task.packageName}`,
          ];
          return expected.some(function differs(word, index,) {
            return task.words[index] !== word;
          },);
        },).map(function nameTask(task,) {
          return `${task.packageName}: ${task.words.join(' ',)}`;
        },);
        expect(wrong,).toEqual([],);
      },
    },),
    it({
      name: 'require the four Linux archives, chromapm\'s macOS archive and the checksums file, which the shared defaults do not',
      fn: async function requiresEveryAsset() {
        const short = SHADOW_WAIT_TASKS.filter(function lacks(task,) {
          const templates = assetTemplatesOf(task.words,);
          const expected = expectedAssetTemplatesFor(task.packageName,);
          return (templates.length !== expected.length)
            || templates.some(function differs(template, index,) {
              return template !== expected[index];
            },);
        },).map(function nameTask(task,) {
          return `${task.packageName}: ${assetTemplatesOf(task.words,)
            .join(', ')}`;
        },);
        expect(short,).toEqual([],);
      },
    },),
  ],
},);
