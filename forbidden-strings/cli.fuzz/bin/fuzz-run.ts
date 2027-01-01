#!/usr/bin/env node
/**
 Run the scanner's fuzz targets from the sidecar's command line.

 The `smoke` mode runs every target once for a short budget; the `run` mode runs the target and words forwarded by the
 Pants `run` task. Both work in a disposable folder under the account's cache, on a copy of the committed seeds, so no
 run writes or removes a file Pants lists.

 @module
 */

import {
  execFile,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  copyFile,
  mkdir,
  mkdtemp,
  readdir,
  rm,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { promisify, } from 'node:util';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 The generic `promisify(execFile)` form trips `strict-void-return`;
 see `doc/troubleshooting/oxlint-promisify-void-return.md`.
 */
const promisifyExecFile: (original: typeof execFile,) => typeof execFile.__promisify__ = promisify;

/**
 `execFile` with a promise result, which never goes through a shell.
 */
const executeFile = promisifyExecFile(execFile,);

//region Arguments

/**
 Target names `cargo fuzz list` prints for this sidecar.

 @returns the target names

 @example
 ```ts
 const targets = await fuzzTargets();
 ```
 */
async function fuzzTargets(): Promise<readonly string[]> {
  /**
   What `cargo fuzz list` printed, one target name on each line.
   */
  const { stdout, } = await executeFile(
    'cargo',
    [
      'fuzz',
      'list',
      '--fuzz-dir',
      '.',
    ],
    { encoding: 'utf8', },
  );
  return stdout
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
   The wrapper's positional array as JSON.
   */
  const { usage_args_json: wordsAsJson = '[]', } = process.env;
  /**
   Decoded JSON value of the wrapper's positional array.
   */
  const decoded: unknown = JSON.parse(wordsAsJson,);
  if (!Array.isArray(decoded,)) return [];
  return decoded.filter(function isWord(word: unknown,): word is string {
    return (typeof word) === 'string';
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
 const work = await makeWorkFolder('smoke');
 ```
 */
async function makeWorkFolder(kind: string,): Promise<string> {
  /**
   Parent folder of the repository's disposable fuzz work folders.
   */
  const parent = join(
    homedir(),
    '.cache',
    'monochromatic-dev',
  );
  await mkdir(
    parent,
    { recursive: true, },
  );
  return await mkdtemp(join(
    parent,
    `forbidden-strings-fuzz-${kind}-`,
  ),);
}

/**
 The names of one target's committed seeds.

 @param seedDir - seed directory of the target, relative to the sidecar

 @returns the file names, none for a target with no committed seeds

 @throws Error when the directory exists and cannot be read

 @example
 ```ts
 const names = await seedNamesIn('seed/fuzz_embedding');
 ```
 */
async function seedNamesIn(seedDir: string,): Promise<readonly string[]> {
  try {
    return await readdir(seedDir,);
  }
  catch (error) {
    if ((!Error.isError(error,)) || (!('code' in error))) throw error;
    if (error.code !== 'ENOENT') throw error;
    console.error(`the fuzzer starts without committed seeds: ${error.message}`,);
    return [];
  }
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
 const corpus = await corpusCopyInWorkFolder({ work, target: 'fuzz_embedding' });
 ```
 */
async function corpusCopyInWorkFolder({
  work,
  target,
}: {
  readonly work: string;
  readonly target: string;
},): Promise<string> {
  /**
   Corpus directory inside the work folder, the only corpus directory libFuzzer sees.
   */
  const corpus = join(
    work,
    'corpus',
    target,
  );
  await mkdir(
    corpus,
    { recursive: true, },
  );
  /**
   Committed seed directory of the target, relative to the sidecar.
   */
  const seedDir = `seed/${target}`;
  /**
   File names of the committed seeds.
   */
  const names = await seedNamesIn(seedDir,);
  await Promise.all(names.map(async function copySeed(name: string,): Promise<void> {
    await copyFile(
      join(
        seedDir,
        name,
      ),
      join(
        corpus,
        name,
      ),
    );
  },),);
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

 @throws Error when the fuzzer cannot start or ends with anything but success

 @example
 ```ts
 await runFuzz({ work, target: 'fuzz_embedding', inputs: ['/cache/corpus/fuzz_embedding'], flags: [] });
 ```
 */
async function runFuzz({
  work,
  target,
  inputs,
  flags,
}: {
  readonly work: string;
  readonly target: string;
  readonly inputs: readonly string[];
  readonly flags: readonly string[];
},): Promise<void> {
  /**
   Directory where libFuzzer writes a crash reproducer, inside the work folder.
   */
  const artifacts = join(
    work,
    'artifacts',
    target,
  );
  await mkdir(
    artifacts,
    { recursive: true, },
  );
  /**
   The fuzzer, printing where this program prints.
   */
  const fuzzer = spawn(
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
  await once(
    fuzzer,
    'close',
  );
  /**
   Exit status and ending signal, one of them null.
   */
  const {
    exitCode,
    signalCode,
  } = fuzzer;
  if (exitCode !== 0) throw new Error(`cargo fuzz run ${target} ended with ${String(exitCode ?? signalCode,)}`,);
}

/**
 Run every target in the smoke mode.

 @param work - the run's work folder

 @example
 ```ts
 await smoke('/cache/work');
 ```
 */
async function smoke(work: string,): Promise<void> {
  /* oxlint-disable eslint/no-await-in-loop -- each target takes the whole machine for its budget, so they run in turn. */
  for (const target of await fuzzTargets()) {
    console.log(`--- ${target} ---`,);
    // The corpus is a copy inside the work folder, so libFuzzer's writes and
    // removals never touch seed/<target> or a corpus/ folder Pants lists.
    await runFuzz({
      work,
      target,
      inputs: [
        await corpusCopyInWorkFolder({
          work,
          target,
        },),
      ],
      flags: [
        '-max_total_time=30',
        '-rss_limit_mb=2048',
        '-dict=dictionary/forbidden-strings.dict',
      ],
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Run one target with the Pants `run` task's forwarded arguments.

 @param work - the run's work folder

 @example
 ```ts
 await runOne('/cache/work');
 ```
 */
async function runOne(work: string,): Promise<void> {
  /**
   Words forwarded after the required target argument.
   */
  const forwarded = forwardedWords();
  /**
   Target name the wrapper gave on its own, absent when it forwarded every word.
   */
  const { usage_target: namedTarget, } = process.env;
  /**
   First forwarded word, which names the target when the wrapper did not.
   */
  const [firstWord = '',] = forwarded;
  /**
   Target name, from the wrapper or the first forwarded word.
   */
  const target = namedTarget ?? firstWord;
  // A help request arrives as the first forwarded word instead of a target name.
  // Print this task's usage and make no corpus or seed target for it.
  if ((namedTarget === undefined) && target.startsWith('-',)) {
    console.error(`run: ${target} was forwarded as the fuzz target, which takes a target name; printing this task help`,);
    console.error('usage: run <target> [libFuzzer flags] [inputs]',);
    return;
  }
  if (target === '') throw new Error('run needs a target name: pass one after --',);
  /**
   Words after the target when the wrapper did not name it separately.
   */
  const extras = (namedTarget === undefined) ? forwarded.slice(1,) : forwarded;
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
  await runFuzz({
    work,
    target,
    inputs: (replays.length === 0)
      ? [
        await corpusCopyInWorkFolder({
          work,
          target,
        },),
      ]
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
 await inWorkFolder({ kind: 'smoke', body: smoke });
 ```
 */
async function inWorkFolder({
  kind,
  body,
}: {
  readonly kind: string;
  readonly body: (work: string,) => Promise<void>;
},): Promise<void> {
  /**
   The run's disposable work folder.
   */
  const work = await makeWorkFolder(kind,);
  try {
    await body(work,);
  }
  catch (error) {
    console.error(`fuzz work folder kept for diagnosis: ${work}`,);
    throw error;
  }
  await rm(
    work,
    {
      recursive: true,
      force: true,
    },
  );
}

//endregion Running

//region Entry point

/**
 Mode word after the script path.
 */
const mode = process.argv[2] ?? '';
if (mode === 'smoke') await inWorkFolder({
  kind: 'smoke',
  body: smoke,
},);
else if (mode === 'run') await inWorkFolder({
  kind: 'run',
  body: runOne,
},);
else throw new Error(`fuzz-run takes smoke or run, not ${JSON.stringify(mode)}`,);

//endregion Entry point
