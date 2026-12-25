#!/usr/bin/env node
/**
 Run the scanner's fuzz targets from the sidecar's command line.

 The `smoke` mode runs every target once for a short budget; the `run` mode runs the target and words forwarded by the
 Pants `run` task.

 @module
 */

import { execFileSync } from 'node:child_process';
import { mkdirSync } from 'node:fs';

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

//region Running

/**
 Run one target with its corpus directories and libFuzzer flags.

 @param target - fuzz target name

 @param inputs - corpus directories or replay files passed before `--`

 @param flags - libFuzzer flags passed after `--`

 @example
 ```ts
 runFuzz({ target: 'fuzz_embedding', inputs: ['corpus/fuzz_embedding'], flags: [] });
 ```
 */
function runFuzz({
  target,
  inputs,
  flags,
}: {
  readonly target: string;
  readonly inputs: readonly string[];
  readonly flags: readonly string[];
},): void {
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
      ...flags,
    ],
    { stdio: 'inherit', },
  );
}

/**
 Run every target in the smoke mode.

 @example
 ```ts
 smoke();
 ```
 */
function smoke(): void {
  for (const target of fuzzTargets()) {
    console.log(`--- ${target} ---`,);
    // Dual corpus: gitignored scratch first (libFuzzer writes new discoveries
    // only to the first dir), committed seed/<target> second (read-only in
    // practice). Explicit corpus positionals replace cargo-fuzz's default
    // corpus/<target>, and cargo-fuzz only auto-creates the default, so both
    // dirs are created here before the run.
    mkdirSync(`corpus/${target}`, { recursive: true, },);
    mkdirSync(`seed/${target}`, { recursive: true, },);
    runFuzz({
      target,
      inputs: [
        `corpus/${target}`,
        `seed/${target}`,
      ],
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

 @example
 ```ts
 runOne();
 ```
 */
function runOne(): void {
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
  /**
   Corpus directories passed when no replay input is named.
   */
  const corpusDirs = [
    `corpus/${target}`,
    `seed/${target}`,
  ];
  if (replays.length === 0) {
    for (const dir of corpusDirs) mkdirSync(dir, { recursive: true, },);
  }
  runFuzz({
    target,
    inputs: replays.length === 0 ? corpusDirs : replays,
    flags: [
      '-dict=dictionary/forbidden-strings.dict',
      ...flags,
    ],
  },);
}

//endregion Running

//region Entry point

/**
 Mode word after the script path.
 */
const mode = process.argv[2] ?? '';
if (mode === 'smoke') smoke();
else if (mode === 'run') runOne();
else throw new Error(`fuzz-run takes smoke or run, not ${JSON.stringify(mode)}`,);

//endregion Entry point
