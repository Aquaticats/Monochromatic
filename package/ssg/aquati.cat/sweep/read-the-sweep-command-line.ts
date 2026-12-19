/**
 Reads the command line `test:sweep` was given, with the defaults the design's step 10 names.

 The words are read here rather than in the program that sweeps, so that program reads as the
 sequence of steps it takes, and so that a mistyped word fails before a browser or a server starts.

 @module
 */

import { stat } from 'node:fs/promises';
import {
  dirname,
  isAbsolute,
  join,
  resolve
} from 'node:path';

import {
  findRootCached,
  PNPM_WORKSPACE,
} from '@monochromatic-dev/fs-path-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { DEFAULT_COMMAND_TIMEOUT_MILLISECONDS } from './browse-with-agent-browser.ts';
import { DEFAULT_SETTLE_MILLISECONDS } from './sweep.ts';

/**
 How long the sweep of one build may take end to end when `--deadline-ms` is absent.

 Measured 2026-12-03: the survey's arms of 120 pages took 26 s each
 (`page-measurements-width-320-scheme-light.jsonl`: 120 loads, 26 068 ms), so fifteen minutes is
 room for a slow page or a browser relaunch without waiting on a dead one.
 */
const DEFAULT_SWEEP_DEADLINE_MILLISECONDS = 900_000;

/**
 The narrower viewport the arms run at when `--widths` is absent, in CSS pixels.

 The design's step 13 sweeps every page at this width and at {@link WIDE_VIEWPORT_WIDTH_PIXELS}, in both colour
 schemes, which is the survey's own shape (`DESIGN.site-update-of-2026-12.md`: "The 480 is 120 pages at two widths
 (320px and 1280px) in two colour schemes").
 */
const NARROW_VIEWPORT_WIDTH_PIXELS: number = 320;

/**
 The wider viewport the arms run at when `--widths` is absent, in CSS pixels, named by the same design step.
 */
const WIDE_VIEWPORT_WIDTH_PIXELS: number = 1_280;

/**
 The viewport widths the arms run at when `--widths` is absent, which is the survey's own pair.
 */
export const DEFAULT_VIEWPORT_WIDTHS: readonly number[] = [
  NARROW_VIEWPORT_WIDTH_PIXELS,
  WIDE_VIEWPORT_WIDTH_PIXELS,
];

/**
 The colour schemes the arms run at when `--schemes` is absent, which is the survey's own pair.
 */
export const DEFAULT_COLOUR_SCHEMES = [
  'light',
  'dark',
] as const;

/**
 The prefix of the arms' browser sessions, one per arm, each closed when the sweep ends.
 */
const DEFAULT_SESSION_NAME = 'aquati-cat-sweep';

/**
 The folder the report and the arm records go to when `--out` is absent, beside the swept tree.
 */
const DEFAULT_OUTPUT_FOLDER_NAME = 'sweep-report';

/**
 Tagged logger for the command-line reader's root discovery.
 */
const commandLineLogger = tagged({ tag: 'readTheSweepCommandLine', },);

/**
 Sentinel returned when no pnpm workspace root stands above the cwd.
 */
const NO_WORKSPACE_ROOT: unique symbol = Symbol('no pnpm workspace root found',);

/**
 Marks a command-line word the sweep was not given.
 */
const MISSING_ARGUMENT: unique symbol = Symbol('sweep argument not given',);

/**
 Everything one sweep of one build needs.

 @internal
 */
export type SweepRunOptions = {
  /**
   Absolute path of the built tree to sweep.
   */
  readonly tree: string;
  /**
   Absolute path of the folder the report and the arm records go to.
   */
  readonly outDir: string;
  /**
   The viewport widths to run an arm at.
   */
  readonly viewportWidths: readonly number[];
  /**
   The colour schemes to run an arm at.
   */
  readonly colourSchemes: readonly ('light' | 'dark')[];
  /**
   The prefix of the arms' browser sessions, one per arm.
   */
  readonly sessionName: string;
  /**
   How long each page settles before it is measured.
   */
  readonly settleMilliseconds: number;
  /**
   How long one `agent-browser` call may take.
   */
  readonly commandTimeoutMilliseconds: number;
  /**
   When the whole sweep stops opening pages.
   */
  readonly deadlineAtEpochMilliseconds: number;
};

/**
 Reads one command-line word's value, or the missing marker.

 @param words - The command-line words.
 
 @param flag - The flag whose value is read.

 @returns The word after the flag, or the missing marker when the flag is absent.
 */
function argumentAfter({
  words,
  flag
}: {
  readonly words: readonly string[];
  readonly flag: string;
}): string | typeof MISSING_ARGUMENT {
  /**
   Where the flag stands in the words, or -1 when it is absent.
   */
  const index = words.indexOf(flag,);
  if (index === (-1)) return MISSING_ARGUMENT;
  /**
   What follows the flag, which is its value.
   */
  const value = words[index + 1];
  if (value === undefined) throw new Error(`${flag} needs a value`,);
  return value;
}

/**
 Reads one command-line word's value, or the fallback when the flag is absent.

 @param words - The command-line words.
 
 @param flag - The flag whose value is read.
 
 @param fallback - The value to use when the flag is absent.

 @returns The word after the flag, or the fallback.
 */
function argumentOr({
  words,
  flag,
  fallback
}: {
  readonly words: readonly string[];
  readonly flag: string;
  readonly fallback: string;
}): string {
  /**
   The word after the flag, or the missing marker.
   */
  const value = argumentAfter({
    words,
    flag,
  },);
  return value === MISSING_ARGUMENT ? fallback : value;
}

/**
 Reads a command-line number, or the fallback when the flag is absent.

 @param words - The command-line words.
 
 @param flag - The flag whose value is read.
 
 @param fallback - The number to use when the flag is absent.

 @returns The number after the flag, or the fallback.
 */
function numberOr({
  words,
  flag,
  fallback
}: {
  readonly words: readonly string[];
  readonly flag: string;
  readonly fallback: number;
}): number {
  /**
   The word after the flag, or the fallback as text.
   */
  const text = argumentOr({
    words,
    flag,
    fallback: String(fallback,),
  },);
  /* oxlint-disable unicorn/prefer-number-coercion -- a flag's word has always been read as the digits it opens with, where Number() reads the whole word: 250ms is NaN there and 1e3 is a thousand */
  /**
   The text as a whole number.

   The digits a word opens with are what every flag here has always meant by its number, so a word that opens with
   digits and goes on is read as those digits, and `Number` would read the whole word instead
   (`sweep/README.md`, "Why the numbers a flag carries keep their parser").
   */
  const value = Number.parseInt(
    text,
    10,
  );
  /* oxlint-enable unicorn/prefer-number-coercion */
  if (Number.isNaN(value,)) throw new Error(`${flag} needs a whole number, not ${text}`,);
  return value;
}

/**
 Reads a comma-separated number list, or the fallback when the flag is absent.

 @param words - The command-line words.
 
 @param flag - The flag whose list is read.
 
 @param fallback - The list to use when the flag is absent.

 @returns The numbers after the flag, in the order given.
 */
function numbersOr({
  words,
  flag,
  fallback
}: {
  readonly words: readonly string[];
  readonly flag: string;
  readonly fallback: readonly number[];
}): readonly number[] {
  /**
   The word after the flag, or the fallback list as text.
   */
  const text = argumentOr({
    words,
    flag,
    fallback: fallback.join(',',),
  },);
  return text.split(',',)
    .map(function asNumber(part,) {
      /* oxlint-disable unicorn/prefer-number-coercion -- one member of a list is read the way a single flag's word is, and Number() would read the whole part: 250ms is NaN there */
      /**
       The part as a whole number, read as the digits it opens with, exactly as a single number flag is read.
       */
      const value = Number.parseInt(
        part.trim(),
        10,
      );
      /* oxlint-enable unicorn/prefer-number-coercion */
      if (Number.isNaN(value,)) throw new Error(`${flag} needs whole numbers, not ${part}`,);
      return value;
    },);
}

/**
 Reads a comma-separated scheme list, or the default pair when the flag is absent.

 @param words - The command-line words.

 @returns The schemes after the flag, in the order given.
 */
function schemesOr({ words }: { readonly words: readonly string[]; },): readonly ('light' | 'dark')[] {
  /**
   The word after the flag, or the default pair as text.
   */
  const text = argumentOr({
    words,
    flag: '--schemes',
    fallback: DEFAULT_COLOUR_SCHEMES.join(',',),
  },);
  /**
   The schemes read so far.
   */
  const schemes: ('light' | 'dark')[] = [];
  for (const part of text.split(',',)) {
    /**
     One scheme name, trimmed.
     */
    const scheme = part.trim();
    if ((scheme !== 'light') && (scheme !== 'dark')) {
      throw new Error(`--schemes names light or dark, not ${scheme}`,);
    }
    schemes.push(scheme,);
  }
  return schemes;
}

/**
 Resolves the pnpm workspace root, or {@link NO_WORKSPACE_ROOT} when the sweep runs outside one.

 @returns the workspace root, or {@link NO_WORKSPACE_ROOT} when no workspace marker stands above the cwd

 @example
 ```ts
 const root = await findWorkspaceRoot();
 ```
 */
async function findWorkspaceRoot(): Promise<string | typeof NO_WORKSPACE_ROOT> {
  try {
    return await findRootCached({ marker: PNPM_WORKSPACE, },);
  }
  catch (error: unknown) {
    commandLineLogger.debug(`no pnpm workspace root found: ${String(error,)}`,);
    return NO_WORKSPACE_ROOT;
  }
}

/**
 Resolves the build tree the sweep was pointed at.

 Three folders a relative `--dist` may be meant against, most likely first: the folder `mise` runs
 the task in (the package, where `--dist dist` is right), the folder the caller's shell stood in
 (`MISE_ORIGINAL_CWD`), and the pnpm workspace root. The first one that holds the path wins, so
 `--dist dist` written for the task and `--dist package/ssg/aquati.cat/dist` written at the
 repository root both reach the same tree.

 @param path - The path as typed.

 @returns The absolute path, as the first candidate folder that holds it.

 @throws When no candidate folder holds the path.

 @example
 ```ts
 const tree = await buildTreeAt({ path: 'dist' });
 ```
 */
async function buildTreeAt({ path }: { readonly path: string; }): Promise<string> {
  if (isAbsolute(path,)) return path;
  /**
   Workspace root holding the package, absent outside a pnpm workspace.
   */
  const workspaceRoot = await findWorkspaceRoot();
  /**
   The folders a relative path may be meant against, most likely first.
   */
  const candidateFolders: string[] = [process.cwd(),];
  /**
   Folder the caller's shell stood in, when the task environment records one.
   */
  const originalCwd = process.env
    .MISE_ORIGINAL_CWD;
  if (originalCwd !== undefined) {
    candidateFolders.push(originalCwd,);
  }
  if (workspaceRoot !== NO_WORKSPACE_ROOT) {
    candidateFolders.push(workspaceRoot,);
  }
  /**
   Why each candidate folder was rejected, which a failure's message carries.
   */
  const rejections: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the folders are tried in the caller's order of likelihood and the search stops at the first that answers, so a later folder must not be probed before an earlier one answered */
  for (const folder of candidateFolders) {
    /**
     The path this candidate folder would make.
     */
    const candidate = resolve(
      folder,
      path,
    );
    try {
      await stat(candidate,);
      return candidate;
    }
    catch (error) {
      rejections.push(`${candidate}: ${String(error,)
        .split('\n',)[0]
        ?? ''}`,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  throw new Error(
    `--dist ${path} was found in none of these folders:\n${rejections.join('\n',)}`,
  );
}

/**
 Resolves a folder the sweep writes against the folder the caller typed it in.

 The report folder is made by the sweep, so it cannot be required to exist; only the folder it is
 meant against is decided here.

 @param path - The path as typed.
 
 @param kind - What the path names, for the failure's message.

 @returns The absolute path.
 */
function wroteAgainstTheCaller({
  path,
  kind
}: {
  readonly path: string;
  readonly kind: string;
}): string {
  /**
   The folder the caller's shell stood in, which `mise` passes to the task it starts.
   */
  const callerFolder = process.env
    .MISE_ORIGINAL_CWD;
  if (isAbsolute(path,)) return path;
  if (callerFolder === undefined) {
    process.stderr
      .write(
      `${kind} ${path} is read against ${process.cwd()}, because MISE_ORIGINAL_CWD is not set\n`,
      );
    return resolve(path,);
  }
  return resolve(
    callerFolder,
    path,
  );
}

/**
 Reads the sweep's options from its command-line words.

 @param words - The words after the script's own path.

 @returns What the sweep should do, with the build tree and the output folder resolved.

 @example
 ```ts
 const options = await readSweepOptions({ words: ['--dist', 'dist'] });
 ```
 */
export async function readSweepOptions({ words }: {
  readonly words: readonly string[];
}): Promise<SweepRunOptions> {
  /**
   The word `--dist` names, or the missing marker.
   */
  const distArgument = argumentAfter({
    words,
    flag: '--dist',
  },);
  if (distArgument === MISSING_ARGUMENT) {
    throw new Error('--dist names the built tree to sweep, for example --dist dist',);
  }
  /**
   The built tree to sweep, as an absolute path.
   */
  const tree = await buildTreeAt({ path: distArgument, },);
  return {
    tree,
    outDir: wroteAgainstTheCaller({
      path: argumentOr({
        words,
        flag: '--out',
        fallback: join(
          dirname(tree,),
          DEFAULT_OUTPUT_FOLDER_NAME,
        ),
      },),
      kind: '--out',
    },),
    viewportWidths: numbersOr({
      words,
      flag: '--widths',
      fallback: DEFAULT_VIEWPORT_WIDTHS,
    },),
    colourSchemes: schemesOr({ words, },),
    sessionName: argumentOr({
      words,
      flag: '--session',
      fallback: DEFAULT_SESSION_NAME,
    },),
    settleMilliseconds: numberOr({
      words,
      flag: '--settle-ms',
      fallback: DEFAULT_SETTLE_MILLISECONDS,
    },),
    commandTimeoutMilliseconds: numberOr({
      words,
      flag: '--command-timeout-ms',
      fallback: DEFAULT_COMMAND_TIMEOUT_MILLISECONDS,
    },),
    deadlineAtEpochMilliseconds: Date.now() + numberOr({
      words,
      flag: '--deadline-ms',
      fallback: DEFAULT_SWEEP_DEADLINE_MILLISECONDS,
    },),
  };
}
