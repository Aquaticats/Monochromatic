#!/usr/bin/env node
/**
 Run the scanner's fuzz targets from the sidecar's command line.

 The `smoke` mode runs every target once for a short budget; the `run` mode runs the target and words forwarded by the
 Pants `run` task. Both work in a disposable folder under the account's cache, on a copy of the committed seeds, so no
 run writes or removes a file Pants lists.

 @module
 */

import { execFileSync } from 'node:child_process';
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  rmSync,
} from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';

//region Arguments

/**
 Target names `cargo fuzz list` prints for this sidecar.

 @returns the target names

 @example
 ```ts
 const targets = fuzzTargets();
 ```
 */
function fuzzTargets(): readonly string[] {
  return execFileSync(
    'cargo',
    [
      'fuzz',
      'list',
      '--fuzz-dir',
      '.',
    ],
    { encoding: 'utf8', },
  )
    .split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .filter(function nonEmpty(line: string,): boolean {
      return line !== '';
    },);
}

/**
 Forwarded words from the Pants `run` wrapper.

 @returns the forwarded words, none when the variable is absent or malformed

 @example
 ```ts
 const words = forwardedWords();
 ```
 */
function forwardedWords(): readonly string[] {
  /**
   Decoded JSON value of the wrapper's positional array.
   */
  const decoded: unknown = JSON.parse(process.env.usage_args_json ?? '[]',);
  if (!Array.isArray(decoded,)) return [];
  return decoded.filter(function isWord(word: unknown,): word is string {
    return typeof word === 'string';
  },);
}

//endregion Arguments

//region Work folder

/**
 Make one run's disposable work folder under the account's cache.

 @param kind - mode name that appears in the folder name

 @returns the absolute work folder path

 @example
 ```ts
 const work = makeWorkFolder('smoke');
 ```
 */
function makeWorkFolder(kind: string,): string {
  /**
   Parent folder of the repository's disposable fuzz work folders.
   */
  const parent = join(
    homedir(),
    '.cache',
    'monochromatic-dev',
  );
  mkdirSync(parent, { recursive: true, },);
  return mkdtempSync(join(
    parent,
    `forbidden-strings-fuzz-${kind}-`,
  ),);
}

/**
 Copy one target's committed seeds into a fresh corpus inside the work folder.

 Only one corpus directory is passed to libFuzzer: with two, this libFuzzer also wrote newly discovered units into the
 second one, which polluted the committed seed directory.

 @param work - the run's work folder

 @param target - fuzz target name

 @returns the corpus directory inside the work folder

 @example
 ```ts
 const corpus = corpusCopyInWorkFolder({ work, target: 'fuzz_embedding' });
 ```
 */
function corpusCopyInWorkFolder({
  work,
  target,
}: {
  readonly work: string;
  readonly target: string;
},): string {
  /**
   Corpus directory inside the work folder, the only corpus directory libFuzzer sees.
   */
  const corpus = join(
    work,
    'corpus',
    target,
  );
  mkdirSync(corpus, { recursive: true, },);
  /**
   Committed seed directory of the target, relative to the sidecar.
   */
  const seedDir = `seed/${target}`;
  if (existsSync(seedDir,)) {
    for (const entry of readdirSync(seedDir,)) {
      copyFileSync(
        join(
          seedDir,
          entry,
        ),
        join(
          corpus,
          entry,
        ),
      );
    }
  }
  return corpus;
}

//endregion Work folder

//region Running

/**
 Run one target with its corpus or replay inputs and libFuzzer flags, keeping crash artifacts in the work folder.

 @param work - the run's work folder

 @param target - fuzz target name

 @param inputs - corpus directories or replay files passed before `--`

 @param flags - libFuzzer flags passed after `--`

 @example
 ```ts
 runFuzz({ work, target: 'fuzz_embedding', inputs: ['/cache/corpus/fuzz_embedding'], flags: [] });
 ```
 */
function runFuzz({
  work,
  target,
  inputs,
  flags,
}: {
  readonly work: string;
  readonly target: string;
  readonly inputs: readonly string[];
  readonly flags: readonly string[];
},): void {
  /**
   Directory where libFuzzer writes a crash reproducer, inside the work folder.
   */
  const artifacts = join(
    work,
    'artifacts',
    target,
  );
  mkdirSync(artifacts, { recursive: true, },);
  execFileSync(
    'cargo',
    [
      'fuzz',
      'run',
      '--fuzz-dir',
      '.',
      target,
      '--sanitizer',
      'address',
      '--target',
      'x86_64-unknown-linux-gnu',
      ...inputs,
      '--',
      `-artifact_prefix=${artifacts}/`,
      ...flags,
    ],
    { stdio: 'inherit', },
  );
}

/**
 Run every target in the smoke mode.

 @param work - the run's work folder

 @example
 ```ts
 smoke('/cache/work');
 ```
 */
function smoke(work: string,): void {
  for (const target of fuzzTargets()) {
    console.log(`--- ${target} ---`,);
    // The corpus is a copy inside the work folder, so libFuzzer's writes and
    // removals never touch seed/<target> or a corpus/ folder Pants lists.
    runFuzz({
      work,
      target,
      inputs: [corpusCopyInWorkFolder({ work, target, }),],
      flags: [
        '-max_total_time=30',
        '-rss_limit_mb=2048',
        '-dict=dictionary/forbidden-strings.dict',
      ],
    },);
  }
}

/**
 Run one target with the Pants `run` task's forwarded arguments.

 @param work - the run's work folder

 @example
 ```ts
 runOne('/cache/work');
 ```
 */
function runOne(work: string,): void {
  /**
   Words forwarded after the required target argument.
   */
  const forwarded = forwardedWords();
  /**
   Target name, from the wrapper or the first forwarded word.
   */
  const target = process.env.usage_target ?? forwarded[0] ?? '';
  // A help request arrives as the first forwarded word instead of a target name.
  // Print this task's usage and make no corpus or seed target for it.
  if ((process.env.usage_target === undefined) && target.startsWith('-',)) {
    console.error(`run: ${target} was forwarded as the fuzz target, which takes a target name; printing this task help`,);
    console.error('usage: run <target> [libFuzzer flags] [inputs]',);
    process.exit(0,);
  }
  if (target === '') throw new Error('run needs a target name: pass one after --',);
  /**
   Words after the target when the wrapper did not name it separately.
   */
  const extras = process.env.usage_target === undefined ? forwarded.slice(1,) : forwarded;
  /**
   LibFuzzer flags among the forwarded words.
   */
  const flags = extras.filter(function isFlag(part: string,): boolean {
    return part.startsWith('-',);
  },);
  /**
   Replay input paths among the forwarded words.
   */
  const replays = extras.filter(function isReplay(part: string,): boolean {
    return !part.startsWith('-',);
  },);
  runFuzz({
    work,
    target,
    inputs: replays.length === 0
      ? [corpusCopyInWorkFolder({ work, target, }),]
      : replays,
    flags: [
      '-dict=dictionary/forbidden-strings.dict',
      ...flags,
    ],
  },);
}

/**
 Run one mode in a work folder that is removed when it succeeds and kept with its path printed when it fails.

 @param kind - mode name that appears in the work folder name

 @param body - what the mode does with the work folder

 @example
 ```ts
 await inWorkFolder('smoke', smoke);
 ```
 */
function inWorkFolder({
  kind,
  body,
}: {
  readonly kind: string;
  readonly body: (work: string,) => void;
},): void {
  /**
   The run's disposable work folder.
   */
  const work = makeWorkFolder(kind,);
  try {
    body(work,);
  }
  catch (error) {
    console.error(`fuzz work folder kept for diagnosis: ${work}`,);
    throw error;
  }
  rmSync(work, {
    recursive: true,
    force: true,
  },);
}

//endregion Running

//region Entry point

/**
 Mode word after the script path.
 */
const mode = process.argv[2] ?? '';
if (mode === 'smoke') inWorkFolder({ kind: 'smoke', body: smoke, },);
else if (mode === 'run') inWorkFolder({ kind: 'run', body: runOne, },);
else throw new Error(`fuzz-run takes smoke or run, not ${JSON.stringify(mode)}`,);

//endregion Entry point
