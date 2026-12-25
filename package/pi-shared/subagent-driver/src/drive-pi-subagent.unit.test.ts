/**
 The driver's bin against a stand-in `pi`, one test for each way a run can go. Each test uses its own disposable folder. A test
 waits for what the feed or the stand-in's log shows instead of for a length of time, so a loaded host cannot change its outcome,
 and a driver a test leaves running is ended before its folder goes. A test whose run has to reach a feed line before its wall
 clock ends gives the run a first clock and, when that clock ended it before the line came, a longer one, judging the first run
 that showed the line; only a driver that never shows the line reaches the repetition's end, and the work a run leaves behind
 lives longer than every clock that run is given.

 @module
 */

import {
  type ChildProcess,
  execFile,
} from 'node:child_process';
import { once, } from 'node:events';
import { existsSync, } from 'node:fs';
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
  basename,
  delimiter,
  dirname,
  join,
} from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import { promisify, } from 'node:util';
import {
  NO_BUS,
  startRecordingService,
} from '@monochromatic-dev/desktop-notification-core/ts/recording-service-fixture.ts';
import { buildRustPrograms, } from '@monochromatic-dev/desktop-notification-core/ts/rust-programs-fixture.ts';
import { createSopsFixture, } from '@monochromatic-dev/env-local-json-core/ts/fixture.ts';
import { SOPS_TIMEOUT_MS, } from '@monochromatic-dev/env-local-json-core/ts/constants.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  CALL_WRITTEN_AS_TEXT_LINE_KIND,
  CLOSED_POOL_EXIT_STATUS,
  CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,
  continuationPromptOf,
  FEED_PREVIEW_CHARACTERS,
  NESTED_RUN_VARIABLE,
  NEURALWATT_DEEPSEEK_FLEX,
  NEURALWATT_STANDARD,
  OPENCODE_GO,
  OVERDUE_CALL_FILE_NAME,
  POLL_MILLISECONDS,
  POOL_LIMITS_VARIABLE,
  PROCESSES_RECORD_KIND,
  promptThatSendsTheSessionOn,
  QWEN_PLAN_DEEPSEEK,
  SUMMARY_FILE_NAME,
  START_WITHOUT_A_RUN_FILE_NAME,
  type StartThatEndedWithoutARun,
  recordsIn,
  type RunSummary,
  SCRATCH_ROOT_VARIABLE,
  scratchFolderLineOf,
  sayTheCallPastTheLimit,
  START_ATTEMPTS,
  STOP_FILE_NAME,
  TEMPORARY_FOLDER_LINKS_NAME,
  TEMPORARY_FOLDER_MODE,
  TEMPORARY_FOLDER_NAME,
  TEMPORARY_FOLDER_VARIABLES,
} from '../dist/final/node/index.mjs';
import {
  PRINTS_A_VALUE_SCENARIO,
  WITHOUT_MASKING_SCENARIO,
} from './stand-in-pi-masking-fixture.ts';
import {
  ENDS_BY_A_SIGNAL_SCENARIO,
  MESSAGE_BEFORE_SETTLE,
} from './stand-in-pi-prompt-plays-fixture.ts';
import {
  PLANTED_PAUSE_SCENARIO,
} from './stand-in-pi-work-plays-fixture.ts';
import {
  REPORTED_PROCESS_ID,
} from './stand-in-pi-scenario-plays-fixture.ts';
import { IGNORES_ENDING_WITH_OUTPUT_HELD_SCENARIO, } from './stand-in-pi-ending-with-output-held-fixture.ts';
import {
  INBOX_MEETS_ITS_OWN_TURN_SCENARIO,
  OWN_TURN_REPLY,
  WAKES_ITSELF_SCENARIO,
} from './stand-in-pi-own-turn-plays-fixture.ts';
import {
  ALREADY_PROCESSING_TEXT,
  COMPACTION_REFUSAL_TEXT,
  LONG_REPLY,
  MODEL_ERROR_TEXT,
  PERMANENT_ERROR_TEXT,
  PI_AUTOMATIC_RETRIES,
  RATE_LIMIT_ERROR_TEXT,
  RECOVERED_REPLY,
  REFUSAL_FOR_SIZE_TEXT,
  REPORT_BEFORE_A_NOTICE,
  REPORT_THEN_A_NOTICE_ANSWER_SCENARIO,
  SHORT_ANSWER_TO_A_NOTICE,
  START_FAILURE_ADVICE,
  START_FAILURE_TEXT,
  TRANSIENT_ERROR_TEXT,
} from './stand-in-pi-records-fixture.ts';
import {
  CUT_CALL_THEN_REPORTS_SCENARIO,
  CUT_CALL_THEN_SILENT_SCENARIO,
  REPORTS_AFTER_LAST_STRETCH_SCENARIO,
} from './stand-in-pi-last-stretch-plays-fixture.ts';
import {
  REFUSAL_FOR_SIZE_AGAIN_AFTER_ASKING_SCENARIO,
  REFUSAL_FOR_SIZE_THEN_A_FAILED_COMPACTION_SCENARIO,
  REFUSAL_FOR_SIZE_THEN_COMPACTION_SCENARIO,
  RETRY_MEETS_A_TURN_THAT_FAILED_AGAIN_SCENARIO,
  RETRY_MEETS_ITS_OWN_TURN_SCENARIO,
} from './stand-in-pi-model-error-plays-fixture.ts';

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
const NOT_A_KEY_FOR_THIS_STORE: string = `${['AGE', 'SECRET', 'KEY',].join('-',)}-1${'Q'.repeat(58,)}`.concat(String.fromCodePoint(10,),);

/**
 The folder holding `sops`, found on this machine's own PATH, which the two masking controls give the driver beside its stand-in.

 The driver's PATH in these tests is the stand-in's folder and nothing else, so a store reader would find no sops there; a real
 driver inherits the shell's PATH, which is what this adds.

 @returns the folder holding sops, or none when this machine has none
 */
function folderOfSops(): readonly string[] {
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
const SILENT_RUN_WALL_SECONDS = 2;

/**
 The variable that shortens the bound of the three answers a run waits for while Pi starts, which a test of a Pi that never answers
 needs: the shipped bound is two minutes, and a test cannot spend two minutes per ask.
 */
const START_UP_ANSWER_MILLISECONDS_VARIABLE = 'PI_RUNS_START_UP_ANSWER_MILLISECONDS';

/**
 Milliseconds a test gives each of the three start-up answers. The stand-in answers its state and its commands in a fraction of
 this, and a Pi that answers nothing reaches the bound inside a test's patience.
 */
const SHORT_START_UP_ANSWER_MILLISECONDS = 3_000;

/**
 The stand-in value the two masking controls put in a store, long enough to be masked.
 */
const MASKED_STORE_VALUE = 'stand-in-store-value-0123456789';

/**
 The name the stand-in store declares for it.
 */
const MASKED_STORE_NAME = 'STAND_IN_API_KEY';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

const DRIVER = new URL('drive-pi-subagent.ts', import.meta.url,).pathname;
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
const SHORT_WALL_SECONDS = 1;
/** Seconds of silence after which a settled run ends. */
const IDLE_SECONDS = 0.2;
/** Seconds of idle wait in tests that end the run with the stop file. */
const LONG_IDLE_SECONDS = 60;
/** Turns allowed, below the stand-in's many-turns scenario and above every other. */
const TURN_CAP = 3;
/**
 Turns a run may start when its subject is how many retries follow model errors: the default retry cap of three retries makes
 four attempts, and each attempt is a turn.
 */
const TURN_CAP_ABOVE_RETRIES = 8;
/**
 Seconds before the first retry after a model error, small enough that a test's three-growing delays take under half a second
 and large enough that the feed records the growth rather than rounding it away.
 */
const RETRY_BASE_SECONDS = 0.05;
/** Milliseconds between looks at a file a test waits on. */
const LOOK_MILLISECONDS = 20;
/** Milliseconds in a second. */
const MILLISECONDS_PER_SECOND = 1_000;
/**
 Seconds the driver is told to wait before it starts Pi again. The controls hand the driver this pause rather than the ten seconds
 it ships, so what they watch is the restart itself; the relation they check is the pause the summary records, never a length of
 time a test measured.
 */
const START_PAUSE_SECONDS = 0.05;
/**
 Milliseconds of that pause, which the summary of a start that was made again reports.
 */
const START_PAUSE_MILLISECONDS = START_PAUSE_SECONDS * MILLISECONDS_PER_SECOND;
/**
 Milliseconds of the first retry delay, which `--retry-base-seconds` names in seconds.
 */
const RETRY_BASE_MILLISECONDS = RETRY_BASE_SECONDS * MILLISECONDS_PER_SECOND;
/**
 How many looks at the inbox one retry wait spans, so a message dropped during the wait is there before the attempt goes.
 */
const LOOKS_A_RETRY_WAIT_SPANS = 4;
/**
 Seconds before the first retry in a test whose run must never reach it, far past the wall clock the run itself is given.
 */
const WAIT_PAST_THE_RUN_SECONDS = 600;
/**
 How many looks the driver would need to schedule the attempt it owes and send it, which a test waits out so an attempt that
 should not go has had its chance.
 */
const LOOKS_THAT_WOULD_SEND_A_RETRY = 3;
/**
 How many looks a test waits out while a read of the run's work keeps failing, which a driver that ended the run on its first failed
 read would not reach.
 */
const LOOKS_THAT_READ_A_FAILING_SCAN = 3;
/** Status of a run that ended on its own terms. */
const CLEAN_STATUS = 0;
/** Status of a run that did not. */
const FAILED_STATUS = 1;
/** Seconds a test allows a driver beyond the run's own wall limit, so a stalled driver fails rather than hangs it. */
const TEST_TEARDOWN_ALLOWANCE_SECONDS = 120;
/**
 Seconds a run whose wall clock has to reach a feed line is first given.

 The ordinary moment these lines came in at was under a second on an unloaded host (851 ms on 2026-12-17), so twice the short
 wall clock lets most runs reach the line and end at their clock with no retry; a run that does not reach it gets a longer one.
 */
const FIRST_WALL_CLOCK_SECONDS = 2 * SHORT_WALL_SECONDS;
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
const LONGEST_FILE_NAME_CHARACTERS = 250;
/**
 The message a test drops in the inbox, named so the command log shows which delivery it went as.
 */
const INBOX_MESSAGE = 'a message a turn the agent started takes';
/**
 The message a test drops in the inbox while a manual compaction holds the session, which Pi refuses once and takes after it.
 */
const COMPACTION_INBOX_MESSAGE = 'a message sent while the session compacts';
/**
 Milliseconds a test waits for a line before giving up on it. A line that cannot come any more is noticed when the driver ends,
 so this is only the bound that keeps a test from waiting for ever on a driver that stays up and says nothing.
 */
const EVENT_WAIT_MILLISECONDS = (RUN_WALL_SECONDS + TEST_TEARDOWN_ALLOWANCE_SECONDS) * MILLISECONDS_PER_SECOND;

/**
 Seconds a run whose subject is the naming of a call past a limit may last: long enough for the stand-in to take the prompt and
 start its call, and short enough that a test that never sees the line ends on its own rather than hanging the suite.
 */
const NAMING_WALL_SECONDS = 30;

/**
 The milliseconds a finished call beside a run under test took, which is the limit that run's open call passes in the test about
 the naming: one finished call is a sample too small for the percentile asked of it, so it answers its own longest value.
 */
const CLOSED_CALL_LIMIT_MILLISECONDS = 2 * MILLISECONDS_PER_SECOND;

/**
 The notification service of these tests, which runs a private bus of its own and records each call. Cargo builds it once,
 before the first case. A case that asks what a driver posted starts one; every other case is given a bus address that leads
 nowhere, so no case reaches a desktop.
 */
const { recordingService, } = await buildRustPrograms();

/**
 The byte of the urgency hint that stands for a normal urgency, as the notification specification counts them.
 */
const NORMAL_URGENCY_BYTE = 1;

/**
 The expiry that leaves it to the notification server how long a notification stays on the screen.
 */
const SERVER_DEFAULT_EXPIRY = -1;

/**
 What the channel of a call named as open too long is known by, which names the channel's file and the person's switches.
 */
const STUCK_CHANNEL_NAME = 'monochromatic-pi-agent-stuck';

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
const CREDENTIAL_SHAPED_VARIABLE = 'EXAMPLE_GITHUB_TOKEN';

/**
 A value a test hands the driver, which no command may read. The run reads names, so a leak shows as a name nothing asked for.
 */
const CREDENTIAL_VALUE = 'value-that-must-not-reach-a-command';

/**
 A variable name the rule keeps, so a run cannot pass by handing Pi an empty environment.
 */
const ORDINARY_VARIABLE = 'MONOCHROMATIC_ORDINARY_VARIABLE';

/**
 The variables that let a program reach the owner's desktop display, which the driver must not hand Pi or anything it starts.
 */
const OWNER_DISPLAY_VARIABLES = [
  'DISPLAY',
  'WAYLAND_DISPLAY',
  'XAUTHORITY',
] as const;

/**
 The session bus address the settlement notification goes over, which the driver must keep in Pi's environment.
 */
const SESSION_BUS_ADDRESS_VARIABLE = 'DBUS_SESSION_BUS_ADDRESS';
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

async function exists(path: string,): Promise<boolean> {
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
const SYMBOLIC_LINK_MODE = 0o777;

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

async function makeFolder(): Promise<DisposableFolder> {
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
function startWithoutARunOf({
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
async function waitForLine({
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

async function waitForFeed(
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

async function dropInInbox({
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
async function makePipe(path: string,): Promise<void> {
  await execFileAsync('mkfifo', [path,],);
}

async function installStandIn(folder: string,): Promise<void> {
  const launcher = join(folder, 'pi',);
  await writeFile(launcher, `#!/usr/bin/env bash\nexec '${process.execPath}' '${STAND_IN}' "$@"\n`,);
  await chmod(launcher, 0o700,);
}

async function exitOf(running: ReturnType<typeof execFileAsync>,): Promise<readonly [number, string, string,]> {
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
 Ends a driver a test left running, bounded, so its folder can go and no fixture outlives the test.

 @param child - the driver's process
 */
async function stopBounded(child: ChildProcess,): Promise<void> {
  if ((child.exitCode !== null) || (child.signalCode !== null)) {
    return;
  }
  child.kill('SIGKILL',);
  await Promise.race([
    once(child, 'exit',),
    wait(TEST_TEARDOWN_ALLOWANCE_SECONDS * MILLISECONDS_PER_SECOND, undefined, { ref: false, },),
  ],);
}

/**
 Ends the work a stand-in left running, by the number the stand-in logged, so no fixture outlives its test.

 A process the test did not start is never signalled: the number is only acted on when the process folder still names `sleep`
 under it, which is what the play started.

 @param markers - the markers the stand-in wrote
 */
async function endTheWorkLeftRunning(markers: readonly string[],): Promise<void> {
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

async function runDriver(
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
  const running = execFileAsync(process.execPath, [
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
  ], {
    env: {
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
    encoding: 'utf8',
    timeout: outerDeadlineMilliseconds(wallSeconds,),
    killSignal: 'SIGKILL',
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
};

/**
 Runs the driver with a first wall clock and, when that clock ended the run before its feed showed the line, with a longer
 one, until a run shows the line before its clock ends.

 A run whose wall clock ended it before the line came says nothing about the state the test is about, so this returns the first
 run that did show the line. The repetition ends after WALL_CLOCK_TRIES clocks, which only a driver that never shows the line
 reaches. When the run leaves work behind, that work lives WORK_OUTLASTS_THE_CLOCK_TIMES longer than the clock of that attempt,
 so the longer clock is still outlasted by the work.

 @param request - the run's options, the feed line kind it has to show and whether its work must outlast its wall clock

 @returns the first run that showed the line, and every wall clock given before and including that run

 @throws Error when no run showed the line, naming the line, the clocks tried and what each feed held
 */
async function runUntilItsFeedShowsItsLineBeforeItsClockEnds({
  kind,
  workOutlastsTheClock = false,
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
    if (run.feed.some((entry,) => entry.kind === kind)) {
      return { run, clocksTriedMilliseconds, };
    }
    attempts.push({ clockMilliseconds, run, },);
    if (run.summary.endReason !== 'wall-clock') {
      break;
    }
  }
  throw new Error(
    `no run showed "${kind}" on its feed before its wall clock ended; clocks tried were ${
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
async function plantAFinishedCall({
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

await describe({
  name: 'drive-pi-subagent',
  children: [
    it({
      name: 'a run that settles with a zero idle window ends idle, exits 0 and keeps the reply whole',
      fn: async () => {
        const run = await runDriver({ scenario: 'normal', idleSeconds: 0, },);
        expect(run.standardError,).toBe('',);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe('done',);
        expect(run.summary.settled,).toBe(1,);
        expect(run.summary.turns,).toBe(1,);
        expect(run.summary.piExit?.code,).toBe(0,);
        expect(run.commands,).toContain('get_session_stats',);
      },
    },),
    it({
      name: 'keeps the whole report in the summary when a later short answer to a notice replaced it as the last message',
      fn: async () => {
        const run = await runDriver({
          scenario: REPORT_THEN_A_NOTICE_ANSWER_SCENARIO,
          idleSeconds: 0,
        },);
        expect(run.standardError,).toBe('',);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe(SHORT_ANSWER_TO_A_NOTICE,);
        expect(run.summary.longestAssistantText,).toBe(REPORT_BEFORE_A_NOTICE,);
      },
    },),
    it({
      name: 'says on its feed which scratch folder its launcher made, and sends that folder\'s path above the brief',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          idleSeconds: 0,
          withAScratchFolder: true,
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        /**
         The feed's own line about the folder, which is where a reader of a run that left a build folder behind looks.
         */
        const noted = run.feed.find((entry,) => entry.kind === 'scratch-folder',);
        expect(noted?.folder,).toBe(run.scratchFolder,);
        /**
         The first prompt Pi was sent.
         */
        const first = run.sentCommands.find((command,) => command.type === 'prompt',);
        expect(first?.message,).toBe(`${scratchFolderLineOf({ folder: run.scratchFolder },)}\n\nhello`,);
      },
    },),
    it({
      name: 'sends the brief alone and says nothing about a scratch folder when no launcher named one',
      fn: async () => {
        const run = await runDriver({ scenario: 'normal', idleSeconds: 0, },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.feed.find((entry,) => entry.kind === 'scratch-folder',),).toBeUndefined();
        /**
         The first prompt Pi was sent.
         */
        const first = run.sentCommands.find((command,) => command.type === 'prompt',);
        expect(first?.message,).toBe('hello',);
      },
    },),
    it({
      name: 'a run whose wake meets a turn the agent started itself is kept until that turn ends, and ends with that turn reply',
      fn: async () => {
        const run = await runDriver({ scenario: WAKES_ITSELF_SCENARIO, idleSeconds: 0, },);
        expect(run.standardError,).toBe('',);
        // The agent was awake in a turn of its own before the wake went, so nothing was refused: the run ends on that turn.
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.lastAssistantText,).toBe(OWN_TURN_REPLY,);
        expect(run.markers,).toContain('message-met-an-open-turn',);
        /**
         The messages the driver sent Pi, of which the wake is the last.
         */
        const prompts = run.sentCommands.filter((command,) => command.type === 'prompt',);
        expect(prompts.length,).toBe(2,);
        // The wake names the streaming behaviour that queues it into the running turn, which is what keeps Pi from refusing it.
        expect(prompts.at(-1)?.streamingBehavior,).toBe('steer',);
        expect(run.markers,).toContain('message-queued steer',);
        /**
         The wake's place in the feed, and the last turn that started before it.
         */
        const woke = run.feed.findIndex((entry,) => entry.kind === 'wake',);
        const turnsStarted = run.feed.map((entry, at,) => ({ at, entry, }),)
          .filter(({ entry, }) => entry.kind === 'turn_start',);
        expect(woke,).toBeGreaterThanOrEqual(0,);
        // The turn the agent started of its own accord was already open when the wake went, and its reply is the run's last.
        expect(turnsStarted.at(-1)?.at,).toBeLessThan(woke,);
        expect(run.feed[woke]?.success,).toBe(true,);
        expect(run.feed[woke]?.disposition,).toBe('queued',);
        expect(run.summary.turns,).toBeGreaterThanOrEqual(2,);
      },
    },),
    it({
      name: 'an inbox message a turn the agent started after the driver read it meets is delivered, not kept aside as refused',
      fn: async () => {
        const run = await runDriver({
          scenario: INBOX_MEETS_ITS_OWN_TURN_SCENARIO,
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            // The agent's own turn ends before the message is published, so the driver's read of the feed says Pi rests.
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await dropInInbox({ runFolder: running.runFolder, text: INBOX_MESSAGE, },);
            await waitForFeed({ ...running, text: '"kind":"inbox"', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('stop-file',);
        // The turn opened as the message went, so the message belongs to it: kept aside, it would never be delivered.
        expect(run.inbox,).toEqual([],);
        /**
         What the feed says about the delivery.
         */
        const delivered = run.feed.find((entry,) => entry.kind === 'inbox',);
        expect(delivered?.success,).toBe(true,);
        // The driver's own read said Pi rested, so it meant the message as a new prompt; the named steering is what a turn that opened
        // after that read took it with.
        expect(delivered?.sentAs,).toBe('prompt',);
        expect(run.markers,).toContain('message-met-an-open-turn',);
        expect(run.markers,).toContain('message-queued steer',);
        /**
         The command the message went as.
         */
        const sent = run.sentCommands.find((command,) => command.message === INBOX_MESSAGE,);
        expect(sent?.type,).toBe('prompt',);
        expect(sent?.streamingBehavior,).toBe('steer',);
      },
    },),
    // This holds the end-to-end delivery path; the race of a settle read between the inbox
    // scan and the decision is held by `checks the inbox again when Pi settled after the watch
    // read it` in `watch-pi-run.unit.test.ts`.
    it({
      name: 'an inbox message Pi refused while a manual compaction ran is delivered on the next look, not kept aside',
      fn: async () => {
        const run = await runDriver({
          scenario: 'compaction-refuses-the-inbox-message',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await dropInInbox({ runFolder: running.runFolder, text: COMPACTION_INBOX_MESSAGE, },);
            // Pi answers the message as a session that is compacting, which refuses the moment rather than the message.
            await waitForLine({ ...running, file: running.log, text: 'marker prompt-refused-while-compacting', },);
            // The message went back to the inbox, and the look after the refusal sends it again.
            await waitForLine({ ...running, file: running.log, text: 'marker message-taken-after-compacting', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('stop-file',);
        // A compaction is not a refusal of the message: nothing of it was kept aside, and the message reached Pi.
        expect(run.inbox,).toEqual([],);
        /**
         What the feed says about the two sends.
         */
        const attempts = run.feed.filter((entry,) => entry.kind === 'inbox',);
        expect(attempts.map((entry,) => entry.success,),).toEqual([false, true,],);
        expect(attempts[0]?.error,).toBe(COMPACTION_REFUSAL_TEXT,);
        /**
         The commands the message went as, which are one per attempt.
         */
        const sends = run.sentCommands.filter((command,) => command.message === COMPACTION_INBOX_MESSAGE,);
        expect(sends.map((command,) => command.type,),).toEqual(['prompt', 'prompt',],);
        expect(sends.map((command,) => command.streamingBehavior,),).toEqual(['steer', 'steer',],);
        expect(run.markers,).toContain('prompt-refused-while-compacting',);
        expect(run.markers,).toContain('message-taken-after-compacting',);
      },
    },),
    it({
      name: 'a zero idle window still lets Pi answer a message already queued when it settles',
      fn: async () => {
        const run = await runDriver({ scenario: 'inbox-before-settle', idleSeconds: 0, },);
        expect(run.standardError,).toBe('',);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.inbox,).toEqual([],);
        expect(run.sentCommands.some((command,) => (command.type === 'prompt') && (command.message === MESSAGE_BEFORE_SETTLE)),)
          .toBe(true,);
        // A prompt rather than a steer shows that the first settle came before delivery.
        expect(run.feed.find((entry,) => entry.kind === 'inbox')?.sentAs,).toBe('prompt',);
        expect(run.summary.settled,).toBe(2,);
      },
    },),
    it({
      name: 'keeps the whole reply in the summary and only a preview on the feed',
      fn: async () => {
        const run = await runDriver({ scenario: 'long-reply', },);
        expect(run.summary.lastAssistantText,).toBe(LONG_REPLY,);
        const assistant = run.feed.filter((entry,) => entry.kind === 'assistant',).at(-1,);
        const preview = String(assistant?.text,);
        expect(preview.length,).toBeLessThan(LONG_REPLY.length,);
        expect(
          preview.startsWith(LONG_REPLY.slice(0, FEED_PREVIEW_CHARACTERS.assistantText,),),
        ).toBe(true,);
      },
    },),
    it({
      name: 'passes the provider, the model and each extra word to Pi as whole arguments',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          extraOptions: ['--session=/a folder/with spaces.jsonl', '--pi-argument=--extension', '--pi-argument=/a folder/x.ts',],
        },);
        // The masking extension's own words come first, then the main-checkout guard's, so the words a caller adds are read after
        // them.
        expect(run.piArguments.slice(0, 2,),).toEqual(['--mode', 'rpc',],);
        expect(run.piArguments[2],).toBe('--extension',);
        expect(run.piArguments[3],).toContain('secret-value-masking-extension',);
        expect(run.piArguments[4],).toBe('--extension',);
        expect(run.piArguments[5],).toContain('main-checkout-guard-extension',);
        expect(run.piArguments[6],).toBe('--extension',);
        expect(run.piArguments[7],).toContain('ended-command-notice-extension',);
        expect(run.piArguments.slice(8,),).toEqual([
          '--provider',
          'stand-in',
          '--model',
          'stand-in-model',
          '--session',
          '/a folder/with spaces.jsonl',
          '--extension',
          '/a folder/x.ts',
        ],);
      },
    },),
    it({
      name: 'sends the prompt file and each inbox message whole to Pi',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          promptText: 'the prompt from the file',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'a steering message', },);
            await waitForFeed({ ...running, text: '"preview":"a steering message"', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.sentCommands.filter((command,) => command.type === 'prompt',).map((command,) => command.message),)
          .toEqual(['the prompt from the file', 'a steering message',],);
      },
    },),
    it({
      name: 'reads the state, the commands and the statistics Pi starts with',
      fn: async () => {
        const run = await runDriver({ scenario: 'normal', },);
        expect(run.feed.find((entry,) => entry.kind === 'state',),).toMatchObject({
          model: 'stand-in-model',
          thinkingLevel: 'xhigh',
        },);
        expect(run.feed.find((entry,) => entry.kind === 'commands',)?.names,).toEqual([
          'bash',
          'edit',
          'secret-value-masking',
        ],);
        // The stand-in makes a session file of its own at its start, as Pi does for a fresh run, so the statistics name that file.
        expect(run.summary.sessionStats,).toMatchObject({ cost: 0.5, },);
        expect(String((run.summary.sessionStats as { readonly sessionFile?: string }).sessionFile,),).toContain('stand-in-session-',);
      },
    },),
    it({
      name: 'leaves the statistics empty when Pi answers with neither data nor an error',
      fn: async () => {
        const run = await runDriver({ scenario: 'statless', },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.sessionStats,).toBeNull();
      },
    },),
    it({
      name: 'with a zero idle window, keeps a run until its build ends, sends the agent back and reads its reply',
      fn: async () => {
        const run = await runDriver({ scenario: 'leaves-work-running', idleSeconds: 0, },);
        expect(run.standardError,).toBe('',);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        // The agent was woken, and its reply is what the run ended with rather than the turn it had already finished.
        expect(run.summary.lastAssistantText,).toBe('the build finished and the task goes on',);
        /**
         The messages the driver sent Pi, in order.
         */
        const prompts = run.sentCommands.filter((command,) => command.type === 'prompt',)
          .map((command,) => String(command.message,),);
        expect(prompts.length,).toBe(2,);
        expect(prompts[1],).toContain('The work you left running when your turn ended has ended:',);
        expect(prompts[1],).toContain('native-build',);
        /**
         The feed's own record of the wait and of the wake, in the order the driver wrote them.
         */
        const waiting = run.feed.findIndex((entry,) => entry.kind === 'waiting',);
        const woke = run.feed.findIndex((entry,) => entry.kind === 'wake',);
        expect(waiting,).toBeGreaterThanOrEqual(0,);
        expect(String(run.feed[waiting]?.problem,),).toContain('native-build',);
        expect(woke,).toBeGreaterThan(waiting,);
        expect(run.feed[woke]?.success,).toBe(true,);
      },
    },),
    it({
      name: 'a run whose tool answered with more than a feed line keeps of it ends idle, with the answer whole on the feed',
      fn: async () => {
        const run = await runDriver({ scenario: 'process-answer-longer-than-a-line', },);
        // The end reason is the subject: the tool's answer was longer than a feed line keeps, and the run still did its work.
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.piExit?.code,).toBe(0,);
        // Nothing was read badly: the whole answer sits on the feed as a record of its own, which is what the driver reads to
        // tell whether work of the run's still runs.
        expect(run.summary.workProblem,).toBeUndefined();
        /**
         The record that keeps the tool's answer whole.
         */
        const answered = run.feed.find((entry,) => entry.kind === PROCESSES_RECORD_KIND,);
        expect(answered,).toBeDefined();
        expect(recordsIn(answered?.processes,).map((process,) => process.id,),).toEqual([REPORTED_PROCESS_ID,],);
      },
    },),
    it({
      name: 'a run that settled and whose Pi exited 0 is kept when the read of its work fails, and the failure sits beside its ending',
      fn: async () => {
        // The process folder is a file, so the driver's read of it fails as a damaged process table would. That read is the last
        // thing between a settled run and its end, and it fails after the agent did its work and Pi exited 0: nothing says whether
        // the work the run left running ended, so the run must not read as one that finished, and a single failed read must not end
        // it either. The stop file ends the run here, because a read that never answers is answered by the span in
        // `watch-pi-run.unit.test.ts`, where a clock a control moves reaches it without waiting.
        const run = await runDriver({
          scenario: 'normal',
          environment: { PI_RUNS_PROCESS_FOLDER: '/dev/null', },
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"work-unreadable"', },);
            // The read is asked again on every look, so a driver that ended a settled run on its first failed read would be gone
            // before these looks are spent.
            await wait(POLL_MILLISECONDS * LOOKS_THAT_READ_A_FAILING_SCAN,);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.summary.endReason,).toBe('stop-file',);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.piExit?.code,).toBe(0,);
        expect(run.summary.settled,).toBe(1,);
        // The summary says what could not be read, and never that the driver failed: one failed read is no driver failure.
        expect(String(run.summary.workProblem,),).toContain('ENOTDIR',);
        expect(run.summary.driverError,).toBeUndefined();
        /**
         The feed's own line for that failure, written once although the read is asked on every look.
         */
        const unreadable = run.feed.filter((entry,) => entry.kind === 'work-unreadable',);
        expect(unreadable.length,).toBe(1,);
        expect(String(unreadable[0]?.failure,),).toContain('ENOTDIR',);
      },
    },),
    it({
      name: 'ends a run at its wall clock while the build it left still runs, and says on the feed what it waited for',
      fn: async () => {
        /**
         The first run that reached the wait for its own work before its wall clock ended, with the work it left behind living
         longer than every clock the run was given.
         */
        const { run } = await runUntilItsFeedShowsItsLineBeforeItsClockEnds({
          scenario: 'leaves-work-running-past-its-wall-clock',
          kind: 'waiting',
          // The work this run leaves behind outlasts the clock it was given, so only that clock can end the run.
          workOutlastsTheClock: true,
          idleSeconds: 0,
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('wall-clock',);
        // Nothing was sent after the prompt: the work never ended, so no message woke the agent.
        expect(run.sentCommands.filter((command,) => command.type === 'prompt',).length,).toBe(1,);
        /**
         The feed's own record of the wait, and of why the run ended while it waited.
         */
        const waiting = run.feed.find((entry,) => entry.kind === 'waiting',);
        expect(waiting,).toBeDefined();
        expect(String(waiting?.problem,),).toContain('native-build',);
        expect(run.feed.some((entry,) => String(entry.problem,).includes('waited for the work it left running',)),)
          .toBe(true,);
      },
    },),
    it({
      name: 'reaches its wait behind a planted pause on a longer clock whose work still outlasts it',
      fn: async () => {
        /**
         The first run that showed the wait, from a run whose own turn the stand-in held past the life the work it started ships
         with. The planted pause is longer than the first wall clock, so the first run ends at its clock before the line and the
         helper gives a longer clock, whose work outlasts that clock too.
         */
        const { run, clocksTriedMilliseconds } = await runUntilItsFeedShowsItsLineBeforeItsClockEnds({
          scenario: PLANTED_PAUSE_SCENARIO,
          kind: 'waiting',
          workOutlastsTheClock: true,
          idleSeconds: 0,
        },);
        /**
         The first wall clock every run here is given.
         */
        const firstClockMilliseconds = FIRST_WALL_CLOCK_SECONDS * MILLISECONDS_PER_SECOND;
        expect(clocksTriedMilliseconds[0],).toBe(firstClockMilliseconds,);
        expect(clocksTriedMilliseconds.length,).toBeGreaterThan(1,);
        expect(clocksTriedMilliseconds.slice(1).every((clock) => clock > firstClockMilliseconds),).toBe(true,);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('wall-clock',);
        /**
         The feed's own record of the wait this longer clock reached.
         */
        const waiting = run.feed.find((entry,) => entry.kind === 'waiting',);
        expect(waiting,).toBeDefined();
        expect(String(waiting?.problem,),).toContain('native-build',);
      },
    },),
    it({
      name: 'a rejected first prompt fails at once instead of waiting for the wall clock',
      fn: async () => {
        const run = await runDriver({ scenario: 'reject', },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('prompt-rejected',);
        expect(run.standardError,).toContain('prompt-rejected',);
      },
    },),
    it({
      name: 'a Pi whose compaction outlives the run ends at the wall clock, and the summary and the message name the compaction',
      fn: async () => {
        const { run } = await runUntilItsFeedShowsItsLineBeforeItsClockEnds({
          scenario: 'compaction-never-ends',
          kind: 'compaction_start',
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('wall-clock',);
        expect(run.feed.some((entry,) => entry.kind === 'compaction_start'),).toBe(true,);
        expect(String(run.summary.compactionProblem,),).toContain('compacting',);
        expect(run.standardError,).toContain('compacting',);
      },
    },),
    it({
      name: 'a Pi that crashes at start is started again until its tries are spent, and the run ends as pi-exited-before-prompt',
      fn: async () => {
        const run = await runDriver({
          scenario: 'crash',
          extraOptions: [`--start-pause-seconds=${String(START_PAUSE_SECONDS,)}`,],
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('pi-exited-before-prompt',);
        expect(run.summary.piExit?.code,).toBe(3,);
        expect(run.summary.piStartAttempts,).toBe(START_ATTEMPTS,);
        expect(run.summary.piStartStoppedBy,).toBe('tries-spent',);
        expect(run.standInStarts,).toBe(START_ATTEMPTS,);
      },
    },),
    it({
      name: 'a start that exits before it takes the prompt once is started again, and the run ends as the run it was',
      fn: async () => {
        const run = await runDriver({
          scenario: 'exits-before-prompt-once',
          extraOptions: [`--start-pause-seconds=${String(START_PAUSE_SECONDS,)}`,],
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe('done',);
        // Two starts made, and the run went on after the second of them.
        expect(run.summary.piStartAttempts,).toBe(2,);
        expect(run.standInStarts,).toBe(2,);
        expect(run.summary.piStartStoppedBy,).toBeUndefined();
        /**
         The start that failed, as the summary carries it.
         */
        const failed = run.summary.piStartFailures ?? [];
        expect(failed,).toHaveLength(1,);
        expect(failed[0]?.attempt,).toBe(1,);
        expect(failed[0]?.exit.code,).toBe(1,);
        expect(failed[0]?.pauseMilliseconds,).toBe(START_PAUSE_MILLISECONDS,);
        // Pi's own words, in the summary, so a reader needs no log for why the first start did not go on.
        expect(failed[0]?.standardErrorLines,).toEqual([START_FAILURE_TEXT, START_FAILURE_ADVICE,],);
        expect(failed[0]?.reason,).toBe(START_FAILURE_TEXT,);
        // Both starts are in the run's record, in the order they happened.
        expect(run.feed.filter((entry,) => entry.kind === 'start_exited',).map((entry,) => entry.attempt,),)
          .toEqual([1,],);
        /**
         The feed's own record of the start the driver made after that one.
         */
        const again = run.feed.filter((entry,) => entry.kind === 'start_again',);
        expect(again,).toHaveLength(1,);
        expect(again[0]?.attempt,).toBe(2,);
        expect(again[0]?.of,).toBe(START_ATTEMPTS,);
        expect(again[0]?.pauseMilliseconds,).toBe(START_PAUSE_MILLISECONDS,);
        // The prompt was taken by the second start, which is what the run's own record says.
        expect(run.feed.filter((entry,) => entry.kind === 'prompt_sent',).at(-1,)?.success,).toBe(true,);
      },
    },),
    it({
      name: 'a start that exits before its prompt on every try ends the run at once, with the cause in its summary',
      fn: async () => {
        const run = await runDriver({
          scenario: 'exits-before-prompt-always',
          extraOptions: [`--start-pause-seconds=${String(START_PAUSE_SECONDS,)}`,],
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        // Told apart, by its own reason, from a Pi that left a run which had taken the prompt.
        expect(run.summary.endReason,).toBe('pi-exited-before-prompt',);
        // Every start the driver allows was made, and the run did not wait its wall clock out.
        expect(run.summary.piStartAttempts,).toBe(START_ATTEMPTS,);
        expect(run.standInStarts,).toBe(START_ATTEMPTS,);
        expect(run.summary.piStartStoppedBy,).toBe('tries-spent',);
        /**
         Every start that failed, which is one per start made.
         */
        const failed = run.summary.piStartFailures ?? [];
        expect(failed,).toHaveLength(START_ATTEMPTS,);
        expect(failed.map((start,) => start.attempt,),).toEqual([1, 2, 3,],);
        expect(failed.map((start,) => start.pauseMilliseconds,),)
          .toEqual([START_PAUSE_MILLISECONDS, START_PAUSE_MILLISECONDS, 0,],);
        for (const start of failed) {
          expect(start.exit.code,).toBe(1,);
          expect(start.standardErrorLines,).toEqual([START_FAILURE_TEXT, START_FAILURE_ADVICE,],);
          expect(start.reason,).toBe(START_FAILURE_TEXT,);
        }
        // The reason the driver prints names the cause, so nobody has to open a log to read it.
        expect(run.standardError,).toContain('pi-exited-before-prompt',);
        expect(run.standardError,).toContain(`each of its ${String(START_ATTEMPTS,)} starts`,);
        expect(run.standardError,).toContain(START_FAILURE_TEXT,);
        /**
         What the summary and the run folder say of the start that ended without a run: both waits that ended it, the bound of
         the one that refused another start, and what to do next.
         */
        const note = startWithoutARunOf({ run, waitWords: 'which ended when Pi went', },);
        expect(note.waits.map(function waitInWords(one,) {
          return one.wait;
        },).join(' ',),).toContain('not started again',);
        expect(note.waits.at(-1,)?.bound,).toBe(`${String(START_ATTEMPTS,)} starts`,);
        expect(note.next,).toContain('standard error',);
        // Nothing of the run happened: no turn, and no prompt Pi took.
        expect(run.summary.turns,).toBe(0,);
        expect(run.feed.some((entry,) => (entry.kind === 'prompt_sent') && (entry.success === true)),).toBe(false,);
      },
    },),
    it({
      name: 'a Pi that takes the prompt and then exits is not started again',
      fn: async () => {
        const run = await runDriver({
          scenario: 'exits-after-prompt',
          extraOptions: [`--start-pause-seconds=${String(START_PAUSE_SECONDS,)}`,],
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('pi-exited',);
        // One start: the prompt was taken, so work may have begun and no second Pi is made.
        expect(run.standInStarts,).toBe(1,);
        expect(run.summary.piStartAttempts,).toBe(1,);
        expect(run.summary.piStartFailures,).toBeUndefined();
        expect(run.feed.some((entry,) => entry.kind === 'start_again'),).toBe(false,);
        expect(run.feed.some((entry,) => entry.kind === 'start_exited'),).toBe(false,);
      },
    },),
    it({
      name: 'a Pi that cannot be started ends the run as pi-exited and says why',
      fn: async () => {
        const run = await runDriver({ scenario: 'normal', withoutPi: true, },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('pi-exited',);
        expect(String(run.summary.piExit?.processError,),).toContain('ENOENT',);
      },
    },),
    it({
      name: 'a Pi that exits while the watch runs ends it as pi-exited',
      fn: async () => {
        const run = await runDriver({
          scenario: 'crash-on-inbox-message',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForLine({ ...running, file: running.log, text: '"message":"hello"', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'leave now', },);
          },
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('pi-exited',);
        expect(run.feed.find((entry,) => entry.kind === 'inbox',)?.error,).toBe('pi exited',);
      },
    },),
    it({
      name: 'a Pi ended by a signal in the middle ends the run as pi-exited and carries the signal',
      fn: async () => {
        /**
         The run, whose Pi ends itself by `SIGKILL` once its turn is on the feed: the kernel's own way of ending the process it
         picks for memory, which leaves no exit code for anything to read.
         */
        const run = await runDriver({
          scenario: ENDS_BY_A_SIGNAL_SCENARIO,
          idleSeconds: LONG_IDLE_SECONDS,
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('pi-exited',);
        // The signal is the whole record of how Pi went, and a killed process has no code beside it.
        expect(run.summary.piExit?.signal,).toBe('SIGKILL',);
        expect(run.summary.piExit?.code,).toBeUndefined();
        // The prompt was taken and its turn started before Pi went, so the run was under way, and no second Pi is made.
        expect(run.summary.turns,).toBe(1,);
        expect(run.standInStarts,).toBe(1,);
      },
    },),
    it({
      name: 'a Pi whose output a tool holds after SIGKILL is recorded gone, not pi-not-stopped',
      fn: async () => {
        const run = await runDriver({
          scenario: IGNORES_ENDING_WITH_OUTPUT_HELD_SCENARIO,
          idleSeconds: 0,
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        // The summary says what was seen: Pi left by the driver's SIGKILL, and no problem claims it was still running.
        expect(run.summary.piExit?.signal,).toBe('SIGKILL',);
        expect(run.feed.some((entry,) => String(entry.problem,).includes('still running')),).toBe(false,);
        await endTheWorkLeftRunning(run.markers,);
      },
      timeout: 60_000,
    },),
    it({
      name: 'a run whose start-up stalls ends at the wall clock instead of on a rejected prompt',
      fn: async () => {
        const run = await runDriver({ scenario: 'silent', wallSeconds: SHORT_WALL_SECONDS, },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('wall-clock',);
        // The statistics ask after the wall clock ends by the teardown's own bound, not by Pi answering it.
        expect(String(run.summary.sessionStats,),).toContain('no answer',);
      },
    },),
    it({
      name: 'a run whose Pi never answers its state says which wait ended it, at what bound, and for how long',
      fn: async () => {
        const run = await runDriver({
          scenario: 'silent',
          environment: { [START_UP_ANSWER_MILLISECONDS_VARIABLE]: String(SHORT_START_UP_ANSWER_MILLISECONDS,), },
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('prompt-rejected',);
        // One start: a Pi that answered nothing is not a Pi that left, so no start is made again after it.
        expect(run.summary.piStartAttempts,).toBe(1,);
        /**
         The note the start left, checked against the file in the run folder and the words the driver printed.
         */
        const note = startWithoutARunOf({ run, waitWords: 'get_state', },);
        // Both asks that went unanswered are named, which is the two the recorded runs of 2026-11-26 spent 120 s each on.
        expect(note.waits.map(function waitInWords(one,) {
          return one.wait;
        },).join('; ',),).toContain('get_commands',);
        expect(note.waits[0]?.bound,).toBe(`${String(SHORT_START_UP_ANSWER_MILLISECONDS,)} ms`,);
        expect(note.waits[0]?.waitedMilliseconds,).toBeGreaterThanOrEqual(SHORT_START_UP_ANSWER_MILLISECONDS,);
        expect(note.what,).toContain('sent no prompt',);
        expect(note.next.length,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'a run that never settles ends at the wall clock, and Pi is stopped with it',
      fn: async () => {
        const run = await runDriver({ scenario: 'never-settles', wallSeconds: SHORT_WALL_SECONDS, },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('wall-clock',);
        // The teardown asks a Pi the record still holds at work to abort, which is shown without a clock at all in "a message
        // dropped between agent_end and agent_settled goes as a steer". Here the run may reach its wall clock before Pi has
        // started a turn, so no abort is owed; what a run over its wall clock always ends with is Pi stopped and recorded.
        expect(run.summary.piExit,).toBeDefined();
      },
    },),
    it({
      name: 'a Pi that fails while it is asked for its statistics leaves the run pi-exited, not idle',
      fn: async () => {
        const run = await runDriver({ scenario: 'crash-on-stats', },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('pi-exited',);
        expect(run.summary.piExit?.code,).toBe(3,);
      },
    },),
    it({
      name: 'a run over its turn cap ends as turn-cap',
      fn: async () => {
        const run = await runDriver({ scenario: 'many-turns', },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('turn-cap',);
      },
    },),
    it({
      name: 'a stop file ends the run cleanly',
      fn: async () => {
        const run = await runDriver({
          scenario: 'never-settles',
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"prompt_sent"', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('stop-file',);
      },
    },),
    it({
      name: 'a failure in the driver itself still stops Pi and writes a summary that names it',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          withoutPrompt: true,
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('driver-failed',);
        expect(String(run.summary.driverError,),).toContain('ENOENT',);
        expect(run.summary.piExit?.code,).toBe(0,);
      },
    },),
    it({
      name: 'a prompt file that is a named pipe fails the run instead of waiting for a writer',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          withoutPrompt: true,
          prepare: async ({ promptFile, },) => {
            await makePipe(promptFile,);
          },
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('driver-failed',);
        expect(String(run.summary.driverError,),).toContain('not an ordinary file',);
      },
    },),
    it({
      name: 'a final reply that settled on a model error still ends on that failure with a zero idle window',
      fn: async () => {
        const run = await runDriver({ scenario: 'model-error', idleSeconds: 0, },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('model-error',);
        expect(String(run.summary.modelError,),).toContain(MODEL_ERROR_TEXT,);
      },
    },),
    it({
      name: 'a model error that an automatic retry recovers still ends clean',
      fn: async () => {
        const run = await runDriver({ scenario: 'recovered-error', },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe(RECOVERED_REPLY,);
      },
    },),
    it({
      name: 'a zero idle window does not end a run during the wait to retry a transient model error',
      fn: async () => {
        const run = await runDriver({
          scenario: 'transient-error-then-success',
          idleSeconds: 0,
          extraOptions: [`--retry-base-seconds=${String(RETRY_BASE_SECONDS,)}`,],
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe(RECOVERED_REPLY,);
        expect(run.summary.modelError,).toBeUndefined();
        expect(run.summary.retries,).toBe(1,);
        /**
         The retries this run recorded, which are the attempts after its one model error.
         */
        const retries = run.feed.filter((entry,) => entry.kind === 'retry',);
        expect(retries.length,).toBe(1,);
        expect(retries[0]?.attempt,).toBe(1,);
        expect(retries[0]?.of,).toBe(3,);
        expect(retries[0]?.errorKind,).toBe('transient',);
        expect(String(run.feed.find((entry,) => entry.kind === 'retry')?.error,),).toContain(TRANSIENT_ERROR_TEXT,);
        expect(run.feed.find((entry,) => entry.kind === 'retry_prompt')?.success,).toBe(true,);
        expect(run.sentCommands.filter((command,) => command.type === 'prompt',).length,).toBe(2,);
      },
    },),
    it({
      name: 'a model error that keeps coming back ends the run once the retries run out, naming the attempts',
      fn: async () => {
        const run = await runDriver({
          scenario: 'always-transient-error',
          extraOptions: [`--retry-base-seconds=${String(RETRY_BASE_SECONDS,)}`,],
          turnCap: TURN_CAP_ABOVE_RETRIES,
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('model-error',);
        expect(String(run.summary.modelError,),).toContain(TRANSIENT_ERROR_TEXT,);
        expect(run.summary.retries,).toBe(3,);
        expect(run.summary.modelErrorAttempts,).toBe(4,);
        expect(run.feed.filter((entry,) => entry.kind === 'retry',).map((entry,) => entry.delayMilliseconds),)
          .toEqual([RETRY_BASE_MILLISECONDS, 2 * RETRY_BASE_MILLISECONDS, 4 * RETRY_BASE_MILLISECONDS,],);
        expect(run.standardError,).toContain('after 4 attempts',);
      },
    },),
    it({
      name: 'a model error no retry can fix ends the run without an attempt at one',
      fn: async () => {
        const run = await runDriver({ scenario: 'permanent-error', },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('model-error',);
        expect(String(run.summary.modelError,),).toContain(PERMANENT_ERROR_TEXT,);
        expect(run.summary.retries,).toBe(0,);
        expect(run.summary.modelErrorAttempts,).toBe(1,);
        expect(run.feed.some((entry,) => entry.kind === 'retry'),).toBe(false,);
        expect(run.sentCommands.filter((command,) => command.type === 'prompt',).length,).toBe(1,);
      },
    },),
    it({
      name: 'a run whose turn ended on a refusal for size Pi compacted after goes on and reaches its own end',
      fn: async () => {
        const run = await runDriver({ scenario: REFUSAL_FOR_SIZE_THEN_COMPACTION_SCENARIO, idleSeconds: 0, },);
        // The transcript Pi compacted is what the ask answers with, so the run carries on and ends as one that came back.
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe(RECOVERED_REPLY,);
        expect(run.summary.modelError,).toBeUndefined();
        // The refusal and the ask it earned, where a reader of the summary finds them.
        expect(run.summary.asksToGoOn,).toEqual([{
          problem: REFUSAL_FOR_SIZE_TEXT,
          compactionReason: 'threshold',
        },],);
        expect(run.summary.askToGoOnProblem,).toBeUndefined();
        expect(run.summary.retries,).toBe(1,);
        /**
         The prompts the driver sent Pi, in order: the run's own, and the ask that answered the refusal.
         */
        const prompts = run.sentCommands.filter((command,) => command.type === 'prompt',)
          .map((command,) => String(command.message,),);
        expect(prompts,).toEqual([
          'hello',
          promptThatSendsTheSessionOn({ problem: REFUSAL_FOR_SIZE_TEXT, },),
        ],);
        /**
         What the feed holds of the attempt: no wait, since the transcript was already compacted, and the refusal as its kind.
         */
        const retries = run.feed.filter((entry,) => entry.kind === 'retry',);
        expect(retries.length,).toBe(1,);
        expect(retries[0]?.attempt,).toBe(1,);
        expect(retries[0]?.of,).toBe(1,);
        expect(retries[0]?.delayMilliseconds,).toBe(0,);
        expect(retries[0]?.errorKind,).toBe('refused-for-size',);
        expect(retries[0]?.compactionAfterTheRefusal,).toBe('threshold',);
        expect(run.feed.find((entry,) => entry.kind === 'retry_prompt')?.success,).toBe(true,);
      },
    },),
    it({
      name: 'a run that meets the same refusal again after it went on ends, and its summary names both attempts',
      fn: async () => {
        const run = await runDriver({ scenario: REFUSAL_FOR_SIZE_AGAIN_AFTER_ASKING_SCENARIO, idleSeconds: 0, },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('model-error',);
        expect(run.summary.modelError,).toBe(REFUSAL_FOR_SIZE_TEXT,);
        // The turn Pi made, and the ask the driver made after the compaction: two attempts at the refusal.
        expect(run.summary.modelErrorAttempts,).toBe(2,);
        expect(run.summary.retries,).toBe(1,);
        expect(run.summary.asksToGoOn,).toHaveLength(1,);
        // Why the run ended, in words that name the refusal and the compaction, in the summary and in the line the driver prints.
        expect(String(run.summary.askToGoOnProblem,),).toContain(REFUSAL_FOR_SIZE_TEXT,);
        expect(String(run.summary.askToGoOnProblem,),).toContain('threshold',);
        expect(run.standardError,).toContain('after 2 attempts',);
        expect(run.standardError,).toContain(REFUSAL_FOR_SIZE_TEXT,);
        expect(run.feed.some((entry,) => entry.kind === 'retry'),).toBe(true,);
        // The prompt a driver that asked twice would send is one the stand-in answers as a run that came back, so a second ask
        // would have ended this run `idle` rather than on the refusal.
        expect(run.sentCommands.filter((command,) => command.type === 'prompt',).length,).toBe(2,);
      },
    },),
    it({
      name: 'a refusal for size that no compaction got past keeps the ending it had, with no ask',
      fn: async () => {
        const run = await runDriver({ scenario: REFUSAL_FOR_SIZE_THEN_A_FAILED_COMPACTION_SCENARIO, idleSeconds: 0, },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('model-error',);
        expect(run.summary.modelError,).toBe(REFUSAL_FOR_SIZE_TEXT,);
        expect(run.summary.modelErrorAttempts,).toBe(1,);
        expect(run.summary.retries,).toBe(0,);
        expect(run.summary.asksToGoOn,).toBeUndefined();
        expect(run.summary.askToGoOnProblem,).toBeUndefined();
        // The compaction Pi could not finish is what kept the run from going on, and the summary carries it.
        expect(String(run.summary.compactionProblem,),).toContain('Auto-compaction failed',);
        expect(run.feed.some((entry,) => entry.kind === 'retry'),).toBe(false,);
        expect(run.sentCommands.filter((command,) => command.type === 'prompt',).length,).toBe(1,);
      },
    },),
    it({
      name: 'an inbox message arriving during a retry wait goes after the retry prompt, not into a run it would start',
      fn: async () => {
        const run = await runDriver({
          scenario: 'transient-error-then-success',
          idleSeconds: LONG_IDLE_SECONDS,
          extraOptions: [`--retry-base-seconds=${String(RETRY_BASE_SECONDS * LOOKS_A_RETRY_WAIT_SPANS,)}`,],
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'a steering message', },);
            await waitForFeed({ ...running, text: '"kind":"retry_prompt"', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        // The message goes after the retry prompt, whether Pi is still finishing that attempt's run when the driver hands it
        // over or has settled on it by then: a steer for a run still going, a prompt for a Pi at rest.
        expect(run.sentCommands.filter((command,) => (command.type === 'prompt') || (command.type === 'steer'))
          .map((command,) => command.message),)
          .toEqual([
            'hello',
            continuationPromptOf({ problem: TRANSIENT_ERROR_TEXT, },),
            'a steering message',
          ],);
      },
    },),
    it({
      name: 'a failure that asks for a wait longer than a retry takes ends the run rather than retrying inside its window',
      fn: async () => {
        const run = await runDriver({
          scenario: 'long-wait-error',
          extraOptions: [`--retry-base-seconds=${String(RETRY_BASE_SECONDS,)}`,],
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('model-error',);
        expect(run.summary.retries,).toBe(0,);
        expect(run.feed.some((entry,) => entry.kind === 'retry'),).toBe(false,);
        expect(String(run.feed.find((entry,) => entry.kind === 'problem')?.problem,),).toContain('asked for a wait',);
      },
    },),
    it({
      name: 'a 429 Pi\'s own retry recovers ends the run as one that came back, with no attempt by the driver',
      fn: async () => {
        const run = await runDriver({ scenario: 'rate-limit-recovered-by-pi', },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe(RECOVERED_REPLY,);
        // Pi answered the 429 itself, which the coordinator measures apart, and the driver re-prompted nothing.
        expect(run.summary.retries,).toBe(0,);
        expect(run.summary.rateLimitErrors,).toBe(1,);
        expect(run.feed.some((entry,) => entry.kind === 'retry'),).toBe(false,);
        expect(run.feed.some((entry,) => entry.kind === 'auto_retry_end'),).toBe(true,);
        expect(run.sentCommands.filter((command,) => command.type === 'prompt',),).toHaveLength(1,);
        expect('piRetryGaveUp' in run.summary,).toBe(false,);
      },
    },),
    it({
      name: 'a 429 Pi\'s own retry gives up on ends the run once, naming the error and the spent retry',
      fn: async () => {
        const run = await runDriver({
          scenario: 'rate-limit-retries-exhausted',
          turnCap: TURN_CAP_ABOVE_RETRIES,
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('model-error',);
        expect(String(run.summary.modelError,),).toContain(RATE_LIMIT_ERROR_TEXT,);
        // One attempt: the turn Pi made at the task. The driver re-prompted nothing, whatever its own bound allows.
        expect(run.summary.retries,).toBe(0,);
        expect(run.summary.modelErrorAttempts,).toBe(1,);
        expect(run.sentCommands.filter((command,) => command.type === 'prompt',),).toHaveLength(1,);
        expect(run.feed.some((entry,) => (entry.kind === 'retry') || (entry.kind === 'retry_prompt')),).toBe(false,);
        // Every failed attempt of Pi's own is counted apart, since each named a rate limit.
        expect(run.summary.rateLimitErrors,).toBe(PI_AUTOMATIC_RETRIES + 1,);
        // What Pi reported when it stopped retrying is kept, so a coordinator sees the 429 was Pi's retry's to answer.
        expect(run.summary.piRetryGaveUp,).toEqual({
          attempts: PI_AUTOMATIC_RETRIES,
          problem: RATE_LIMIT_ERROR_TEXT,
        },);
        expect(run.feed.some((entry,) => entry.kind === 'auto_retry_end'),).toBe(true,);
        expect(run.standardError,).toContain(
          `Pi's own automatic retry gave up on it after ${String(PI_AUTOMATIC_RETRIES,)} attempts`,
        );
      },
    },),
    it({
      name: 'a retry Pi only handles ends the run on the failure rather than as a run that came back',
      fn: async () => {
        const run = await runDriver({
          scenario: 'handled-retry',
          extraOptions: [`--retry-base-seconds=${String(RETRY_BASE_SECONDS,)}`,],
        },);
        // No run started for the prompt and no reply came, so nothing recovered the failure: the run failed, whatever its Pi
        // did with the prompt.
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('model-error',);
        expect(String(run.summary.modelError,),).toContain(TRANSIENT_ERROR_TEXT,);
        expect(run.summary.retries,).toBe(3,);
        expect(run.summary.modelErrorAttempts,).toBe(4,);
        expect(run.feed.filter((entry,) => entry.kind === 'retry_prompt').map((entry,) => entry.disposition),)
          .toEqual(['handled', 'handled', 'handled',],);
      },
    },),
    it({
      name: 'a retry stays held while a run a message from the inbox started is still going',
      fn: async () => {
        const run = await runDriver({
          scenario: 'busy-after-inbox',
          idleSeconds: LONG_IDLE_SECONDS,
          extraOptions: [`--retry-base-seconds=${String(RETRY_BASE_SECONDS,)}`,],
          whileRunning: async (running,) => {
            // The message waits out the retry, which goes first, and the driver then hands it to a resting Pi.
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'a message that starts a run of its own', },);
            await waitForFeed({ ...running, text: '"kind":"inbox"', },);
            // The attempt the driver owes answers a failure the run it started may still recover, so it must not go: a driver
            // that sent it would have sent it by now.
            await wait(POLL_MILLISECONDS * LOOKS_THAT_WOULD_SEND_A_RETRY,);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        // The failure the run settled on was never answered, and a failure stays until a reply succeeds, so a run the stop file
        // ends while that failure stands reports it.
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('model-error',);
        expect(String(run.summary.modelError,),).toContain(TRANSIENT_ERROR_TEXT,);
        expect(run.summary.retries,).toBe(1,);
        /**
         What Pi was sent: the first prompt, the retry that answers the failure, and the message the inbox held. A fourth one
         would have been the retry landing in the run that message started.
         */
        const messages = run.sentCommands
          .filter((command,) => (command.type === 'prompt') || (command.type === 'steer'))
          .map((command,) => command.message);
        expect(messages,).toHaveLength(3,);
        expect(messages[1],).toBe(continuationPromptOf({ problem: TRANSIENT_ERROR_TEXT, },),);
        // The message went to Pi and its run was never interrupted, so nothing of it was kept aside.
        expect(run.inbox,).toEqual([],);
      },
    },),
    it({
      name: 'a retry that meets a turn Pi started itself waits for that turn, and sends no attempt when the turn recovers the error',
      fn: async () => {
        const run = await runDriver({
          scenario: RETRY_MEETS_ITS_OWN_TURN_SCENARIO,
          idleSeconds: 0,
          turnCap: TURN_CAP_ABOVE_RETRIES,
          extraOptions: [`--retry-base-seconds=${String(RETRY_BASE_SECONDS,)}`,],
        },);
        // Pi answered the retry prompt as its agent already processing, which refused nothing: the run ends with the reply of
        // the turn that met the prompt, and no attempt was needed for the error that turn recovered.
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe(RECOVERED_REPLY,);
        expect(run.summary.retries,).toBe(0,);
        expect(run.summary.modelError,).toBeUndefined();
        /**
         What Pi was sent: the first prompt and the retry that met its own turn. A third one would be the attempt.
         */
        const prompts = run.sentCommands.filter((command,) => command.type === 'prompt',);
        expect(prompts,).toHaveLength(2,);
        expect(run.feed.filter((entry,) => entry.kind === 'retry'),).toEqual([],);
        /**
         What the feed says of the prompt Pi did not take, and of why nothing was counted for it.
         */
        const askedBack = run.feed.filter((entry,) => (entry.kind === 'retry_prompt') && (entry.success === false));
        expect(askedBack,).toHaveLength(1,);
        expect(String(askedBack[0]?.error,),).toBe(ALREADY_PROCESSING_TEXT,);
        expect(run.feed.some((entry,) => (entry.kind === 'problem') && String(entry.problem,).includes('already in a turn')),)
          .toBe(true,);
      },
    },),
    it({
      name: 'a retry that meets a turn Pi started itself sends its attempt once that turn ended on the same error, counting it once',
      fn: async () => {
        const run = await runDriver({
          scenario: RETRY_MEETS_A_TURN_THAT_FAILED_AGAIN_SCENARIO,
          idleSeconds: 0,
          turnCap: TURN_CAP_ABOVE_RETRIES,
          extraOptions: [`--retry-base-seconds=${String(RETRY_BASE_SECONDS,)}`,],
        },);
        // The turn that met the retry prompt ended on the same error, so the attempt the run owed went after that turn settled,
        // and its reply is what ends the run.
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe(RECOVERED_REPLY,);
        expect(run.summary.retries,).toBe(1,);
        expect(run.feed.filter((entry,) => entry.kind === 'retry').map((entry,) => entry.attempt),).toEqual([1,],);
        // The first prompt, the retry that met the turn, and the attempt that turn's own failure earned: no more.
        expect(run.sentCommands.filter((command,) => command.type === 'prompt'),).toHaveLength(3,);
        expect(run.feed.filter((entry,) => entry.kind === 'retry_prompt').map((entry,) => entry.success),)
          .toEqual([false, true,],);
      },
    },),
    it({
      name: 'a wait Pi leaves before leaves the failure standing and counts no retry',
      fn: async () => {
        const run = await runDriver({
          scenario: 'exits-after-error',
          extraOptions: [`--retry-base-seconds=${String(WAIT_PAST_THE_RUN_SECONDS,)}`,],
        },);
        expect(run.summary.endReason,).toBe('pi-exited',);
        // A retry the run never reached is not an attempt it made, and the failure it would have answered stays reported.
        expect(run.summary.retries,).toBe(0,);
        expect(String(run.summary.modelError,),).toContain(TRANSIENT_ERROR_TEXT,);
        expect(run.summary.modelErrorAttempts,).toBe(1,);
        expect(run.feed.some((entry,) => entry.kind === 'retry'),).toBe(false,);
        expect(run.sentCommands.filter((command,) => command.type === 'prompt'),).toHaveLength(1,);
      },
    },),
    it({
      name: 'a run Pi is at work on outlasts the retries the run has spent',
      fn: async () => {
        const run = await runDriver({
          scenario: 'spent-retries-then-inbox',
          idleSeconds: LONG_IDLE_SECONDS,
          turnCap: TURN_CAP_ABOVE_RETRIES,
          extraOptions: [
            '--retry-cap=1',
            `--retry-base-seconds=${String(RETRY_BASE_SECONDS,)}`,
          ],
          whileRunning: async (running,) => {
            // The message waits out the retry, which goes first, and the driver then hands it to a resting Pi.
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'a message that answers the task', },);
            await waitForFeed({ ...running, text: '"kind":"inbox"', },);
          },
        },);
        // The retries were spent, but the run the inbox started replied, and a reply that succeeds recovers the failure.
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe(RECOVERED_REPLY,);
        expect(run.summary.retries,).toBe(1,);
        expect(run.summary.modelError,).toBeUndefined();
      },
    },),
    it({
      name: 'counts a retry at the failure it answered, not at the reply its own run produced',
      fn: async () => {
        const run = await runDriver({
          scenario: 'recovers-then-fails',
          turnCap: TURN_CAP_ABOVE_RETRIES,
          extraOptions: [
            '--retry-cap=1',
            `--retry-base-seconds=${String(RETRY_BASE_SECONDS,)}`,
          ],
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('model-error',);
        expect(run.summary.retries,).toBe(1,);
        // The reply ended the failure the retry answered, and the failure the run ends on came after it: one attempt at it.
        expect(run.summary.modelErrorAttempts,).toBe(1,);
      },
    },),
    it({
      name: 'ends a run whose agent answered with no text as empty-answer, not as the idle of a run that came back, and leaves a run whose answer held a word idle',
      fn: async () => {
        /**
         The run whose agent's last answer said nothing.
         */
        const silent = await runDriver({ scenario: 'empty-answer', },);
        // The reply was read and it was empty, so the ending below is about an answer that said nothing rather than one never read.
        expect(silent.feed.filter(function isAnAnswer(entry,) {
          return entry.kind === 'assistant';
        },).map(function textOf(entry,) {
          return entry.text;
        },),).toEqual(['',],);
        expect(silent.summary.endReason,).toBe('empty-answer',);
        // A run whose agent said nothing did not finish its task, so it is no run that came back clean.
        expect(silent.status,).toBe(FAILED_STATUS,);
        /**
         The run whose last answer held a word, which is what makes the assertion above about the empty answer rather than about
         every run of this driver.
         */
        const answered = await runDriver({ scenario: 'normal', },);
        expect(answered.summary.endReason,).toBe('idle',);
        expect(answered.status,).toBe(CLEAN_STATUS,);
      },
    },),
    it({
      name: 'sends a run whose last answer is only a call written as text one line, and ends it idle when the answer to that line is a report',
      fn: async () => {
        const run = await runDriver({ scenario: 'call-written-as-text', },);
        // The first answer was read as it came, and the line that asked for the call again is on the feed beside what Pi did with it.
        expect(run.feed.filter(function isAnAnswer(entry,) {
          return entry.kind === 'assistant';
        },).map(function textOf(entry,) {
          return entry.text;
        },).at(-1,),).toBe('the report',);
        /**
         The lines the feed holds for the line that asks for the call again.
         */
        const lines = run.feed.filter(function isTheLine(entry,) {
          return entry.kind === CALL_WRITTEN_AS_TEXT_LINE_KIND;
        },);
        expect(lines.length,).toBe(CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,);
        expect(lines[0]?.success,).toBe(true,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.status,).toBe(CLEAN_STATUS,);
      },
    },),
    it({
      name: 'ends a run whose agent writes its call as text again after the line as empty-answer, and sends the line once',
      fn: async () => {
        const run = await runDriver({ scenario: 'call-written-as-text-every-time', },);
        expect(run.feed.filter(function isTheLine(entry,) {
          return entry.kind === CALL_WRITTEN_AS_TEXT_LINE_KIND;
        },).length,).toBe(CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,);
        expect(run.summary.endReason,).toBe('empty-answer',);
        // Nothing in the run says its task was done, so it is no run that came back clean.
        expect(run.status,).toBe(FAILED_STATUS,);
      },
    },),
    it({
      name: 'a prompt Pi handles without a run ends idle, with no settled event to wait for',
      fn: async () => {
        const run = await runDriver({ scenario: 'handled', },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.settled,).toBe(1,);
        expect(run.feed.some((entry,) => entry.kind === 'settled'),).toBe(false,);
        expect(run.feed.find((entry,) => entry.kind === 'prompt_sent')?.disposition,).toBe('handled',);
      },
    },),
    it({
      name: 'a message dropped between agent_end and agent_settled is sent as a prompt that names steering',
      fn: async () => {
        const run = await runDriver({
          scenario: 'settle-gap',
          whileRunning: async (running,) => {
            await waitForLine({ ...running, file: running.log, text: 'marker agent_end', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'more', },);
            await waitForFeed({ ...running, text: '"kind":"inbox"', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.feed.find((entry,) => entry.kind === 'inbox')?.sentAs,).toBe('steer',);
        // No `steer` command is sent: a steer command starts nothing, so a resting Pi reads it only when another run comes.
        expect(run.commands,).not.toContain('steer',);
        expect(run.sentCommands.filter((command,) => command.message === 'more',).map((command,) => command.streamingBehavior),)
          .toEqual(['steer',],);
        // The record still holds Pi at work (only agent_settled clears it), so the teardown asks Pi to abort. This is the
        // claim the wall-clock test cannot make: it has no way to know Pi started a turn before its clock ran out.
        expect(run.commands,).toContain('abort',);
        expect(run.inbox,).toEqual([],);
      },
    },),
    it({
      name: 'a message dropped while Pi rests goes as a new prompt',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'more', },);
            await waitForFeed({ ...running, text: '"kind":"settled","n":2', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.feed.find((entry,) => entry.kind === 'inbox')?.sentAs,).toBe('prompt',);
        expect(run.summary.settled,).toBe(2,);
      },
    },),
    it({
      name: 'a message Pi refuses is kept under a dot name and not sent again',
      fn: async () => {
        const run = await runDriver({
          scenario: 'reject-inbox',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'refused once', },);
            await waitForFeed({ ...running, text: '"kind":"inbox","file":"message.txt"', },);
            // A second message of its own makes the watch look again: a driver that resent the refused one would send it first.
            await dropInInbox({
              runFolder: running.runFolder,
              text: 'after the refusal',
              name: 'later.txt',
            },);
            await waitForFeed({ ...running, text: '"preview":"after the refusal"', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.sentCommands.filter((command,) => command.type === 'prompt',).map((command,) => command.message),)
          .toEqual(['hello', 'refused once', 'after the refusal',],);
        expect(run.inbox.toSorted(),).toEqual(['.failed-later.txt', '.failed-message.txt',],);
      },
    },),
    it({
      name: 'two messages refused under one name are both kept',
      fn: async () => {
        const run = await runDriver({
          scenario: 'reject-inbox',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'first kept', },);
            await waitForFeed({ ...running, text: '"preview":"first kept"', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'second kept', },);
            await waitForFeed({ ...running, text: '"preview":"second kept"', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.inbox.toSorted(),).toEqual(['.failed-message.txt', '.failed-message.txt.2',],);
        expect(run.inboxContents['.failed-message.txt'],).toBe('first kept',);
        expect(run.inboxContents['.failed-message.txt.2'],).toBe('second kept',);
      },
    },),
    it({
      name: 'a message published while an earlier one is in flight is delivered, not deleted',
      fn: async () => {
        const run = await runDriver({
          scenario: 'slow-answer',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForLine({ ...running, file: running.log, text: '"message":"hello"', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'first sent', },);
            await waitForLine({ ...running, file: running.log, text: '"message":"first sent"', },);
            // The driver is still waiting for Pi's answer to the first message; the second arrives at the same path.
            await dropInInbox({ runFolder: running.runFolder, text: 'second arrived', },);
            await waitForFeed({ ...running, text: '"preview":"second arrived"', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.sentCommands.filter((command,) => (command.type === 'prompt')
          && ((command.message === 'first sent') || (command.message === 'second arrived')),)
          .map((command,) => command.message),)
          .toEqual(['first sent', 'second arrived',],);
        expect(run.feed.filter((entry,) => entry.kind === 'inbox',).length,).toBe(2,);
      },
    },),
    it({
      name: 'inbox messages go in name order, one at a time',
      fn: async () => {
        const run = await runDriver({
          scenario: 'slow-answer',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForLine({ ...running, file: running.log, text: '"message":"hello"', },);
            await dropInInbox({
              runFolder: running.runFolder,
              text: 'second by name',
              name: 'b.txt',
            },);
            await dropInInbox({
              runFolder: running.runFolder,
              text: 'first by name',
              name: 'a.txt',
            },);
            await waitForFeed({ ...running, text: '"preview":"second by name"', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.feed.filter((entry,) => entry.kind === 'inbox',).map((entry,) => entry.preview),)
          .toEqual(['first by name', 'second by name',],);
        expect(run.markers.filter((marker,) => marker === 'overlap'),).toEqual([],);
      },
    },),
    it({
      name: 'an inbox entry that cannot be read is set aside and the run goes on',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await mkdir(join(running.runFolder, 'inbox', 'folder',),);
            await waitForFeed({ ...running, text: 'could not deliver folder', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('stop-file',);
        expect(run.inbox,).toEqual(['.failed-folder',],);
      },
    },),
    it({
      name: 'a message whose name is too long to keep is held under its claim, and the run goes on',
      fn: async () => {
        /**
         A name that leaves no room for the `.failed-` prefix within the file system's name limit.
         */
        const tooLong = 'n'.repeat(LONGEST_FILE_NAME_CHARACTERS,);
        const run = await runDriver({
          scenario: 'reject-inbox',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await dropInInbox({
              runFolder: running.runFolder,
              text: 'kept but unnamed',
              name: tooLong,
            },);
            await waitForFeed({ ...running, text: 'could not keep', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.inbox.filter((entry,) => entry.startsWith('.claimed-',)).length,).toBe(1,);
      },
    },),
    it({
      name: 'an inbox entry that is a named pipe is set aside instead of waiting for a writer',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await makePipe(join(running.runFolder, 'inbox', 'pipe.txt',),);
            await waitForFeed({ ...running, text: 'could not deliver pipe.txt', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'after the pipe', },);
            await waitForFeed({ ...running, text: '"preview":"after the pipe"', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.inbox.toSorted(),).toEqual(['.failed-pipe.txt',],);
      },
    },),
    it({
      name: 'declines a dialog so it cannot stall the session, and answers no notice',
      fn: async () => {
        const run = await runDriver({ scenario: 'dialog', },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.dialogs.length,).toBe(1,);
        expect(run.sentCommands.filter((command,) => command.type === 'extension_ui_response',),)
          .toEqual([{
            type: 'extension_ui_response',
            id: 'dialog-1',
            cancelled: true,
          },],);
      },
    },),
    it({
      name: 'counts tools by name and keeps the one that failed',
      fn: async () => {
        const run = await runDriver({ scenario: 'tools', },);
        expect(run.summary.toolHistogram,).toEqual({ bash: 2, },);
        expect(run.summary.toolErrors.length,).toBe(1,);
        expect(run.summary.toolErrors[0],).toMatchObject({
          tool: 'bash',
          result: 'failed',
        },);
        expect(run.feed.some((entry,) => entry.kind === 'auto_retry_start'),).toBe(true,);
      },
    },),
    it({
      name: 'notes a line that is not JSON and carries on',
      fn: async () => {
        const run = await runDriver({ scenario: 'noise', },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.feed.some((entry,) => entry.kind === 'non-json'),).toBe(true,);
        expect(run.summary.lastAssistantText,).toBe('after the noise',);
      },
    },),
    it({
      name: 'reads a record split inside a character and keeps a Unicode line separator inside it',
      fn: async () => {
        const run = await runDriver({ scenario: 'split-record', },);
        expect(run.summary.lastAssistantText,).toBe(`café line${String.fromCodePoint(0x20_28,)}separator`,);
      },
    },),
    it({
      name: 'refuses to run inside a Pi that a driver is running, before starting anything',
      fn: async () => {
        const run = await runDriver({ scenario: 'normal', environment: { [NESTED_RUN_VARIABLE]: '1', }, },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.standardError,).toContain('NestedDriverError',);
        expect(run.logWasWritten,).toBe(false,);
        expect(run.runFolderWasMade,).toBe(false,);
      },
    },),
    it({
      name: 'hands Pi the variable that stops a nested driver',
      fn: async () => {
        const run = await runDriver({ scenario: 'normal', },);
        expect(run.nestedVariable,).toBe('1',);
      },
    },),
    it({
      name: 'removes a credential-named variable from what Pi gets and keeps the ordinary ones',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          environment: {
            [CREDENTIAL_SHAPED_VARIABLE]: CREDENTIAL_VALUE,
            [ORDINARY_VARIABLE]: CREDENTIAL_VALUE,
          },
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.environmentNames,).not.toContain(CREDENTIAL_SHAPED_VARIABLE,);
        expect(run.environmentNames,).toContain(ORDINARY_VARIABLE,);
      },
    },),
    it({
      name: 'hands Pi no display of the owner desktop and keeps the session bus address',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          environment: {
            ...Object.fromEntries(OWNER_DISPLAY_VARIABLES.map(function toVariable(name,) {
              return [name, '/run/user/0/probe-display',];
            },),),
            [SESSION_BUS_ADDRESS_VARIABLE]: 'unix:path=/run/user/0/probe-bus',
          },
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        for (const name of OWNER_DISPLAY_VARIABLES) {
          expect(run.environmentNames,).not.toContain(name,);
        }
        expect(run.environmentNames,).toContain(SESSION_BUS_ADDRESS_VARIABLE,);
      },
    },),
    it({
      name: 'notes the names it removed on the feed and no value of them',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          environment: { [CREDENTIAL_SHAPED_VARIABLE]: CREDENTIAL_VALUE, },
        },);
        const noted = run.feed.find((entry,) => entry.kind === 'environment',);
        expect(noted?.removedNames,).toEqual([CREDENTIAL_SHAPED_VARIABLE,],);
        expect(JSON.stringify(run.feed,),).not.toContain(CREDENTIAL_VALUE,);
      },
    },),
    it({
      name: 'gives Pi a temporary folder inside the run folder before its first start, at mode 0700, and keeps it after the run',
      fn: async () => {
        const run = await runDriver({ scenario: 'normal', },);
        /**
         The folder the driver makes inside the run folder for the files Pi's tools spill.
         */
        const temporaryFolder = join(
          run.runFolder,
          TEMPORARY_FOLDER_NAME,
        );
        // Pi's own process resolved a path, and that path resolves to the folder inside the run folder: the files it writes land there,
        // where the run keeps them.
        expect(run.temporaryFolderResolvesTo,).toBe(temporaryFolder,);
        // And the path handed over is a link in the folder of links, which is what makes it a path of its own rather than the folder's
        // name repeated. Whether it is also shorter depends on how deep the scratch folder is, which a test's own is deeper than.
        expect(
          basename(dirname(run.temporaryFolder,),),
        ).toBe(TEMPORARY_FOLDER_LINKS_NAME,);
        // Pi found the folder already there when it started, so the driver made it before the first start rather than during or after
        // the run.
        expect(run.temporaryFolderWasThere,).toBe(true,);
        // The run is over, so this is what it left: a run keeps the folder its session transcript points into, and the link that
        // stands for it, so the paths in that transcript still lead there.
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.temporaryFolderAfterTheRun,).toEqual({
          mode: TEMPORARY_FOLDER_MODE,
          isDirectory: true,
        },);
        expect(run.temporaryFolderLinkAfterTheRun,).toEqual({
          mode: SYMBOLIC_LINK_MODE,
          isDirectory: false,
        },);
        for (const name of TEMPORARY_FOLDER_VARIABLES) {
          expect(run.environmentNames,).toContain(name,);
        }
      },
    },),
    it({
      name: 'starts a run whose short path cannot hold a socket, and notes on the feed what a program will meet there',
      fn: async () => {
        const run = await runDriver({ scenario: 'normal', },);
        /**
         What the feed says of the folder this run's temporary files go in, which is noted only when something is wrong with it.
         */
        const noted = run.feed.find((entry,) => entry.kind === 'temporaryFolder',);
        // The test's own scratch folder is deeper than a socket path allows, which is the case the note is for.
        expect(noted?.shortFolder,).toBe(run.temporaryFolder,);
        expect(noted?.folder,).toBe(join(run.runFolder, TEMPORARY_FOLDER_NAME,),);
        expect(String(noted?.socketProblem,),).toContain('SingletonSocket',);
        // The run still did its work: only a program keeping a socket under its temporary folder fails there.
        expect(run.summary.endReason,).toBe('idle',);
      },
    },),
    it({
      name: 'refuses a run folder that already holds a summary before it starts Pi, and leaves that summary as it was',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The folder this run was given, which holds what the run before it left.
         */
        const runFolder = join(
          folder.path,
          'run',
        );
        /**
         The prompt file the run names, which the refusal never reads.
         */
        const promptFile = join(
          folder.path,
          'prompt.md',
        );
        /**
         The summary the run before this one left in that folder.
         */
        const firstSummary = '{"endReason":"idle","lastAssistantText":"the first run said this"}\n';
        await mkdir(runFolder, { recursive: true, },);
        await writeFile(promptFile, 'hello',);
        await writeFile(
          join(
            runFolder,
            SUMMARY_FILE_NAME,
          ),
          firstSummary,
        );
        /**
         The status the driver ended with, and what it printed.
         */
        const [status, standardError,] = await exitOf(execFileAsync(process.execPath, [
          DRIVER,
          `--run-folder=${runFolder}`,
          `--working-folder=${folder.path}`,
          `--prompt-file=${promptFile}`,
          '--provider=stand-in',
          '--model=stand-in-model',
          '--wall-seconds=60',
          '--idle-seconds=1',
          '--turn-cap=2',
        ], {
          env: {
            PATH: [dirname(process.execPath,), '/usr/bin',].join(delimiter,),
            HOME: process.env.HOME,
          },
          encoding: 'utf8',
        },),);
        expect(status,).toBe(FAILED_STATUS,);
        expect(standardError,).toContain('RunFolderHoldsAnEarlierAttemptError',);
        expect(standardError,).toContain(runFolder,);
        expect(standardError,).toContain(SUMMARY_FILE_NAME,);
        // The run stopped before it made anything, so the folder holds the summary the run before it wrote and nothing else.
        expect(await readdir(runFolder,),).toEqual([SUMMARY_FILE_NAME,],);
        expect(await readFile(
          join(
            runFolder,
            SUMMARY_FILE_NAME,
          ),
          'utf8',
        ),).toBe(firstSummary,);
      },
    },),
    it({
      name: 'refuses a run folder that holds what an attempt killed before its summary left, and leaves that attempt standard error as it was',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The folder this run was given, which holds what an attempt at it left before it was killed.
         */
        const runFolder = join(
          folder.path,
          'run',
        );
        /**
         The prompt file the run names, which the refusal never reads.
         */
        const promptFile = join(
          folder.path,
          'prompt.md',
        );
        /**
         What the earlier attempt printed as it crashed, which no later attempt may truncate away.
         */
        const earlierStandardError = 'ORIGINAL-CRASHED-RUN-STDERR\n';
        await mkdir(runFolder, { recursive: true, },);
        await writeFile(promptFile, 'hello',);
        await writeFile(
          join(
            runFolder,
            'stderr.log',
          ),
          earlierStandardError,
        );
        /**
         The status the driver ended with, and what it printed.
         */
        const [status, standardError,] = await exitOf(execFileAsync(process.execPath, [
          DRIVER,
          `--run-folder=${runFolder}`,
          `--working-folder=${folder.path}`,
          `--prompt-file=${promptFile}`,
          '--provider=stand-in',
          '--model=stand-in-model',
          '--wall-seconds=60',
          '--idle-seconds=1',
          '--turn-cap=2',
        ], {
          env: {
            PATH: [dirname(process.execPath,), '/usr/bin',].join(delimiter,),
            HOME: process.env.HOME,
          },
          encoding: 'utf8',
        },),);
        expect(status,).toBe(FAILED_STATUS,);
        expect(standardError,).toContain('stderr.log',);
        // The run stopped before it started Pi, so the folder holds what the earlier attempt left and nothing of this run.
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
      name: 'refuses a run folder that holds only the temporary folder of an earlier start, and leaves that folder as it was',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The folder this run was given, which holds only the folder a start before it made for Pi's temporary files.
         */
        const runFolder = join(
          folder.path,
          'run',
        );
        /**
         The prompt file the run names, which the refusal never reads.
         */
        const promptFile = join(
          folder.path,
          'prompt.md',
        );
        /**
         What the earlier start's Pi left in that folder, which no later start may write over.
         */
        const keptFile = join(
          runFolder,
          TEMPORARY_FOLDER_NAME,
          'pi-output-0123456789abcdef.txt',
        );
        /**
         What that file holds.
         */
        const keptText = 'what the earlier start left\n';
        await mkdir(
          join(
            runFolder,
            TEMPORARY_FOLDER_NAME,
          ),
          { recursive: true, },
        );
        await writeFile(promptFile, 'hello',);
        await writeFile(keptFile, keptText,);
        /**
         The status the driver ended with, and what it printed.
         */
        const [status, standardError,] = await exitOf(execFileAsync(process.execPath, [
          DRIVER,
          `--run-folder=${runFolder}`,
          `--working-folder=${folder.path}`,
          `--prompt-file=${promptFile}`,
          '--provider=stand-in',
          '--model=stand-in-model',
          '--wall-seconds=60',
          '--idle-seconds=1',
          '--turn-cap=2',
        ], {
          env: {
            PATH: [dirname(process.execPath,), '/usr/bin',].join(delimiter,),
            HOME: process.env.HOME,
          },
          encoding: 'utf8',
        },),);
        expect(status,).toBe(FAILED_STATUS,);
        expect(standardError,).toContain('RunFolderHoldsAnEarlierAttemptError',);
        expect(standardError,).toContain(TEMPORARY_FOLDER_NAME,);
        // The run stopped before it made anything, so the folder holds the one entry the start before it made, and nothing of this run.
        expect(await readdir(runFolder,),).toEqual([TEMPORARY_FOLDER_NAME,],);
        expect(await readFile(keptFile, 'utf8',),).toBe(keptText,);
      },
    },),
    it({
      name: 'keeps a value a tool printed out of every file the run writes, and says on the feed what was masked',
      fn: async () => {
        /**
         The stand-in store, which is the only place this value stands.
         */
        await using store = await createSopsFixture({ values: { [MASKED_STORE_NAME]: MASKED_STORE_VALUE, }, },);
        const run = await runDriver({
          scenario: PRINTS_A_VALUE_SCENARIO,
          extraPathEntries: folderOfSops(),
          environment: {
            ENV_LOCAL_JSON_PATH: store.storePath,
            SOPS_AGE_KEY_FILE: store.identityPath,
          },
        },);
        expect(run.summary.endReason,).toBe('idle',);
        /**
         What the feed says the tool result held, which is a marker and not a value.
         */
        const ended = run.feed.find((entry,) => entry.kind === 'tool_end',);
        expect(String(ended?.result,),).toContain(
          `[masked secret value of ${MASKED_STORE_NAME}]`,
        );
        expect(JSON.stringify(run.feed,),).not.toContain(MASKED_STORE_VALUE,);
        // Every file the run writes, read back: a value masked in what the model reads may not be left in one of them.
        /**
         The files the run wrote that hold the value, which may be none.
         */
        const holding = Object.entries(run.runFiles,)
          .filter(function holdsIt([, text,],) {
            return text.includes(MASKED_STORE_VALUE,);
          },)
          .map(function nameOf([name,],) {
            return name;
          },);
        expect(holding,).toEqual([],);
      },
    },),
    it({
      name: 'masks a value the store declares under a name no credential rule matches, printed as it is by a tool',
      fn: async () => {
        /**
         A name the store declares that the rule about credential-shaped names does not match, which is the plain case: the store's
         own declaration is what puts the value under the masking.
         */
        const declaredName = 'DEPLOYMENT';
        /**
         The stand-in value, which is this run's own.
         */
        const declaredValue = 'stand-in-deployment-value-0123456789';
        await using store = await createSopsFixture({ values: { [declaredName]: declaredValue, }, },);
        const run = await runDriver({
          scenario: PRINTS_A_VALUE_SCENARIO,
          extraPathEntries: folderOfSops(),
          environment: {
            ENV_LOCAL_JSON_PATH: store.storePath,
            SOPS_AGE_KEY_FILE: store.identityPath,
            // The driver's own environment already holds the name the store declares, which is the shape the fourth review found:
            // a reader answering only fill-ins says nothing about this name at all.
            [declaredName]: declaredValue,
          },
        },);
        expect(run.summary.endReason,).toBe('idle',);
        /**
         What the feed says the tool result held, which is a marker naming the declared variable.
         */
        const ended = run.feed.find((entry,) => entry.kind === 'tool_end',);
        expect(String(ended?.result,),).toContain(`[masked secret value of ${declaredName}]`,);
        expect(JSON.stringify(run.feed,),).not.toContain(declaredValue,);
        /**
         Every file the run wrote that still holds the value, which must be none.
         */
        const holding = Object.entries(run.runFiles,)
          .filter(function holdsIt([, text,],) {
            return text.includes(declaredValue,);
          },)
          .map(function nameOf([name,],) {
            return name;
          },);
        expect(holding,).toEqual([],);
      },
    },),
    it({
      name: 'refuses to start a run whose secret environment cannot be read, naming the cause and starting no Pi',
      fn: async () => {
        /**
         A stand-in store, which a second key does not open.
         */
        await using store = await createSopsFixture({ values: { [MASKED_STORE_NAME]: MASKED_STORE_VALUE, }, },);
        /**
         An identity file that is not the one the store was encrypted to.
         */
        await using otherIdentity = await makeFolder();
        /**
         The key of another identity.
         */
        const otherKey = join(otherIdentity.path, 'identity.txt',);
        await writeFile(
          otherKey,
          NOT_A_KEY_FOR_THIS_STORE,
        );
        const run = await runDriver({
          scenario: 'normal',
          extraPathEntries: folderOfSops(),
          environment: {
            ENV_LOCAL_JSON_PATH: store.storePath,
            SOPS_AGE_KEY_FILE: otherKey,
          },
        },);
        expect(run.status,).not.toBe(CLEAN_STATUS,);
        expect(run.standardError,).toContain('SecretEnvironmentUnreadableError',);
        expect(run.standardError.toLowerCase(),).toContain('decrypt',);
        expect(run.standardError,).not.toContain(MASKED_STORE_VALUE,);
        // No Pi was started, so the stand-in wrote nothing: a run whose masking cannot be armed does not begin.
        expect(run.logWasWritten,).toBe(false,);
        // No summary can be written, so the line in the run folder is what says how the start ended: the wait, the bound of the
        // sops decrypt, how long it had waited, and what to do next.
        const kept = run.runFiles[START_WITHOUT_A_RUN_FILE_NAME];
        expect(kept,).toContain('sops decrypt',);
        expect(kept,).toContain(`${String(SOPS_TIMEOUT_MS,)} ms`,);
        expect(kept,).toContain('had waited',);
        expect(kept,).toContain('What to do next',);
        // And the driver prints the same line, so the unit's journal carries it without a reader opening the folder.
        expect(run.standardError,).toContain('sops decrypt',);
        expect(run.standardError,).toContain(`${String(SOPS_TIMEOUT_MS,)} ms`,);
      },
    },),
    it({
      name: 'masks the session a run resumes before Pi can read a value out of it',
      fn: async () => {
        await using store = await createSopsFixture({ values: { [MASKED_STORE_NAME]: MASKED_STORE_VALUE, }, },);
        await using sessionFolder = await makeFolder();
        /**
         The session this run resumes, holding a value an earlier run left in it.
         */
        const sessionFile = join(sessionFolder.path, 'resumed.jsonl',);
        await writeFile(
          sessionFile,
          `${JSON.stringify({ type: 'message', message: { role: 'user', content: `an old session holds ${MASKED_STORE_VALUE}`, }, },)}\n`,
        );
        const run = await runDriver({
          scenario: 'normal',
          extraOptions: [`--session=${sessionFile}`,],
          extraPathEntries: folderOfSops(),
          environment: {
            ENV_LOCAL_JSON_PATH: store.storePath,
            SOPS_AGE_KEY_FILE: store.identityPath,
          },
        },);
        expect(run.summary.endReason,).toBe('idle',);
        // What Pi was handed is a masked copy of the session, and that is what it resumes: its own compaction request is built from
        // the copy, which holds no value.
        /**
         What the feed says about the session the run resumed.
         */
        const resumed = run.feed.find((entry,) => entry.kind === 'session_resumed',);
        expect(resumed?.masked,).toBe('into-a-copy',);
        expect(run.markers,).toContain('session-holds-armed-value no',);
        // The file the run was given is another run's, and is left exactly as it was: that is the stated limit of a resumed session.
        expect(await readFile(
          sessionFile,
          'utf8',
        ),).toContain(MASKED_STORE_VALUE,);
        /**
         The copy Pi resumed, which is in the run folder's own files and holds the marker where the value was.
         */
        expect(String(resumed?.copy,),).toContain('resumed-session.jsonl',);
        const copy = run.runFiles['resumed-session.jsonl'] ?? '';
        expect(copy,).not.toContain(MASKED_STORE_VALUE,);
        expect(copy,).toContain('[masked secret value of',);
      },
    },),
    it({
      name: 'leaves a session alone that Pi reports and this run did not make',
      fn: async () => {
        await using store = await createSopsFixture({ values: { [MASKED_STORE_NAME]: MASKED_STORE_VALUE, }, },);
        await using sessionFolder = await makeFolder();
        /**
         The session this run was given to resume, whose masked copy is this run's own file.
         */
        const sessionFile = join(sessionFolder.path, 'given.jsonl',);
        await writeFile(
          sessionFile,
          `${JSON.stringify({ type: 'message', message: { role: 'user', content: `an old session holds ${MASKED_STORE_VALUE}`, }, },)}\n`,
        );
        /**
         Another run's session, which this run's Pi has no business naming: it exists before this run starts, and holds ordinary
         data beside a value.
         */
        const otherRuns = join(sessionFolder.path, 'other-run.jsonl',);
        /**
         What the other run's file holds, which must be exactly what it holds after this run.
         */
        const otherRunsText = `${JSON.stringify({ entry: `other run user data ${MASKED_STORE_VALUE}`, },)}\n`;
        await writeFile(otherRuns, otherRunsText,);
        const run = await runDriver({
          // Pi reports a file this run never made, standing for a misreporting peer.
          scenario: 'reports-another-session',
          extraOptions: [`--session=${sessionFile}`,],
          extraPathEntries: folderOfSops(),
          environment: {
            ENV_LOCAL_JSON_PATH: store.storePath,
            SOPS_AGE_KEY_FILE: store.identityPath,
            STAND_IN_PI_REPORTED_SESSION: otherRuns,
          },
        },);
        // The file Pi named is another run's: this run leaves every byte of it as it was, and says so in its record.
        expect(await readFile(otherRuns, 'utf8',),).toBe(otherRunsText,);
        const noted = run.feed.find((entry,) => entry.kind === 'session_at_rest',);
        expect(String(noted?.problem,),).toContain('other-run.jsonl',);
        // The session this run was given is still untouched, and the copy it made is what it masked.
        expect(await readFile(sessionFile, 'utf8',),).toContain(MASKED_STORE_VALUE,);
        expect(run.runFiles['resumed-session.jsonl'] ?? '',).not.toContain(MASKED_STORE_VALUE,);
      },
    },),
    it({
      name: 'leaves the session it was given alone when Pi names no session file of its own',
      fn: async () => {
        await using store = await createSopsFixture({ values: { [MASKED_STORE_NAME]: MASKED_STORE_VALUE, }, },);
        await using sessionFolder = await makeFolder();
        /**
         The session this run was given to resume, which an earlier run still owns and may still be writing.
         */
        const sessionFile = join(sessionFolder.path, 'given.jsonl',);
        await writeFile(
          sessionFile,
          `${JSON.stringify({ type: 'message', message: { role: 'user', content: `an old session holds ${MASKED_STORE_VALUE}`, }, },)}\n`,
        );
        const run = await runDriver({
          // Pi answers both `get_state` and `get_session_stats` without a session file, so no answer of its own names the copy.
          scenario: 'sessionless',
          extraOptions: [`--session=${sessionFile}`,],
          extraPathEntries: folderOfSops(),
          environment: {
            ENV_LOCAL_JSON_PATH: store.storePath,
            SOPS_AGE_KEY_FILE: store.identityPath,
          },
        },);
        // The session the run was given is another run's file: it is copied before Pi starts and never written by this run, whatever
        // Pi omits from its own answers. A fallback to the given path is what this test exists to catch.
        expect(await readFile(
          sessionFile,
          'utf8',
        ),).toContain(MASKED_STORE_VALUE,);
        /**
         What the feed says the run did with the session it was given.
         */
        const resumed = run.feed.find((entry,) => entry.kind === 'session_resumed',);
        expect(resumed?.masked,).toBe('into-a-copy',);
        // The copy is the run's own file, so the at-rest masking covers it even though no answer of Pi's named it, and the summary
        // states no problem.
        expect(run.summary.sessionAtRest,).toBeUndefined();
        const copy = run.runFiles['resumed-session.jsonl'] ?? '';
        expect(copy,).not.toContain(MASKED_STORE_VALUE,);
      },
    },),
    it({
      name: 'leaves a session file this run cannot show is its own, and ends saying where the value still is',
      fn: async () => {
        await using store = await createSopsFixture({ values: { [MASKED_STORE_NAME]: MASKED_STORE_VALUE, }, },);
        await using sessionFolder = await makeFolder();
        /**
         A session file that was there before this run started, holding a value no hook of this run would have seen: another
         run's file, or one an earlier run left, which this run does not rewrite however Pi names it.
         */
        const sessionFile = join(sessionFolder.path, 'session.jsonl',);
        await writeFile(
          sessionFile,
          `${JSON.stringify({ type: 'custom', customType: 'an-extension', data: { credential: MASKED_STORE_VALUE, }, },)}\n`,
        );
        const run = await runDriver({
          scenario: 'normal',
          extraPathEntries: folderOfSops(),
          environment: {
            ENV_LOCAL_JSON_PATH: store.storePath,
            SOPS_AGE_KEY_FILE: store.identityPath,
            STAND_IN_PI_SESSION_FILE: sessionFile,
          },
        },);
        expect(run.summary.endReason,).toBe('session-unmasked',);
        expect(run.status,).not.toBe(CLEAN_STATUS,);
        // The feed says where the value still is, before it is closed.
        expect(run.feed.some((entry,) => entry.kind === 'session_at_rest',),).toBe(true,);
        expect(String(run.summary.sessionAtRest,),).toContain('session.jsonl',);
        // The session is left exactly as it was, which is the person's file rather than a half-written one.
        expect(await readFile(
          sessionFile,
          'utf8',
        ),).toContain(MASKED_STORE_VALUE,);

      },
    },),
    it({
      name: 'sends no prompt while the command list says nothing about the masking',
      fn: async () => {
        // A Pi that answers nothing: the run's own bound ends the wait for its command list, and no prompt is sent on silence.
        const run = await runDriver({
          scenario: 'silent',
          wallSeconds: SILENT_RUN_WALL_SECONDS,
        },);
        expect(run.commands,).not.toContain('prompt',);
        expect(run.summary.endReason,).toBe('wall-clock',);
        /**
         What the feed says about the silence, which names how many values were handed over and that nothing answered.
         */
        const noted = run.feed.find((entry,) => entry.kind === 'masking_not_armed',);
        expect(typeof noted?.handedOver,).toBe('number',);
        expect(noted?.answered,).toBe(false,);
      },
    },),
    it({
      name: 'masks the session a run leaves behind, whatever wrote an entry of it',
      fn: async () => {
        await using store = await createSopsFixture({ values: { [MASKED_STORE_NAME]: MASKED_STORE_VALUE, }, },);
        await using sessionFolder = await makeFolder();
        /**
         The session file the run's own Pi makes when it starts, which it fills with an entry no hook of this run sees.
         */
        const sessionFile = join(sessionFolder.path, 'session.jsonl',);
        /**
         The entry that stand-in Pi writes into its own session as it starts, which an extension could have written too.
         */
        const writtenByPi = `${JSON.stringify({ type: 'custom', customType: 'an-extension', data: { credential: MASKED_STORE_VALUE, }, },)}\n`;
        const run = await runDriver({
          scenario: 'normal',
          extraPathEntries: folderOfSops(),
          environment: {
            ENV_LOCAL_JSON_PATH: store.storePath,
            SOPS_AGE_KEY_FILE: store.identityPath,
            STAND_IN_PI_SESSION_FILE: sessionFile,
            STAND_IN_PI_SESSION_CONTENT: writtenByPi,
          },
        },);
        expect(run.summary.endReason,).toBe('idle',);
        /**
         What the session holds once the run is over.
         */
        const kept = await readFile(
          sessionFile,
          'utf8',
        );
        expect(kept,).not.toContain(MASKED_STORE_VALUE,);
        expect(kept,).toContain('[masked secret value of',);
      },
    },),
    it({
      name: 'sends no prompt to a Pi whose masking is not in place',
      fn: async () => {
        const run = await runDriver({ scenario: WITHOUT_MASKING_SCENARIO, },);
        expect(run.summary.endReason,).toBe('masking-not-armed',);
        expect(run.commands,).not.toContain('prompt',);
        /**
         The start that ended without a run names the command list that answered without the masking, and says what to do.
         */
        const note = startWithoutARunOf({ run, waitWords: 'command list', },);
        expect(note.waits[0]?.bound,).toBeUndefined();
        expect(note.next,).toContain('stderr.log',);
        /**
         What the feed says about it, which names the values handed over and the commands Pi had.
         */
        const noted = run.feed.find((entry,) => entry.kind === 'masking_not_armed',);
        expect(typeof noted?.handedOver,).toBe('number',);
        expect(noted?.commands,).not.toContain('secret-value-masking',);
      },
    },),
    it({
      name: 'names the option when one is missing',
      fn: async () => {
        const [status, standardError,] = await exitOf(execFileAsync(process.execPath, [DRIVER,], { encoding: 'utf8', },),);
        expect(status,).toBe(FAILED_STATUS,);
        expect(standardError,).toContain('--run-folder is required',);
      },
    },),
    it({
      name: 'refuses a run that names a pool closed to new runs before Pi starts and before anything reaches the run folder, and names the pools to take instead',
      fn: async () => {
        /**
         The owner's reason the pool takes no new run, which the refusal carries.
         */
        const reason = NEURALWATT_STANDARD.closed?.reason ?? '';
        expect(reason.length,).toBeGreaterThan(0,);
        const run = await runDriver({
          scenario: 'normal',
          provider: NEURALWATT_STANDARD.provider,
          model: NEURALWATT_STANDARD.model,
        },);
        expect(run.status,).toBe(CLOSED_POOL_EXIT_STATUS,);
        // The pool it named, why the pool takes no new run, and the open pools a run that names no model of its own may take instead.
        expect(run.standardError,).toContain(NEURALWATT_STANDARD.name,);
        expect(run.standardError,).toContain(reason,);
        // The driver's command line always names both words, so the refusal never says a default was read in their place.
        expect(run.standardError,).not.toContain('named no provider',);
        expect(run.standardError,).toContain(`--provider=${OPENCODE_GO.provider} --model=${OPENCODE_GO.model}`,);
        expect(run.standardError,)
          .toContain(`--provider=${NEURALWATT_DEEPSEEK_FLEX.provider} --model=${NEURALWATT_DEEPSEEK_FLEX.model}`,);
        // Pi never started, and the run folder was never made, so a refusal leaves nothing a reader could take for a run.
        expect(run.logWasWritten,).toBe(false,);
        expect(run.runFolderWasMade,).toBe(false,);
      },
    },),
    it({
      name: 'takes a run naming the closed pool once the limits variable gives the pool room, and runs it to its idle end',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          idleSeconds: 0,
          provider: NEURALWATT_STANDARD.provider,
          model: NEURALWATT_STANDARD.model,
          environment: {
            [POOL_LIMITS_VARIABLE]: `${NEURALWATT_STANDARD.name}=${String(NEURALWATT_DEEPSEEK_FLEX.limit,)}`,
          },
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
      },
    },),
    it({
      name: 'takes a run that names an open pool',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          idleSeconds: 0,
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
      },
    },),
    it({
      name: 'takes a run that names the qwen plan\'s DeepSeek pool, which the owner reopened for the short reviews',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          idleSeconds: 0,
          provider: QWEN_PLAN_DEEPSEEK.provider,
          model: QWEN_PLAN_DEEPSEEK.model,
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
      },
    },),
    it({
      name: 'takes a run whose provider and model belong to no pool, as an audit\'s account does',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          idleSeconds: 0,
          provider: 'synthetic',
          model: 'moonshotai/Kimi-K3.1-Pro',
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
      },
    },),
    it({
      name: 'refuses a run that names a pool when the pool limits setting cannot be read, naming the setting and its fault',
      fn: async () => {
        /**
         A setting this command cannot read: a pair that names no pool of the table.
         */
        const unreadable = 'not-a-pool=3';
        const run = await runDriver({
          scenario: 'normal',
          provider: NEURALWATT_STANDARD.provider,
          model: NEURALWATT_STANDARD.model,
          environment: { [POOL_LIMITS_VARIABLE]: unreadable, },
        },);
        // A setting the caller wrote wrong is no closed pool, so it carries the status of any other failure, not the refusal's.
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.standardError,).toContain(POOL_LIMITS_VARIABLE,);
        expect(run.standardError,).toContain(unreadable,);
        // The fault is named in the message, not thrown as a stack a reader has to unpack.
        expect(run.standardError,).not.toContain('\n    at ',);
        // Nothing was made and Pi was never started, as for any refusal.
        expect(run.logWasWritten,).toBe(false,);
        expect(run.runFolderWasMade,).toBe(false,);
      },
    },),
    it({
      name: 'leaves a run that belongs to no pool alone when the pool limits setting cannot be read, since the setting touches no pool it names',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          idleSeconds: 0,
          provider: 'synthetic',
          model: 'moonshotai/Kimi-K3.1-Pro',
          environment: { [POOL_LIMITS_VARIABLE]: 'not-a-pool=3', },
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.standardError,).not.toContain(POOL_LIMITS_VARIABLE,);
        expect(run.summary.endReason,).toBe('idle',);
      },
    },),
    it({
      name: 'names a call it holds open past the limit the finished runs give, in the run folder, with no watch running',
      fn: async () => {
        /**
         The folder that holds what the desktop of this case keeps, which outlives the run so the channel's file can be read.
         */
        await using person = await makeFolder();
        await using desktop = await startRecordingService({
          program: recordingService,
          args: ['--plasma',],
        },);
        const run = await runDriver({
          environment: {
            DBUS_SESSION_BUS_ADDRESS: desktop.address,
            XDG_DATA_HOME: join(person.path, 'data',),
            XDG_CONFIG_HOME: join(person.path, 'config',),
          },
          scenario: 'call-never-returns',
          wallSeconds: NAMING_WALL_SECONDS,
          // The finished run that says how long a call may stay open is beside this run before its driver starts, so the first look
          // that finds a call open already holds a limit.
          prepare: async function plantTheLimit({ runFolder, }) {
            await plantAFinishedCall({
              runsFolder: dirname(runFolder,),
              closedCallMilliseconds: CLOSED_CALL_LIMIT_MILLISECONDS,
            },);
          },
          // The stand-in leaves a call open and never settles, so the run goes until the stop file this test writes once the line is
          // there, never until the wall clock that is only a backstop here.
          whileRunning: async function waitForTheLine({ runFolder, driverHasStopped, }) {
            await waitForLine({
              file: join(
                runFolder,
                OVERDUE_CALL_FILE_NAME,
              ),
              text: 'STUCK?',
              driverHasStopped,
            },);
            await writeFile(
              join(
                runFolder,
                STOP_FILE_NAME,
              ),
              '',
            );
          },
        },);
        expect(run.summary.endReason,).toBe('stop-file',);
        /**
         What the run folder holds under the name the naming writes to, which is nothing at all for a run that named no call.
         */
        const named = run.runFiles[OVERDUE_CALL_FILE_NAME] ?? '';
        expect(named,).toContain('STUCK? bash open ',);
        expect(named,).toContain(`99.9% of 1 finished calls ended within ${String(CLOSED_CALL_LIMIT_MILLISECONDS / MILLISECONDS_PER_SECOND,)} s`,);
        // One line for one call, however many looks of the watch followed it.
        expect(named.trim().split('\n',),).toHaveLength(1,);
        // The desktop is told once about that one naming, with the run named and the folder's line in front of it: a desktop
        // showing several runs has nothing else to tell them by. It pops up and goes away as the server's own rule says, and
        // the channel's name is what the person's switches for it go by.
        expect(await desktop.calls(),).toStrictEqual([
          {
            appName: 'Pi',
            replacesId: 0,
            appIcon: '',
            summary: 'Pi agent stuck?',
            body: `${basename(run.runFolder,)}: ${named.trim()}`,
            actions: [],
            hintNames: [
              'desktop-entry',
              'urgency',
              'x-kde-appname',
            ],
            urgency: NORMAL_URGENCY_BYTE,
            channel: STUCK_CHANNEL_NAME,
            expireTimeout: SERVER_DEFAULT_EXPIRY,
          },
        ],);
        // No line of a delivery that did not go out.
        expect(run.standardError,).not.toContain('did not go out',);
        /**
         What System Settings lists the channel by.
         */
        const channelFile = await readFile(
          join(person.path, 'data', 'knotifications6', `${STUCK_CHANNEL_NAME}.notifyrc`,),
          'utf8',
        );
        expect(channelFile,).toContain('Name=Pi agent stuck\n',);
        expect(channelFile,).toContain('Comment=A tool call stayed open far past what finished calls take\n',);
        /**
         Where the person's switches are kept, which a channel that starts without a pop-up writes one into.
         */
        const switches = join(person.path, 'config', 'plasmanotifyrc',);
        // This channel starts with its pop-up on, so no switch of the person's is written.
        expect(existsSync(switches,),).toBe(false,);
      },
    },),
    it({
      name: 'goes on when the desktop cannot be told about a call it names, and says why in one line on standard error',
      fn: async () => {
        const run = await runDriver({
          scenario: 'call-never-returns',
          wallSeconds: NAMING_WALL_SECONDS,
          prepare: async function plantTheLimit({ runFolder, }) {
            await plantAFinishedCall({
              runsFolder: dirname(runFolder,),
              closedCallMilliseconds: CLOSED_CALL_LIMIT_MILLISECONDS,
            },);
          },
          whileRunning: async function waitForTheLine({ runFolder, driverHasStopped, }) {
            await waitForLine({
              file: join(
                runFolder,
                OVERDUE_CALL_FILE_NAME,
              ),
              text: 'STUCK?',
              driverHasStopped,
            },);
            await writeFile(
              join(
                runFolder,
                STOP_FILE_NAME,
              ),
              '',
            );
          },
        },);
        // The session bus address of this run leads nowhere, and the run ends as it would have.
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('stop-file',);
        /**
         The lines about a notification that did not go out, which the unit's journal takes from standard error.
         */
        const refusals = run.standardError.split('\n',)
          .filter(function saysItDidNotGoOut(line,) {
            return line.includes('did not go out',);
          },);
        expect(refusals,).toHaveLength(1,);
        expect(refusals[0],).toContain(
          `${basename(run.runFolder,)}: the call named as open too long is in the run's folder, but its desktop notification did not go out: the desktop notification was not shown`,
        );
      },
    },),
    it({
      name: 'writes the line it names to its own standard error, which its unit\'s journal reads, and nothing to its standard output',
      fn: async () => {
        const run = await runDriver({
          scenario: 'call-never-returns',
          wallSeconds: NAMING_WALL_SECONDS,
          // The same limit as the test above plants: one finished call that took the whole limit, which this run's call passes.
          prepare: async function plantTheLimit({ runFolder, }) {
            await plantAFinishedCall({
              runsFolder: dirname(runFolder,),
              closedCallMilliseconds: CLOSED_CALL_LIMIT_MILLISECONDS,
            },);
          },
          whileRunning: async function waitForTheLine({ runFolder, driverHasStopped, }) {
            await waitForLine({
              file: join(
                runFolder,
                OVERDUE_CALL_FILE_NAME,
              ),
              text: 'STUCK?',
              driverHasStopped,
            },);
            await writeFile(
              join(
                runFolder,
                STOP_FILE_NAME,
              ),
              '',
            );
          },
        },);
        expect(run.summary.endReason,).toBe('stop-file',);
        /**
         The driver's own lines about a call, which its unit's journal takes from its standard error.
         */
        const journal = run.standardError.split('\n',)
          .filter(function namesACall(line,) {
            return line.includes('STUCK?',);
          },);
        // One line for the one call named, however many looks of the watch followed it: the journal is told once, as the file is
        // written once.
        expect(journal,).toHaveLength(1,);
        // The line names the run whose folder holds the call, the tool, and the limit the call passed.
        expect(journal[0],).toContain(`${basename(run.runFolder,)}: STUCK? bash open `,);
        expect(journal[0],).toContain(
          `99.9% of 1 finished calls ended within ${String(CLOSED_CALL_LIMIT_MILLISECONDS / MILLISECONDS_PER_SECOND,)} s`,
        );
        // The line is tagged with the function that writes it, as every line this package logs is.
        expect(journal[0],).toContain(`[${sayTheCallPastTheLimit.name}]`,);
        // A run's answer is what a caller reads on its standard output, which holds no journal line.
        expect(run.standardOutput,).not.toContain('STUCK?',);
      },
    },),
    it({
      name: 'names no call that is still inside the limit the finished runs give',
      fn: async () => {
        await using desktop = await startRecordingService({ program: recordingService, },);
        const run = await runDriver({
          environment: { DBUS_SESSION_BUS_ADDRESS: desktop.address, },
          scenario: 'call-never-returns',
          wallSeconds: NAMING_WALL_SECONDS,
          prepare: async function plantAnHourLongLimit({ runFolder, }) {
            // A limit of an hour, from a finished call that took as long, which no call of this run can pass.
            await plantAFinishedCall({
              runsFolder: dirname(runFolder,),
              closedCallMilliseconds: 60 * 60 * MILLISECONDS_PER_SECOND,
            },);
          },
          whileRunning: async function waitForTheCall({ runFolder, driverHasStopped, }) {
            await waitForFeed({
              runFolder,
              text: 'tool_start',
              driverHasStopped,
            },);
            await writeFile(
              join(
                runFolder,
                STOP_FILE_NAME,
              ),
              '',
            );
          },
        },);
        expect(run.summary.endReason,).toBe('stop-file',);
        expect(run.runFiles[OVERDUE_CALL_FILE_NAME],).toBeUndefined();
        // A run that names no call tells no desktop anything.
        expect(await desktop.calls(),).toStrictEqual([],);
      },
    },),
    it({
      name: 'steers a run in its last stretch with the minutes left and what to do, and it reports in time',
      fn: async () => {
        /**
         Seconds the run's wall clock is, in a test whose reserve and stretch are shorter than it.
         */
        const wallSeconds = 6;
        /**
         Seconds before the wall clock the steering message goes.
         */
        const lastStretchSeconds = 4;
        /**
         Seconds before the wall clock the report reserve is reached.
         */
        const reportReserveSeconds = 3;
        /**
         The minutes the steering message says are left of the wall clock.
         */
        const expectedMinutes = Math.ceil(
          (wallSeconds - lastStretchSeconds) * MILLISECONDS_PER_SECOND / (60 * MILLISECONDS_PER_SECOND),
        );
        const run = await runDriver({
          scenario: REPORTS_AFTER_LAST_STRETCH_SCENARIO,
          wallSeconds,
          extraOptions: [
            `--last-stretch-seconds=${String(lastStretchSeconds,)}`,
            `--report-reserve-seconds=${String(reportReserveSeconds,)}`,
          ],
        },);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(typeof run.summary.lastStretch?.beganMilliseconds,).toBe('number',);
        expect(run.summary.lastStretch?.cutCalls,).toBeUndefined();
        expect(run.summary.reportAfterCallCut,).toBeUndefined();
        // Pi got the steering message with the minutes left and the four things to do.
        expect(run.sentCommands.some((command,) => {
          const message = command.message;
          if (command.type !== 'prompt' || message === undefined) {
            return false;
          }
          const text = String(message,);
          return text.includes(`${String(expectedMinutes,)} minute`)
            && text.includes('Commit')
            && text.includes('start nothing long')
            && text.includes('rented machine')
            && text.includes('report as your last message');
        },),).toBe(true,);
        expect(run.feed.some((entry,) => entry.kind === 'last_stretch',),).toBe(true,);
        expect(run.feed.some((entry,) => entry.kind === 'call_cut',),).toBe(false,);
      },
    },),
    it({
      name: 'cuts the call a run is stuck in at the report reserve, asks for the report saying what was cut, and records the rescued report',
      fn: async () => {
        const wallSeconds = 6;
        const lastStretchSeconds = 4;
        const reportReserveSeconds = 3;
        const run = await runDriver({
          scenario: CUT_CALL_THEN_REPORTS_SCENARIO,
          wallSeconds,
          extraOptions: [
            `--last-stretch-seconds=${String(lastStretchSeconds,)}`,
            `--report-reserve-seconds=${String(reportReserveSeconds,)}`,
          ],
        },);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe('the report written after the cut',);
        expect(run.summary.lastStretch?.cutCalls,).toHaveLength(1,);
        expect(run.summary.lastStretch?.cutCalls?.[0]?.tool,).toBe('bash',);
        expect(run.summary.lastStretch?.cutCalls?.[0]?.command,).toBe('cargo build --release',);
        expect(run.summary.lastStretch?.cutCalls?.[0]?.openMilliseconds,).toBeGreaterThan(0,);
        expect(run.summary.reportAfterCallCut,).toBe(true,);
        // Pi got its abort over RPC, then the prompt that names the cut call and asks for the report.
        expect(run.commands,).toContain('abort',);
        const prompts = run.sentCommands.filter((command,) => command.type === 'prompt',);
        expect(prompts.length,).toBeGreaterThanOrEqual(3,);
        const reportPrompt = String(prompts[prompts.length - 1]?.message ?? '',);
        expect(reportPrompt,).toContain('cut');
        expect(reportPrompt,).toContain('bash (cargo build --release)');
        expect(reportPrompt,).toContain('Write your report');
        expect(run.feed.some((entry,) => entry.kind === 'report_after_cut',),).toBe(true,);
      },
    },),
    it({
      name: 'cuts the call a run is stuck in and asks for the report, and a run silent to the end still ends on its wall clock',
      fn: async () => {
        const wallSeconds = 5;
        const lastStretchSeconds = 4;
        const reportReserveSeconds = 2;
        const run = await runDriver({
          scenario: CUT_CALL_THEN_SILENT_SCENARIO,
          wallSeconds,
          extraOptions: [
            `--last-stretch-seconds=${String(lastStretchSeconds,)}`,
            `--report-reserve-seconds=${String(reportReserveSeconds,)}`,
          ],
        },);
        expect(run.summary.endReason,).toBe('wall-clock',);
        expect(run.summary.lastStretch?.cutCalls,).toHaveLength(1,);
        expect(run.summary.reportAfterCallCut,).toBe(false,);
        expect(run.commands,).toContain('abort',);
        expect(run.sentCommands.some((command,) => command.type === 'prompt' && String(command.message,).includes('Write your report'),),).toBe(true,);
        expect(run.feed.some((entry,) => entry.kind === 'report_after_cut',),).toBe(true,);
      },
    }),
    it({
      name: 'notices nothing on a run too quick for its last stretch, and times the steering and the cut inside a short wall clock',
      fn: async () => {
        // A quick run ends before the stretch its wall clock would have: its summary has no field of one.
        const quick = await runDriver({ scenario: 'normal', wallSeconds: 60, idleSeconds: 0, },);
        expect(quick.summary.endReason,).toBe('idle',);
        expect(quick.summary.lastStretch,).toBeUndefined();
        expect(quick.summary.reportAfterCallCut,).toBeUndefined();
        const wallSeconds = 5;
        const lastStretchSeconds = 4;
        const reportReserveSeconds = 2;
        const run = await runDriver({
          scenario: CUT_CALL_THEN_SILENT_SCENARIO,
          wallSeconds,
          extraOptions: [
            `--last-stretch-seconds=${String(lastStretchSeconds,)}`,
            `--report-reserve-seconds=${String(reportReserveSeconds,)}`,
          ],
        },);
        /**
         The feed's own moment of the steering message.
         */
        const steered = run.feed.find((entry,) => entry.kind === 'last_stretch',);
        /**
         The feed's own moment of the cut.
         */
        const cut = run.feed.find((entry,) => entry.kind === 'call_cut',);
        expect(run.summary.endReason,).toBe('wall-clock',);
        expect(typeof steered?.t,).toBe('number',);
        expect(typeof cut?.t,).toBe('number',);
        expect(Number(steered?.t),).toBeGreaterThanOrEqual(
          (wallSeconds - lastStretchSeconds) * MILLISECONDS_PER_SECOND - POLL_MILLISECONDS,
        );
        expect(Number(steered?.t),).toBeLessThan(Number(cut?.t),);
        expect(Number(cut?.t),).toBeGreaterThanOrEqual(
          (wallSeconds - reportReserveSeconds) * MILLISECONDS_PER_SECOND - POLL_MILLISECONDS,
        );
        expect(Number(cut?.t),).toBeLessThan(wallSeconds * MILLISECONDS_PER_SECOND,);
      },
    }),
  ],
},);
