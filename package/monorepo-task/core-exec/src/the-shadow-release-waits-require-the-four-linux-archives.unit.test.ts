/**
 Checks that each of the four shadow tools' `release:wait` task requires what its release actually holds: the four Linux
 archives (gnu and static musl on x86_64 and aarch64) and the checksums file.

 The shared wait command's default asset list names only the two gnu archives, so a task that leaves the list alone
 reports `PUBLISHED` for a release that never received a static musl archive or its checksums file. The four tasks are
 therefore the only place that requires those assets for these crates, and the option that does it is one long run line
 per file, easy to shorten by accident.

 The check reads the shipped task files as text, because that is what mise reads, and asserts the exact `--asset-template`
 values rather than that a name appears somewhere in the line. It runs no mise, no node task and no network.

 @module
 */

import { readFile, } from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region The tasks under test and the assets they must require

/**
 Header of the task table whose run line is checked, as each package's `mise.toml` declares it.
 */
const WAIT_TASK_HEADER = '[tasks."release:wait"]';

/**
 The four shadow tools whose releases carry the Linux archives, as their package directories are named.
 */
const SHADOW_PACKAGES: readonly string[] = [
  'cargo-shadow',
  'mpm-shadow',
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
 tasks must require too.
 */
const CHECKSUMS_TEMPLATE = '{crate}-{version}-sha256sums.txt';

/**
 The `--asset-template` values every one of the four tasks must pass, in the order a report lists them.
 */
const EXPECTED_ASSET_TEMPLATES: readonly string[] = [
  ...LINUX_TARGETS.map(function archiveTemplate(target,) {
    return `{crate}-{version}-${target}.tar.gz`;
  },),
  CHECKSUMS_TEMPLATE,
];

//endregion

//region Reading a run line out of a task file

/**
 Read the text of the TOML basic string that starts on a line, applying a multiline string's line-ending backslashes.

 @param options - the file's lines and the index of the line that holds the string

 @returns the string's text

 @throws Error when the line does not start a basic string, or a multiline string never closes
 */
function basicStringAt({ lines, at, }: {
  readonly lines: readonly string[];
  readonly at: number;
},): string {
  const line = lines[at];
  if (line === undefined) throw new Error(`line ${String(at + 1)} is past the end of the file`,);
  const first = line.slice('run = '.length,);
  if (first.startsWith('"""',)) {
    const parts: string[] = [];
    let rest = first.slice(3,);
    let index = at;
    for (;;) {
      const closes = rest.endsWith('"""',);
      parts.push(closes ? rest.slice(0, -3,) : rest,);
      if (closes) break;
      index += 1;
      const next = lines[index];
      if (next === undefined) throw new Error(`the multiline string at line ${String(at + 1)} never closes`,);
      rest = next;
    }
    let text = '';
    for (const [position, part,] of parts.entries()) {
      if (position === 0) text = part;
      // TOML drops a line-ending backslash, the newline and the next line's indentation.
      else if (text.endsWith('\\',)) text = text.slice(0, -1,) + part.trimStart();
      else text = `${text}\n${part}`;
    }
    return text.trim();
  }
  if ((first.length >= 2) && first.endsWith('"',)) return first.slice(1, -1,);
  throw new Error(`line ${String(at + 1)} does not start a TOML basic string: ${line}`,);
}

/**
 Split a run line into words the way mise does for a task without a shell: whitespace separates words and single or
 double quotes group them.

 @param text - the run string

 @returns the words in order
 */
function wordsOf(text: string,): readonly string[] {
  const words: string[] = [];
  let current = '';
  // Empty means no quote is open; a run line never opens an empty quoted word.
  let quote = '';
  for (const character of text) {
    if (quote !== '') {
      if (character === quote) quote = '';
      else current += character;
      continue;
    }
    if ((character === "'") || (character === '"')) {
      quote = character;
      continue;
    }
    if (character.trim() === '') {
      if (current !== '') {
        words.push(current,);
        current = '';
      }
      continue;
    }
    current += character;
  }
  if (current !== '') words.push(current,);
  return words;
}

/**
 Read the words of one task file's `release:wait` run line.

 @param text - the task file's text

 @returns the words, empty when the file declares no such task or the task has no run line

 @throws Error when a run line is present but is not a TOML basic string this reader can read
 */
function waitRunWords(text: string,): readonly string[] {
  const lines = text.split('\n',);
  const headerAt = lines.indexOf(WAIT_TASK_HEADER,);
  if (headerAt === (-1)) return [];
  for (let at = headerAt + 1; at < lines.length; at += 1) {
    const line = lines[at];
    if (line === undefined) return [];
    // A line at the file's own left margin opens the next table, which ends this task's.
    if (line.startsWith('[',)) return [];
    if (line.startsWith('run = "',)) return wordsOf(basicStringAt({ lines, at, },),);
  }
  return [];
}

/**
 The values of `--asset-template` in a task's words, in order.

 @param words - the task's words

 @returns one entry per occurrence, whether written as a pair or with an `=` sign

 @throws Error when `--asset-template` is the last word, which gives it no value
 */
function assetTemplatesOf(words: readonly string[],): readonly string[] {
  const templates: string[] = [];
  for (const [index, word,] of words.entries()) {
    if (word === '--asset-template') {
      const value = words[index + 1];
      if (value === undefined) throw new Error('--asset-template is the last word of the run line',);
      templates.push(value,);
      continue;
    }
    if (word.startsWith('--asset-template=',)) {
      templates.push(word.slice('--asset-template='.length,),);
    }
  }
  return templates;
}

//endregion

//region The four tasks

/**
 One shadow package's task file and the words its `release:wait` task runs.
 */
type ShadowWaitTask = {
  readonly packageName: string;
  readonly words: readonly string[];
};

/**
 The four tasks, read from the files that ship them.
 */
const SHADOW_WAIT_TASKS: readonly ShadowWaitTask[] = await Promise.all(SHADOW_PACKAGES.map(async function readTask(packageName,) {
  const text = await readFile(
    new URL(`../../../../package/${packageName}/cli/mise.toml`, import.meta.url,),
    'utf8',
  );
  return { packageName, words: waitRunWords(text,), };
},),);

//endregion

await describe({
  name: 'shadow release:wait tasks',
  children: [
    it({
      name: 'are found in all four task files, so a task that lost its run line cannot pass the checks below',
      fn: async function findsEveryTask() {
        const missing = SHADOW_WAIT_TASKS.filter(function hasNoRun(task,) {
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
      name: 'require the four Linux archives and the checksums file, which the shared defaults do not',
      fn: async function requiresEveryAsset() {
        const short = SHADOW_WAIT_TASKS.filter(function lacks(task,) {
          const templates = assetTemplatesOf(task.words,);
          return (templates.length !== EXPECTED_ASSET_TEMPLATES.length)
            || templates.some(function differs(template, index,) {
              return template !== EXPECTED_ASSET_TEMPLATES[index];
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
