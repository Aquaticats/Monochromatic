/**
 What the drive-pi-subagent test files share: the one helper that runs the driver against a stand-in `pi`, what a finished run
 holds, the waits a test watches a run with, and the constants those tests read. Kept beside the test files so the tests, split by
 what they cover, use the one set-up. A test waits for what the feed or the stand-in's log shows instead of for a length of time,
 so a loaded host cannot change its outcome, and a driver a test leaves running is ended before its folder goes.

 @module
 */

import {
  type ChildProcess,
  execFile,
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  existsSync,
} from 'node:fs';
import {
  chmod,
  lstat,
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  realpath,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';
import {
  setTimeout as wait,
} from 'node:timers/promises';
import {
  promisify,
} from 'node:util';
import {
  NO_BUS,
} from '@monochromatic-dev/desktop-notification-core/ts/recording-service-fixture.ts';
import {
  buildRecordingService,
} from '@monochromatic-dev/desktop-notification-core/ts/rust-programs-fixture.ts';
import {
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  killProcessGroup,
  waitForProcessGroupGone,
} from './a-process-group-of-a-stopped-program-fixture.ts';
import {
  START_WITHOUT_A_RUN_FILE_NAME,
  type StartThatEndedWithoutARun,
  type RunSummary,
  SCRATCH_ROOT_VARIABLE,
  TEMPORARY_FOLDER_NAME,
} from '../dist/final/node/index.mjs';


/**
 Reads every file a run wrote, whole, so a test can ask what a run left behind without holding the folder it was in.

 @param folder - the run's folder

 @returns each file's text, by its name under the folder
 */
async function textsOfEveryFileIn({ folder, }: { readonly folder: string },): Promise<Readonly<Record<string, string>>> {
  // A run that refused before making its folder wrote nothing, which is an empty answer rather than a failure.
  if (!await exists(folder,)) {
    return {};
  }
  /**
   What the folder holds, of any depth.
   */
  const entries = await readdir(
    folder,
    { recursive: true, withFileTypes: true, },
  );
  /**
   The files of the folder, each with the name it has under it.
   */
  const files = entries.filter(function isFile(entry,) {
    return entry.isFile();
  },);
  /**
   Each file's text, read in parallel because there are as many reads as the folder holds files.
   */
  const texts = await Promise.all(files.map(function readOne(entry,) {
    return readFile(
      join(
        entry.parentPath,
        entry.name,
      ),
      'utf8',
    );
  },),);
  return Object.fromEntries(files.map(function textOf(entry, index,) {
    return [entry.name, texts[index] ?? '',];
  },),);
}

/**
 An age identity file that opens nothing: a key of the right shape that no store was encrypted to.

 It is built from parts so the file holds no text any scanner would take for a key, and it is not one: no store anywhere is
 encrypted to it, and this machine has none.
 */
export const NOT_A_KEY_FOR_THIS_STORE: string = `${['AGE', 'SECRET', 'KEY',].join('-',)}-1${'Q'.repeat(58,)}`.concat(String.fromCodePoint(10,),);

/**
 The folder holding `sops`, found on this machine's own PATH, which the two masking controls give the driver beside its stand-in.

 The driver's PATH in these tests is the stand-in's folder and nothing else, so a store reader would find no sops there; a real
 driver inherits the shell's PATH, which is what this adds.

 @returns the folder holding sops, or none when this machine has none
 */
export function folderOfSops(): readonly string[] {
  /**
   The folder of this machine's PATH that holds sops, if one does.
   */
  const folder = (process.env.PATH ?? '').split(delimiter,)
    .find(function holdsSops(entry,) {
      return existsSync(join(
        entry,
        'sops',
      ),);
    },);
  return (folder === undefined) ? [] : [folder,];
}

/**
 Takes a folder's permission to make a new file away for as long as the test's scope lasts, and gives it back after.

 @param folder - the folder

 @returns a disposer that gives the mode back
 */
async function refuseNewFiles({ folder, }: { readonly folder: string },): Promise<{
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  await chmod(
    folder,
    0o500,
  );
  return {
    async [Symbol.asyncDispose]() {
      await chmod(
        folder,
        0o700,
      );
    },
  };
}

/**
 How long a run whose Pi answers nothing may last, in seconds: long enough for the start's own bound to end the wait for the
 command list, and short enough that the test spends no minute on it.
 */
export const SILENT_RUN_WALL_SECONDS: number = 2;

/**
 The variable that shortens the bound of the three answers a run waits for while Pi starts, which a test of a Pi that never answers
 needs: the shipped bound is two minutes, and a test cannot spend two minutes per ask.
 */
export const START_UP_ANSWER_MILLISECONDS_VARIABLE = 'PI_RUNS_START_UP_ANSWER_MILLISECONDS';

/**
 Milliseconds a test gives each of the three start-up answers. The stand-in answers its state and its commands in a fraction of
 this, and a Pi that answers nothing reaches the bound inside a test's patience.
 */
export const SHORT_START_UP_ANSWER_MILLISECONDS: number = 3_000;

/**
 Milliseconds a timer may settle before the wall clock reaches its bound; the product's own bound is exact and one timer
 tick early is still the same bound.
 */
export const TIMER_TICK_MILLISECONDS: number = 1;

/**
 The stand-in value the two masking controls put in a store, long enough to be masked.
 */
export const MASKED_STORE_VALUE = 'stand-in-store-value-0123456789';

/**
 The name the stand-in store declares for it.
 */
export const MASKED_STORE_NAME = 'STAND_IN_API_KEY';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
export const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

export const DRIVER: string = new URL('drive-pi-subagent.ts', import.meta.url,).pathname;
const STAND_IN = new URL('stand-in-pi-for-tests.ts', import.meta.url,).pathname;

/**
 Seconds a run may last when something other than the wall clock ends it: the stop file a test writes, or Pi settling. The wall
 clock is only a backstop here, so it sits far above the events a test waits for. It used to be 60, which a busy host could
 spend on start-up alone: at `CPUQuota=25%` on 2026-11-09 one run took 60 s to show its first settled event, and ended at the
 wall clock while the test was still waiting.
 */
const RUN_WALL_SECONDS = 300;
/**
 Seconds a run may last when its subject is the wall clock ending it. Such a test asserts nothing about a state the run must
 reach first, so start-up delayed past this limit changes how the run got there, never what it ends with.
 */
export const SHORT_WALL_SECONDS: number = 1;
/** Seconds of silence after which a settled run ends. */
const IDLE_SECONDS = 0.2;
/** Seconds of idle wait in tests that end the run with the stop file. */
export const LONG_IDLE_SECONDS: number = 60;
/** Turns allowed, below the stand-in's many-turns scenario and above every other. */
const TURN_CAP = 3;
/**
 Turns a run may start when its subject is how many retries follow model errors: the default retry cap of three retries makes
 four attempts, and each attempt is a turn.
 */
export const TURN_CAP_ABOVE_RETRIES: number = 8;
/**
 Seconds before the first retry after a model error, small enough that a test's three-growing delays take under half a second
 and large enough that the feed records the growth rather than rounding it away.
 */
export const RETRY_BASE_SECONDS: number = 0.05;
/** Milliseconds between looks at a file a test waits on. */
const LOOK_MILLISECONDS = 20;
/** Milliseconds in a second. */
export const MILLISECONDS_PER_SECOND: number = 1_000;
/**
 Seconds the driver is told to wait before it starts Pi again. The controls hand the driver this pause rather than the ten seconds
 it ships, so what they watch is the restart itself; the relation they check is the pause the summary records, never a length of
 time a test measured.
 */
export const START_PAUSE_SECONDS: number = 0.05;
/**
 Milliseconds of that pause, which the summary of a start that was made again reports.
 */
export const START_PAUSE_MILLISECONDS: number = START_PAUSE_SECONDS * MILLISECONDS_PER_SECOND;
/**
 Milliseconds of the first retry delay, which `--retry-base-seconds` names in seconds.
 */
export const RETRY_BASE_MILLISECONDS: number = RETRY_BASE_SECONDS * MILLISECONDS_PER_SECOND;
/**
 How many looks at the inbox one retry wait spans, so a message dropped during the wait is there before the attempt goes.
 */
export const LOOKS_A_RETRY_WAIT_SPANS: number = 4;
/**
 Seconds before the first retry in a test whose run must never reach it, far past the wall clock the run itself is given.
 */
export const WAIT_PAST_THE_RUN_SECONDS: number = 600;
/**
 How many looks the driver would need to schedule the attempt it owes and send it, which a test waits out so an attempt that
 should not go has had its chance.
 */
export const LOOKS_THAT_WOULD_SEND_A_RETRY: number = 3;
/**
 How many looks a test waits out while a read of the run's work keeps failing, which a driver that ended the run on its first failed
 read would not reach.
 */
export const LOOKS_THAT_READ_A_FAILING_SCAN: number = 3;
/** Status of a run that ended on its own terms. */
export const CLEAN_STATUS: number = 0;
/** Status of a run that did not. */
export const FAILED_STATUS: number = 1;
/** Seconds a test allows a driver beyond the run's own wall limit, so a stalled driver fails rather than hangs it. */
const TEST_TEARDOWN_ALLOWANCE_SECONDS = 120;
/**
 Seconds a run whose wall clock has to reach a feed line is first given.

 The ordinary moment these lines came in at was under a second on an unloaded host (851 ms on 2026-12-17), so twice the short
 wall clock lets most runs reach the line and end at their clock with no retry; a run that does not reach it gets a longer one.
 */
export const FIRST_WALL_CLOCK_SECONDS: number = 2 * SHORT_WALL_SECONDS;
/**
 How many times longer each wall clock given after a run whose clock ended before its feed showed the line is than the one before
 it. The run of 2026-12-17 reached its line more than four times slower than the run before it, so one longer clock covers that
 ratio and the next covers four times it again.
 */
const LONGER_WALL_CLOCK_TIMES = 4;
/**
 How many wall clocks a run that never shows its line is given before the test fails: a repetition ends here only for a driver
 that never shows the line, and a driver that shows it at any clock ends the repetition at that run.
 */
const WALL_CLOCK_TRIES = 3;
/**
 How many times longer than the run's own wall clock the work a run leaves behind lives: the clock has to end the run while that
 work still runs, whatever the clock was sized to on this host.
 */
const WORK_OUTLASTS_THE_CLOCK_TIMES = 2;
/** Characters in a file name that leave no room for a prefix, which most file systems cap at 255 bytes. */
export const LONGEST_FILE_NAME_CHARACTERS: number = 250;
/**
 The message a test drops in the inbox, named so the command log shows which delivery it went as.
 */
export const INBOX_MESSAGE = 'a message a turn the agent started takes';
/**
 The message a test drops in the inbox while a manual compaction holds the session, which Pi refuses once and takes after it.
 */
export const COMPACTION_INBOX_MESSAGE = 'a message sent while the session compacts';
/**
 Milliseconds a test waits for a line before giving up on it. A line that cannot come any more is noticed when the driver ends,
 so this is only the bound that keeps a test from waiting for ever on a driver that stays up and says nothing.
 */
const EVENT_WAIT_MILLISECONDS = (RUN_WALL_SECONDS + TEST_TEARDOWN_ALLOWANCE_SECONDS) * MILLISECONDS_PER_SECOND;

/**
 Seconds a run whose subject is the naming of a call past a limit may last: long enough for the stand-in to take the prompt and
 start its call, and short enough that a test that never sees the line ends on its own rather than hanging the suite.
 */
export const NAMING_WALL_SECONDS: number = 30;

/**
 The milliseconds a finished call beside a run under test took, which is the limit that run's open call passes in the test about
 the naming: one finished call is a sample too small for the percentile asked of it, so it answers its own longest value.
 */
export const CLOSED_CALL_LIMIT_MILLISECONDS: number = 2 * MILLISECONDS_PER_SECOND;

/**
 The recording service the tests that ask what the driver posted start, built from the release build the package build
 already made beside this test run. Only those tests wait for it, so the other tests of these files never wait for Cargo.
 */
let recordingServiceProgram: Promise<string> | undefined;

/**
 Builds the recording service once, from the release build Cargo already holds, and keeps its path for every caller.

 @returns the built recording service
 */
export async function recordingServiceForTests(): Promise<string> {
  recordingServiceProgram ??= buildRecordingService({ fromTheReleaseBuild: true, },);
  return await recordingServiceProgram;
}

/**
 The byte of the urgency hint that stands for a normal urgency, as the notification specification counts them.
 */
export const NORMAL_URGENCY_BYTE: number = 1;

/**
 The expiry that leaves it to the notification server how long a notification stays on the screen.
 */
export const SERVER_DEFAULT_EXPIRY: number = -1;

/**
 What the channel of a call named as open too long is known by, which names the channel's file and the person's switches.
 */
export const STUCK_CHANNEL_NAME = 'monochromatic-pi-agent-stuck';

/**
 Milliseconds a driver is given for one run before the test kills it: the run's own wall limit, and everything the driver does
 after it.
 @param wallSeconds - the run's own wall limit

 @returns the milliseconds the driver may take

 @example
 ```ts
 const bound = outerDeadlineMilliseconds(SHORT_WALL_SECONDS,);
 ```
 */
function outerDeadlineMilliseconds(wallSeconds: number,): number {
  // A whole number of milliseconds: the bound is handed to `execFile` as `timeout`, which refuses a fraction.
  return Math.ceil((wallSeconds + TEST_TEARDOWN_ALLOWANCE_SECONDS) * MILLISECONDS_PER_SECOND,);
}

/**
 A variable name the credential rule removes: the one an agent's `env` dump leaked into a model provider's context.
 */
export const CREDENTIAL_SHAPED_VARIABLE = 'EXAMPLE_GITHUB_TOKEN';

/**
 A value a test hands the driver, which no command may read. The run reads names, so a leak shows as a name nothing asked for.
 */
export const CREDENTIAL_VALUE = 'value-that-must-not-reach-a-command';

/**
 A variable name the rule keeps, so a run cannot pass by handing Pi an empty environment.
 */
export const ORDINARY_VARIABLE = 'MONOCHROMATIC_ORDINARY_VARIABLE';

/**
 The variables that let a program reach the owner's desktop display, which the driver must not hand Pi or anything it starts.
 */
export const OWNER_DISPLAY_VARIABLES = [
  'DISPLAY',
  'WAYLAND_DISPLAY',
  'XAUTHORITY',
] as const;

/**
 The session bus address the settlement notification goes over, which the driver must keep in Pi's environment.
 */
export const SESSION_BUS_ADDRESS_VARIABLE = 'DBUS_SESSION_BUS_ADDRESS';
/** What a test sees when the driver wrote no summary; no field of it can pass for a real run's. */
const ABSENT_SUMMARY: RunSummary = {
  endReason: 'driver-failed',
  totalMilliseconds: 0,
  turns: 0,
  settled: 0,
  toolHistogram: {},
  toolErrors: [],
  dialogs: [],
  sessionStats: null,
  lastAssistantText: '',
  retries: 0,
  rateLimitErrors: 0,
  piStartAttempts: 1,
};

type Finished = {
  readonly status: number;
  readonly standardError: string;

  /**
   What the driver wrote to its own standard output, which is the stream a caller reads its answer on and the one a line a
   reader of the journal needs must never reach.
   */
  readonly standardOutput: string;
  readonly summary: RunSummary;
  readonly feed: readonly Record<string, unknown>[];
  readonly commands: readonly string[];
  readonly sentCommands: readonly Record<string, unknown>[];
  readonly markers: readonly string[];
  readonly nestedVariable: string;

  /**
   The names of the variables Pi started with, never their values.
   */
  readonly environmentNames: readonly string[];
  readonly piArguments: readonly string[];

  /**
   The path the stand-in's own `os.tmpdir()` named, which the driver hands Pi for the folder its tools keep a tool output too long
   for a result in: the short path that stands for that folder inside the run folder.
   */
  readonly temporaryFolder: string;

  /**
   The scratch folder the launcher named, which this run's first prompt holds above the brief.
   */
  readonly scratchFolder: string;

  /**
   What the path the stand-in's own `os.tmpdir()` named resolved to while the run's folder was still there, which is the folder
   inside the run folder the files land in. Empty when the path named nothing.
   */
  readonly temporaryFolderResolvesTo: string;

  /**
   Whether the folder the stand-in's own `os.tmpdir()` named was already there when it started, which tells a folder the driver
   made before the start from one it made later.
   */
  readonly temporaryFolderWasThere: boolean;

  /**
   What the folder Pi's temporary files go in is once the run ended, which is what the run left behind: the folder inside the run
   folder, read while the run's folder was still there.
   */
  readonly temporaryFolderAfterTheRun: KindOfAPath;

  /**
   What the path the driver handed Pi is once the run ended, read without following it, which says whether the link a run's
   temporary folder is named by outlives the run.
   */
  readonly temporaryFolderLinkAfterTheRun: KindOfAPath;

  /**
   The folder this run was given, whose path a test about what the run folder holds needs.
   */
  readonly runFolder: string;

  /**
   How many times the driver started the stand-in, which is how many starts the run made.
   */
  readonly standInStarts: number;
  readonly inbox: readonly string[];
  readonly inboxContents: Readonly<Record<string, string>>;
  readonly logWasWritten: boolean;
  readonly runFolderWasMade: boolean;

  /**
   Every file the run wrote, whole, which is what a test of what a run leaves behind reads.
   */
  readonly runFiles: Readonly<Record<string, string>>;
};

type RunPaths = {
  readonly runFolder: string;
  readonly promptFile: string;
  readonly log: string;
};

type RunInProgress = RunPaths & {
  /**
   Whether the driver has ended, so a line that never came cannot come any more.
   */
  readonly driverHasStopped: () => boolean;
};

type RunRequest = {
  readonly scenario: string;
  readonly extraOptions?: readonly string[];
  readonly environment?: Readonly<Record<string, string>>;
  readonly withoutPi?: boolean;

  /**
   The provider this run names, which is the stand-in provider unless a test asks about the pool a run may take.
   */
  readonly provider?: string;

  /**
   The model this run names, which is the stand-in model unless a test asks about the pool a run may take.
   */
  readonly model?: string;

  /**
   Text of the prompt file, which no test leaves empty.
   */
  readonly promptText?: string;
  readonly withoutPrompt?: boolean;

  /**
   Whether the launcher named this run a scratch folder, which is the folder the driver puts above the brief in the first prompt.
   */
  readonly withAScratchFolder?: boolean;

  /**
   Folders added to the driver's PATH after the stand-in's own, which a test of the store reader needs for sops.
   */
  readonly extraPathEntries?: readonly string[];
  readonly wallSeconds?: number;
  readonly idleSeconds?: number;

  /**
   Turns this run may start. A retry after a model error is a turn of its own, so a test that counts retries sets this above the
   default.
   */
  readonly turnCap?: number;

  /**
   Runs after the folders are made and before the driver starts.
   */
  readonly prepare?: (paths: RunPaths,) => Promise<void>;
  readonly whileRunning?: (paths: RunInProgress,) => Promise<void>;
};

type DisposableFolder = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

function isMissingFile(error: unknown,): boolean {
  return (error as NodeJS.ErrnoException).code === 'ENOENT';
}

export async function exists(path: string,): Promise<boolean> {
  try {
    await lstat(path,);
    return true;
  }
  catch (error) {
    if (isMissingFile(error,)) {
      return false;
    }
    throw error;
  }
}

/**
 What a path is, read after a run so a test sees what the run left behind.
 */
type KindOfAPath =
  | { readonly mode: number; readonly isDirectory: boolean }
    | { readonly absent: true };

/**
 The permission bits `lstat` reports for a symbolic link, which is what a link's own mode reads as on this platform.
 */
export const SYMBOLIC_LINK_MODE: number = 0o777;

/**
 Reads what a path is, or that it is not there. The answer is taken here rather than handed a path, because a test's own scratch
 folder is removed when the run that used it returns.

 @param path - the path to read

 @returns its permission bits and whether it is a folder, or that nothing is there
 */
async function kindOf(path: string,): Promise<KindOfAPath> {
  try {
    /**
     What the operating system says about the path.
     */
    const stats = await lstat(path,);
    return {
      mode: stats.mode & 0o777,
      isDirectory: stats.isDirectory(),
    };
  }
  catch (error) {
    if (isMissingFile(error,)) {
      return { absent: true, };
    }
    throw error;
  }
}

/**
 What a path resolves to, following every link, or empty when nothing is there.

 @param path - the path to resolve

 @returns where it leads, or empty when it leads nowhere
 */
async function resolvedOrNothing(path: string,): Promise<string> {
  if (path === '') {
    return '';
  }
  try {
    return await realpath(path,);
  }
  catch (error) {
    if (isMissingFile(error,)) {
      return '';
    }
    throw error;
  }
}

export async function makeFolder(): Promise<DisposableFolder> {
  const path = await mkdtemp(join(scratchRoot(), 'pi-subagent-driver-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

async function readLines(file: string,): Promise<readonly string[]> {
  try {
    return (await readFile(file, 'utf8',)).split('\n',).filter((line,) => line !== '');
  }
  catch (error) {
    // A test that makes the feed a folder it cannot write sees no lines, which is what it is after.
    if (isMissingFile(error,) || ((error as NodeJS.ErrnoException).code === 'EISDIR')) {
      return [];
    }
    throw error;
  }
}

async function readSummary(file: string,): Promise<RunSummary> {
  try {
    return JSON.parse(await readFile(file, 'utf8',),) as RunSummary;
  }
  catch (error) {
    if (isMissingFile(error,)) {
      return ABSENT_SUMMARY;
    }
    throw error;
  }
}

async function listInbox(folder: string,): Promise<readonly string[]> {
  try {
    return await readdir(folder,);
  }
  catch (error) {
    if (isMissingFile(error,)) {
      return [];
    }
    throw error;
  }
}

async function contentsOfInbox(folder: string,): Promise<Readonly<Record<string, string>>> {
  /**
   What each entry holds, by name.
   */
  const contents: Record<string, string> = {};
  for (const name of await listInbox(folder,)) {
    /**
     The entry itself, which a test may have made a pipe or a folder.
     */
    const path = join(folder, name,);
    // oxlint-disable-next-line eslint/no-await-in-loop -- each entry is inspected in turn, so a name never stands for another's contents; see doc/lint/sequential-awaits.md
    if ((await lstat(path,)).isFile()) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- the contents of one entry, read once its kind is known
      contents[name] = await readFile(path, 'utf8',);
    }
  }
  return contents;
}

/**
 What a file ended with, cut to the lines a failure message can carry, so a test that waited for a line says what it got instead.

 @param lines - the file's lines, as last read

 @returns the last lines, joined
 */
function endingOf(lines: readonly string[],): string {
  /**
   How many of the last lines a failure message carries.
   */
  const shown = 10;
  return lines.length === 0 ? 'nothing at all' : lines.slice(-shown,).join('\n',);
}

/**
 Reads the note a start that ended without a run left, and checks that the three places a reader looks say the same thing: the
 summary, the file in the run folder, and the words the driver printed.

 @param run - the finished run

 @param waitWords - text the wait that ended it must name, so a test says which wait its ending was about

 @returns the note, for a test's assertions about its bound and its advice
 */
export function startWithoutARunOf({
  run,
  waitWords,
}: {
  readonly run: Finished;
  readonly waitWords: string;
},): StartThatEndedWithoutARun {
  /**
   What the run's summary says of the start that ended without a run.
   */
  const note = run.summary.startThatEndedWithoutARun;
  if (note === undefined) {
    throw new Error(
      `the run ended "${
        run.summary.endReason
      }" and its summary names no start that ended without a run. Its feed was:\n${
        run.feed.map((entry,) => JSON.stringify(entry,),)
          .join('\n',)
      }\nIts run folder held: ${
        Object.keys(run.runFiles,)
          .join(', ',)
      }\nThe driver printed:\n${run.standardError}`,
    );
  }
  expect(note.waits.map(function waitInWords(one,) {
    return one.wait;
  },).join('; ',),).toContain(waitWords,);
  /**
   The same fact as the file in the run folder keeps it, which a reader who opens the folder finds without the summary.
   */
  const kept = run.runFiles[START_WITHOUT_A_RUN_FILE_NAME];
  expect(kept,).toContain(waitWords,);
  // And the same fact in the words the driver printed, which is what the unit's journal and a batch carry.
  expect(run.standardError,).toContain(waitWords,);
  return note;
}

/**
 Waits for a file to hold a line, and gives up when the line can no longer come: the driver has ended, or the wait's own bound
 passed. The driver's own limits end its run well inside that bound, so a wait that reaches it means the driver is up and silent,
 and the failure says what the file ended with.
 @param file - file the run writes as it goes

 @param text - text to wait for

 @param driverHasStopped - whether the driver has ended
 */
export async function waitForLine({
  file,
  text,
  driverHasStopped,
}: {
  readonly file: string;
  readonly text: string;
  readonly driverHasStopped: () => boolean;
},): Promise<void> {
  /**
   When to give up.
   */
  const deadline = Date.now() + EVENT_WAIT_MILLISECONDS;
  for (;;) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the file is read again after each wait, which is the whole point of the loop; see doc/lint/sequential-awaits.md
    const lines = await readLines(file,);
    if (lines.some((line,) => line.includes(text,))) {
      return;
    }
    if (driverHasStopped()) {
      throw new Error(`the driver ended before ${file} showed ${text}; the file ended with:\n${endingOf(lines,)}`,);
    }
    if (Date.now() >= deadline) {
      throw new Error(
        `${file} showed no ${text} after ${String(EVENT_WAIT_MILLISECONDS,)} ms, and the driver is still up; the file ended with:\n${endingOf(lines,)}`,
      );
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- the run writes as it goes, so the test looks again after waiting; see doc/lint/sequential-awaits.md
    await wait(LOOK_MILLISECONDS,);
  }
}

export async function waitForFeed(
  { runFolder, text, driverHasStopped, }: {
    readonly runFolder: string;
    readonly text: string;
    readonly driverHasStopped: () => boolean;
  },
): Promise<void> {
  await waitForLine({
    file: join(runFolder, 'feed.jsonl',),
    text,
    driverHasStopped,
  },);
}

export async function dropInInbox({
  runFolder,
  text,
  name = 'message.txt',
}: {
  readonly runFolder: string;
  readonly text: string;
  readonly name?: string;
},): Promise<void> {
  const published = join(runFolder, 'inbox', name,);
  await writeFile(join(runFolder, 'inbox', '.writing',), text,);
  await rename(join(runFolder, 'inbox', '.writing',), published,);
}

/**
 Makes a named pipe, which waits for a writer.

 @param path - where the pipe is made
 */
export async function makePipe(path: string,): Promise<void> {
  await execFileAsync('mkfifo', [path,],);
}

async function installStandIn(folder: string,): Promise<void> {
  const launcher = join(folder, 'pi',);
  await writeFile(launcher, `#!/usr/bin/env bash\nexec '${process.execPath}' '${STAND_IN}' "$@"\n`,);
  await chmod(launcher, 0o700,);
}

export async function exitOf(running: ReturnType<typeof execFileAsync>,): Promise<readonly [number, string, string,]> {
  try {
    const result = await running;
    return [CLEAN_STATUS, String(result.stderr,), String(result.stdout,),];
  }
  catch (error) {
    /**
     What the operating system said about the driver's end, read field by field because a killed process has no exit code.
     */
    const failure = error as {
      readonly code?: unknown;
      readonly signal?: unknown;
      readonly stderr?: unknown;
      readonly stdout?: unknown;
    };
    // A driver the test's own outer deadline killed has no exit code, so the signal that ended it is named in the text a
    // failing test prints, instead of the test reporting a bare null status.
    const endedBySignal = (typeof failure.signal) === 'string';
    const exitCodeIsNumber = (typeof failure.code) === 'number';
    const standardErrorIsText = (typeof failure.stderr) === 'string';
    const standardOutputIsText = (typeof failure.stdout) === 'string';
    const signalNote = endedBySignal ? `\n[the driver was ended by ${failure.signal}]` : '';
    return [
      exitCodeIsNumber ? failure.code : FAILED_STATUS,
      `${standardErrorIsText ? failure.stderr : ''}${signalNote}`,
      standardOutputIsText ? failure.stdout : '',
    ];
  }
}

/**
 Runs the driver in a process group of its own and answers what execFile would: its streams, its ending, and its child
 process.

 `execFile` does not pass `detached` to `spawn`, so its child shares the test process's group and killing the group would
 signal the test itself.

 @param request - the command's arguments, its environment and its own deadline

 @returns the promise of its output and its child process

 @example
 ```ts
 const running = startDriverInItsOwnProcessGroup({ words: [], environment: {}, timeoutMilliseconds: 300_000, });
 ```
 */
function startDriverInItsOwnProcessGroup({
  words,
  environment,
  timeoutMilliseconds,
}: {
  readonly words: readonly string[];
  readonly environment: Readonly<Record<string, string>>;
  readonly timeoutMilliseconds: number;
},): ReturnType<typeof execFileAsync> {
  /**
   The driver process, leading its own process group.
   */
  const child = spawn(
    process.execPath,
    [...words,],
    {
      env: environment,
      stdio: ['ignore', 'pipe', 'pipe',],
      detached: true,
    },
  );
  /**
   What the driver printed and whether the test's own deadline ended it.
   */
  const collected = {
    stdout: '',
    stderr: '',
    timedOut: false,
  };
  child.stdout.setEncoding('utf8',);
  child.stderr.setEncoding('utf8',);
  child.stdout.on('data', function keep(chunk: string,) {
    collected.stdout += chunk;
  },);
  child.stderr.on('data', function keep(chunk: string,) {
    collected.stderr += chunk;
  },);
  /**
   The timer that kills the whole group at the test's own deadline.
   */
  const timer = setTimeout(function endAtTheDeadline() {
    collected.timedOut = true;
    if (child.pid !== undefined) {
      killProcessGroup({ pid: child.pid, },);
    }
  }, timeoutMilliseconds,);
  /**
   The promise execFile would hand back, with the same shape of answer and failure.
   */
  const running = new Promise<{ readonly stdout: string; readonly stderr: string }>(function run(resolve, reject,) {
    child.once('error', function failed(error,) {
      clearTimeout(timer,);
      reject(error,);
    },);
    child.once('close', function ended(code, signal,) {
      clearTimeout(timer,);
      if ((code === 0) && (!collected.timedOut)) {
        resolve({ stdout: collected.stdout, stderr: collected.stderr, },);
        return;
      }
      /**
       What execFile rejects with for a failed or killed command.
       */
      const failure = Object.assign(
        new Error(`the driver ended with ${String(code ?? signal,)}`,),
        {
          ...(code === null ? {} : { code, }),
          ...(signal === null ? {} : { signal, }),
          ...(collected.timedOut ? { killed: true, } : {}),
          stdout: collected.stdout,
          stderr: collected.stderr,
        },
      );
      reject(failure,);
    },);
  },);
  return Object.assign(running, { child, },) as ReturnType<typeof execFileAsync>;
}

/**
 Ends a driver a test left running, bounded, so its folder can go and no fixture outlives the test.

 @param child - the driver's process
 */
async function stopBounded(child: ChildProcess,): Promise<void> {
  const { pid, } = child;
  if (pid !== undefined) {
    killProcessGroup({ pid, },);
  }
  if ((child.exitCode === null) && (child.signalCode === null)) {
    await Promise.race([
      once(child, 'exit',),
      wait(TEST_TEARDOWN_ALLOWANCE_SECONDS * MILLISECONDS_PER_SECOND, undefined, { ref: false, },),
    ],);
  }
  if (pid !== undefined) {
    await waitForProcessGroupGone({ pid, },);
  }
}

/**
 Ends the work a stand-in left running, by the number the stand-in logged, so no fixture outlives its test.

 A process the test did not start is never signalled: the number is only acted on when the process folder still names `sleep`
 under it, which is what the play started.

 @param markers - the markers the stand-in wrote
 */
export async function endTheWorkLeftRunning(markers: readonly string[],): Promise<void> {
  /**
   The numbers the plays logged, which is one per play that left work running.
   */
  const pids = markers.map(function numberLogged(marker,) {
    return Number(marker.replace('work ', '',),);
  },)
    .filter(function isANumber(number,) {
      return Number.isInteger(number,);
    },);
  await Promise.all(pids.map(async function endOne(pid,) {
    /**
     What the process folder says that process runs.
     */
    const named = await nameOfProcess(pid,);
    // Only the `sleep` a play started is signalled: a number that names anything else belongs to somebody else.
    if (named !== 'sleep') {
      return;
    }
    process.kill(pid, 'SIGKILL',);
  },),);
}

/**
 Reads what a process runs, by its number.

 @param pid - the process's number

 @returns the program's name, or empty text when the process folder no longer holds it
 */
async function nameOfProcess(pid: number,): Promise<string> {
  try {
    return (await readFile(`/proc/${String(pid,)}/comm`, 'utf8',)).trim();
  }
  catch (error) {
    if (isMissingFile(error,)) {
      return '';
    }
    throw error;
  }
}

/**
 Owns a driver process a test started, so every way out of a test ends it before its folder goes.

 @param running - the driver's own promise, which holds its process

 @returns what the test uses, and a disposer that ends the process
 */
async function owningDriver(
  running: ReturnType<typeof execFileAsync>,
): Promise<{
  readonly running: ReturnType<typeof execFileAsync>;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  return {
    running,
    async [Symbol.asyncDispose]() {
      await stopBounded(running.child,);
    },
  };
}

export async function runDriver(
  {
    scenario,
    extraOptions = [],
    environment = {},
    withoutPi = false,
    provider = 'stand-in',
    model = 'stand-in-model',
    promptText = 'hello',
    withoutPrompt = false,
    withAScratchFolder = false,
    extraPathEntries = [],
    wallSeconds = RUN_WALL_SECONDS,
    idleSeconds = IDLE_SECONDS,
    turnCap = TURN_CAP,
    prepare,
    whileRunning,
  }: RunRequest,
): Promise<Finished> {
  await using folder = await makeFolder();
  const runFolder = join(folder.path, 'run',);
  const promptFile = join(folder.path, 'prompt.md',);

  /**
   The scratch folder a launcher names, made here so the path is one the test owns rather than one of the account's own.
   */
  const scratchFolder = join(folder.path, 'scratch',);
  if (withAScratchFolder) {
    await mkdir(scratchFolder, { recursive: true, },);
  }
  const log = join(folder.path, 'commands.log',);
  /**
   The home folder of this run, its own, so nothing the driver posts or logs reaches the files of the person running the tests.
   */
  const home = join(folder.path, 'home',);
  await mkdir(home,);
  /**
   Where a stand-in counts the starts of this run, which the separate processes of one run share.
   */
  const startCount = join(folder.path, 'starts.count',);
  /**
   A folder holding no executable, so a test that takes Pi away cannot reach a real one.
   */
  const withoutExecutables = join(folder.path, 'no-executables',);
  await mkdir(withoutExecutables,);
  if (!withoutPrompt) {
    await writeFile(promptFile, promptText,);
  }
  if (!withoutPi) {
    await installStandIn(folder.path,);
  }
  await prepare?.({
    runFolder,
    promptFile,
    log,
  },);
  const pathWithStandIn = [folder.path, dirname(process.execPath,), '/usr/bin', ...extraPathEntries,].join(delimiter,);
  const running = startDriverInItsOwnProcessGroup({
    words: [
      DRIVER,
      `--run-folder=${runFolder}`,
      `--working-folder=${folder.path}`,
      `--prompt-file=${promptFile}`,
      ...(withAScratchFolder ? [`--scratch-folder=${scratchFolder}`,] : []),
      `--provider=${provider}`,
      `--model=${model}`,
      `--wall-seconds=${String(wallSeconds,)}`,
      `--idle-seconds=${String(idleSeconds,)}`,
      `--turn-cap=${String(turnCap,)}`,
      ...extraOptions,
    ],
    environment: {
      PATH: withoutPi ? withoutExecutables : pathWithStandIn,
      // The folders a notification's channel is written in are this run's own, and its session bus address leads nowhere: the
      // notification library finds the real ones by itself when it is not told.
      HOME: home,
      XDG_DATA_HOME: join(folder.path, 'data',),
      XDG_CONFIG_HOME: join(folder.path, 'config',),
      DBUS_SESSION_BUS_ADDRESS: NO_BUS,
      // The test's own scratch folder, so the link a run's temporary folder is handed stands beside the test's files rather than
      // among the links of the runs this machine keeps.
      [SCRATCH_ROOT_VARIABLE]: folder.path,
      STAND_IN_PI_SCENARIO: scenario,
      STAND_IN_PI_INBOX_FILE: join(runFolder, 'inbox', 'before-settle.txt',),
      STAND_IN_PI_LOG: log,
      STAND_IN_PI_START_COUNT_FILE: startCount,
      ...environment,
    },
    timeoutMilliseconds: outerDeadlineMilliseconds(wallSeconds,),
  },);
  await using driver = await owningDriver(running,);
  const [[status, standardError, standardOutput,],] = await Promise.all([
    exitOf(driver.running,),
    whileRunning?.({
      runFolder,
      promptFile,
      log,
      driverHasStopped: function driverHasStopped() {
        return (driver.running.child.exitCode !== null) || (driver.running.child.signalCode !== null);
      },
    },) ?? Promise.resolve(),
  ],);
  const logged = await readLines(log,);
  /**
   The folder the stand-in's own `os.tmpdir()` named, which is where Pi's tools keep a tool output too long for a result.
   */
  const temporaryFolder = logged.find((line,) => line.startsWith('temporary-folder ',))
    ?.slice('temporary-folder '.length,) ?? '';
  const sentCommands = logged.filter((line,) => line.startsWith('command ',))
    .map((line,) => JSON.parse(line.slice('command '.length,),) as Record<string, unknown>);
  return {
    status,
    standardError,
    standardOutput,
    scratchFolder,
    summary: await readSummary(join(runFolder, 'summary.json',),),
    feed: (await readLines(join(runFolder, 'feed.jsonl',),)).map((line,) => JSON.parse(line,) as Record<string, unknown>),
    commands: sentCommands.map((command,) => String(command.type,),),
    sentCommands,
    markers: logged.filter((line,) => line.startsWith('marker ',)).map((line,) => line.slice('marker '.length,)),
    nestedVariable: logged.find((line,) => line.startsWith('nested ',))?.slice('nested '.length,) ?? '',
    environmentNames: JSON.parse(
      logged.find((line,) => line.startsWith('environment-names ',))?.slice('environment-names '.length,) ?? '[]',
    ) as readonly string[],
    piArguments: logged.filter((line,) => line.startsWith('arguments ',)).flatMap((line,) =>
      JSON.parse(line.slice('arguments '.length,),) as string[]
    ),
    temporaryFolder,
    temporaryFolderResolvesTo: await resolvedOrNothing(temporaryFolder,),
    temporaryFolderWasThere: (logged.find((line,) => line.startsWith('temporary-folder-was-there '))
      ?.slice('temporary-folder-was-there '.length,) === 'yes'),
    temporaryFolderAfterTheRun: await kindOf(join(
      runFolder,
      TEMPORARY_FOLDER_NAME,
    ),),
    temporaryFolderLinkAfterTheRun: await kindOf(temporaryFolder,),
    runFolder,
    standInStarts: logged.filter((line,) => line.startsWith('arguments ',)).length,
    inbox: await listInbox(join(runFolder, 'inbox',),),
    inboxContents: await contentsOfInbox(join(runFolder, 'inbox',),),
    logWasWritten: logged.length > 0,
    runFolderWasMade: await exists(runFolder,),
    runFiles: await textsOfEveryFileIn({ folder: runFolder, },),
  };
}

type RequestForARunWhoseWallClockMustReachItsLine = Omit<RunRequest, 'wallSeconds'> & {
  /**
   The feed line kind the run has to show before its wall clock ends.
   */
  readonly kind: string;

  /**
   Whether the work this run leaves behind lives longer than whatever wall clock the run is given, so only that clock can end
   the run.
   */
  readonly workOutlastsTheClock?: boolean;

  /**
   What else the run has to reach before its wall clock ends, when its feed line alone does not say that it got there.
   */
  readonly alsoReached?: {
    /**
     Whether a finished run reached it.
     */
    readonly by: (run: Finished,) => boolean;

    /**
     What it is, for the failure that names what no run reached.
     */
    readonly what: string;
  };
};

/**
 Runs the driver with a first wall clock and, when that clock ended the run before its feed showed the line, with a longer
 one, until a run shows the line before its clock ends.

 A run whose wall clock ended it before the line came says nothing about the state the test is about, so this returns the first
 run that did show the line. The repetition ends after WALL_CLOCK_TRIES clocks, which only a driver that never shows the line
 reaches. When the run leaves work behind, that work lives WORK_OUTLASTS_THE_CLOCK_TIMES longer than the clock of that attempt,
 so the longer clock is still outlasted by the work.

 @param request - the run's options, the feed line kind it has to show, what else it has to reach, and whether its work must
 outlast its wall clock

 @returns the first run that showed the line, and every wall clock given before and including that run

 @throws Error when no run showed the line, naming the line, the clocks tried and what each feed held
 */
export async function runUntilItsFeedShowsItsLineBeforeItsClockEnds({
  kind,
  workOutlastsTheClock = false,
  alsoReached,
  environment = {},
  ...request
}: RequestForARunWhoseWallClockMustReachItsLine,): Promise<{
  readonly run: Finished;
  readonly clocksTriedMilliseconds: readonly number[];
}> {
  /**
   Every wall clock given, oldest first.
   */
  const clocksTriedMilliseconds: number[] = [];
  /**
   Each run that showed no line, with the wall clock it was given, so the failure names what each feed held.
   */
  const attempts: { readonly clockMilliseconds: number; readonly run: Finished }[] = [];
  for (let attempt = 0; attempt < WALL_CLOCK_TRIES; attempt += 1) {
    /**
     The wall clock given this attempt, in milliseconds and seconds.
     */
    const clockMilliseconds = FIRST_WALL_CLOCK_SECONDS * (LONGER_WALL_CLOCK_TIMES ** attempt) * MILLISECONDS_PER_SECOND;
    // oxlint-disable-next-line eslint/no-await-in-loop -- each clock is given only after the one before ended before the line; see doc/lint/sequential-awaits.md
    const run = await runDriver({
      ...request,
      environment: {
        ...environment,
        ...(workOutlastsTheClock
          ? { STAND_IN_PI_WORK_MILLISECONDS: String(WORK_OUTLASTS_THE_CLOCK_TIMES * clockMilliseconds,), }
          : {}),
      },
      wallSeconds: clockMilliseconds / MILLISECONDS_PER_SECOND,
    },);
    clocksTriedMilliseconds.push(clockMilliseconds,);
    // oxlint-disable-next-line eslint/no-await-in-loop -- the work of one attempt is ended before the next attempt starts; see doc/lint/sequential-awaits.md
    await endTheWorkLeftRunning(run.markers,);
    if (run.feed.some((entry,) => entry.kind === kind) && (alsoReached?.by(run,) ?? true)) {
      return { run, clocksTriedMilliseconds, };
    }
    attempts.push({ clockMilliseconds, run, },);
    if (run.summary.endReason !== 'wall-clock') {
      break;
    }
  }
  throw new Error(
    `no run showed "${kind}" on its feed${
      alsoReached === undefined ? '' : ` and reached ${alsoReached.what}`
    } before its wall clock ended; clocks tried were ${
      clocksTriedMilliseconds.map((clock) => `${String(Math.round(clock,))} ms`).join(', ',)
    } and what each feed held was:\n${
      attempts.map(({ clockMilliseconds, run }) =>
        `clock ${String(Math.round(clockMilliseconds,))} ms, run ended ${run.summary.endReason} with ${
          String(run.feed.length,)
        } lines:\n${
          run.feed.map((entry,) => JSON.stringify(entry,)).join('\n',)
        }`
      ).join('\n\n',)
    }`,
  );
}

/**
 Writes one finished run beside a run under test, whose one call says how long a call may stay open. The runs folder a run is
 given is the folder its own folder sits in, so this is where its driver reads the limit from.

 @param runsFolder - the folder the run under test writes into

 @param closedCallMilliseconds - how long the finished run's one call took
 */
export async function plantAFinishedCall({
  runsFolder,
  closedCallMilliseconds,
}: {
  readonly runsFolder: string;
  readonly closedCallMilliseconds: number;
},): Promise<void> {
  /**
   The finished run's own folder, named so no run under test takes it for one of its attempts.
   */
  const folder = join(
    runsFolder,
    'finished-before-1',
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  await writeFile(
    join(
      folder,
      'summary.json',
    ),
    JSON.stringify({
      endReason: 'idle',
      totalMilliseconds: closedCallMilliseconds * 10,
    },),
  );
  await writeFile(
    join(
      folder,
      'feed.jsonl',
    ),
    `${[
      JSON.stringify({
        t: 0,
        kind: 'tool_start',
        tool: 'bash',
      },),
      JSON.stringify({
        t: closedCallMilliseconds,
        kind: 'tool_end',
        tool: 'bash',
      },),
    ].join('\n',)}\n`,
  );
}
