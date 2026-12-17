// widening_flag_pairs.ripgrep.ts
// Ripgrep runs, version reading, help checking and the real rg lookup for
// `measure_the_widening_flag_pairs.ts`.

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { realpath, } from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  FLAGS_THAT_MENTION_IGNORING_AND_ARE_NOT_ABOUT_THE_WALK,
  HELP_EVIDENCE,
  MAX_OUTPUT_BYTES,
  RIPGREP_ARGUMENT,
  WIDENING_FLAGS,
} from './widening_flag_pairs.data.ts';

/**
 What one ripgrep run printed.
 */
export type RunOutput = {
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 The measured ripgrep's version lines.
 */
export type VersionInfo = {
  readonly version: string;
  readonly revision?: string;
  readonly versionText: string;
};

/**
 Collects one child stream's chunks as buffers.

 @param stream - readable stream to drain

 @returns every chunk in arrival order
 */
function collectChunks(stream: NodeJS.ReadableStream,): Promise<readonly Buffer[]> {
  return Array.fromAsync(
    stream,
    function chunkBuffer(chunk: unknown,): Buffer {
      if (!Buffer.isBuffer(chunk,)) {
        throw new Error(`ripgrep output chunk is not a buffer: ${typeof chunk}`,);
      }
      return chunk;
    },
  );
}

/**
 Reads the close event's values as unknown before their types are checked.

 @param closeEvent - values the close event delivered

 @returns the close event values as unknown
 */
function closeParts(closeEvent: unknown[],): readonly unknown[] {
  return Array.from(
    closeEvent,
    function unknownPart(part: unknown,): unknown {
      return part;
    },
  );
}

/**
 Runs the measured tool once.

 @param ripgrep - absolute path of the real ripgrep

 @param words - every word after the program's name

 @param options - the folder to run in and the environment the run gets

 @returns the run's status, its standard output and its standard error

 @internal
 */
export async function runRipgrep({
  ripgrep,
  words,
  options,
}: {
  readonly ripgrep: string;
  readonly words: readonly string[];
  readonly options: {
    readonly workingDirectory: string;
    readonly environment: NodeJS.ProcessEnv;
  };
},): Promise<RunOutput> {
  /**
   Child process running ripgrep.
   */
  const child = spawn(
    ripgrep,
    [...words,],
    {
      cwd: options.workingDirectory,
      env: options.environment,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  if ((child.stdout === null) || (child.stderr === null)) {
    throw new Error(`${ripgrep} has no output pipe`,);
  }
  /**
   Standard output, standard error and close details, collected together.
   */
  const [outputChunks, errorChunks, closeEvent,] = await Promise.all([
    collectChunks(child.stdout,),
    collectChunks(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  /**
   Close event values.
   */
  const parts: readonly unknown[] = closeParts(closeEvent,);
  /**
   Exit status reported by the child, absent when a signal ended it.
   */
  const [statusPart,] = parts;
  /**
   Complete standard output.
   */
  const stdoutBuffer: Buffer = Buffer.concat(outputChunks,);
  /**
   Complete standard error.
   */
  const stderrBuffer: Buffer = Buffer.concat(errorChunks,);
  if ((stdoutBuffer.length + stderrBuffer.length) > MAX_OUTPUT_BYTES) {
    throw new Error(`could not run ${ripgrep}: output exceeded ${MAX_OUTPUT_BYTES} bytes`,);
  }
  return {
    status: ((typeof statusPart) === 'number') ? statusPart : -1,
    stdout: stdoutBuffer.toString('utf8',),
    stderr: stderrBuffer.toString('utf8',),
  };
}

/**
 Finds the real ripgrep to measure: the path given on the command line, or the first `rg` on `PATH`.

 @returns the absolute path of the program to run

 @throws when no `rg` is found

 @internal
 */
export async function resolveRipgrep(): Promise<string> {
  /**
   Path given on the command line, when present.
   */
  const given = process.argv[RIPGREP_ARGUMENT];
  if (given !== undefined) {
    return realpath(given,);
  }
  /**
   `PATH` value of this process, absent when unset.
   */
  const { PATH: rawSearchPath, } = process.env;
  /**
   Folders named on `PATH`, in order.
   */
  const searchPath: string = rawSearchPath ?? '';
  for (const folder of searchPath.split(':',)) {
    if (folder === '') {
      continue;
    }
    /**
     Candidate ripgrep in this folder.
     */
    const candidate = join(
      folder,
      'rg',
    );
    try {
      /**
       Version answer of the candidate.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- PATH order decides which rg is measured, so candidates are tried one at a time
      const looked = await runRipgrep({
        ripgrep: candidate,
        words: ['--version',],
        options: {
          workingDirectory: folder,
          environment: process.env,
        },
      },);
      if (looked.status === 0) {
        return candidate;
      }
    }
    catch (error) {
      // A PATH folder with no runnable rg is skipped, as spawnSync's start error was skipped.
      continue;
    }
  }
  throw new Error(
    'no real ripgrep found: pass the path of one as the only argument, for example `/usr/bin/rg`',
  );
}

/**
 Reads the first line of the version output as a ripgrep version line.

 @param ripgrep - absolute path of the real ripgrep

 @param firstLine - first line of `rg --version`

 @returns the match

 @throws when the line is not a ripgrep version line
 */
function matchVersionLine({
  ripgrep,
  firstLine,
}: {
  readonly ripgrep: string;
  readonly firstLine: string;
},): RegExpExecArray {
  /**
   Match of the version line.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed ripgrep version line grammar from `rg --version`; one anchored linear match
  const matched = /^ripgrep (?<version>\d+\.\d+\.\d+)(?: \(rev (?<revision>[0-9a-f]+)\))?/u.exec(firstLine,);
  if (matched === null) {
    throw new Error(`no ripgrep version line in the output of ${ripgrep} --version: ${firstLine}`,);
  }
  return matched;
}

/**
 Reads the version and the revision of the measured tool.

 @param ripgrep - absolute path of the real ripgrep

 @returns the three-part version and the revision when the tool prints one

 @throws when the output is a `search-shadow` link's, or holds no version line

 @internal
 */
export async function measureVersion({ ripgrep, }: { readonly ripgrep: string; },): Promise<VersionInfo> {
  /**
   Version answer of the measured tool.
   */
  const printed = await runRipgrep({
    ripgrep,
    words: ['--version',],
    options: {
      workingDirectory: dirname(ripgrep,),
      environment: { PATH: '/usr/bin:/bin', },
    },
  },);
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed search-shadow announcement prefix; one anchored linear match
  if (/^search-shadow /mu.test(printed.stdout,)) {
    throw new Error(
      `${ripgrep} is a search-shadow link, so a run of it measures the shadow and not ripgrep: pass the real tool's path`,
    );
  }
  /**
   First line of the version output, which names the tool and its version.
   */
  const firstLine = printed.stdout
    .split('\n',)[0]
    ?? '';
  /**
   Match of the version line.
   */
  const matched = matchVersionLine({
    ripgrep,
    firstLine,
  },);
  /**
   Named parts of the version line.
   */
  const { groups, } = matched;
  /**
   Version part captured from the line.
   */
  const version = groups?.version;
  if (version === undefined) {
    throw new Error(`no version number in the output of ${ripgrep} --version: ${firstLine}`,);
  }
  /**
   Revision part captured from the line, absent when the tool prints none.
   */
  const revision = groups?.revision;
  return {
    version,
    ...(revision === undefined ? {} : { revision, }),
    versionText: firstLine,
  };
}

/**
 Checks that `rg --help` of the measured tool still holds each flag this table is about.

 @param ripgrep - absolute path of the real ripgrep

 @throws when the help text lacks a flag or one of the sentences the fixture's meaning rests on

 @internal
 */
export async function checkHelp({ ripgrep, }: { readonly ripgrep: string; },): Promise<void> {
  /**
   Help answer of the measured tool.
   */
  const printed = await runRipgrep({
    ripgrep,
    words: ['--help',],
    options: {
      workingDirectory: dirname(ripgrep,),
      environment: { PATH: '/usr/bin:/bin', },
    },
  },);
  /**
   Help text of the measured tool.
   */
  const help: string = printed.stdout;
  for (const flag of WIDENING_FLAGS) {
    if (flag.startsWith('--',) && (!help.includes(flag,))) {
      throw new Error(`rg --help of ${ripgrep} does not name ${flag}`,);
    }
  }
  for (const [flag, sentence,] of HELP_EVIDENCE) {
    if (!help.includes(sentence,)) {
      throw new Error(`rg --help of ${ripgrep} does not hold \`${sentence}\` beside ${flag}`,);
    }
  }
  // What:     Every long flag of `rg --help` whose name mentions ignoring, minus the ones that are not about the walk,
  // must be one of this table's flags.
  // Why:      A tool that adds or renames an ignore source would otherwise leave the table quietly incomplete,
  // because the version gate only notices a new number.
  //
  // In TS you'd write (pseudocode):
  // ```ts
  // const named = [...help.matchAll(/^ +(--(?:no-)?ignore[a-z-]*)/gm)].map((match) => match[1]);
  // const missing = setMinus(new Set(named), new Set([...WIDENING_FLAGS, ...FLAGS_THAT_MENTION_IGNORING_AND_ARE_NOT_ABOUT_THE_WALK]));
  // if (missing.size > 0) throw new Error(`rg --help of ${ripgrep} names ${[...missing].join(', ')} ...`);
  // ```
  /**
   Flags named in the help text's flag column.
   */
  const namedInHelp: Set<string> = new Set<string>();
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed rg --help flag-column grammar: four spaces then a long ignore flag; one linear scan
  for (const match of help.matchAll(/^ {4}(?<flag>--(?:no-)?ignore[a-z-]*)/gmu,)) {
    /**
     Named parts of the matched help line.
     */
    const {groups} = match;
    if (groups === undefined) {
      continue;
    }
    /**
     Flag named by the matched help line.
     */
    const {flag} = groups;
    if (flag !== undefined) {
      namedInHelp.add(flag,);
    }
  }
  /**
   Flags this table already knows about.
   */
  const known: ReadonlySet<string> = new Set([
    ...WIDENING_FLAGS,
    ...FLAGS_THAT_MENTION_IGNORING_AND_ARE_NOT_ABOUT_THE_WALK,
  ],);
  /**
   Help flags that are neither measured nor listed as unrelated.
   */
  const forgotten: readonly string[] = [...namedInHelp,].filter(function isUnknown(flag: string,): boolean {
    return !known.has(flag,);
  },);
  if (forgotten.length > 0) {
    throw new Error(
      `rg --help of ${ripgrep} names ${forgotten.join(', ',)}, which this table neither measures nor lists as not about the walk: add it to WIDENING_FLAGS and measure the table again`,
    );
  }
}
