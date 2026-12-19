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

 `.github/workflows/cargo-publish.yml` names the same four in the checksums step of every shadow release.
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
 One shadow package's `BUILD` file and the runnable and words its `release.wait` target runs.
 */
type ShadowWaitTask = {
  readonly packageName: string;
  readonly runnable: string;
  readonly words: readonly string[];
};

/**
 Quoted strings in one text slice, in order.
 */
function quotedStringsIn(text: string,): readonly string[] {
  const values: string[] = [];
  let at = 0;
  while (at < text.length) {
    const start = text.indexOf('"', at,);
    if (start === (-1)) break;
    const end = text.indexOf('"', start + 1,);
    if (end === (-1)) break;
    values.push(text.slice(start + 1, end,),);
    at = end + 1;
  }
  return values;
}

/**
 Reads the `release.wait` target's runnable and argument words from one package `BUILD` file.
 */
function waitTargetOf({ packageName, text, }: { readonly packageName: string; readonly text: string; },): ShadowWaitTask {
  const openMarker = 'adhoc_tool(';
  const closeMarker = '\n)';
  for (let from = 0; from < text.length;) {
    const open = text.indexOf(openMarker, from,);
    if (open === (-1)) break;
    const close = text.indexOf(closeMarker, open + openMarker.length,);
    if (close === (-1)) break;
    const block = text.slice(open, close + closeMarker.length,);
    const lines = block.split('\n',);
    let name = '';
    let runnable = '';
    for (const line of lines) {
      const trimmed = line.trim();
      if (trimmed.startsWith('name="',)) name = trimmed.slice('name="'.length, -2,);
      else if (trimmed.startsWith('runnable="',)) runnable = trimmed.slice('runnable="'.length, -2,);
    }
    if (name === WAIT_TARGET_NAME) {
      let words: readonly string[] = [];
      const argsAt = block.indexOf('args=[',);
      if (argsAt !== (-1)) {
        const listStart = argsAt + 'args=['.length;
        const listEnd = block.indexOf(']', listStart,);
        if (listEnd !== (-1)) words = quotedStringsIn(block.slice(listStart, listEnd,),);
      }
      return { packageName, runnable, words, };
    }
    from = close + closeMarker.length;
  }
  return { packageName, runnable: '', words: [], };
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
            '../../crate-release/cli/bin/await-release.ts',
            '--crate',
            `monochromatic-${task.packageName}`,
          ];
          return (task.runnable !== '//:node')
            || expected.some(function differs(word, index,) {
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
