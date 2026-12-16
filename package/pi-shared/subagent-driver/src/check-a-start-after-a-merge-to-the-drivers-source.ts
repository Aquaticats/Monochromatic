#!/usr/bin/env node
/**
 `check-a-start-after-a-merge-to-the-drivers-source`: starts this package's launcher and the driver it hands the unit against a stand-in
 for Pi, in a throwaway repository and a runs folder of its own, and refuses with a non-zero status that names the file it read and what
 that file held when no round started.

 Every start runs the driver from the checkout's working tree, so a merge to `src/` changes what every later start runs and nothing runs
 between the merge and the next start (issue 6747): the merge `8a5b19f582` made the launcher write a note the driver's own check refuses,
 so thirty-two starts left a run folder holding only that note, which the session's starter took for a start. The merge owner runs this
 command after a merge to this package's `src/`, in place of the fifteen-minute watch the handover describes
 (`doc/handover/cli-git-rust-implementation.md`, "The merge owner").

 Nothing here starts a unit of this machine and nothing reads or writes this machine's real runs folder: the stand-in `systemd-run` runs
 the unit's own command in this process's tree, the stand-in `systemctl` names no unit, and every path a start is given lies under the
 command's own scratch folder under `${HOME}/temp/agent`. No session bus is named for anything this command starts.

 @module
 */

import {
  mkdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  argv,
  env,
  execPath,
} from 'node:process';
import {
  type RoundStartVerdict,
  verdictOfARunFolder,
} from './deciding-whether-a-round-started.ts';
import { OPENCODE_GO, } from './pool-limits.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import { siblingCommandEntry, } from './sibling-command-entry.ts';
import {
  makeAThrowawayRepository,
  sessionPathOfAStart,
} from './the-stand-ins-of-a-check-of-a-start.ts';
import {
  writeMise,
  writePi,
  writeSystemctl,
  writeSystemdRun,
} from './the-programs-a-check-of-a-start-writes.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';
import {
  A_TURN_BEHAVIOUR,
  NOTHING_BEHAVIOUR,
} from './what-the-stand-in-pi-of-a-check-answers.ts';

//region Constants

/**
 The command's command line, for the error message.
 */
const USAGE = 'check-a-start-after-a-merge-to-the-drivers-source [--never-answers] [--keep]';

/**
 The option that starts a stand-in Pi that never answers, which is the arm that must be refused.
 */
const NEVER_ANSWERS_OPTION = '--never-answers';

/**
 The option that keeps the scratch folder of a passing check, which a refused one keeps without asking.
 */
const KEEP_OPTION = '--keep';

/**
 The name of this check's scratch folder, before the clock's stamp.
 */
const CHECK_FOLDER_NAME = 'check-a-start-after-a-merge-to-the-drivers-source';

/**
 The name of the run this check starts, which names its unit, its scratch folder and its run folder.

 It is no component of any folder the check makes, so no process of the check reads as this run's own work when the launcher weighs
 whether work it started still runs: a folder carrying this name as one component is where such work would work, and none of the
 check's folders does.
 */
const RUN_NAME = 'the-start-after-a-merge';

/**
 How long the run may last, in seconds, which is the unit's wall clock.
 */
const WALL_SECONDS = 60;

/**
 The bound on the launcher's own start, in seconds: the run's wall clock plus the grace its wait is given, and room for the questions
 a start asks before its unit. A launcher still running past it is a stop, never a refusal of the round.
 */
const START_BOUND_SECONDS = 1_000;

/**
 The bound each of the three answers a start waits for is given, in milliseconds, for the arm whose stand-in Pi answers nothing: the
 shipped bound is two minutes each, so the arm that must be refused would outlast this check's own bound. It is the seam this package's
 tests use, and no launcher of a real run starts one with it.
 */
const NEVER_ANSWERS_BOUND_MILLISECONDS = 2_000;

/**
 The caps the check's unit is given, which are the words a launcher accepts: nothing here reaches a real manager, so no cap is a
 measurement of anything.
 */
const CHECK_UNIT_CAPS = {
  cpu: 100,
  memory: '1G',
  tasks: 100,
  turnCap: 10,
} as const;

/**
 Milliseconds in one second, which turns the elapsed time this command prints into seconds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The mode of every folder this check makes, which the check alone reads.
 */
const CHECK_FOLDER_MODE = 0o700;

/**
 Digits in a two-digit number, which every part of the scratch folder's stamp is padded to.
 */
const STAMP_DIGITS = 2;

/**
 Minutes in one hour, which turns the instant's offset into the stamp's hours.
 */
const MINUTES_PER_HOUR = 60;

//endregion Constants

// The word that asks for help goes to the command as an argument, and the command answers it before it reads an option or touches
// anything: mise appends a word its task's usage spec does not claim to the task's text, and `--help` is mise's own flag.
if (usageWasAsked({
  words: argv.slice(2,),
  usage: USAGE,
},)) {
  process.exitCode = 0;
  process.exit(0,);
}

//region No session bus, for anything this command starts

// Every command this package runs gets the environment it names merged over this process's own (`runCommandWithChildProcess`), so a
// variable deleted here is deleted from every program the check starts: the launcher, the driver the stand-in `systemd-run` runs, and
// the stand-in Pi. It is deleted rather than never set, because the launcher keeps the rest of this command's environment, and a
// session-bus address in it is the one thing a check of a start must not hand on: an address is what a program reaches this machine's
// user manager through, and this check reaches no manager at all.
delete env.DBUS_SESSION_BUS_ADDRESS;

//endregion No session bus, for anything this command starts

//region What this run of the check was asked for

/**
 The words this command was given, after its own name.
 */
const commandLine: ReadonlySet<string> = new Set(argv.slice(2,));

/**
 Whether this check starts a stand-in Pi that never answers, which is the arm a merge owner expects to be refused.
 */
const neverAnswers: boolean = commandLine.has(NEVER_ANSWERS_OPTION,);

/**
 Whether a passing check keeps its scratch folder, which a refused one keeps without asking.
 */
const keepTheFolder: boolean = commandLine.has(KEEP_OPTION,);

//endregion What this run of the check was asked for

//region Naming this check's folder and instant

/**
 The clock's parts at one instant, in the time zone this command runs in, each padded to two digits where a record pads it.

 @param at - the instant to read
 

 @returns its year, month, day, hours, minutes and seconds, as text
 

 @example
 ```ts
 const parts = localPartsOf({ at: new Date('2026-12-07T11:58:03-05:00'), },);
 ```
 */
function localPartsOf({ at, }: { readonly at: Date },): {
  readonly year: string;
  readonly month: string;
  readonly day: string;
  readonly hours: string;
  readonly minutes: string;
  readonly seconds: string;
} {
  return {
    year: String(at.getFullYear(),),
    month: String(at.getMonth() + 1,)
      .padStart(
      STAMP_DIGITS,
      '0',
      ),
    day: String(at.getDate(),)
      .padStart(
      STAMP_DIGITS,
      '0',
      ),
    hours: String(at.getHours(),)
      .padStart(
      STAMP_DIGITS,
      '0',
      ),
    minutes: String(at.getMinutes(),)
      .padStart(
      STAMP_DIGITS,
      '0',
      ),
    seconds: String(at.getSeconds(),)
      .padStart(
      STAMP_DIGITS,
      '0',
      ),
  };
}

/**
 Writes the clock's instant as a stamp a folder name can hold.

 @param at - the instant to write
 

 @returns the stamp, as `YYYYMMDDTHHMMSS+ZZZZ`
 

 @example
 ```ts
 const stamp = stampOf({ at: new Date('2026-12-07T11:58:03-05:00'), },); // '20261207T115803-0500'
 ```
 */
function stampOf({ at, }: { readonly at: Date },): string {
  /**
   The instant's local parts.
   */
  const parts = localPartsOf({ at, },);
  /**
   The instant's offset from UTC, in minutes, which the stamp writes as a record does.
   */
  const offsetMinutes = (-at.getTimezoneOffset());
  /**
   The sign of that offset.
   */
  const sign = (offsetMinutes < 0) ? '-' : '+';
  /**
   The offset's hours, padded to two digits.
   */
  const hours = String(Math.trunc(Math.abs(offsetMinutes) / MINUTES_PER_HOUR,),)
    .padStart(
    STAMP_DIGITS,
    '0',
    );
  /**
   The offset's minutes, padded to two digits.
   */
  const minutes = String(Math.abs(offsetMinutes) % MINUTES_PER_HOUR,)
    .padStart(
    STAMP_DIGITS,
    '0',
    );
  return `${parts.year}${parts.month}${parts.day}T${parts.hours}${parts.minutes}${parts.seconds}${sign}${hours}${minutes}`;
}

/**
 The clock's instant this check began, written as every record of this package writes one: the local time and its offset from UTC.

 @param at - the instant to write
 

 @returns the instant, as `YYYY-MM-DDTHH:MM:SS+ZZZZ`
 

 @example
 ```ts
 const iso = isoWithOffsetOf({ at: new Date('2026-12-07T11:58:03-05:00'), },);
 ```
 */
function isoWithOffsetOf({ at, }: { readonly at: Date },): string {
  /**
   The instant's local parts.
   */
  const parts = localPartsOf({ at, },);
  /**
   The instant's offset from UTC, in minutes.
   */
  const offsetMinutes = (-at.getTimezoneOffset());
  /**
   The sign of that offset.
   */
  const sign = (offsetMinutes < 0) ? '-' : '+';
  /**
   The offset's hours, padded to two digits.
   */
  const hours = String(Math.trunc(Math.abs(offsetMinutes) / MINUTES_PER_HOUR,),)
    .padStart(
    STAMP_DIGITS,
    '0',
    );
  /**
   The offset's minutes, padded to two digits.
   */
  const minutes = String(Math.abs(offsetMinutes) % MINUTES_PER_HOUR,)
    .padStart(
    STAMP_DIGITS,
    '0',
    );
  return `${parts.year}-${parts.month}-${parts.day}T${parts.hours}:${parts.minutes}:${parts.seconds}${sign}${hours}${minutes}`;
}

/**
 The clock's instant this check began.
 */
const startedAt: Date = new Date();

/**
 The folder of this check under the folder every run's scratch lives in, named for what it holds and when.
 */
const checkFolder: string = join(
  env.HOME ?? homedir(),
  'temp',
  'agent',
  `${CHECK_FOLDER_NAME}-${stampOf({ at: startedAt, },)}`,
);

//endregion Naming this check's folder and instant

//region The folders and files one start is given

/**
 The throwaway repository the run works in, which is the checkout its base is read from.
 */
const repository = join(
  checkFolder,
  'repository',
);

/**
 The runs folder of this check, which holds the run folder the launcher makes and nothing of this machine's.
 */
const runsFolder = join(
  checkFolder,
  'runs',
);

/**
 The home of this check, whose `temp/agent` holds the run's scratch folder and whose settings name nothing.
 */
const home = join(
  checkFolder,
  'home',
);

/**
 The folder this check's stand-in programs are written in.
 */
const programFolder = join(
  checkFolder,
  'bin',
);

/**
 The file the launcher's own output is kept in, which a start that made no run folder is read through.
 */
const launcherOutputFile = join(
  checkFolder,
  'launcher.log',
);

/**
 The prompt file of this check's run, which is one line the stand-in Pi is handed and never reads for its answer.
 */
const promptFile = join(
  checkFolder,
  'prompt.md',
);

/**
 The run folder this check's launcher makes, which is the first folder of this run's name in a runs folder of its own.
 */
const runFolder = join(
  runsFolder,
  `${RUN_NAME}-1`,
);

//endregion The folders and files one start is given

//region One start of the check

/**
 What one start of this check answered.
 */
type AStartOfTheCheck = {
  /**
   The status the launcher ended with.
   */
  readonly launcherStatus: number;

  /**
   The launcher's own output, on both streams, as it was kept.
   */
  readonly launcherOutput: string;

  /**
   How long the launcher ran, in milliseconds.
   */
  readonly launcherMilliseconds: number;

  /**
   What the run folder says about whether a round started.
   */
  readonly verdict: RoundStartVerdict;
};

/**
 Starts the launcher once and reads the run folder it made.

 @param startUpAnswerMilliseconds - the bound the driver gives each start-up answer, when this arm names one
 

 @returns the launcher's status and output, its elapsed time, and the verdict of its run folder
 

 @example
 ```ts
 const started = await startTheLauncherOnce({},);
 ```
 */
async function startTheLauncherOnce({
  startUpAnswerMilliseconds,
}: {
  readonly startUpAnswerMilliseconds?: number;
},): Promise<AStartOfTheCheck> {
  /**
   The `PATH` the session's own processes get, which stands this check's programs in front of the caller's `git` and the rest.
   */
  const sessionPath = sessionPathOfAStart({ programFolder, },);
  /**
   The environment the launcher runs with: its programs' `PATH` and its home, and nothing else of this command's own environment.
   No session bus is named at all, so no program of the start can reach this machine's manager through one.
   */
  const startEnvironment: Record<string, string> = {
    PATH: sessionPath,
    HOME: home,
    ...((startUpAnswerMilliseconds === undefined) ? {} : {
      PI_RUNS_START_UP_ANSWER_MILLISECONDS: String(startUpAnswerMilliseconds,),
    }),
  };
  /**
   When the launcher began, which its elapsed time is measured from.
   */
  const before = Date.now();
  /**
   What the launcher printed and how it ended.
   */
  const answered = await runCommandWithChildProcess({
    command: execPath,
    words: [
      await siblingCommandEntry({
        folder: import.meta.dirname,
        command: 'start-pi-run-in-a-worktree',
      },),
      `--name=${RUN_NAME}`,
      '--branch=none',
      `--prompt=${promptFile}`,
      `--cpu=${String(CHECK_UNIT_CAPS.cpu,)}`,
      `--memory=${CHECK_UNIT_CAPS.memory}`,
      `--tasks=${String(CHECK_UNIT_CAPS.tasks,)}`,
      `--wall=${String(WALL_SECONDS,)}`,
      `--turn-cap=${String(CHECK_UNIT_CAPS.turnCap,)}`,
      `--runs-folder=${runsFolder}`,
      `--checkout-folder=${repository}`,
      `--provider=${OPENCODE_GO.provider}`,
      `--model=${OPENCODE_GO.model}`,
    ],
    folder: repository,
    environment: startEnvironment,
    timeoutMilliseconds: START_BOUND_SECONDS * MILLISECONDS_PER_SECOND,
  },);
  /**
   The launcher's output as one file holds it: its standard output, which carries the start's own lines, and then its standard
   error, which carries what the driver wrote when it ended early.
   */
  const launcherOutput = `${answered.stdout}${answered.stderr}`;
  await writeFile(
    launcherOutputFile,
    launcherOutput,
  );
  return {
    launcherStatus: answered.status,
    launcherOutput,
    launcherMilliseconds: (Date.now() - before),
    verdict: await verdictOfARunFolder({
      runFolder,
      launcherOutputFile,
    },),
  };
}

//endregion One start of the check

//region The check

// The folder is made before anything else, so a start that refuses still leaves the place its evidence went.
await mkdir(
  checkFolder,
  {
    recursive: true,
    mode: CHECK_FOLDER_MODE,
  },
);
await Promise.all([
  programFolder,
  runsFolder,
  home,
].map(async function makeFolder(folder,) {
  await mkdir(
    folder,
    {
      recursive: true,
      mode: CHECK_FOLDER_MODE,
    },
  );
},),);
await writeFile(
  promptFile,
  'The one-line brief of the check after a merge to this package\'s source.\n',
);

// The throwaway repository's `main` names the commit a start's base is read against: a repository with no commit is a start refused
// before its unit, which is no arm of this check.
await makeAThrowawayRepository(repository,);
await writeMise({
  folder: programFolder,
  sessionPath: sessionPathOfAStart({ programFolder, },),
  node: execPath,
},);
await writeSystemctl(programFolder,);
await writeSystemdRun(programFolder,);
await writePi({
  folder: programFolder,
  node: execPath,
  standIn: await siblingCommandEntry({
    folder: import.meta.dirname,
    command: 'a-stand-in-pi-that-takes-a-turn',
  },),
  behaviour: neverAnswers ? NOTHING_BEHAVIOUR : A_TURN_BEHAVIOUR,
},);

/**
 What this check's one start answered.
 */
const started = await startTheLauncherOnce((neverAnswers ? { startUpAnswerMilliseconds: NEVER_ANSWERS_BOUND_MILLISECONDS, } : {}));

/**
 What this check prints: the clock's instant, the lines the launcher printed, the verdict, and where the evidence is.
 */
const lines: string[] = [`${CHECK_FOLDER_NAME}: ${isoWithOffsetOf({ at: startedAt, },)}`,];
for (const line of started.launcherOutput
  .split('\n',)) {
  if (line.trim() !== '') {
    lines.push(line,);
  }
}
/**
 The seconds the launcher ran for, in a reader's words.
 */
const elapsedSeconds = (started.launcherMilliseconds / MILLISECONDS_PER_SECOND).toFixed(1,);
lines.push(`${RUN_NAME}: the launcher ended with status ${String(started.launcherStatus,)} after ${elapsedSeconds} s`,);

if (started.verdict
  .started) {
  lines.push(`a round started: ${started.verdict
    .evidence}`,);
  if (keepTheFolder) {
    lines.push(`the scratch folder ${checkFolder} is kept: ${KEEP_OPTION} was given`,);
  }
  else {
    await rm(
      checkFolder,
      {
        recursive: true,
        force: true,
      },
    );
    lines.push(`the scratch folder ${checkFolder} was removed`,);
  }
  process.stdout
    .write(`${lines.join('\n',)}\n`,);
  process.exitCode = 0;
}
else {
  lines.push(
    `no round started: ${started.verdict
      .refusal}`,
    `the scratch folder ${checkFolder} is kept, with the run folder ${runFolder} and the launcher's own output ${launcherOutputFile}`
  );
  process.stdout
    .write(`${lines.join('\n',)}\n`,);
  process.stderr
    .write(`${CHECK_FOLDER_NAME}: no round started\n`,);
  process.exitCode = 1;
}

//endregion The check
