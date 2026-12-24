/**
 The worktree launcher's own preflight: a run whose session would find a git that is not this repository's policy wrapper is
 refused before the launcher asks git anything else, so a reader is told the wrong git rather than what that git answered, and
 before it makes a worktree or starts a unit.

 Two orders of failure are covered: a session whose git is not the wrapper while the base is also unreadable, where the wrapper
 is the reason, and a session whose git is the wrapper while the base names no commit, where the base is.

 The launcher is started as the command it is, with stand-ins on a `PATH` of its own, so what this reaches is the wiring a
 coordinator's launch goes through rather than a function beside it.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { createHash, } from 'node:crypto';
import {
  existsSync,
  statSync,
} from 'node:fs';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';
import { promisify, } from 'node:util';
import { execFile, } from 'node:child_process';
import { setTimeout as wait, } from 'node:timers/promises';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { startAFlexFloorStandIn, } from './flex-floor-endpoint-standing-in-fixture.ts';
import {
  CLOSED_POOL_EXIT_STATUS,
  FLEX_FLOOR_ENDPOINT_VARIABLE,
  FLEX_FLOOR_READ_MILLISECONDS_VARIABLE,
  FLEX_LANE_MARGIN,
  KEPT_FOLDER_NAME,
  NEURALWATT_DEEPSEEK_FLEX,
  NEURALWATT_KEY_VARIABLE,
  WOKEN_ABOUT_FILE_NAME,
  wokenAboutRecordOf,
  NEURALWATT_KIMI_FLEX,
  NEURALWATT_STANDARD,
  NO_SLOT_EXIT_STATUS,
  OPENCODE_GO,
  POOL_LIMITS_VARIABLE,
  PROVIDER_POOLS,
  QWEN_PLAN_DEEPSEEK,
  SCRATCH_FOLDER_NAME_END,
  SUMMARY_FILE_NAME,
  VIRTUAL_WRITER,
  WRAPPER_COMMAND,
  entriesOrNothingIn,
  entryLineOf,
  poolTakesNoNewRun,
  reasonInFailedStart,
  runtimeMaxSecondsOf,
  wallSecondsOn,
  worktreeFolderOf,
} from '../dist/final/node/index.mjs';

/**
 The launcher's own entry, run as the command a coordinator runs.
 */
const LAUNCHER = new URL('start-pi-run-in-a-worktree.ts', import.meta.url,).pathname;

/**
 The line the policy wrapper's help starts with, which is the one identity signal the preflight reads. It is built from the
 package's own word for that command, so a rename breaks this fixture rather than leaving it standing for a program nothing
 answers.
 */
const WRAPPER_HELP_LINE = `Usage: git ${WRAPPER_COMMAND} <command> [options]`;

/**
 The error Pi printed when the settled-notification extension could not be loaded, which is what a Pi that leaves before its first
 turn leaves in `stderr.log`.
 */
const EXTENSION_ERROR = 'Error: Failed to load extension '
  + '"/repo/package/pi-plugin/agent-settled-notification/dist/final/node/index.mjs": '
  + "Failed to load extension: Cannot find module '@monochromatic-dev/async-time-core/ts'";

/**
 The advice Pi prints after an extension it could not load, which is not the reason the run did not start.
 */
const PI_ADVICE = 'Hint: Start without extensions using "pi -ne".';

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The floor the stand-in endpoint publishes, which is the room the flex lane ships at plus the owner's margin: a launch in this file
 counts the lane at the room the table gives it, so every count in this file reads as it did before the lane was read.
 */
const FLEX_FLOOR_OF_THE_SHIPPED_ROOM = NEURALWATT_DEEPSEEK_FLEX.limit + FLEX_LANE_MARGIN;

/**
 The bound this file gives a read, in milliseconds: long enough that a stall of a loaded machine is no failed read.
 */
const THE_BOUND_THIS_FILE_GIVES = 60_000;

/**
 The stand-in key the launcher reads the floor with, which no real account holds and which nothing may print.
 */
const A_STAND_IN_KEY = 'sk-stand-in-of-this-test-do-not-print';

/**
 The wall clock every launch in this file asks for, in seconds, which a pool that answers more slowly stretches.
 */
const WALL_SECONDS_OF_A_TEST_RUN = 60;

/**
 The one plugin package a fixture's checkout can hold, whose manifest names a built file and whose folder owes a build this checkout
 has no bundler for: what a repository of another shape, or one whose package has no build task, answers a start with.
 */
const PLUGIN_THAT_OWES_A_BUILD = {
  name: 'stand-in-plugin',
  manifest: JSON.stringify({
    name: '@monochromatic-dev/pi-plugin-stand-in-plugin',
    pi: { extensions: ['./dist/final/node/index.mjs',], },
  },),
};

/**
 The commit a fixture's checkout stands at, which the refresh asks about when that checkout holds a plugin package that owes a build.
 */
const CHECKOUT_COMMIT = 'c0ffee00c0ffee00c0ffee00c0ffee00c0ffee00';

/**
 Seconds the launcher may take before the test calls it a launch that never ended. A refusal is a few process starts; this only
 keeps one that hangs from holding the test.
 */
const PATIENCE_SECONDS = 60;

/**
 The variable a launcher reads the grace it allows the run's own work from, in seconds. It is written here as the word the launcher's
 own module exports (`OWN_WORK_GRACE_VARIABLE`, asserted in `wake-a-run-whose-work-outlives-its-turn.unit.test.ts`) rather than
 imported from the built copy, because the control of 2026-12-08 runs against a build that does not read it yet and a missing import
 would fail the file instead of naming the wait it read.
 */
const A_GRACE_THE_TEST_NAMES = 'PI_RUNS_OWN_WORK_GRACE_SECONDS';

/**
 Seconds the grace of the control below is cut to, which is short enough to run beside the other cases and long enough for the
 launcher to read the process table twice.
 */
const A_GRACE_SHORT_ENOUGH_FOR_A_TEST = 2;

/**
 The machine's boot clock as the fixture's process folder reads it, in seconds. The launcher reads the run's own start from the same
 record, so a process whose `stat` names this second is the run's own, and one naming an earlier second stood there before it.
 */
const THE_BOOT_CLOCK_OF_THE_FIXTURE = 1_000;

/**
 The unit the fixture's own-work process is in, which is the run's own unit, as a process the run started is.
 */
const THE_WORK_OF_THE_RUN = 'pi-refused';

/**
 The boot clock the process of the reader's p4 started on, in seconds: before the clock the resumed launch of that case reads for
 itself, and after the clock the wake's own record carries for the run.
 */
const THE_CLOCK_THE_PROCESS_STARTED_ON = 900;

/**
 The clock the wake's record carries for the first launcher of a run, in seconds, which stands before every process that run
 started.
 */
const THE_CLOCK_THE_FIRST_LAUNCH_STARTED_ON = 800;

/**
 The number of the fixture's own-work process, which the run folder's table and the wake's record both name.
 */
const THE_PID_OF_THE_FIXTURES_PROCESS = 9_001;

/**
 The boot clock the process of the other direction started on, in seconds: before the first launcher's clock itself, so no launch of
 that run began it.
 */
const THE_CLOCK_BEFORE_THE_FIRST_CLOCK = 700;

/**
 Seconds the control of a launcher that stays after its run ended allows it to end: the launcher's grace, the reads around it, and
 the slack a loaded machine needs, all far below the wall clock the control asks for the run.
 */
const A_BOUND_THE_CONTROL_NAMES = 60;

/**
 A folder for one test, removed when the test ends.

 @returns the folder's path, and the disposer that removes it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  const path = await mkdtemp(join(scratchRoot(), 'pi-launcher-preflight-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, {
        recursive: true,
        force: true,
      },);
    },
  };
}

/**
 Writes an executable stand-in program.

 @param request - where it goes, its name, and what it does

 @returns the path of the program written

 @example
 ```ts
 const git = await writeProgram({ folder: bin, name: 'git', body: 'exit 0\n', },);
 ```
 */
async function writeProgram({
  folder,
  name,
  body,
}: {
  readonly folder: string;
  readonly name: string;
  readonly body: string;
}): Promise<string> {
  /**
   The program's file.
   */
  const file = join(
    folder,
    name,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  await writeFile(file, `#!/bin/sh\n${body}`,);
  await chmod(file, 0o700,);
  return file;
}

/**
 Reads what a stand-in logged, which is empty when it was never asked anything.

 @param file - the stand-in's log

 @returns the log's text, or empty text when the stand-in wrote none

 @throws Error when the log is there and cannot be read, which would hide what the stand-in was asked

 @example
 ```ts
 const asked = await logIn(join(folder.path, 'launcher.log'));
 ```
 */
async function logIn(file: string,): Promise<string> {
  try {
    return await readFile(
      file,
      'utf8',
    );
  }
  catch (error) {
    // A stand-in that was asked nothing writes no log at all, which is the empty answer; any other failure would hide what it
    // was asked, so it is carried out.
    if ((error as NodeJS.ErrnoException).code !== MISSING_PATH_CODE) {
      throw error;
    }
    return '';
  }
}

/**
 Reads a file's text, which is empty text when the path holds nothing.

 @param file - the file to read

 @returns its text, or empty text when there is no file there

 @example
 ```ts
 const text = await textOrNothingIn(join(folder.path, 'a-file'));
 ```
 */
async function textOrNothingIn(file: string,): Promise<string> {
  try {
    return await readFile(file, 'utf8',);
  }
  catch (error) {
    // No file under the name is the empty answer this reads for; any other failure would hide what a start left there.
    if ((error as NodeJS.ErrnoException).code !== MISSING_PATH_CODE) {
      throw error;
    }
    return '';
  }
}

/**
 What one run of the launcher ended with, whether it refused or answered.

 @param request - the stand-in folders the launcher's own search finds, the folder one run's files go in, the branch the run works on, the provider and model it names, the environment the launcher runs with, the run folder number to ask for when the run asks for one, how long the run may last, and how long this test waits for the launcher

 @returns the status it exited with, both streams, and how long the launcher took to end

 @example
 ```ts
 const ended = await launch({ folder, launcherBin, runs, checkout, prompt });
 ```
 */
async function launch({
  folder,
  launcherBin,
  runs,
  checkout,
  prompt,
  branch = 'none',
  provider,
  model,
  environment = {},
  runNumber,
  name = 'refused',
  wallSeconds = WALL_SECONDS_OF_A_TEST_RUN,
  patienceSeconds = PATIENCE_SECONDS,
}: {
  readonly folder: string;
  readonly launcherBin: string;
  readonly runs: string;
  readonly checkout: string;
  readonly prompt: string;
  readonly branch?: string;
  readonly provider?: string;
  readonly model?: string;
  readonly environment?: Readonly<Record<string, string>>;
  readonly runNumber?: number;
  readonly name?: string;

  /**
   How long the run may last, in seconds, which the launcher's own wait after the run's end must not follow.
   */
  readonly wallSeconds?: number;

  /**
   How long this test waits for the launcher before it is killed and read as one that never ended.
   */
  readonly patienceSeconds?: number;
}): Promise<{
  readonly code: number;
  readonly stdout: string;
  readonly stderr: string;

  /**
   How long the launcher took to end, measured here so a control can name the bound it failed.
   */
  readonly elapsedMilliseconds: number;
}> {
  /**
   When this test asked the launcher to start.
   */
  const startedAt = Date.now();
  try {
    /**
     What a launcher that answered printed.
     */
    const answered = await execFileAsync(process.execPath, [
      LAUNCHER,
      `--name=${name}`,
      `--branch=${branch}`,
      `--prompt=${prompt}`,
      '--cpu-percent=100',
      '--memory=1G',
      '--tasks=100',
      `--wall=${String(wallSeconds,)}`,
      '--turn-cap=10',
      `--runs-folder=${runs}`,
      `--checkout-folder=${checkout}`,
      ...((provider === undefined) ? [] : [`--provider=${provider}`,]),
      ...((model === undefined) ? [] : [`--model=${model}`,]),
      ...((runNumber === undefined) ? [] : [`--run=${String(runNumber,)}`,]),
    ], {
      env: {
        PATH: [
          launcherBin,
          dirname(process.execPath,),
          '/usr/bin',
        ].join(delimiter,),
        HOME: folder,
        ...environment,
      },
      encoding: 'utf8',
      timeout: patienceSeconds * 1_000,
      killSignal: 'SIGKILL',
    },);
    return {
      code: 0,
      stdout: answered.stdout,
      stderr: answered.stderr,
      elapsedMilliseconds: Date.now() - startedAt,
    };
  }
  catch (error) {
    /**
     What the launcher's own failure reported, read field by field because a refusal carries the status it exited with.
     */
    const failure = error as {
      readonly code?: unknown;
      readonly stdout?: unknown;
      readonly stderr?: unknown;
    };
    return {
      code: ((typeof failure.code) === 'number') ? failure.code : (-1),
      stdout: ((typeof failure.stdout) === 'string') ? failure.stdout : '',
      stderr: ((typeof failure.stderr) === 'string') ? failure.stderr : '',
      elapsedMilliseconds: Date.now() - startedAt,
    };
  }
}

/**
 Waits, bounded, until a file is there, which a stand-in writes when it reaches the step this test holds it at.

 @param file - the file to wait for

 @example
 ```ts
 await waitForAFile(holding);
 ```
 */
async function waitForAFile(file: string,): Promise<void> {
  /**
   When to give up, which only stops a launch that never reached the step from holding the test.
   */
  const deadline = Date.now() + (PATIENCE_SECONDS * 1_000);
  for (;;) {
    if (existsSync(file,)) {
      return;
    }
    if (Date.now() >= deadline) {
      throw new Error(`${file} was not written within ${String(PATIENCE_SECONDS,)} s`,);
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- the file is looked for again after each wait, which is the whole point; see doc/lint/sequential-awaits.md
    await wait(LOOK_MILLISECONDS_FOR_A_MARKER,);
  }
}

/**
 How long a look at a marker waits before looking again, in milliseconds.
 */
const LOOK_MILLISECONDS_FOR_A_MARKER = 20;

/**
 Writes the stand-ins a launcher walks through to reach its unit: a git that resolves the base, a mise that answers the session's
 `PATH` and the node the unit runs, a manager that answers a free unit name, a unit manager that writes what a driver writes and
 fails, and a session whose git is the wrapper and whose Pi prints its help.

 @param request - the folder the launcher's own search path finds, the session's own search path, the checkout folder, the prompt
 file, the run's name, whose scratch folder the unit manager looks for, the marker the unit manager leaves, the file it writes the
 words it was asked with to, the file it writes whether that folder was there to, whether the manager lists no unit, and whether the
 checkout holds a plugin package that owes a build

 @returns nothing, once every program is written

 @example
 ```ts
 await standInsThatReachTheUnit({ launcherBin, sessionBin, checkout, prompt, runName: 'refused', unitMarker, unitWords, scratchThereWhenTheUnitStarted });
 ```
 */
async function standInsThatReachTheUnit({
  launcherBin,
  sessionBin,
  checkout,
  prompt,
  runName,
  unitMarker,
  unitWords,
  scratchThereWhenTheUnitStarted,
  unitsCannotBeListed = false,
  withAPluginThatOwesABuild = false,
  theRunWorksInAWorktree = false,
  theUnitWritesThisSummary = '{"endReason":"pi-exited","piExit":{"code":1}}',
  theUnitEndsWithStatus = 1,
}: {
  readonly launcherBin: string;
  readonly sessionBin: string;
  readonly checkout: string;
  readonly prompt: string;
  readonly runName: string;
  readonly unitMarker: string;
  readonly unitWords: string;
  readonly scratchThereWhenTheUnitStarted: string;
  readonly unitsCannotBeListed?: boolean;
  readonly withAPluginThatOwesABuild?: boolean;

  /**
   Whether the run works on a branch of its own, which is what makes the launcher weigh the work it left running: a run that only
   reads works in the checkout itself and is never resumed.
   */
  readonly theRunWorksInAWorktree?: boolean;

  /**
   The summary the unit writes for the run before it ends, which is how a run that ended on its own terms is told from one whose Pi
   left.
   */
  readonly theUnitWritesThisSummary?: string;

  /**
   The status the unit ends with, which a run that finished its turn ends with 0.
   */
  readonly theUnitEndsWithStatus?: number;
},): Promise<void> {
  await mkdir(
    checkout,
    { recursive: true, },
  );
  if (withAPluginThatOwesABuild) {
    /**
     The folder of the one plugin package the checkout holds.
     */
    const packageFolder = join(
      checkout,
      'package',
      'pi-plugin',
      PLUGIN_THAT_OWES_A_BUILD.name,
    );
    await mkdir(packageFolder, { recursive: true, },);
    await writeFile(join(packageFolder, 'package.json',), PLUGIN_THAT_OWES_A_BUILD.manifest,);
  }
  await writeFile(prompt, 'do the work',);
  /**
   The answer the launcher's own git gives to the commit of the checkout, which only a launch that reaches the refresh's build asks
   for: every other launch here reads no commit, so it records nothing and claims nothing in the checkout it was given.
   */
  const commitCase = withAPluginThatOwesABuild
    ? `  'rev-parse HEAD')\n    printf '%s\\n' '${CHECKOUT_COMMIT}'\n    exit 0 ;;\n`
    : '';
  /**
   The answer the launcher's own git gives about the checkout's working tree, which the refresh asks before it builds: a hanging tree
   would stop the build before the line this launch is here to read.
   */
  const workingTreeCase = withAPluginThatOwesABuild
    ? `  'status --porcelain'*)\n    exit 0 ;;\n`
    : '';
  /**
   The answers a launch that works on a branch of its own needs after the add: the add makes the folder it was given, the run's HEAD
   reads as a branch, and the tree it leaves is clean. It is a stand-in: no worktree of this repository is made here.
   */
  const worktreeCases = theRunWorksInAWorktree
    ? `  *'worktree add'*)\n    for word in "$@"; do\n      case "$word" in\n        '${checkout}'/*)\n          mkdir --parents "$word"\n          ;;\n      esac\n    done\n    exit 0 ;;\n  *'symbolic-ref'*)\n    printf '%s\\n' 'refs/heads/fix/the-work'\n    exit 0 ;;\n  *'status --porcelain'*)\n    exit 0 ;;\n`
    : '';
  /**
   The git the launcher itself uses, which resolves the base and the checkout's root, and that commit when this launch reaches it.
   */
  await writeProgram({
    folder: launcherBin,
    name: 'git',
    body: `case "$*" in\n  'rev-parse --show-toplevel')\n    printf '%s\\n' '${checkout}'\n    exit 0 ;;\n  *'rev-parse --path-format=absolute --absolute-git-dir'*)\n    mkdir --parents '${checkout}/.git'\n    printf '%s\\n' '${checkout}/.git'\n    exit 0 ;;\n  *'rev-parse --path-format=absolute --git-common-dir'*)\n    mkdir --parents '${checkout}/.git'\n    printf '%s\\n' '${checkout}/.git'\n    exit 0 ;;\n  *'rev-parse --verify'*)\n    printf '%s\\n' 'a-commit'\n    exit 0 ;;\n${commitCase}${workingTreeCase}${worktreeCases}esac\nexit 1\n`,
  },);
  /**
   The environment launcher the launcher itself uses, which answers the session's `PATH` and the node the unit runs.
   */
  await writeProgram({
    folder: launcherBin,
    name: 'launcher',
    body: `case "$*" in\n  'exec -- printenv PATH')\n    printf '%s\\n' '${sessionBin}${delimiter}/usr/bin'\n    exit 0 ;;\n  *'command -v node'*)\n    printf '%s\\n' '${process.execPath}'\n    exit 0 ;;\nesac\nexit 1\n`,
  },);
  /**
   The manager this test reads a unit's name from, which is free because no unit holds it. It answers slowly enough that the
   unit's waiter has ended by the time the launcher looks again, so the wait reads the waiter gone rather than spending its
   one-minute look interval.
   */
  await writeProgram({
    folder: launcherBin,
    name: 'systemctl',
    body: `sleep 0.2\nprintf '%s\\n' 'not-found'\nexit 0\n`,
  },);
  if (unitsCannotBeListed) {
    await writeProgram({
      folder: launcherBin,
      name: 'systemctl',
      body: `printf '%s\\n' 'Failed to connect to bus: No such file or directory' >&2\nexit 1\n`,
    },);
  }
  /**
   The unit manager, which writes the words it was asked with, leaves the marker, says whether the run's scratch folder was there as
   the unit started, writes what a driver writes for a run whose Pi left, prints the block systemd-run prints for a failed unit, and
   ends with a failing status.

   The folder it looks for is under this run's home, named for this run, so the answer says the launcher made it and named it, and a
   test that runs with no such folder is told so rather than reading a folder of the account's own.
   */
  await writeProgram({
    folder: launcherBin,
    name: 'systemd-run',
    body: `case "$*" in\n  *-manager-check*)\n    exit 0 ;;\nesac\nfor word in "$@"; do\n  case "$word" in\n    --run-folder=*)\n      runFolder="\${word#--run-folder=}"\n      ;;\n    --setenv=HOME=*)\n      unitHome="\${word#--setenv=HOME=}"\n      ;;\n  esac\ndone\nprintf '%s\\n' "$@" > '${unitWords}'\nprintf '%s\\n' 'the unit started' > '${unitMarker}'\nif [ -d "\${unitHome}/temp/agent/${runName}${SCRATCH_FOLDER_NAME_END}" ]; then\n  printf '%s\\n' 'there' > '${scratchThereWhenTheUnitStarted}'\nfi\nprintf '%s\\n' '${theUnitWritesThisSummary}' > "$runFolder/summary.json"\nprintf '%s\\n' 'Pi left before it took the prompt' > "$runFolder/stderr.log"\nexit ${String(
      theUnitEndsWithStatus,
    )}\n`,
  },);
  /**
   The git the session would find, which answers the policy namespace help as the wrapper does.
   */
  await writeProgram({
    folder: sessionBin,
    name: 'git',
    body: `printf '%s\\n' '${WRAPPER_HELP_LINE}'\nexit 0\n`,
  },);
  /**
   The Pi the session would find, which loads its extensions and prints its help.
   */
  await writeProgram({
    folder: sessionBin,
    name: 'pi',
    body: `printf '%s\\n' 'Usage: pi [options]'\nexit 0\n`,
  },);
}

/**
 One launcher another run has going, as the process table lists it.
 */
type OtherLauncher = {
  /**
   The run's name.
   */
  readonly name: string;

  /**
   The pool the launcher's own command line names, when it names one.
   */
  readonly pool?: {
    readonly provider: string;
    readonly model: string;
  };
};

/**
 Writes one launcher process into a test's process folder, as the kernel would list it.

 @param request - the process folder, the process's number, and the words the kernel split its command line into

 @example
 ```ts
 await writeLauncherProcess({ folder: processes, pid: '101', words: ['node', 'start-pi-run-in-a-worktree.ts', '--name=a',], },);
 ```
 */
async function writeLauncherProcess({
  folder,
  pid,
  words,
}: {
  readonly folder: string;
  readonly pid: string;
  readonly words: readonly string[];
},): Promise<void> {
  await mkdir(join(
    folder,
    pid,
  ), { recursive: true, },);
  await writeFile(join(
    folder,
    pid,
    'cmdline',
  ), `${words.join('\0',)}\0`,);
}

/**
 Launches one run through the stand-ins that reach its unit, in a folder of the test's own that goes when the answer is read.

 @param request - the provider and model the run names, when it names them; the environment the launcher runs with; the branch
 the run works on; the run's own name; the runs another launch has going, which the counts read; whether the manager lists no unit
 at all; whether the run's brief wrote in its scratch folder, which this test fills with the tree a run leaves there; whether a
 process the run left working works in its run folder; and whether the checkout holds a plugin package that owes a build

 @returns what the launcher ended with, whether its unit manager was reached, the words that manager was asked with, what its
 runs, checkout and scratch folders hold, and whether the run's scratch folder was there when the unit started

 @example
 ```ts
 const answered = await launchThroughTheStandIns({ provider: OPENCODE_GO.provider, model: OPENCODE_GO.model });
 ```
 */
async function launchThroughTheStandIns({
  provider,
  model,
  environment = {},
  branch = 'none',
  name,
  otherLaunchers = [],
  unitsCannotBeListed = false,
  withScratchFolder = false,
  runsFolderIsNotThere = false,
  scratchFolderIsAPath = false,
  withOwnWorkStillRunning = false,
  withANoteFromAnEarlierWake = false,
  theClockTheProcessStartedOn = THE_BOOT_CLOCK_OF_THE_FIXTURE,
  theRecordNamesThisRunStart = false,
  theNoteCarriesNoRecord = false,
  theRecordCarriesNoRunStart = false,
  summaryNamesASession = false,
  withAPluginThatOwesABuild = false,
  runEndedOnItsOwnTerms = false,
  theRunWorksInAWorktree = false,
  wallSeconds = WALL_SECONDS_OF_A_TEST_RUN,
  patienceSeconds = PATIENCE_SECONDS,
  graceSeconds,
}: {
  readonly provider?: string;
  readonly model?: string;
  readonly environment?: Readonly<Record<string, string>>;
  readonly branch?: string;

  /**
   The run's own name, which names its unit, its run folder and its scratch folder. A control that reads a folder named for the
   run passes its own, because the launcher's stand-ins here were written for a run named `refused`.
   */
  readonly name?: string;
  readonly otherLaunchers?: readonly OtherLauncher[];
  readonly unitsCannotBeListed?: boolean;
  readonly withScratchFolder?: boolean;

  /**
   Whether no folder stands where the runs folder is named, which is a computer that has started no run.
   */
  readonly runsFolderIsNotThere?: boolean;

  /**
   Whether a file somebody else left stands under the run's scratch folder's name, which is a start that may make no folder there.
   */
  readonly scratchFolderIsAPath?: boolean;
  readonly withOwnWorkStillRunning?: boolean;

  /**
   Whether this launch is the one that continues a wake: its prompt file is a note an earlier wake left, and that note's folder
   records the process the wake was about.
   */
  readonly withANoteFromAnEarlierWake?: boolean;

  /**
   The boot clock the fixture's process started on, in seconds after the boot.
   */
  readonly theClockTheProcessStartedOn?: number;

  /**
   Whether the note's record carries no record at all, which is what a wake of `main`'s code leaves behind: it writes none.
   */
  readonly theNoteCarriesNoRecord?: boolean;

  /**
   Whether the note's record names a process and carries no clock of the run before it, which is the reader's probe C.
   */
  readonly theRecordCarriesNoRunStart?: boolean;

  /**
   Whether the wake's record carries the first launcher's own run start, as every wake of this package writes it.
   */
  readonly theRecordNamesThisRunStart?: boolean;

  /**
   Whether the run's summary names a session file, as a real summary does: the one the launcher would resume the session from.
   */
  readonly summaryNamesASession?: boolean;

  readonly withAPluginThatOwesABuild?: boolean;

  /**
   Whether the unit writes a summary for a run that finished its turn and ends with status 0, which is the one ending that makes the
   launcher wait for work the run left running.
   */
  readonly runEndedOnItsOwnTerms?: boolean;

  /**
   Whether the run works on a branch of its own, which is what makes the launcher wait for the work it left running.
   */
  readonly theRunWorksInAWorktree?: boolean;

  /**
   How long the run may last, in seconds.
   */
  readonly wallSeconds?: number;

  /**
   How long this test waits for the launcher before it is killed and read as one that never ended.
   */
  readonly patienceSeconds?: number;

  /**
   The grace the launcher reads for its wait after the run's end, in seconds, so a control does not wait the shipped minutes.
   */
  readonly graceSeconds?: number;
},): Promise<{
  readonly code: number;
  readonly stdout: string;
  readonly stderr: string;
  readonly unitWasReached: boolean;
  readonly unitWords: readonly string[];

  /**
   How long the launcher took to end, measured here so a control can name the bound it failed.
   */
  readonly elapsedMilliseconds: number;

  /**
   The home the launcher was given, which is where the folder every run's scratch lives in is under.
   */
  readonly home: string;
  readonly scratchFolderWasThereWhenTheUnitStarted: boolean;
  readonly runsFolderHolds: readonly string[];
  readonly checkoutHolds: readonly string[];
  readonly scratchFolderHolds: readonly string[];
  readonly scratchFolderKeptHolds: readonly string[];

  /**
   The text under the run's scratch folder's name when that name holds a file rather than a folder, which a start may not replace.
   */
  readonly whatStandsUnderTheScratchFolderName: string;
}> {
  await using folder = await makeFolder();
  /**
   Where the stand-ins of the launcher's own search path live.
   */
  const launcherBin = join(
    folder.path,
    'launcher-bin',
  );
  /**
   Where the stand-in of the session's own search path lives.
   */
  const sessionBin = join(
    folder.path,
    'session-bin',
  );
  /**
   The checkout the run would work in.
   */
  const checkout = join(
    folder.path,
    'checkout',
  );
  /**
   The folder the run's folder goes in.
   */
  const runs = join(
    folder.path,
    'runs',
  );
  /**
   The prompt of the run, which for a launch that continues a wake is the note that wake left.
   */
  const noteFolder = join(
    folder.path,
    'the-note-of-an-earlier-wake',
  );
  const prompt = withANoteFromAnEarlierWake
    ? join(noteFolder, 'wake-prompt.md',)
    : join(
      folder.path,
      'prompt.md',
    );
  if (withANoteFromAnEarlierWake) {
    // The folder the note goes in is made before the stand-ins write the prompt a start would read.
    await mkdir(noteFolder, { recursive: true, },);
  }
  /**
   The marker the unit manager leaves, which is what says the launcher got past every check.
   */
  const unitMarker = join(
    folder.path,
    'unit-started',
  );
  /**
   The marker the unit manager leaves when the run's scratch folder was there as the unit started, which is what says the folder
   the launcher hands the unit is the folder it made rather than one the stand-in invented.
   */
  const scratchThereWhenTheUnitStarted = join(
    folder.path,
    'scratch-there-when-the-unit-started',
  );
  /**
   The words the unit manager was asked with, one per line, which is where a control reads what the unit was given.
   */
  const unitWords = join(
    folder.path,
    'unit-words',
  );
  /**
   The folder the process table is read from, which holds only the launchers this test put there, so no test counts the
   processes of the machine it runs on.
   */
  const processes = join(
    folder.path,
    'processes',
  );
  if (!runsFolderIsNotThere) {
    await mkdir(
      runs,
      { recursive: true, },
    );
  }
  await mkdir(
    processes,
    { recursive: true, },
  );
  await Promise.all(otherLaunchers.map(function writesOne(other, index,) {
    return writeLauncherProcess({
      folder: processes,
      pid: String(index + 1,),
      words: [
        'node',
        join(
          folder.path,
          'start-pi-run-in-a-worktree.ts',
        ),
        `--name=${other.name}`,
        ...((other.pool === undefined) ? [] : [`--provider=${other.pool.provider}`, `--model=${other.pool.model}`]),
      ],
    },);
  },),);
  await standInsThatReachTheUnit({
    launcherBin,
    sessionBin,
    checkout,
    prompt,
    runName: name ?? 'refused',
    unitMarker,
    unitWords,
    scratchThereWhenTheUnitStarted,
    unitsCannotBeListed,
    withAPluginThatOwesABuild,
    theRunWorksInAWorktree,
    ...(runEndedOnItsOwnTerms
      ? {
        theUnitWritesThisSummary: `{"endReason":"idle"${summaryNamesASession ? `,"sessionStats":{"sessionFile":"${join(
          folder.path,
          'a-session.jsonl',
        )}"}` : ''}}`,
        theUnitEndsWithStatus: 0,
      }
      : {}),
  },);
  /**
   The folder every run's scratch lives in, under the home the launcher is given.
   */
  const agentScratchFolder = join(
    folder.path,
    'temp',
    'agent',
  );
  /**
   The run's scratch folder, named the way a brief names it: the run's name and `-scratch`.
   */
  const scratchFolder = join(
    agentScratchFolder,
    `${name ?? 'refused'}${SCRATCH_FOLDER_NAME_END}`,
  );
  if (withScratchFolder) {
    // The tree a run leaves in its scratch folder: what a build and a fixture repository made, a file whose name only starts with
    // the kept folder's, and the report a reader of the run needs, which is inside the kept folder.
    await mkdir(
      join(
        scratchFolder,
        KEPT_FOLDER_NAME,
      ),
      { recursive: true, },
    );
    await writeFile(join(
      scratchFolder,
      KEPT_FOLDER_NAME,
      'report.md',
    ), 'the report',);
    await mkdir(
      join(
        scratchFolder,
        'build',
      ),
      { recursive: true, },
    );
    await writeFile(join(
      scratchFolder,
      'build',
      'index.html',
    ), '<p>built</p>',);
    await writeFile(join(
      scratchFolder,
      'keepsake',
    ), 'a file that only starts with keep',);
  }
  if (scratchFolderIsAPath) {
    // A file where the run's scratch folder's name goes, which is not this run's to replace: the start may make no folder there.
    await mkdir(agentScratchFolder, { recursive: true, },);
    await writeFile(scratchFolder, 'a file somebody else left',);
  }
  if (withOwnWorkStillRunning) {
    // A process the run left working in its run folder. The folder itself is made by the launcher later, so this link names a path
    // that is not there yet; the read that weighs a run's own work follows the link and finds it.
    await mkdir(
      join(
        processes,
        String(THE_PID_OF_THE_FIXTURES_PROCESS,),
      ),
      { recursive: true, },
    );
    await writeFile(join(
      processes,
      String(THE_PID_OF_THE_FIXTURES_PROCESS,),
      'comm',
    ), 'bash',);
    await symlink(
      join(
        runs,
        'refused-1',
      ),
      join(
        processes,
        String(THE_PID_OF_THE_FIXTURES_PROCESS,),
        'cwd',
      ),
    );
    // The machine's boot clock and the process's start on it, which is what tells the work this run started from the work that stood
    // there before it. The run's own start is read from this same record, so the process below is the run's own to the second.
    await writeFile(
      join(
        processes,
        'uptime',
      ),
      `${String(THE_BOOT_CLOCK_OF_THE_FIXTURE,)}.00 4000.00\n`,
    );
    await writeFile(
      join(
        processes,
        String(THE_PID_OF_THE_FIXTURES_PROCESS,),
        'stat',
      ),
      `9001 (${THE_WORK_OF_THE_RUN}) S 1 9001 9001 0 -1 4194560 100 0 0 0 1 0 0 0 20 0 1 0 ${String(
        theClockTheProcessStartedOn * 100,
      )} 20000 1000 18446744073709551615\n`,
    );
    await writeFile(
      join(
        processes,
        String(THE_PID_OF_THE_FIXTURES_PROCESS,),
        'cgroup',
      ),
      `0::/user.slice/user-1000.slice/user@1000.service/app.slice/agent-work.slice/${THE_WORK_OF_THE_RUN}.scope\n`,
    );
    await writeFile(
      join(
        processes,
        String(THE_PID_OF_THE_FIXTURES_PROCESS,),
        'cmdline',
      ),
      'node\0--input-type=commonjs\0-e\0setInterval(() => {}, 1000)\0',
    );
  }
  if (withANoteFromAnEarlierWake) {
    // The note an earlier wake of this launch's chain left, and the record beside it saying which process it was about: the launch
    // that continues it must not wake the run about that process a second time.
    await mkdir(
      noteFolder,
      { recursive: true, },
    );
    await writeFile(join(noteFolder, 'wake-prompt.md',), 'work you left running is still running',);
    // The reader's probe F: a note whose wake wrote no record at all, which is what a launcher running `main`'s code leaves behind,
    // because `main` writes no such record.
    if (!theNoteCarriesNoRecord) {
      await writeFile(
        join(noteFolder, WOKEN_ABOUT_FILE_NAME,),
        wokenAboutRecordOf({
          runStartedSecondsAfterBoot: theRecordNamesThisRunStart
            ? THE_CLOCK_THE_FIRST_LAUNCH_STARTED_ON
            : THE_BOOT_CLOCK_OF_THE_FIXTURE,
          processes: [{
            pid: THE_PID_OF_THE_FIXTURES_PROCESS,
            command: 'bash',
            commandHead: 'node --input-type=commonjs -e',
            ageSeconds: THE_BOOT_CLOCK_OF_THE_FIXTURE - theClockTheProcessStartedOn,
            unitName: THE_WORK_OF_THE_RUN,
            startedSecondsAfterBoot: theClockTheProcessStartedOn,
          },],
        },),
      );
      // The reader's probe C: a record that names a process and carries no clock of the run before it.
      if (theRecordCarriesNoRunStart) {
        await writeFile(
          join(noteFolder, WOKEN_ABOUT_FILE_NAME,),
          `${String(THE_PID_OF_THE_FIXTURES_PROCESS,)} ${String(theClockTheProcessStartedOn,)}\n`,
        );
      }
    }
  }
  /**
   The stand-in Neuralwatt endpoint the launcher reads a flex floor from, which is a server of this test's own so no test reaches
   Neuralwatt.
   */
  await using standIn = await startAFlexFloorStandIn({ floor: FLEX_FLOOR_OF_THE_SHIPPED_ROOM, },);
  /**
   What the launcher ended with.
   */
  const ended = await launch({
    folder: folder.path,
    launcherBin,
    runs,
    checkout,
    prompt,
    branch: theRunWorksInAWorktree ? 'fix/the-work' : branch,
    name: name ?? 'refused',
    wallSeconds,
    patienceSeconds,
    ...((provider === undefined) ? {} : { provider, }),
    ...((model === undefined) ? {} : { model, }),
    environment: {
      PI_RUNS_PROCESS_FOLDER: processes,
      [FLEX_FLOOR_ENDPOINT_VARIABLE]: standIn.url,
      // The read's bound is widened for this file, which checks the wiring of a launch: a scheduler stall of a loaded machine is
      // the machine's and not the wiring's. The shipped bound is asserted in `flex-floor-of-a-lane.unit.test.ts`.
      [FLEX_FLOOR_READ_MILLISECONDS_VARIABLE]: String(THE_BOUND_THIS_FILE_GIVES,),
      [NEURALWATT_KEY_VARIABLE]: A_STAND_IN_KEY,
      ...((graceSeconds === undefined) ? {} : { [A_GRACE_THE_TEST_NAMES]: String(graceSeconds,) }),
      ...environment,
    },
  },);
  /**
   Whether the run's scratch folder is a folder, which a control whose start could not make it says it is not: a file or a link
   under the name is no folder to read.
   */
  const scratchIsAFolder = statSync(scratchFolder, { throwIfNoEntry: false },)?.isDirectory() ?? false;
  return {
    ...ended,
    unitWasReached: existsSync(unitMarker,),
    unitWords: (await logIn(unitWords,)).split('\n',)
      .filter(function isAWord(line,) {
        return line !== '';
      },),
    home: folder.path,
    scratchFolderWasThereWhenTheUnitStarted: (await logIn(scratchThereWhenTheUnitStarted,)).trim() === 'there',
    runsFolderHolds: await entriesOrNothingIn(runs,),
    checkoutHolds: await readdir(checkout,),
    scratchFolderHolds: scratchIsAFolder
      ? (await entriesOrNothingIn(scratchFolder,)).toSorted()
      : [],
    scratchFolderKeptHolds: scratchIsAFolder
      ? (await entriesOrNothingIn(join(
        scratchFolder,
        KEPT_FOLDER_NAME,
      ),)).toSorted()
      : [],
    // What a start that could make no folder left under its name, read here because this test's own folder goes when the launch
    // returns.
    whatStandsUnderTheScratchFolderName: scratchIsAFolder ? '' : await textOrNothingIn(scratchFolder,),
  };
}

/**
 What a stand-in `systemd-run` recorded, or nothing when it recorded nothing because nothing asked it.

 @param marker - the file the stand-in records every call in

 @returns what it recorded, and nothing when the file is not there

 @example
 ```ts
 const asked = await askOfTheManager({ marker: unitMarker, });
 ```
 */
async function askOfTheManager({ marker }: { readonly marker: string },): Promise<{ readonly asked?: string }> {
  try {
    return { asked: await readFile(marker, 'utf8',), };
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== 'ENOENT') {
      throw error;
    }
    return {};
  }
}

/**
 Says that a refused start asked for no unit of the run's own name, while the question about the manager, which is a unit of its
 own, may have been asked.

 Why not "no unit at all": the question a start asks the manager is itself a unit, and a test that demanded silence there would fail
 for the right reason on the wrong subject.

 @param marker - the file the stand-in `systemd-run` records every call in

 @param runName - the run's name, which names the unit a start must not ask for

 @example
 ```ts
 await expectNoUnitOfTheRun({ marker: unitMarker, runName: 'refused', });
 ```
 */
async function expectNoUnitOfTheRun({
  marker,
  runName,
}: {
  readonly marker: string;
  readonly runName: string;
},): Promise<void> {
  /**
   What the launcher asked the manager for, which is nothing when the file is not there.
   */
  const { asked, } = await askOfTheManager({ marker, },);
  if (asked === undefined) {
    return;
  }
  /**
   The calls that name a unit.
   */
  const units = asked.split('\n',)
    .filter(function namesAUnit(line,) {
      return line.includes('--unit=',);
    },);
  for (const line of units) {
    expect(line,).toContain('-manager-check',);
  }
  expect(asked,).not.toContain(`--unit=${runName}.service`,);
}

await describe({
  name: 'start-pi-run-in-a-worktree',
  children: [
    it({
      name: 'refuses a run whose session would find a git that is not the policy wrapper before it asks git for the base, makes a worktree or starts a unit',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         Where the stand-ins of the launcher's own search path live.
         */
        const launcherBin = join(
          folder.path,
          'launcher-bin',
        );
        /**
         Where the stand-in of the session's own search path lives, which is what the launcher hands the session.
         */
        const sessionBin = join(
          folder.path,
          'session-bin',
        );
        /**
         The checkout the run would work in, which the launcher was told about.
         */
        const checkout = join(
          folder.path,
          'checkout',
        );
        /**
         The folder the run's folder goes in.
         */
        const runs = join(
          folder.path,
          'runs',
        );
        /**
         The prompt of the run.
         */
        const prompt = join(
          folder.path,
          'prompt.md',
        );
        /**
         Where the launcher's own launcher stand-in records what it was asked.
         */
        const launcherLog = join(
          folder.path,
          'launcher.log',
        );
        /**
         Where the launcher's own git stand-in records what it was asked, which is how the test sees that the base was never
         asked for.
         */
        const launcherGitLog = join(
          folder.path,
          'launcher-git.log',
        );
        /**
         The marker a unit would leave, which must never appear.
         */
        const unitMarker = join(
          folder.path,
          'unit-started',
        );
        await mkdir(
          checkout,
          { recursive: true, },
        );
        await mkdir(
          runs,
          { recursive: true, },
        );
        await writeFile(prompt, 'do the work',);
        /**
         The git the launcher itself uses, which records every question and answers only the checkout's root.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'git',
          body: `printf '%s\\n' "$*" >> '${launcherGitLog}'\ncase "$*" in\n  'rev-parse --show-toplevel')\n    printf '%s\\n' '${checkout}'\n    exit 0 ;;\n  *'rev-parse --path-format=absolute --absolute-git-dir'*)\n    mkdir --parents '${checkout}/.git'\n    printf '%s\\n' '${checkout}/.git'\n    exit 0 ;;\n  *'rev-parse --path-format=absolute --git-common-dir'*)\n    mkdir --parents '${checkout}/.git'\n    printf '%s\\n' '${checkout}/.git'\n    exit 0 ;;\nesac\nexit 1\n`,
        },);
        /**
         The environment launcher the launcher itself uses, which answers the session's PATH, and would record a question about dependencies if
         the launcher asked one.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'launcher',
          body: `printf '%s\\n' "$*" >> '${launcherLog}'\ncase "$*" in\n  'exec -- printenv PATH')\n    printf '%s\\n' '${sessionBin}${delimiter}/usr/bin'\n    exit 0 ;;\nesac\nexit 1\n`,
        },);
        /**
         The unit manager the launcher must never reach.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'systemd-run',
          body: `case "$*" in\n  *-manager-check*)\n    exit 0 ;;\nesac\nprintf '%s\\n' "$*" > '${unitMarker}'\nexit 0\n`,
        },);
        /**
         The manager this test reads a unit's name from, which is free because no unit holds it.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'systemctl',
          body: `printf '%s\\n' 'not-found'\nexit 0\n`,
        },);
        /**
         The git the session would find, which answers as the system git does.
         */
        await writeProgram({
          folder: sessionBin,
          name: 'git',
          body: `printf '%s\\n' "git: '${WRAPPER_COMMAND}' is not a git command. See 'git --help'." >&2\nexit 1\n`,
        },);
        /**
         What the launcher ended with.
         */
        const ended = await launch({
          folder: folder.path,
          launcherBin,
          runs,
          checkout,
          prompt,
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
        },);
        expect(ended.code,).toBe(1,);
        expect(ended.stderr,).toContain('refused: refusing to start',);
        expect(ended.stderr,).toContain(join(
          sessionBin,
          'git',
        ),);
        expect(ended.stderr,).toContain('.cache/monochromatic-git-policy-cli-bin',);
        // The base is read with git, and a git that is the wrong program cannot say whether the base names a commit, so the
        // wrong git is the reason a reader gets and the base is never asked about.
        expect(ended.stderr,).not.toContain('names no commit',);
        expect(await logIn(launcherGitLog,),).not.toContain('rev-parse --verify',);
        expect(ended.stdout,).not.toContain('dependencies:',);
        expect((await logIn(launcherLog,)).trim(),).toBe('exec -- printenv PATH',);
        await expectNoUnitOfTheRun({ marker: unitMarker, runName: 'refused', },);
        await expect(readdir(runs,),).resolves.toEqual([],);
      },
    },),
    it({
      name: 'refuses a run whose base names no commit, and says so only after the session git is shown to be the policy wrapper',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         Where the stand-ins of the launcher's own search path live.
         */
        const launcherBin = join(
          folder.path,
          'launcher-bin',
        );
        /**
         Where the stand-in of the session's own search path lives, which is what the launcher hands the session.
         */
        const sessionBin = join(
          folder.path,
          'session-bin',
        );
        /**
         The checkout the run would work in, which the launcher was told about and whose `main` holds no commit.
         */
        const checkout = join(
          folder.path,
          'checkout',
        );
        /**
         The folder the run's folder goes in.
         */
        const runs = join(
          folder.path,
          'runs',
        );
        /**
         The prompt of the run, which can be read.
         */
        const prompt = join(
          folder.path,
          'prompt.md',
        );
        /**
         Where the launcher's own git stand-in records what it was asked.
         */
        const launcherGitLog = join(
          folder.path,
          'launcher-git.log',
        );
        /**
         Where the session's git stand-in records what it was asked.
         */
        const sessionGitLog = join(
          folder.path,
          'session-git.log',
        );
        /**
         The marker a unit would leave, which must never appear.
         */
        const unitMarker = join(
          folder.path,
          'unit-started',
        );
        await mkdir(
          checkout,
          { recursive: true, },
        );
        await mkdir(
          runs,
          { recursive: true, },
        );
        await writeFile(prompt, 'do the work',);
        /**
         The git the launcher itself uses, which records every question and resolves no base.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'git',
          body: `printf '%s\\n' "$*" >> '${launcherGitLog}'\ncase "$*" in\n  'rev-parse --show-toplevel')\n    printf '%s\\n' '${checkout}'\n    exit 0 ;;\n  *'rev-parse --path-format=absolute --absolute-git-dir'*)\n    mkdir --parents '${checkout}/.git'\n    printf '%s\\n' '${checkout}/.git'\n    exit 0 ;;\n  *'rev-parse --path-format=absolute --git-common-dir'*)\n    mkdir --parents '${checkout}/.git'\n    printf '%s\\n' '${checkout}/.git'\n    exit 0 ;;\nesac\nprintf '%s\\n' 'fatal: Needed a single revision' >&2\nexit 1\n`,
        },);
        /**
         The environment launcher the launcher itself uses, which answers the session's PATH.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'launcher',
          body: `case "$*" in\n  'exec -- printenv PATH')\n    printf '%s\\n' '${sessionBin}${delimiter}/usr/bin'\n    exit 0 ;;\nesac\nexit 1\n`,
        },);
        /**
         The unit manager the launcher must never reach.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'systemd-run',
          body: `case "$*" in\n  *-manager-check*)\n    exit 0 ;;\nesac\nprintf '%s\\n' "$*" > '${unitMarker}'\nexit 0\n`,
        },);
        /**
         The manager this test reads a unit's name from, which is free because no unit holds it.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'systemctl',
          body: `printf '%s\\n' 'not-found'\nexit 0\n`,
        },);
        /**
         The git the session would find, which answers the policy namespace help as the wrapper does.
         */
        await writeProgram({
          folder: sessionBin,
          name: 'git',
          body: `printf '%s\\n' "$*" >> '${sessionGitLog}'\nprintf '%s\\n' '${WRAPPER_HELP_LINE}'\nexit 0\n`,
        },);
        /**
         The Pi the session would find, which prints its help and loads the extensions of an empty home.
         */
        await writeProgram({
          folder: sessionBin,
          name: 'pi',
          body: `printf '%s\\n' 'Usage: pi [options]'\nexit 0\n`,
        },);
        /**
         What the launcher ended with.
         */
        const ended = await launch({
          folder: folder.path,
          launcherBin,
          runs,
          checkout,
          prompt,
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
        },);
        expect(ended.code,).toBe(1,);
        // The wrapper answered before the base was read, so the line saying so is there: a launcher that asked the base first
        // would have refused before printing it.
        expect(ended.stdout,).toContain('answers as the policy wrapper',);
        expect(ended.stdout,).not.toContain('dependencies:',);
        expect(ended.stderr,).toContain('refused was not started',);
        expect(ended.stderr,).toContain('the base main names no commit',);
        expect(await logIn(sessionGitLog,),).toContain(`${WRAPPER_COMMAND} --help`,);
        expect(await logIn(launcherGitLog,),).toContain('rev-parse --verify --quiet main^{commit}',);
        await expectNoUnitOfTheRun({ marker: unitMarker, runName: 'refused', },);
        await expect(readdir(runs,),).resolves.toEqual([],);
      },
    },),
    it({
      name: 'refuses a run whose folder already holds the summary of a run that finished, and leaves that summary as it was',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         Where the stand-ins of the launcher's own search path live.
         */
        const launcherBin = join(
          folder.path,
          'launcher-bin',
        );
        /**
         Where the stand-in of the session's own search path lives.
         */
        const sessionBin = join(
          folder.path,
          'session-bin',
        );
        /**
         The checkout the run would work in.
         */
        const checkout = join(
          folder.path,
          'checkout',
        );
        /**
         The folder the run folders go in.
         */
        const runs = join(
          folder.path,
          'runs',
        );
        /**
         The prompt of the run, which can be read.
         */
        const prompt = join(
          folder.path,
          'prompt.md',
        );
        /**
         The folder the run was told to write into, which holds the summary of a run that finished.
         */
        const runFolder = join(
          runs,
          'refused-5',
        );
        /**
         The summary that was there before the launcher ran, in the bytes a reader would parse.
         */
        const summary = '{"endReason":"idle","lastAssistantText":"the review is written"}\n';
        /**
         The marker a unit would leave, which must never appear.
         */
        const unitMarker = join(
          folder.path,
          'unit-started',
        );
        await mkdir(
          checkout,
          { recursive: true, },
        );
        await mkdir(
          runFolder,
          { recursive: true, },
        );
        await writeFile(prompt, 'do the work',);
        await writeFile(
          join(
            runFolder,
            SUMMARY_FILE_NAME,
          ),
          summary,
        );
        /**
         The git the launcher itself uses, which resolves the base and the checkout's root.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'git',
          body: `case "$*" in\n  'rev-parse --show-toplevel')\n    printf '%s\\n' '${checkout}'\n    exit 0 ;;\n  *'rev-parse --path-format=absolute --absolute-git-dir'*)\n    mkdir --parents '${checkout}/.git'\n    printf '%s\\n' '${checkout}/.git'\n    exit 0 ;;\n  *'rev-parse --path-format=absolute --git-common-dir'*)\n    mkdir --parents '${checkout}/.git'\n    printf '%s\\n' '${checkout}/.git'\n    exit 0 ;;\n  *'rev-parse --verify'*)\n    printf '%s\\n' 'a-commit'\n    exit 0 ;;\nesac\nexit 1\n`,
        },);
        /**
         The environment launcher the launcher itself uses, which answers the session's PATH.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'launcher',
          body: `case "$*" in\n  'exec -- printenv PATH')\n    printf '%s\\n' '${sessionBin}${delimiter}/usr/bin'\n    exit 0 ;;\nesac\nexit 1\n`,
        },);
        /**
         The unit manager the launcher must never reach.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'systemd-run',
          body: `case "$*" in\n  *-manager-check*)\n    exit 0 ;;\nesac\nprintf '%s\\n' "$*" > '${unitMarker}'\nexit 0\n`,
        },);
        /**
         The manager this test reads a unit's name from, which is free because no unit holds it.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'systemctl',
          body: `printf '%s\\n' 'not-found'\nexit 0\n`,
        },);
        /**
         The git the session would find, which answers the policy namespace help as the wrapper does.
         */
        await writeProgram({
          folder: sessionBin,
          name: 'git',
          body: `printf '%s\\n' '${WRAPPER_HELP_LINE}'\nexit 0\n`,
        },);
        /**
         The Pi the session would find, which prints its help and loads the extensions of an empty home.
         */
        await writeProgram({
          folder: sessionBin,
          name: 'pi',
          body: `printf '%s\\n' 'Usage: pi [options]'\nexit 0\n`,
        },);
        /**
         What the launcher ended with.
         */
        const ended = await launch({
          folder: folder.path,
          launcherBin,
          runs,
          checkout,
          prompt,
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
          runNumber: 5,
        },);
        expect(ended.code,).toBe(1,);
        expect(ended.stderr,).toContain('refused was not started',);
        expect(ended.stderr,).toContain(runFolder,);
        expect(ended.stderr,).toContain(SUMMARY_FILE_NAME,);
        expect(ended.stderr,).toContain('--run=<number>',);
        expect(ended.stdout,).not.toContain('dependencies:',);
        await expectNoUnitOfTheRun({ marker: unitMarker, runName: 'refused', },);
        expect(await readdir(runFolder,),).toEqual([SUMMARY_FILE_NAME,],);
        expect(await readFile(
          join(
            runFolder,
            SUMMARY_FILE_NAME,
          ),
          'utf8',
        ),).toBe(summary,);
      },
    },),
    it({
      name: 'refuses a run whose folder holds what an attempt killed before its summary left, and leaves that attempt records as they were',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         Where the stand-ins of the launcher's own search path live.
         */
        const launcherBin = join(
          folder.path,
          'launcher-bin',
        );
        /**
         Where the stand-in of the session's own search path lives.
         */
        const sessionBin = join(
          folder.path,
          'session-bin',
        );
        /**
         The checkout the run would work in.
         */
        const checkout = join(
          folder.path,
          'checkout',
        );
        /**
         The folder the run folders go in.
         */
        const runs = join(
          folder.path,
          'runs',
        );
        /**
         The prompt of the run, which can be read.
         */
        const prompt = join(
          folder.path,
          'prompt.md',
        );
        /**
         The folder the run was told to write into, which holds what an attempt at it left when it was killed before its summary.
         */
        const runFolder = join(
          runs,
          'refused-5',
        );
        /**
         What that attempt printed as it crashed, which no later attempt may truncate away.
         */
        const earlierStandardError = 'ORIGINAL-CRASHED-RUN-STDERR\n';
        /**
         The marker a unit would leave, which must never appear.
         */
        const unitMarker = join(
          folder.path,
          'unit-started',
        );
        await mkdir(
          checkout,
          { recursive: true, },
        );
        await mkdir(
          runFolder,
          { recursive: true, },
        );
        await writeFile(prompt, 'do the work',);
        await writeFile(
          join(
            runFolder,
            'stderr.log',
          ),
          earlierStandardError,
        );
        /**
         The git the launcher itself uses, which resolves the base and the checkout's root.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'git',
          body: `case "$*" in\n  'rev-parse --show-toplevel')\n    printf '%s\\n' '${checkout}'\n    exit 0 ;;\n  *'rev-parse --path-format=absolute --absolute-git-dir'*)\n    mkdir --parents '${checkout}/.git'\n    printf '%s\\n' '${checkout}/.git'\n    exit 0 ;;\n  *'rev-parse --path-format=absolute --git-common-dir'*)\n    mkdir --parents '${checkout}/.git'\n    printf '%s\\n' '${checkout}/.git'\n    exit 0 ;;\n  *'rev-parse --verify'*)\n    printf '%s\\n' 'a-commit'\n    exit 0 ;;\nesac\nexit 1\n`,
        },);
        /**
         The environment launcher the launcher itself uses, which answers the session's PATH.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'launcher',
          body: `case "$*" in\n  'exec -- printenv PATH')\n    printf '%s\\n' '${sessionBin}${delimiter}/usr/bin'\n    exit 0 ;;\nesac\nexit 1\n`,
        },);
        /**
         The unit manager the launcher must never reach.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'systemd-run',
          body: `case "$*" in\n  *-manager-check*)\n    exit 0 ;;\nesac\nprintf '%s\\n' "$*" > '${unitMarker}'\nexit 0\n`,
        },);
        /**
         The manager this test reads a unit's name from, which is free because no unit holds it.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'systemctl',
          body: `printf '%s\\n' 'not-found'\nexit 0\n`,
        },);
        /**
         The git the session would find, which answers the policy namespace help as the wrapper does.
         */
        await writeProgram({
          folder: sessionBin,
          name: 'git',
          body: `printf '%s\\n' '${WRAPPER_HELP_LINE}'\nexit 0\n`,
        },);
        /**
         The Pi the session would find, which prints its help and loads the extensions of an empty home.
         */
        await writeProgram({
          folder: sessionBin,
          name: 'pi',
          body: `printf '%s\\n' 'Usage: pi [options]'\nexit 0\n`,
        },);
        /**
         What the launcher ended with.
         */
        const ended = await launch({
          folder: folder.path,
          launcherBin,
          runs,
          checkout,
          prompt,
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
          runNumber: 5,
        },);
        expect(ended.code,).toBe(1,);
        expect(ended.stderr,).toContain('refused was not started',);
        expect(ended.stderr,).toContain(runFolder,);
        expect(ended.stderr,).toContain('stderr.log',);
        expect(ended.stdout,).not.toContain('dependencies:',);
        await expectNoUnitOfTheRun({ marker: unitMarker, runName: 'refused', },);
        expect(await readdir(runFolder,),).toEqual(['stderr.log',],);
        expect(await readFile(
          join(
            runFolder,
            'stderr.log',
          ),
          'utf8',
        ),).toBe(earlierStandardError,);
      },
    },),
    it({
      name: 'says what Pi printed when Pi left before the run started, so the batch names the cause and not the unit memory line',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         Where the stand-ins of the launcher's own search path live.
         */
        const launcherBin = join(
          folder.path,
          'launcher-bin',
        );
        /**
         Where the stand-in of the session's own search path lives.
         */
        const sessionBin = join(
          folder.path,
          'session-bin',
        );
        /**
         The checkout the run would work in.
         */
        const checkout = join(
          folder.path,
          'checkout',
        );
        /**
         The folder the run's folder goes in.
         */
        const runs = join(
          folder.path,
          'runs',
        );
        /**
         The prompt of the run, which can be read.
         */
        const prompt = join(
          folder.path,
          'prompt.md',
        );
        await mkdir(
          checkout,
          { recursive: true, },
        );
        await mkdir(
          runs,
          { recursive: true, },
        );
        await writeFile(prompt, 'do the work',);
        /**
         The git the launcher itself uses, which resolves the base and the checkout's root.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'git',
          body: `case "$*" in\n  'rev-parse --show-toplevel')\n    printf '%s\\n' '${checkout}'\n    exit 0 ;;\n  *'rev-parse --path-format=absolute --absolute-git-dir'*)\n    mkdir --parents '${checkout}/.git'\n    printf '%s\\n' '${checkout}/.git'\n    exit 0 ;;\n  *'rev-parse --path-format=absolute --git-common-dir'*)\n    mkdir --parents '${checkout}/.git'\n    printf '%s\\n' '${checkout}/.git'\n    exit 0 ;;\n  *'rev-parse --verify'*)\n    printf '%s\\n' 'a-commit'\n    exit 0 ;;\nesac\nexit 1\n`,
        },);
        /**
         The environment launcher the launcher itself uses, which answers the session's PATH and the node the unit runs.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'launcher',
          body: `case "$*" in\n  'exec -- printenv PATH')\n    printf '%s\\n' '${sessionBin}${delimiter}/usr/bin'\n    exit 0 ;;\n  *'command -v node')\n    printf '%s\\n' '${process.execPath}'\n    exit 0 ;;\nesac\nexit 1\n`,
        },);
        /**
         The manager this test reads a unit's name from, which is free because no unit holds it. It answers slowly enough that
         the unit's waiter has ended by the time the launcher looks again, so the wait reads the waiter gone rather than
         spending its one-minute look interval.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'systemctl',
          body: `sleep 0.2\nprintf '%s\\n' 'not-found'\nexit 0\n`,
        },);
        /**
         The unit manager, which writes what a driver writes for a Pi that would not load its extensions, prints the block
         systemd-run prints for a failed unit, and ends with a failing status.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'systemd-run',
          body: `case "$*" in\n  *-manager-check*)\n    exit 0 ;;\nesac\nfor word in "$@"; do\n  case "$word" in\n    --run-folder=*)\n      runFolder="\${word#--run-folder=}"\n      ;;\n  esac\ndone\nprintf '%s\\n' '{"endReason":"pi-exited","piExit":{"code":1}}' > "$runFolder/summary.json"\nprintf '%s\\n' '${EXTENSION_ERROR}' '    at loadOne (file:///repo/a.ts:12:9)' '${PI_ADVICE}' > "$runFolder/stderr.log"\nprintf '%s\\n' 'Finished with result: exit-code' 'Memory peak: 12.0M'\nexit 1\n`,
        },);
        /**
         The git the session would find, which answers the policy namespace help as the wrapper does.
         */
        await writeProgram({
          folder: sessionBin,
          name: 'git',
          body: `printf '%s\\n' '${WRAPPER_HELP_LINE}'\nexit 0\n`,
        },);
        /**
         The Pi the session would find, which loads its extensions and prints its help.
         */
        await writeProgram({
          folder: sessionBin,
          name: 'pi',
          body: `printf '%s\\n' 'Usage: pi [options]'\nexit 0\n`,
        },);
        /**
         What the launcher ended with.
         */
        const ended = await launch({
          folder: folder.path,
          launcherBin,
          runs,
          checkout,
          prompt,
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
        },);
        /**
         Everything the launcher printed, which is what a batch keeps and reads its one line from.
         */
        const printed = `${ended.stdout}${ended.stderr}`;
        expect(ended.code,).toBe(1,);
        expect(printed,).not.toContain('Memory peak: 12.0M Pi');
        // The reason comes after the unit's own block, so the line a batch prints carries Pi's words rather than the memory line.
        expect(reasonInFailedStart({ output: printed, },).reason,).toContain('Cannot find module',);
        expect(entryLineOf({
          name: 'refused',
          started: {
            status: ended.code,
            output: printed,
          },
        },),).toContain('Cannot find module',);
        expect(entryLineOf({
          name: 'refused',
          started: {
            status: ended.code,
            output: printed,
          },
        },),).not.toContain('Memory peak',);
      },
    },),
    it({
      name: 'refuses a run that names a closed pool before it makes the worktree or starts a unit, and names the pools to take instead',
      fn: async () => {
        /**
         The owner's reason the pool takes no new run, which the refusal carries.
         */
        const reason = NEURALWATT_STANDARD.closed?.reason ?? '';
        expect(reason.length,).toBeGreaterThan(0,);
        const answered = await launchThroughTheStandIns({
          provider: NEURALWATT_STANDARD.provider,
          model: NEURALWATT_STANDARD.model,
          branch: 'fix/the-work',
        },);
        expect(answered.code,).toBe(CLOSED_POOL_EXIT_STATUS,);
        expect(answered.stderr,).toContain(NEURALWATT_STANDARD.name,);
        expect(answered.stderr,).toContain(reason,);
        expect(answered.stderr,).toContain(`--provider=${OPENCODE_GO.provider} --model=${OPENCODE_GO.model}`,);
        expect(answered.stderr,)
          .toContain(`--provider=${NEURALWATT_DEEPSEEK_FLEX.provider} --model=${NEURALWATT_DEEPSEEK_FLEX.model}`,);
        // Neither a worktree nor a run folder was made, no unit was asked for, and nothing was asked of the session.
        expect(answered.checkoutHolds,).toEqual([],);
        expect(answered.runsFolderHolds,).toEqual([],);
        expect(answered.unitWasReached,).toBe(false,);
        expect(answered.stdout,).not.toContain('answers as the policy wrapper',);
      },
    },),
    it({
      name: 'takes the qwen plan\'s DeepSeek pool when its command line names no provider, and gives the run that pool\'s provider, model and wall clock',
      fn: async () => {
        const answered = await launchThroughTheStandIns({},);
        expect(answered.unitWasReached,).toBe(true,);
        expect(answered.code,).not.toBe(CLOSED_POOL_EXIT_STATUS,);
        // The unit's own command line is what the pool gate counts, so the run holds the slot it took for its whole life.
        expect(answered.unitWords,).toContain(`--provider=${QWEN_PLAN_DEEPSEEK.provider}`,);
        expect(answered.unitWords,).toContain(`--model=${QWEN_PLAN_DEEPSEEK.model}`,);
        // The pool is named beside the counts a reader weighs, and nothing tells that reader the pool gate chose it.
        expect(answered.stdout,).toContain(`pool: ${QWEN_PLAN_DEEPSEEK.name},`,);
        expect(answered.stdout,).toContain('the first open pool a run that names no provider may take',);
        expect(answered.stderr,).not.toContain('takes no new run',);
        // A pool that answers more slowly gets more wall clock, as it does when the pool gate moves a run here.
        expect(answered.unitWords,).toContain(`--property=RuntimeMaxSec=${String(runtimeMaxSecondsOf({
          wallSeconds: wallSecondsOn({
            wallSeconds: WALL_SECONDS_OF_A_TEST_RUN,
            wallFactor: QWEN_PLAN_DEEPSEEK.wallFactor,
          },),
        },),)}`,);
        expect(answered.runsFolderHolds.some(function isTheRunsFolder(entry,) {
          return entry.startsWith('refused-',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'takes opencode-go when the qwen plan\'s DeepSeek pool is closed, and never the closed pool',
      fn: async () => {
        const answered = await launchThroughTheStandIns({
          environment: { [POOL_LIMITS_VARIABLE]: `${QWEN_PLAN_DEEPSEEK.name}=0`, },
        },);
        expect(answered.unitWasReached,).toBe(true,);
        expect(answered.code,).not.toBe(CLOSED_POOL_EXIT_STATUS,);
        expect(answered.unitWords,).toContain(`--provider=${OPENCODE_GO.provider}`,);
        expect(answered.unitWords,).toContain(`--model=${OPENCODE_GO.model}`,);
        expect(answered.stdout,).toContain(`pool: ${OPENCODE_GO.name},`,);
        // The closed pool is named in the counts beside the pool the run took, and not as the pool it took.
        expect(answered.stdout,).not.toContain(`pool: ${QWEN_PLAN_DEEPSEEK.name},`,);
      },
    },),
    it({
      name: 'takes Neuralwatt\'s flex pool when the two pools before it are full, counting the runs the pool gate counts',
      fn: async () => {
        const answered = await launchThroughTheStandIns({
          environment: {
            [POOL_LIMITS_VARIABLE]: `${QWEN_PLAN_DEEPSEEK.name}=1,${OPENCODE_GO.name}=1`,
          },
          otherLaunchers: [
            {
              name: 'another-run',
              pool: QWEN_PLAN_DEEPSEEK,
            },
            {
              name: 'another-review',
              pool: OPENCODE_GO,
            },
          ],
        },);
        expect(answered.unitWasReached,).toBe(true,);
        expect(answered.unitWords,).toContain(`--model=${NEURALWATT_DEEPSEEK_FLEX.model}`,);
        expect(answered.stdout,).toContain(`pool: ${NEURALWATT_DEEPSEEK_FLEX.name},`,);
        // The count the choice was read from is the one the line prints, so a reader sees the pools that were full.
        expect(answered.stdout,).toContain(`${QWEN_PLAN_DEEPSEEK.name} 1/1`,);
        expect(answered.stdout,).toContain(`${OPENCODE_GO.name} 1/1`,);
      },
    },),
    it({
      name: 'refuses a run that names no provider when every pool it may take is closed, naming each pool and why',
      fn: async () => {
        /**
         The pools the run may take, which this test closes the open ones of.
         */
        const defaults = PROVIDER_POOLS.filter(function takesDefaultRuns(pool,) {
          return pool.takesDefaultRuns;
        },);
        const answered = await launchThroughTheStandIns({
          environment: {
            [POOL_LIMITS_VARIABLE]: defaults.filter(function isOpen(pool,) {
              return !poolTakesNoNewRun({ pool, },);
            },)
              .map(function closedByTheCaller(pool,) {
                return `${pool.name}=0`;
              },)
              .join(',',),
          },
        },);
        expect(answered.code,).toBe(NO_SLOT_EXIT_STATUS,);
        // Every pool the run may take is named with why it takes no run now, so a reader is not left guessing which was full.
        for (const pool of defaults) {
          expect(answered.stderr,).toContain(`${pool.name}:`,);
        }
        expect(answered.stderr,).toContain(`${POOL_LIMITS_VARIABLE} set its limit to zero`,);
        expect(answered.stderr,).toContain(NEURALWATT_STANDARD.closed?.reason ?? '',);
        expect(answered.stderr,).toContain('No pool a run that names no provider may take has room now:',);
        // A refused start makes no worktree, no run folder and no unit.
        expect(answered.unitWasReached,).toBe(false,);
        expect(answered.checkoutHolds,).toEqual([],);
        expect(answered.runsFolderHolds,).toEqual([],);
      },
    },),
    it({
      name: 'refuses a run that names no provider when every pool it may take is full, naming each pool and its count',
      fn: async () => {
        /**
         The pools the run may take, which this test fills with one run each.
         */
        const open = PROVIDER_POOLS.filter(function takesDefaultRunsAndIsOpen(pool,) {
          return pool.takesDefaultRuns && (!poolTakesNoNewRun({ pool, },));
        },);
        const answered = await launchThroughTheStandIns({
          environment: {
            [POOL_LIMITS_VARIABLE]: open.map(function oneRunOfRoom(pool,) {
              return `${pool.name}=1`;
            },)
              .join(',',),
          },
          otherLaunchers: open.map(function aRunOn(pool,) {
            return {
              name: `another-${pool.name}`,
              pool: {
                provider: pool.provider,
                model: pool.model,
              },
            };
          },),
        },);
        expect(answered.code,).toBe(NO_SLOT_EXIT_STATUS,);
        for (const pool of open) {
          expect(answered.stderr,).toContain(`${pool.name}: full: 1 going of the 1 it takes`,);
        }
        expect(answered.unitWasReached,).toBe(false,);
        expect(answered.runsFolderHolds,).toEqual([],);
      },
    },),
    it({
      name: 'refuses a run that names no provider when the units going cannot be read, naming the fault rather than guessing a pool',
      fn: async () => {
        const answered = await launchThroughTheStandIns({ unitsCannotBeListed: true, },);
        expect(answered.code,).toBe(1,);
        expect(answered.stderr,).toContain('could not list the Pi units',);
        expect(answered.unitWasReached,).toBe(false,);
        expect(answered.checkoutHolds,).toEqual([],);
        expect(answered.runsFolderHolds,).toEqual([],);
      },
    },),
    it({
      name: 'refuses a run that names only a model, and says which model it kept instead of claiming the command line named nothing',
      fn: async () => {
        const answered = await launchThroughTheStandIns({ model: NEURALWATT_KIMI_FLEX.model, },);
        expect(answered.code,).toBe(CLOSED_POOL_EXIT_STATUS,);
        expect(answered.stderr,).toContain(NEURALWATT_KIMI_FLEX.name,);
        expect(answered.stderr,).toContain(NEURALWATT_KIMI_FLEX.closed?.reason ?? '',);
        // The command line named a model, so the refusal says which one it kept and what the launcher took for the provider
        // instead of telling its reader the command line named nothing.
        expect(answered.stderr,)
          .toContain(`named no provider, so this command took ${NEURALWATT_STANDARD.provider} and kept the model it named, ${NEURALWATT_KIMI_FLEX.model}`,);
        expect(answered.stderr,).not.toContain('named no provider and no model',);
        // The old sentence said the run would have taken the default provider and model, which is not what happened here.
        expect(answered.stderr,).not.toContain('would have taken this command\'s default provider and model',);
        expect(answered.unitWasReached,).toBe(false,);
        expect(answered.runsFolderHolds,).toEqual([],);
      },
    },),
    it({
      name: 'takes a run naming the closed pool once the limits variable gives the pool room, and hands that variable to its unit',
      fn: async () => {
        /**
         The limit the caller gives the closed pool, which is another pool's own limit rather than a number written down here.
         */
        const given = `${NEURALWATT_STANDARD.name}=${String(NEURALWATT_DEEPSEEK_FLEX.limit,)}`;
        const answered = await launchThroughTheStandIns({
          provider: NEURALWATT_STANDARD.provider,
          model: NEURALWATT_STANDARD.model,
          environment: { [POOL_LIMITS_VARIABLE]: given, },
        },);
        expect(answered.unitWasReached,).toBe(true,);
        expect(answered.code,).not.toBe(CLOSED_POOL_EXIT_STATUS,);
        expect(answered.stderr,).not.toContain('takes no new run',);
        // The unit is given the same setting the launcher was: a unit inherits nothing from the shell that asked for it, and the
        // driver inside it reads the variable again before it starts Pi.
        expect(answered.unitWords,).toContain(`--setenv=${POOL_LIMITS_VARIABLE}=${given}`,);
        // The run's own folder was made, beside the answer about Pi kept for the starts that follow.
        expect(answered.runsFolderHolds.some(function isTheRunsFolder(entry,) {
          return entry.startsWith('refused-',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'keeps the owner\'s reason when a caller closes a pool the owner had already closed',
      fn: async () => {
        const answered = await launchThroughTheStandIns({
          model: NEURALWATT_KIMI_FLEX.model,
          environment: { [POOL_LIMITS_VARIABLE]: `${NEURALWATT_KIMI_FLEX.name}=0`, },
        },);
        expect(answered.code,).toBe(CLOSED_POOL_EXIT_STATUS,);
        // Both reasons reach the reader: the caller's zero is what takes no new run now, and the owner's words are why the pool
        // was set aside before that.
        expect(answered.stderr,).toContain(`${POOL_LIMITS_VARIABLE} set its limit to zero`,);
        expect(answered.stderr,).toContain(NEURALWATT_KIMI_FLEX.closed?.reason ?? '',);
      },
    },),
    it({
      name: 'takes a run that names an open pool, and reaches its unit',
      fn: async () => {
        const answered = await launchThroughTheStandIns({
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
        },);
        expect(answered.unitWasReached,).toBe(true,);
        expect(answered.code,).not.toBe(CLOSED_POOL_EXIT_STATUS,);
        expect(answered.stderr,).not.toContain('takes no new run',);
        // A caller who set no limits gets no limits word in the unit, so the unit's environment is never a setting of this
        // command's own making.
        expect(answered.unitWords.filter(function isTheLimitsWord(word,) {
          return word.startsWith(`--setenv=${POOL_LIMITS_VARIABLE}=`,);
        },),).toEqual([],);
      },
    },),
    it({
      name: 'starts the first run of a computer whose runs folder is not there yet, as number one',
      fn: async () => {
        const answered = await launchThroughTheStandIns({
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
          runsFolderIsNotThere: true,
        },);
        expect(answered.stderr,).not.toContain('ENOENT',);
        expect(answered.unitWasReached,).toBe(true,);
        expect(answered.runsFolderHolds,).toContain('refused-1',);
      },
    },),
    it({
      name: 'starts a run in a checkout that holds no folder of Pi plugins, and says nothing about their built files',
      fn: async () => {
        const answered = await launchThroughTheStandIns({
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
        },);
        expect(answered.unitWasReached,).toBe(true,);
        // A checkout of another shape owes no built file, so a start there says nothing about plugins: a line per start about files
        // a checkout never had is one a reader learns to skip.
        expect(`${answered.stdout}${answered.stderr}`,).not.toContain('pi plugins',);
      },
    },),
    it({
      name: 'starts a run whose plugin folder holds a package that owes a build this checkout cannot make, saying one line naming it',
      fn: async () => {
        const answered = await launchThroughTheStandIns({
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
          withAPluginThatOwesABuild: true,
        },);
        expect(answered.unitWasReached,).toBe(true,);
        // The build this checkout has no bundler for fails, and the start goes ahead on the file that was there: one line names the
        // plugin, what the build answered and the command that mends it by hand.
        expect(answered.stderr,).toContain(`could not rebuild package/pi-plugin/${PLUGIN_THAT_OWES_A_BUILD.name}`,);
        expect(answered.stderr,).toContain(`pants --no-pantsd export-codegen //package/pi-plugin/${PLUGIN_THAT_OWES_A_BUILD.name}:build`,);
        // The line stands twice because a start asks twice: once before it makes the worktree and once just before its unit starts, so
        // a merge that lands while the worktree is made is built before Pi loads the files. A single answer here would be the window
        // this start closes.
        expect(answered.stderr.split('could not rebuild',).length - 1,).toBe(2,);
      },
    },),
    it({
      name: 'clears the scratch folder of a run whose unit has ended, and keeps the keep/ its brief left a report in',
      fn: async () => {
        const answered = await launchThroughTheStandIns({
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
          withScratchFolder: true,
        },);
        expect(answered.unitWasReached,).toBe(true,);
        expect(answered.scratchFolderHolds,).toEqual([KEPT_FOLDER_NAME,],);
        expect(answered.scratchFolderKeptHolds,).toEqual(['report.md',],);
        expect(answered.stdout,).toContain(`refused: the scratch folder`,);
        expect(answered.stdout,).toContain('2 entries removed',);
        expect(answered.stdout,).toContain(`cleared beside ${KEPT_FOLDER_NAME}/`,);
      },
    },),
    it({
      name: 'keeps the scratch folder of a run whose own work still runs, and says why it stays',
      fn: async () => {
        const answered = await launchThroughTheStandIns({
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
          withScratchFolder: true,
          withOwnWorkStillRunning: true,
        },);
        expect(answered.unitWasReached,).toBe(true,);
        expect(answered.scratchFolderHolds,).toEqual([
          'build',
          KEPT_FOLDER_NAME,
          'keepsake',
        ],);
        expect(answered.stdout,).toContain('own work still runs',);
        expect(answered.stdout,).not.toContain('cleared beside',);
      },
    },),
    it({
      name: 'ends within its grace after a run whose own work never ends, rather than waiting the run\'s wall clock',
      fn: async () => {
        /**
         How long the control lets the run last. The launcher's wait after the run's end was the run's own wall clock, so this is
         the number that made a launcher of 2026-12-08 wait thirty-one hours for a lock-holding process a test of its round left.
         */
        const WALL_SECONDS_FAR_BEYOND_THE_BOUND = 3_600;
        const answered = await launchThroughTheStandIns({
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
          withScratchFolder: true,
          // A process of the run's own, working in its run folder, which is what the launcher reads as the work it must wait for.
          withOwnWorkStillRunning: true,
          // A run on a branch of its own, because a run that only reads is never resumed and so never waits for its own work.
          theRunWorksInAWorktree: true,
          // A run that finished its turn, which is the one ending whose launcher waits for the work it left running.
          runEndedOnItsOwnTerms: true,
          wallSeconds: WALL_SECONDS_FAR_BEYOND_THE_BOUND,
          graceSeconds: A_GRACE_SHORT_ENOUGH_FOR_A_TEST,
          patienceSeconds: A_BOUND_THE_CONTROL_NAMES + PATIENCE_SECONDS,
        },);
        expect(answered.unitWasReached,).toBe(true,);
        // The bound this control names: the launcher is a process the round's name waits on, so a launcher that outlives its run's
        // end by more than its grace must not be one a session has to find and stop by hand.
        expect(answered.elapsedMilliseconds,).toBeLessThan(A_BOUND_THE_CONTROL_NAMES * 1_000,);
        expect(answered.stdout,).toContain('ended its turn while its own work runs',);
        // No session file is named by this run's summary, so the step says it could not resume and keeps the worktree, which is what
        // it may do without starting a second launch.
        expect(answered.stdout,).toContain('the agent was not resumed',);
        expect(answered.stdout,).toContain('worktree kept',);
      },
    },),
    it({
      name: 'keeps the worktree and the scratch folder of a resumed launch that finds no record of the run first clock',
      fn: async () => {
        /**
         How long the control lets the run last, which no wait after its end may follow.
         */
        const WALL_SECONDS_FAR_BEYOND_THE_BOUND = 3_600;
        await using folder = await makeFolder();
        /**
         What a resumed launch is told it is: a wake of an earlier launch of the same run started it.
         */
        const A_RESUMED_LAUNCH = '1';
        const answered = await launchThroughTheStandIns({
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
          withScratchFolder: true,
          withOwnWorkStillRunning: true,
          withANoteFromAnEarlierWake: true,
          // The reader's probe F: the note is there and its wake wrote no record, which is what `main`'s launcher leaves behind.
          theNoteCarriesNoRecord: true,
          // The process began under the launcher before this one, so this launch's own clock stands after it.
          theClockTheProcessStartedOn: THE_CLOCK_THE_PROCESS_STARTED_ON,
          theRunWorksInAWorktree: true,
          runEndedOnItsOwnTerms: true,
          wallSeconds: WALL_SECONDS_FAR_BEYOND_THE_BOUND,
          graceSeconds: A_GRACE_SHORT_ENOUGH_FOR_A_TEST,
          patienceSeconds: A_BOUND_THE_CONTROL_NAMES + PATIENCE_SECONDS,
          environment: { PI_RUN_WAKES: A_RESUMED_LAUNCH, },
        },);
        expect(answered.unitWasReached,).toBe(true,);
        expect(answered.elapsedMilliseconds,).toBeLessThan(A_BOUND_THE_CONTROL_NAMES * 1_000,);
        // A resumed launch that cannot know when its run began keeps what the run left: no process is called a stranger, the
        // worktree is kept and nothing is cleared.
        expect(answered.stdout,).not.toContain('started before this run did');
        expect(answered.stdout,).not.toContain('worktree remove status');
        expect(answered.stdout,).not.toContain('is cleared');
        expect(answered.stdout,).toContain('worktree kept',);
        expect(answered.scratchFolderHolds,).not.toEqual([],);
      },
    },),
    it({
      name: 'keeps the worktree and the scratch folder of a resumed launch whose record names a process and no run first clock',
      fn: async () => {
        /**
         How long the control lets the run last, which no wait after its end may follow.
         */
        const WALL_SECONDS_FAR_BEYOND_THE_BOUND = 3_600;
        const answered = await launchThroughTheStandIns({
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
          withScratchFolder: true,
          withOwnWorkStillRunning: true,
          withANoteFromAnEarlierWake: true,
          // The reader's probe C: a record that names a process and carries no clock of the run before it.
          theRecordCarriesNoRunStart: true,
          theClockTheProcessStartedOn: THE_CLOCK_THE_PROCESS_STARTED_ON,
          theRunWorksInAWorktree: true,
          runEndedOnItsOwnTerms: true,
          wallSeconds: WALL_SECONDS_FAR_BEYOND_THE_BOUND,
          graceSeconds: A_GRACE_SHORT_ENOUGH_FOR_A_TEST,
          patienceSeconds: A_BOUND_THE_CONTROL_NAMES + PATIENCE_SECONDS,
          environment: { PI_RUN_WAKES: '1', },
        },);
        expect(answered.unitWasReached,).toBe(true,);
        expect(answered.elapsedMilliseconds,).toBeLessThan(A_BOUND_THE_CONTROL_NAMES * 1_000,);
        expect(answered.stdout,).not.toContain('started before this run did');
        expect(answered.stdout,).not.toContain('worktree remove status');
        expect(answered.stdout,).not.toContain('is cleared');
        expect(answered.stdout,).toContain('worktree kept',);
        expect(answered.scratchFolderHolds,).not.toEqual([],);
      },
    },),
    it({
      name: 'reads a process older than the first launch clock as a stranger, and ends the launch as one with no work of its own',
      fn: async () => {
        /**
         How long the control lets the run last, which no wait after its end may follow.
         */
        const WALL_SECONDS_FAR_BEYOND_THE_BOUND = 3_600;
        const answered = await launchThroughTheStandIns({
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
          withScratchFolder: true,
          withOwnWorkStillRunning: true,
          withANoteFromAnEarlierWake: true,
          // A record that carries the first launcher's clock, and a process that began before that clock: no launch of this run began
          // it, so it is no work of the run in any launch of it.
          theRecordNamesThisRunStart: true,
          theClockTheProcessStartedOn: THE_CLOCK_BEFORE_THE_FIRST_CLOCK,
          theRunWorksInAWorktree: true,
          runEndedOnItsOwnTerms: true,
          wallSeconds: WALL_SECONDS_FAR_BEYOND_THE_BOUND,
          graceSeconds: A_GRACE_SHORT_ENOUGH_FOR_A_TEST,
          patienceSeconds: A_BOUND_THE_CONTROL_NAMES + PATIENCE_SECONDS,
          environment: { PI_RUN_WAKES: '1', },
        },);
        expect(answered.unitWasReached,).toBe(true,);
        expect(answered.elapsedMilliseconds,).toBeLessThan(A_BOUND_THE_CONTROL_NAMES * 1_000,);
        // One line names it, nothing waits for it and nothing wakes the run about it: the launch ends as one with no work of its own
        // does, so its clean worktree is removed and its scratch folder is cleared.
        expect(answered.stdout,).toContain('started before this run did');
        expect(answered.stdout,).toContain('process 9001',);
        expect(answered.stdout,).not.toContain('waiting for it, then resuming the session');
        expect(answered.stdout,).not.toContain('has had its one wake and still runs');
        expect(answered.stdout,).toContain('worktree remove status',);
      },
    },),
    it({
      name: 'ends within its bound, keeps the worktree and names the process when the work has had its one wake and still runs',
      fn: async () => {
        /**
         How long the control lets the run last, which no wait after its end may follow.
         */
        const WALL_SECONDS_FAR_BEYOND_THE_BOUND = 3_600;
        const answered = await launchThroughTheStandIns({
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
          withScratchFolder: true,
          // A process of the run's own, working in its run folder, that never ends.
          withOwnWorkStillRunning: true,
          // This launch continues a wake: its prompt is that wake's note, and the note's folder records the process it was about.
          withANoteFromAnEarlierWake: true,
          // The summary names a session file, as a real one does, so this is the shape that used to resume a finished round again and
          // again, once per launch, each resume a whole session of the owner's own.
          summaryNamesASession: true,
          theRunWorksInAWorktree: true,
          runEndedOnItsOwnTerms: true,
          wallSeconds: WALL_SECONDS_FAR_BEYOND_THE_BOUND,
          graceSeconds: A_GRACE_SHORT_ENOUGH_FOR_A_TEST,
          patienceSeconds: A_BOUND_THE_CONTROL_NAMES + PATIENCE_SECONDS,
        },);
        expect(answered.unitWasReached,).toBe(true,);
        // The bound this control names: a process that has had its one wake is waited for by nothing and wakes the run no second time.
        expect(answered.elapsedMilliseconds,).toBeLessThan(A_BOUND_THE_CONTROL_NAMES * 1_000,);
        expect(answered.stdout,).toContain('has had its one wake and still runs',);
        expect(answered.stdout,).toContain('process 9001',);
        expect(answered.stdout,).toContain('worktree kept',);
        // No second wake: nothing in what the launcher printed says it started a session.
        expect(answered.stdout,).not.toContain('resumed run ended with status',);
      },
    },),
    it({
      name: 'keeps the worktree and the scratch folder of a resumed launch whose earlier wake named a process older than its own clock',
      fn: async () => {
        /**
         How long the control lets the run last, which no wait after its end may follow.
         */
        const WALL_SECONDS_FAR_BEYOND_THE_BOUND = 3_600;
        const answered = await launchThroughTheStandIns({
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
          withScratchFolder: true,
          withOwnWorkStillRunning: true,
          withANoteFromAnEarlierWake: true,
          // The reader's p4: the process began under the launcher before this one, so this launch's own clock stands after it.
          theClockTheProcessStartedOn: THE_CLOCK_THE_PROCESS_STARTED_ON,
          // The wake's record carries the first launcher's own run start, which stands before the process: one run, one clock.
          theRecordNamesThisRunStart: true,
          summaryNamesASession: true,
          theRunWorksInAWorktree: true,
          runEndedOnItsOwnTerms: true,
          wallSeconds: WALL_SECONDS_FAR_BEYOND_THE_BOUND,
          graceSeconds: A_GRACE_SHORT_ENOUGH_FOR_A_TEST,
          patienceSeconds: A_BOUND_THE_CONTROL_NAMES + PATIENCE_SECONDS,
        },);
        expect(answered.unitWasReached,).toBe(true,);
        expect(answered.elapsedMilliseconds,).toBeLessThan(A_BOUND_THE_CONTROL_NAMES * 1_000,);
        // The process the earlier wake named is this run's work, not a stranger: the launch ends, and the line says the worktree is
        // kept and names the process.
        expect(answered.stdout,).toContain('has had its one wake and still runs',);
        expect(answered.stdout,).toContain('process 9001',);
        expect(answered.stdout,).toContain('worktree kept',);
        // No removal of the worktree is asked for, and no scratch folder a process works in is cleared: the run's work may still be
        // writing there.
        expect(answered.stdout,).not.toContain('worktree remove status',);
        expect(answered.stdout,).not.toContain('is cleared');
        expect(answered.stdout,).not.toContain('started before this run did',);
        expect(answered.scratchFolderHolds,).not.toEqual([]);
      },
    },),
    it({
      name: 'makes the run\'s scratch folder before its unit starts, and hands that same folder to the unit',
      fn: async () => {
        const answered = await launchThroughTheStandIns({
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
        },);
        expect(answered.unitWasReached,).toBe(true,);
        /**
         The folder the launcher named to its unit.
         */
        const handed = answered.unitWords.find(function isTheScratchWord(word,) {
          return word.startsWith('--scratch-folder=',);
        },);
        expect(handed,).toBe(`--scratch-folder=${join(answered.home, 'temp', 'agent', `refused${SCRATCH_FOLDER_NAME_END}`)}`,);
        // The unit manager looked for the folder as it was asked to start the run, so this says the folder was there before the
        // unit was, rather than one the run made later.
        expect(answered.scratchFolderWasThereWhenTheUnitStarted,).toBe(true,);
        expect(answered.stdout,).toContain(`scratch folder: ${join(answered.home, 'temp', 'agent', `refused${SCRATCH_FOLDER_NAME_END}`)} was made`,);
      },
    },),
    it({
      name: 'leaves a scratch folder that is already there as it is, and says it was already there rather than made',
      fn: async () => {
        const answered = await launchThroughTheStandIns({
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
          withScratchFolder: true,
        },);
        expect(answered.unitWasReached,).toBe(true,);
        expect(answered.scratchFolderWasThereWhenTheUnitStarted,).toBe(true,);
        expect(answered.stdout,).toContain('was already there, and is left as it is',);
        expect(answered.stdout,).not.toContain(' was made',);
        // The folder the run left before this start wrote nothing of its own over: what it held went at the run's end as it does,
        // and the kept folder is what stayed.
        expect(answered.scratchFolderHolds,).toEqual([KEPT_FOLDER_NAME,],);
        expect(answered.scratchFolderKeptHolds,).toEqual(['report.md',],);
      },
    },),
    it({
      name: 'refuses a start whose scratch folder\'s name a file of somebody else\'s holds, before a worktree, a run folder or a unit, and leaves that file',
      fn: async () => {
        const answered = await launchThroughTheStandIns({
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
          scratchFolderIsAPath: true,
        },);
        expect(answered.code,).toBe(1,);
        expect(answered.stderr,).toContain('was not started:',);
        expect(answered.stderr,).toContain('the scratch folder');
        expect(answered.stderr,).toContain('is not a folder');
        expect(answered.unitWasReached,).toBe(false,);
        // The checks passed before the folder was weighed, so their answer is kept beside the runs as it is for every start that
        // gets that far; what no start makes is a run folder of its own or a worktree.
        expect(answered.runsFolderHolds.filter(function isARunFolder(entry,) {
          return entry.startsWith('refused-',);
        },),).toEqual([],);
        expect(answered.checkoutHolds,).toEqual([],);
        // What stood under the name is still there, and this start wrote nothing of its own into it.
        expect(answered.whatStandsUnderTheScratchFolderName,).toBe('a file somebody else left',);
      },
    },),
    it({
      name: 'refuses a home that is not an absolute path before it makes a worktree, a run folder or a unit, naming the folder every run\'s scratch lives in',
      fn: async () => {
        const answered = await launchThroughTheStandIns({
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
          environment: { HOME: 'a-home-that-names-no-place', },
        },);
        expect(answered.code,).toBe(1,);
        expect(answered.stderr,).toContain('the folder every run\'s scratch lives in is not an absolute path',);
        expect(answered.stderr,).toContain('a-home-that-names-no-place');
        expect(answered.unitWasReached,).toBe(false,);
        expect(answered.runsFolderHolds,).toEqual([],);
        expect(answered.checkoutHolds,).toEqual([],);
      },
    },),
    it({
      name: 'refuses a run whose name holds a path separator before it makes a worktree, a run folder or a unit, saying where its scratch folder would land',
      fn: async () => {
        const answered = await launchThroughTheStandIns({
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
          name: 'refused/outside',
        },);
        expect(answered.code,).toBe(1,);
        expect(answered.stderr,).toContain('holds a path separator',);
        expect(answered.stderr,).toContain('refused/outside',);
        expect(answered.unitWasReached,).toBe(false,);
        expect(answered.runsFolderHolds,).toEqual([],);
        expect(answered.checkoutHolds,).toEqual([],);
      },
    },),
    it({
      name: 'makes the worktree and starts the run without an install of its own or a question about which node to run, because the wrapper\'s add copies node_modules and the launcher already runs on its node (issue 6339)',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         Where the stand-ins of the launcher's own search path live.
         */
        const launcherBin = join(
          folder.path,
          'launcher-bin',
        );
        /**
         Where the stand-in of the session's own search path lives.
         */
        const sessionBin = join(
          folder.path,
          'session-bin',
        );
        /**
         The checkout the run would work in, which the launcher was told about and where its worktree goes.
         */
        const checkout = join(
          folder.path,
          'checkout',
        );
        /**
         The folder the run's folder goes in.
         */
        const runs = join(
          folder.path,
          'runs',
        );
        /**
         The prompt of the run, which can be read.
         */
        const prompt = join(
          folder.path,
          'prompt.md',
        );
        /**
         Where the launcher's launcher stand-in records every question and the folder it was asked in, which is how this test sees
         whether an install ran in the worktree.
         */
        const launcherLog = join(
          folder.path,
          'launcher.log',
        );
        /**
         The folder the process table is read from, which holds only what this test put there.
         */
        const processes = join(
          folder.path,
          'processes',
        );
        /**
         The marker a unit would leave, which says the launch got past the checks, the worktree and the decision about its
         dependencies.
         */
        const unitMarker = join(
          folder.path,
          'unit-started',
        );
        /**
         The words the unit manager was asked with, one per line, which is where this control reads the node the driver runs on.
         */
        const unitWords = join(
          folder.path,
          'unit-words',
        );
        await mkdir(
          checkout,
          { recursive: true, },
        );
        await mkdir(
          runs,
          { recursive: true, },
        );
        await mkdir(
          processes,
          { recursive: true, },
        );
        await writeFile(prompt, 'do the work',);
        /**
         The git the launcher itself uses, which resolves the checkout's root and the base, makes the folder the worktree add
         names, and answers the questions a finished run is asked about its worktree. It is a stand-in: no worktree of this
         repository is made here.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'git',
          body: `case "$*" in\n  'rev-parse --show-toplevel')\n    printf '%s\\n' '${checkout}'\n    exit 0 ;;\n  *'rev-parse --path-format=absolute --absolute-git-dir'*)\n    mkdir --parents '${checkout}/.git'\n    printf '%s\\n' '${checkout}/.git'\n    exit 0 ;;\n  *'rev-parse --path-format=absolute --git-common-dir'*)\n    mkdir --parents '${checkout}/.git'\n    printf '%s\\n' '${checkout}/.git'\n    exit 0 ;;\n  *'rev-parse --verify'*)\n    printf '%s\\n' 'a-commit'\n    exit 0 ;;\n  *'worktree add'*)\n    for word in "$@"; do\n      case "$word" in\n        '${checkout}'/*)\n          mkdir --parents "$word"\n          ;;\n      esac\n    done\n    exit 0 ;;\n  *'symbolic-ref'*)\n    printf '%s\\n' 'refs/heads/fix/the-work'\n    exit 0 ;;\n  *'status --porcelain'*)\n    exit 0 ;;\nesac\nexit 0\n`,
        },);
        /**
         The environment launcher the launcher itself uses, which records every question beside the folder it was asked in and answers the
         session's `PATH`. Every other question, the node question this start no longer asks among them, ends with a refusal, so a
         start that still asks it fails here rather than waiting out a bound.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'launcher',
          body: `printf '%s\\t%s\\n' "$PWD" "$*" >> '${launcherLog}'\ncase "$*" in\n  'exec -- printenv PATH')\n    printf '%s\\n' '${sessionBin}${delimiter}/usr/bin'\n    exit 0 ;;\nesac\nexit 1\n`,
        },);
        /**
         The manager this test reads a unit's name from, which is free because no unit holds it. It answers slowly enough that
         the unit's waiter has ended by the time the launcher looks again, so the wait reads the waiter gone rather than
         spending its one-minute look interval.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'systemctl',
          body: `sleep 0.2\nprintf '%s\\n' 'not-found'\nexit 0\n`,
        },);
        /**
         The unit manager, which records the words it was asked with, leaves the marker, writes what a driver writes for a run
         that finished its work, and ends with a success.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'systemd-run',
          body: `case "$*" in\n  *-manager-check*)\n    exit 0 ;;\nesac\nprintf '%s\\n' "$@" > '${unitWords}'\nfor word in "$@"; do\n  case "$word" in\n    --run-folder=*)\n      runFolder="\${word#--run-folder=}"\n      ;;\n  esac\ndone\nprintf '%s\\n' 'the unit started' > '${unitMarker}'\nprintf '%s\\n' '{"endReason":"idle"}' > "$runFolder/summary.json"\nprintf '%s\\n' 'the run finished its work' > "$runFolder/stderr.log"\nexit 0\n`,
        },);
        /**
         The git the session would find, which answers the policy namespace help as the wrapper does.
         */
        await writeProgram({
          folder: sessionBin,
          name: 'git',
          body: `printf '%s\\n' '${WRAPPER_HELP_LINE}'\nexit 0\n`,
        },);
        /**
         The Pi the session would find, which loads its extensions and prints its help.
         */
        await writeProgram({
          folder: sessionBin,
          name: 'pi',
          body: `printf '%s\\n' 'Usage: pi [options]'\nexit 0\n`,
        },);
        /**
         What the launcher ended with.
         */
        const ended = await launch({
          folder: folder.path,
          launcherBin,
          runs,
          checkout,
          prompt,
          branch: 'fix/the-work',
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
          environment: { PI_RUNS_PROCESS_FOLDER: processes, },
        },);
        /**
         Every question the launcher asked the environment launcher, each as the folder it was asked in and its words.
         */
        const asked = (await logIn(launcherLog,)).split('\n',)
          .filter(function isAQuestion(line,) {
            return line !== '';
          },);
        expect(existsSync(unitMarker,),).toBe(true,);
        // The worktree add reached the stand-in, so the launch got past the worktree and the check below is not silence from a
        // start that never made one.
        expect(ended.stdout,).toContain('worktree add: status 0',);
        expect(asked.some(function installsDependencies(question,) {
          return question.includes('pnpm install',);
        },),).toBe(false,);
        // The one question the launcher still asks mise is there, so the check above is not an empty log passing for no install;
        // and the node it runs the driver on is the node running the launcher, which no question asks mise for.
        expect(asked.some(function asksTheSessionPath(question,) {
          return question.endsWith('exec -- printenv PATH',);
        },),).toBe(true,);
        expect(asked.some(function asksForTheNode(question,) {
          return question.includes('command -v node',);
        },),).toBe(false,);
        /**
         The words the unit manager was asked with, one per line.
         */
        const unit = (await readFile(unitWords, 'utf8',)).split('\n',);
        expect(unit,).toContain(process.execPath,);
        // Where the worktree's node_modules comes from is said once, so a reader of a launch log keeps the answer the old status
        // line gave.
        expect(ended.stdout,).toContain('dependencies:',);
        expect(ended.stdout,).toContain('node_modules',);
      },
    },),
    it({
      name: 'says which of the queue\'s four states the relink handed over for its worktree is in, naming the folder it read, and says a state it cannot read as that rather than as done (issue 6339)',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         Where the stand-ins of the launcher's own search path live, whose `git` answers which queue the worktree's record is in.
         */
        const launcherBin = join(
          folder.path,
          'launcher-bin',
        );
        /**
         Where the stand-in of the session's own search path lives.
         */
        const sessionBin = join(
          folder.path,
          'session-bin',
        );
        /**
         The checkout the runs would work in, which is where their worktrees go.
         */
        const checkout = join(
          folder.path,
          'checkout',
        );
        /**
         The prompt of every run here, which can be read.
         */
        const prompt = join(
          folder.path,
          'prompt.md',
        );
        /**
         The folder the runs' own folders go in, which the launcher reads before it makes anything.
         */
        const runs = join(
          folder.path,
          'runs',
        );
        /**
         The common Git directory the stand-in `git` names, which holds the queue this control seeds: a folder of the test's own, so
         no queue of this machine is read.
         */
        const commonDirectory = join(
          folder.path,
          'common',
        );
        /**
         The queue's work folder, which the launcher says it read: the wrapper's own name for it
         (`package/git-policy/cli/src/native/landing/work_item_record.rs`, `WORK_DIRECTORY`).
         */
        const workFolder = join(
          commonDirectory,
          'monochromatic-git-policy-cli',
          'work',
        );
        /**
         The name of the run whose worktree the queue holds a record for in each of its four states.
         */
        const NAMED_BY_THE_QUEUE: Readonly<Record<'pending' | 'claimed' | 'done' | 'failed', string>> = {
          pending: 'queue-pending',
          claimed: 'queue-claimed',
          done: 'queue-done',
          failed: 'queue-failed',
        };
        /**
         The name of the run whose worktree no record of the queue names.
         */
        const UNNAMED_BY_THE_QUEUE = 'queue-none';
        /**
         The name of the run whose queue the stand-in `git` refuses to name at all.
         */
        const WITH_NO_QUEUE_IT_CAN_FIND = 'queue-unreadable';
        /**
         The moment the queue stamped each record with, which is a boundary input rather than a clock: it is the wrapper's
         `toISOString` shape (`package/git-policy/cli/src/native/foundation/iso_time.rs`), and the older stamp beside the newer one
         is what says which record a worktree added twice leaves behind.
         */
        const STAMPED_EARLIER = '2026-12-01T00:00:00.000Z';
        const STAMPED_LATER = '2026-12-02T00:00:00.000Z';
        /**
         The worktree the launcher makes for one run, read from the package so a change to where a run's worktree goes breaks this
         control rather than leaving it standing for a path nothing makes.
         */
        function worktreeOf(name: string,): string {
          return worktreeFolderOf({
            checkoutFolder: checkout,
            runName: name,
          },);
        }
        /**
         One record of the wrapper's queue, built the way the wrapper writes it: the fields of `WorkItem::encode`
         (`package/git-policy/cli/src/native/landing/work_item_record.rs`), the relink entry of `item_of`
         (`package/git-policy/cli/src/native/repair/package_repair_relink_work_item.rs`), and the object name `object_name_of`
         derives from the worktree's path and the moment it was queued.
         */
        function relinkRecordOf({
          worktree,
          created,
        }: {
          readonly worktree: string;
          readonly created: string;
        },): { readonly name: string; readonly text: string } {
          const oid = createHash('sha256',)
            .update(`${worktree}\n${created}`,)
            .digest('hex',)
            .slice(0, 40,);
          const name = `relink-${oid}`;
          return {
            name,
            text: JSON.stringify({
              v: 1,
              tries: 0,
              repository: worktree,
              repositoryHex: Buffer.from(worktree,)
                .toString('hex',),
              gitDir: commonDirectory,
              gitDirHex: Buffer.from(commonDirectory,)
                .toString('hex',),
              kind: 'relink',
              id: name,
              ref: 'refs/monochromatic/relink',
              oid,
              parent: JSON.stringify({
                root: worktree,
                tools: ['pnpm',],
              },),
              created,
            },),
          };
        }
        /**
         Writes one record into one of the queue's state folders.
         */
        async function queueRecord({
          state,
          worktree,
          created,
        }: {
          readonly state: string;
          readonly worktree: string;
          readonly created: string;
        },): Promise<void> {
          const record = relinkRecordOf({
            worktree,
            created,
          },);
          const stateFolder = join(
            workFolder,
            state,
          );
          await mkdir(stateFolder, { recursive: true, },);
          await writeFile(join(
            stateFolder,
            record.name,
          ), record.text,);
        }
        await mkdir(
          checkout,
          { recursive: true, },
        );
        await mkdir(
          runs,
          { recursive: true, },
        );
        await writeFile(prompt, 'do the work',);
        // One record in each of the queue's four states, each naming the worktree of the run this control launches for it.
        await queueRecord({ state: 'pending', worktree: worktreeOf(NAMED_BY_THE_QUEUE.pending,), created: STAMPED_LATER, },);
        await queueRecord({ state: 'claimed', worktree: worktreeOf(NAMED_BY_THE_QUEUE.claimed,), created: STAMPED_LATER, },);
        await queueRecord({ state: 'done', worktree: worktreeOf(NAMED_BY_THE_QUEUE.done,), created: STAMPED_LATER, },);
        await queueRecord({ state: 'failed', worktree: worktreeOf(NAMED_BY_THE_QUEUE.failed,), created: STAMPED_LATER, },);
        // A worktree added twice leaves two records: the older one gave up on a worktree that was removed, and the newer one says
        // what became of the worktree standing there now.
        await queueRecord({ state: 'failed', worktree: worktreeOf(NAMED_BY_THE_QUEUE.done,), created: STAMPED_EARLIER, },);
        /**
         The git the launcher itself uses, which resolves the checkout's root, the base and the common Git directory, makes the
         folder the worktree add names, and answers the questions a finished run is asked about its worktree. It is a stand-in: no
         worktree of this repository is made here, and its answer about the common Git directory is the folder this control seeded.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'git',
          body: `case "$*" in\n  'rev-parse --show-toplevel')\n    printf '%s\\n' '${checkout}'\n    exit 0 ;;\n  *'rev-parse --path-format=absolute --absolute-git-dir'*)\n    mkdir --parents '${checkout}/.git'\n    printf '%s\\n' '${checkout}/.git'\n    exit 0 ;;\n  *'rev-parse --path-format=absolute --git-common-dir'*)\n    mkdir --parents '${checkout}/.git'\n    printf '%s\\n' '${checkout}/.git'\n    exit 0 ;;\n  'rev-parse --git-common-dir')\n    if [ -z "$FIXTURE_COMMON_DIRECTORY" ]; then\n      printf '%s\\n' 'git: the common directory cannot be read' >&2\n      exit 1\n    fi\n    printf '%s\\n' "$FIXTURE_COMMON_DIRECTORY"\n    exit 0 ;;\n  *'rev-parse --verify'*)\n    printf '%s\\n' 'a-commit'\n    exit 0 ;;\n  *'worktree add'*)\n    for word in "$@"; do\n      case "$word" in\n        '${checkout}'/*)\n          mkdir --parents "$word"\n          ;;\n      esac\n    done\n    exit 0 ;;\n  *'symbolic-ref'*)\n    printf '%s\\n' 'refs/heads/fix/the-work'\n    exit 0 ;;\n  *'status --porcelain'*)\n    exit 0 ;;\nesac\nexit 0\n`,
        },);
        /**
         The environment launcher the launcher itself uses, which answers the session's `PATH` and the node the unit runs.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'launcher',
          body: `case "$*" in\n  'exec -- printenv PATH')\n    printf '%s\\n' '${sessionBin}${delimiter}/usr/bin'\n    exit 0 ;;\n  *'command -v node'*)\n    printf '%s\\n' '${process.execPath}'\n    exit 0 ;;\nesac\nexit 0\n`,
        },);
        /**
         The manager this test reads a unit's name from, which is free because no unit holds it.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'systemctl',
          body: `sleep 0.2\nprintf '%s\\n' 'not-found'\nexit 0\n`,
        },);
        /**
         The unit manager, which leaves the marker, writes what a driver writes for a run that finished its work, and ends with a
         success.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'systemd-run',
          body: `case "$*" in\n  *-manager-check*)\n    exit 0 ;;\nesac\nfor word in "$@"; do\n  case "$word" in\n    --run-folder=*)\n      runFolder="\${word#--run-folder=}"\n      ;;\n  esac\ndone\nprintf '%s\\n' '{"endReason":"idle"}' > "$runFolder/summary.json"\nprintf '%s\\n' 'the run finished its work' > "$runFolder/stderr.log"\nexit 0\n`,
        },);
        /**
         The git the session would find, which answers the policy namespace help as the wrapper does.
         */
        await writeProgram({
          folder: sessionBin,
          name: 'git',
          body: `printf '%s\\n' '${WRAPPER_HELP_LINE}'\nexit 0\n`,
        },);
        /**
         The Pi the session would find, which loads its extensions and prints its help.
         */
        await writeProgram({
          folder: sessionBin,
          name: 'pi',
          body: `printf '%s\\n' 'Usage: pi [options]'\nexit 0\n`,
        },);
        /**
         Launches one run whose queue the stand-in `git` finds, or whose queue it cannot name when no folder is given.
         */
        async function launchWithTheQueueAt({
          name,
          common,
        }: {
          readonly name: string;
          readonly common?: string;
        },): Promise<string> {
          /**
           The folder the process table is read from, which holds only what this test put there.
           */
          const processes = join(
            folder.path,
            `processes-${name}`,
          );
          await mkdir(
            processes,
            { recursive: true, },
          );
          const ended = await launch({
            folder: folder.path,
            launcherBin,
            runs,
            checkout,
            prompt,
            name,
            branch: 'fix/the-work',
            provider: OPENCODE_GO.provider,
            model: OPENCODE_GO.model,
            environment: {
              PI_RUNS_PROCESS_FOLDER: processes,
              ...(common === undefined ? {} : { FIXTURE_COMMON_DIRECTORY: common }),
            },
          },);
          return ended.stdout;
        }
        /**
         What the four launches whose worktree the queue names printed, and the two it does not.
         */
        const printedForPending = await launchWithTheQueueAt({ name: NAMED_BY_THE_QUEUE.pending, common: commonDirectory, },);
        const printedForClaimed = await launchWithTheQueueAt({ name: NAMED_BY_THE_QUEUE.claimed, common: commonDirectory, },);
        const printedForDone = await launchWithTheQueueAt({ name: NAMED_BY_THE_QUEUE.done, common: commonDirectory, },);
        const printedForFailed = await launchWithTheQueueAt({ name: NAMED_BY_THE_QUEUE.failed, common: commonDirectory, },);
        const printedForNoRecord = await launchWithTheQueueAt({ name: UNNAMED_BY_THE_QUEUE, common: commonDirectory, },);
        const printedForNoQueue = await launchWithTheQueueAt({ name: WITH_NO_QUEUE_IT_CAN_FIND, },);
        // Each launch says the state of its own worktree's record, names the folder it read, and still makes the worktree and
        // starts the run: reading the queue is no part of the worktree add. The add's own line is asserted first, so a launch that
        // never reached the queue's line fails there rather than passing for a fixture that made nothing.
        expect(printedForPending,).toContain('worktree add: status 0',);
        expect(printedForPending,).toContain(`relink: pending for this worktree, in the queue at ${workFolder}`,);
        expect(printedForClaimed,).toContain(`relink: claimed for this worktree, in the queue at ${workFolder}`,);
        expect(printedForDone,).toContain(`relink: done for this worktree, in the queue at ${workFolder}`,);
        expect(printedForFailed,).toContain(`relink: failed for this worktree, in the queue at ${workFolder}`,);
        // A worktree no record names is said as that, and the line still names where it looked.
        expect(printedForNoRecord,).toContain(`relink: the queue at ${workFolder} holds no record naming this worktree`,);
        expect(printedForNoRecord,).not.toContain('relink: done',);
        // A queue the launcher cannot find is said as a state it could not read, never as a finished relink.
        expect(printedForNoQueue,).toContain('relink: the state could not be read:',);
        expect(printedForNoQueue,).not.toContain('relink: done',);
      },
    },),
    it({
      name: 'takes a run that names Pi\'s virtual writer with the pair it named, and says its router may take the members while the run holds no slot in any pool',
      fn: async () => {
        const answered = await launchThroughTheStandIns({
          provider: VIRTUAL_WRITER.provider,
          model: VIRTUAL_WRITER.model,
        },);
        expect(answered.unitWasReached,).toBe(true,);
        expect(answered.stderr,).not.toContain('takes no new run',);
        // The unit keeps the virtual pair, because that pair is what lets the plugin's router move a refused request on: rewriting it
        // into one member's pair would pin the run to that member.
        expect(answered.unitWords,).toContain(`--provider=${VIRTUAL_WRITER.provider}`,);
        expect(answered.unitWords,).toContain(`--model=${VIRTUAL_WRITER.model}`,);
        // The line names every pool the router may take, and says the run holds no slot in any of them.
        for (const pool of VIRTUAL_WRITER.memberPools) {
          expect(answered.stdout,).toContain(pool.name,);
        }
        expect(answered.stdout,).toContain(`pool: ${VIRTUAL_WRITER.provider}/${VIRTUAL_WRITER.model},`,);
        expect(answered.stdout,).toContain('holds no slot in any pool',);
        // The run may last as long as the slowest pool of that order would give it, because the router can land there.
        expect(answered.unitWords,).toContain(`--property=RuntimeMaxSec=${String(runtimeMaxSecondsOf({
          wallSeconds: wallSecondsOn({
            wallSeconds: WALL_SECONDS_OF_A_TEST_RUN,
            wallFactor: Math.max(...VIRTUAL_WRITER.memberPools.map(function wallFactorOf(pool,) {
              return pool.wallFactor;
            },),),
          },),
        },),)}`,);
        expect(answered.runsFolderHolds.some(function isTheRunsFolder(entry,) {
          return entry.startsWith('refused-',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'takes the first pool of the order for a run that names no provider while a run on the virtual writer goes, because that run holds no slot in that pool',
      fn: async () => {
        const answered = await launchThroughTheStandIns({
          environment: { [POOL_LIMITS_VARIABLE]: `${QWEN_PLAN_DEEPSEEK.name}=1`, },
          otherLaunchers: [
            {
              name: 'another-run',
              pool: {
                provider: VIRTUAL_WRITER.provider,
                model: VIRTUAL_WRITER.model,
              },
            },
          ],
        },);
        expect(answered.unitWasReached,).toBe(true,);
        // A run on the virtual writer is counted in no pool, so the first pool's own room is still free for a run whose command
        // line names no provider.
        expect(answered.stdout,).toContain(`${QWEN_PLAN_DEEPSEEK.name} 0/1`,);
        expect(answered.unitWords,).toContain(`--provider=${QWEN_PLAN_DEEPSEEK.provider}`,);
        expect(answered.unitWords,).toContain(`--model=${QWEN_PLAN_DEEPSEEK.model}`,);
      },
    },),
    it({
      name: 'starts a run on the virtual writer while every member\'s own room is full, because a run on it holds no slot in any pool',
      fn: async () => {
        /**
         The pools the virtual writer's router may take, each given one slot for this command.
         */
        const members = VIRTUAL_WRITER.memberPools;
        const answered = await launchThroughTheStandIns({
          provider: VIRTUAL_WRITER.provider,
          model: VIRTUAL_WRITER.model,
          environment: {
            [POOL_LIMITS_VARIABLE]: members.map(function oneSlot(pool,) {
              return `${pool.name}=1`;
            },)
              .join(',',),
          },
          otherLaunchers: members.map(function aRunOn(pool,) {
            return {
              name: `another-${pool.name}`,
              pool: {
                provider: pool.provider,
                model: pool.model,
              },
            };
          },),
        },);
        expect(answered.unitWasReached,).toBe(true,);
        expect(answered.code,).not.toBe(NO_SLOT_EXIT_STATUS,);
        // Each member's own room is full for the runs pinned to it, and the run on the selection starts anyway.
        for (const pool of members) {
          expect(answered.stdout,).toContain(`${pool.name} 1/1`,);
        }
        expect(answered.stdout,).toContain('holds no slot in any pool',);
      },
    },),
    it({
      name: 'takes a run that names the qwen plan\'s DeepSeek pool, which the owner reopened for the short reviews',
      fn: async () => {
        const answered = await launchThroughTheStandIns({
          provider: QWEN_PLAN_DEEPSEEK.provider,
          model: QWEN_PLAN_DEEPSEEK.model,
        },);
        expect(answered.unitWasReached,).toBe(true,);
        expect(answered.code,).not.toBe(CLOSED_POOL_EXIT_STATUS,);
        expect(answered.stderr,).not.toContain('takes no new run',);
      },
    },),
    it({
      name: 'takes a run whose provider and model belong to no pool, and reaches its unit',
      fn: async () => {
        const answered = await launchThroughTheStandIns({
          provider: 'synthetic',
          model: 'moonshotai/Kimi-K3.1-Pro',
        },);
        expect(answered.unitWasReached,).toBe(true,);
        expect(answered.code,).not.toBe(CLOSED_POOL_EXIT_STATUS,);
        expect(answered.stderr,).not.toContain('takes no new run',);
      },
    },),
    it({
      name: 'refuses a run that names a pool when the pool limits setting cannot be read, before the worktree or a unit, naming the setting and its fault',
      fn: async () => {
        /**
         A setting this command cannot read: a limit that is no whole number.
         */
        const unreadable = `${OPENCODE_GO.name}=twenty`;
        const answered = await launchThroughTheStandIns({
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
          environment: { [POOL_LIMITS_VARIABLE]: unreadable, },
        },);
        expect(answered.code,).toBe(1,);
        expect(answered.stderr,).toContain(POOL_LIMITS_VARIABLE,);
        expect(answered.stderr,).toContain(unreadable,);
        expect(answered.stderr,).not.toContain('\n    at ',);
        expect(answered.unitWasReached,).toBe(false,);
        expect(answered.runsFolderHolds,).toEqual([],);
        expect(answered.checkoutHolds,).toEqual([],);
      },
    },),
    it({
      name: 'takes a run that belongs to no pool even when the pool limits setting cannot be read',
      fn: async () => {
        const answered = await launchThroughTheStandIns({
          provider: 'synthetic',
          model: 'moonshotai/Kimi-K3.1-Pro',
          environment: { [POOL_LIMITS_VARIABLE]: 'not-a-pool=3', },
        },);
        expect(answered.unitWasReached,).toBe(true,);
        expect(answered.stderr,).not.toContain(POOL_LIMITS_VARIABLE,);
      },
    },),
    it({
      name: 'gives each of two starts of one name its own run folder when the second reads the runs folder while the first is making its worktree',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The fork of the run both starts ask for, which names its unit, its run folder and its scratch folder.
         */
        const runName = 'same-instant';
        /**
         Where the stand-ins of the launcher's own search path live.
         */
        const launcherBin = join(folder.path, 'launcher-bin',);
        /**
         Where the stand-in of the session's own search path lives.
         */
        const sessionBin = join(folder.path, 'session-bin',);
        /**
         The checkout the run would work in.
         */
        const checkout = join(folder.path, 'checkout',);
        /**
         The folder the run folders go in.
         */
        const runs = join(folder.path, 'runs',);
        /**
         The prompt of the run.
         */
        const prompt = join(folder.path, 'prompt.md',);
        /**
         The folder the process table is read from, which holds no launcher, so neither start counts the other.
         */
        const processes = join(folder.path, 'processes',);
        /**
         The marker the held `git worktree add` leaves when it begins waiting, which is the moment the second start may read the
          runs folder.
         */
        const holding = join(folder.path, 'the-first-start-is-making-its-worktree',);
        /**
         The file the test writes to let the held `git worktree add` answer.
         */
        const release = join(folder.path, 'release-the-worktree-add',);
        await mkdir(checkout, { recursive: true, },);
        await mkdir(runs, { recursive: true, },);
        await mkdir(processes, { recursive: true, },);
        await writeFile(prompt, 'do the work',);
        /**
         The git the launcher itself uses. Its `worktree add` is the step the first start is held at, which is after the number it
          read and before the folder it would make: a start that names `HOLD_THE_WORKTREE_ADD_UNTIL` writes that marker and waits for
          the file the test names, so the other start reads the runs folder in that window. It is a stand-in: no worktree of this
          repository is made here.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'git',
          body: `case "$*" in\n  'rev-parse --show-toplevel')\n    printf '%s\\n' '${checkout}'\n    exit 0 ;;\n  *'rev-parse --path-format=absolute --absolute-git-dir'*)\n    mkdir --parents '${checkout}/.git'\n    printf '%s\\n' '${checkout}/.git'\n    exit 0 ;;\n  *'rev-parse --path-format=absolute --git-common-dir'*)\n    mkdir --parents '${checkout}/.git'\n    printf '%s\\n' '${checkout}/.git'\n    exit 0 ;;\n  *'rev-parse --verify'*)\n    printf '%s\\n' 'a-commit'\n    exit 0 ;;\n  *'worktree add'*)\n    if [ -n "$HOLD_THE_WORKTREE_ADD_UNTIL" ]; then\n      printf '%s\\n' 'waiting' > "$HOLD_THE_WORKTREE_ADD_UNTIL"\n      seen=0\n      while [ ! -f "$RELEASE_THE_WORKTREE_ADD" ] && [ "$seen" -lt 1200 ]; do\n        sleep 0.05\n        seen=$((seen + 1))\n      done\n      if [ ! -f "$RELEASE_THE_WORKTREE_ADD" ]; then\n        printf '%s\\n' 'the worktree add was never released' >&2\n        exit 1\n      fi\n    fi\n    for word in "$@"; do\n      case "$word" in\n        '${checkout}'/*)\n          mkdir --parents "$word"\n          ;;\n      esac\n    done\n    exit 0 ;;\n  *'symbolic-ref'*)\n    printf '%s\\n' 'refs/heads/fix/the-work'\n    exit 0 ;;\n  *'status --porcelain'*)\n    exit 0 ;;\nesac\nexit 0\n`,
        },);
        /**
         The environment launcher the launcher itself uses, which answers the session's `PATH` and the node the unit runs.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'launcher',
          body: `case "$*" in\n  'exec -- printenv PATH')\n    printf '%s\\n' '${sessionBin}${delimiter}/usr/bin'\n    exit 0 ;;\n  *'command -v node'*)\n    printf '%s\\n' '${process.execPath}'\n    exit 0 ;;\nesac\nexit 1\n`,
        },);
        /**
         The manager this test reads a unit's name from, which is free because no unit holds it. It answers slowly enough that the
          unit's waiter has ended by the time the launcher looks again.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'systemctl',
          body: `sleep 0.2\nprintf '%s\\n' 'not-found'\nexit 0\n`,
        },);
        /**
         The unit manager, which writes the summary a driver writes into the folder it was told, so each start's own folder is where
          the record of its run lands.
         */
        await writeProgram({
          folder: launcherBin,
          name: 'systemd-run',
          body: `case "$*" in\n  *-manager-check*)\n    exit 0 ;;\nesac\nfor word in "$@"; do\n  case "$word" in\n    --run-folder=*)\n      runFolder="\${word#--run-folder=}"\n      ;;\n  esac\ndone\nprintf '%s\\n' '{"endReason":"idle"}' > "$runFolder/summary.json"\nprintf '%s\\n' 'the run finished its work' > "$runFolder/stderr.log"\nexit 0\n`,
        },);
        /**
         The git the session would find, which answers the policy namespace help as the wrapper does.
         */
        await writeProgram({
          folder: sessionBin,
          name: 'git',
          body: `printf '%s\\n' '${WRAPPER_HELP_LINE}'\nexit 0\n`,
        },);
        /**
         The Pi the session would find, which prints its help.
         */
        await writeProgram({
          folder: sessionBin,
          name: 'pi',
          body: `printf '%s\\n' 'Usage: pi [options]'\nexit 0\n`,
        },);
        /**
         The first start, held at its `git worktree add` after it has read the runs folder.
         */
        const first = launch({
          folder: folder.path,
          launcherBin,
          runs,
          checkout,
          prompt,
          name: runName,
          branch: 'fix/the-work',
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
          environment: {
            PI_RUNS_PROCESS_FOLDER: processes,
            HOLD_THE_WORKTREE_ADD_UNTIL: holding,
            RELEASE_THE_WORKTREE_ADD: release,
          },
        },);
        await waitForAFile(holding,);
        /**
         The second start of the same name, which reads a runs folder the first has not written into yet.
         */
        const second = await launch({
          folder: folder.path,
          launcherBin,
          runs,
          checkout,
          prompt,
          name: runName,
          branch: 'fix/the-work',
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
          environment: { PI_RUNS_PROCESS_FOLDER: processes, },
        },);
        await writeFile(release, '',);
        /**
         What the first start ended with, once it was let go.
         */
        const firstEnded = await first;
        // Neither start was refused, so the folders below are two runs rather than one run and a refusal.
        expect(second.code,).toBe(0,);
        expect(firstEnded.code,).toBe(0,);
        /**
         The run folders the runs folder holds, which are its folders: the launcher also keeps a record of the start beside them.
         */
        const runFolders = (await readdir(runs,)).filter(function isAFolder(entry,) {
          return statSync(join(runs, entry,), { throwIfNoEntry: false },)?.isDirectory() ?? false;
        },)
          .toSorted();
        // A folder each, and each folder holds the summary of its own run: one start's record is no longer the other's.
        expect(runFolders,).toEqual([`${runName}-1`, `${runName}-2`,],);
        for (const runFolder of runFolders) {
          /**
           The path of that folder's summary.
           */
          const summary = join(runs, runFolder, SUMMARY_FILE_NAME,);
          expect(existsSync(summary,),).toBe(true,);
        }
      },
    },),
  ],
},);
