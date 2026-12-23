/**
 Command-line entry for recording Windows desktop videos and checking their
 scenario sentences against source.
 */

import {
  access,
} from 'node:fs/promises';
import {
  dirname,
  isAbsolute,
  join,
  relative,
  resolve,
} from 'node:path';

import {
  WindowsDesktopVideoError,
} from './errors.ts';
import {
  createRealEnvironment,
} from './environment.ts';
import {
  recordScenarioToVideo,
} from './recording.ts';
import {
  MILLISECONDS_PER_SECOND,
  type RecordingEnvironment,
} from './recording-types.ts';
import {
  checkScenarioSentences,
  discoverScenarioPaths,
  describeSentenceCheck,
  loadScenarioFile,
} from './source-check.ts';

/**
 Exit status of a failed command or a usage mistake.
 */
const FAILURE_EXIT = 1;

/**
 Exit status of a successful command.
 */
const SUCCESS_EXIT = 0;

/**
 Exit status of SIGINT interruption.
 */
const SIGINT_EXIT = 130;

/**
 Help text printed for `--help`.
 */
export const USAGE: string = [
  'Usage: windows-desktop-video record <scenario.ts> --out <file.mp4> [--still <seconds>]',
  '       windows-desktop-video check [scenario.ts...]',
  '',
  'record boots a throwaway windows-desktop guest without network, records the',
  'scenario through QEMU keys and screenshots, and joins the pictures into one',
  'H.264 video with ffmpeg. --still also saves the frame at that second as PNG.',
  'check verifies every listed sentence still stands in the scenario source',
  'folder, without starting a guest; with no scenario it checks all committed',
  'package/**/asset/readme/videos/*.scenario.ts files.',
  '',
].join('\n',);

/**
 Writes text to one output stream.
 */
export type TextWriter = (text: string,) => void;

/**
 Options for {@link main}.
 */
export type MainOptions = {
  readonly argv: readonly string[];
  readonly stdout: TextWriter;
  readonly stderr: TextWriter;
  readonly cwd?: string;
  readonly repositoryRoot?: string;
  readonly environment?: RecordingEnvironment;
  readonly signal?: AbortSignal;
};

/**
 Finds the repository root by looking for `pants.toml` upward.

 @param start - folder to start from

 @returns absolute repository root

 @throws WindowsDesktopVideoError when no marker is found


 @example
 ```ts
 const root = await findRepositoryRoot(process.cwd());
 ```
  */
export async function findRepositoryRoot(start: string,): Promise<string> {
  /**
   Cursor walking folders upward from the start folder.
   */
  const cursor = { current: resolve(start,), };
  for (;;) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- parent folders are probed in order.
      await access(join(
        cursor.current,
        'pants.toml',
      ),);
      return cursor.current;
    }
    catch (error) {
      if ((!(Error.isError(error,))) || (!('code' in error))
        || (error.code !== 'ENOENT'))
        throw error;
    }
    /**
     Parent folder of the current cursor.
     */
    const parent = dirname(cursor.current,);
    if (parent === cursor.current) {
      throw new WindowsDesktopVideoError({
        detail: `no pants.toml found above ${start}`,
      },);
    }
    cursor.current = parent;
  }
}

/**
 Parses a non-negative decimal number of seconds.

 @param text - option value

 @returns milliseconds rounded to the nearest millisecond

 @throws WindowsDesktopVideoError when the value is not a non-negative number
 */
function parseStillSeconds(text: string,): number {
  /**
   Seconds value parsed from the option text.
   */
  const seconds = Number(text,);
  if ((!Number.isFinite(seconds,)) || (seconds < 0)) {
    throw new WindowsDesktopVideoError({
      detail: `--still must be a non-negative number of seconds, not "${text}"`,
    },);
  }
  return Math.round(seconds * MILLISECONDS_PER_SECOND,);
}

/**
 Runs the `record` command.

 @param argv - arguments after `record`

 @param stderr - writer for progress and failures

 @param cwd - invoking folder

 @param environment - recording environment, or the real mvm host when absent

 @param repositoryRoot - absolute repository root

 @param signal - abort signal stopping the recording

 @returns exit status
 */
async function runRecord({
  argv,
  cwd,
  environment,
  repositoryRoot,
  signal,
  stderr,
}: {
  readonly argv: readonly string[];
  readonly cwd: string;
  readonly environment?: RecordingEnvironment;
  readonly repositoryRoot: string;
  readonly signal?: AbortSignal;
  readonly stderr: TextWriter;
},): Promise<number> {
  /**
   Parsed scenario path and options before validation.
   */
  const parsed: {
    scenario?: string;
    out?: string;
    still?: string
  } = {};
  for (let index = 0; index < argv.length; index += 1) {
    /**
     One argument token at the current position.
     */
    const argument = argv[index];
    if (argument === undefined)
      continue;
    if (argument === '--out') {
      index += 1;
      /**
       Output path value following --out.
       */
      const value = argv[index];
      if (value !== undefined)
        parsed.out = value;
      continue;
    }
    if (argument === '--still') {
      index += 1;
      /**
       Still time value following --still.
       */
      const value = argv[index];
      if (value !== undefined)
        parsed.still = value;
      continue;
    }
    if (argument.startsWith('--',)) {
      stderr(`${USAGE}\n`,);
      return FAILURE_EXIT;
    }
    if (parsed.scenario !== undefined) {
      stderr(`${USAGE}\n`,);
      return FAILURE_EXIT;
    }
    parsed.scenario = argument;
  }
  if ((parsed.scenario === undefined) || (parsed.out === undefined)) {
    stderr(`${USAGE}\n`,);
    return FAILURE_EXIT;
  }
  /**
   Absolute scenario file path.
   */
  const scenarioPath = resolve(
    cwd,
    parsed.scenario,
  );
  /**
   Checked scenario loaded from its module.
   */
  const scenario = await loadScenarioFile(scenarioPath,);
  /**
   Still time in milliseconds when `--still` was given.
   */
  const stillAtMs = parsed.still === undefined ? undefined : parseStillSeconds(parsed.still,);
  /**
   Outcome of the recording.
   */
  const result = await recordScenarioToVideo({
    scenario,
    scenarioPath,
    outputPath: resolve(
      cwd,
      parsed.out,
    ),
    repositoryRoot,
    ...stillAtMs === undefined ? {} : { stillAtMs, },
    environment: environment ?? createRealEnvironment(),
    ...signal === undefined ? {} : { signal, },
  },);
  stderr(`wrote ${result.outputPath} (${String(result.frames,)} pictures)\n`,);
  return SUCCESS_EXIT;
}

/**
 Scenario path printed in check results: repository-relative when inside, else
 absolute.

 @param repositoryRoot - absolute repository root

 @param scenarioPath - absolute scenario path

 @returns path to print
 */
function displayScenarioPath({
  repositoryRoot,
  scenarioPath,
}: {
  readonly repositoryRoot: string;
  readonly scenarioPath: string;
},): string {
  if (!isAbsolute(scenarioPath,))
    return scenarioPath;
  /**
   Path of the scenario relative to the repository root.
   */
  const fromRoot = relative(
    repositoryRoot,
    scenarioPath,
  );
  return fromRoot.startsWith('..',) ? scenarioPath : fromRoot;
}

/**
 Runs the `check` command.

 @param argv - scenario paths, or empty to discover all committed scenarios

 @param cwd - invoking folder

 @param repositoryRoot - absolute repository root

 @param stderr - writer for failures

 @param stdout - writer for result lines

 @returns exit status
 */
async function runCheck({
  argv,
  cwd,
  repositoryRoot,
  stderr,
  stdout,
}: {
  readonly argv: readonly string[];
  readonly cwd: string;
  readonly repositoryRoot: string;
  readonly stderr: TextWriter;
  readonly stdout: TextWriter;
},): Promise<number> {
  /**
   Scenario paths selected for checking.
   */
  const scenarios = argv.length === 0
    ? await discoverScenarioPaths(repositoryRoot,)
    : argv;
  /**
   Whether any scenario was invalid or outdated.
   */
  const outcome = { failed: false, };
  for (const scenarioArgument of scenarios) {
    /**
     Absolute scenario path of one checked video.
     */
    const scenarioPath = resolve(
      cwd,
      scenarioArgument,
    );
    try {
      /**
       Scenario loaded and validated from its module.
       */
      // oxlint-disable-next-line no-await-in-loop -- scenarios are checked one after another.
      const scenario = await loadScenarioFile(scenarioPath,);
      /**
       Sentence check result for one scenario.
       */
      // oxlint-disable-next-line no-await-in-loop -- scenarios are checked one after another.
      const check = await checkScenarioSentences({
        repositoryRoot,
        scenario,
        scenarioPath: displayScenarioPath({
          repositoryRoot,
          scenarioPath,
        },),
      },);
      stdout(`${describeSentenceCheck(check)}\n`,);
      if (check.kind !== 'match')
        outcome.failed = true;
    }
    catch (error) {
      if (!(error instanceof WindowsDesktopVideoError))
        throw error;
      stderr(`${error.message}\n`,);
      outcome.failed = true;
    }
  }
  return outcome.failed ? FAILURE_EXIT : SUCCESS_EXIT;
}

/**
 Runs the command with explicit streams and environment for tests.

 @param options - arguments, streams, root, environment and abort signal

 @returns process exit status


 @example
 ```ts
 const exit = await main({ argv, stdout, stderr });
 ```
  */
export async function main(options: MainOptions,): Promise<number> {
  /**
   Options unpacked for the command implementation.
   */
  const {
    argv,
    cwd = process.cwd(),
    environment,
    repositoryRoot: givenRoot,
    signal,
    stderr,
    stdout,
  } = options;
  if (argv.includes('--help',) || argv.includes('-h',)) {
    stdout(USAGE,);
    return SUCCESS_EXIT;
  }
  /**
   Command word and its remaining arguments.
   */
  const [command, ...rest] = argv;
  if ((command !== 'record') && (command !== 'check')) {
    stderr(`${USAGE}\n`,);
    return FAILURE_EXIT;
  }
  process.env
    .MONOCHROMATIC_LOG_CONSOLE ??= 'stderr';
  try {
    /**
     Absolute repository root for source checks and pushed files.
     */
    const repositoryRoot = givenRoot ?? await findRepositoryRoot(cwd,);
    if (command === 'check') {
      return await runCheck({
        argv: rest,
        cwd,
        repositoryRoot,
        stderr,
        stdout,
      },);
    }
    return await runRecord({
      argv: rest,
      cwd,
      repositoryRoot,
      stderr,
      ...environment === undefined ? {} : { environment, },
      ...signal === undefined ? {} : { signal, },
    },);
  }
  catch (error) {
    if (signal?.aborted === true)
      return SIGINT_EXIT;
    if (error instanceof WindowsDesktopVideoError) {
      stderr(`${error.message}\n`,);
      return FAILURE_EXIT;
    }
    throw error;
  }
}
