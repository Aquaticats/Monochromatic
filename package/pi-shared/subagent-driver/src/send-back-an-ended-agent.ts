#!/usr/bin/env node
/**
 `send-back-an-ended-agent`: continues an ended agent in its own conversation with a new brief, under its own run name and
 branch, with the session file of its newest attempt and a turn cap sized from the runs that finished by themselves in the last
 seven days. See `README.md` for the options.

 The whole brief is written beside the brief it was made from, and the launch unit is asked of the service manager with this
 package's own worktree launcher and node. The key of the run is removed from the state folder's `handled.txt` and
 `ended-and-not-merged-yet.txt` once the launch unit is asked for, so the watch reports the new run's end.

 @module
 */

import {
  mkdir,
  rename,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  dirname,
  join,
} from 'node:path';
import {
  argv,
  env,
  execPath,
  pid,
} from 'node:process';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { refuseWhenStartedByItself, } from './a-round-tool-that-starts-another.ts';
import {
  ENDED_NOT_MERGED_FILE_NAME,
  HANDLED_FILE_NAME,
  stateFileIn,
} from './agent-watch-state-files.ts';
import { TURN_CAP_CONTINUE_BRIEF, } from './briefs/send-back-template.ts';
import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import {
  SEND_BACK_USAGE,
  parseSendBackOptions,
} from './parse-send-back-options.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import {
  RUN_UNIT_CPU_PERCENT,
  RUN_UNIT_MEMORY,
  RUN_UNIT_TASK_COUNT,
  RUN_WALL_SECONDS,
  SEND_BACK_MODEL,
  SEND_BACK_PROVIDER,
} from './run-settings-of-one-run.ts';
import {
  LAUNCH_UNIT_CPU_PERCENT,
  LAUNCH_UNIT_IO_WEIGHT,
  LAUNCH_UNIT_MEMORY,
  LAUNCH_UNIT_TASK_COUNT,
  sendBackLaunchCommandOf,
  sendBackLaunchUnitNameOf,
} from './send-back-launch-command.ts';
import { branchOfAnAgent, } from './branch-of-an-ended-agent.ts';
import { gitRunnerOf, } from './git-command.ts';
import { ensureWorktreeOfAnEndedAgent, } from './worktree-of-an-ended-agent.ts';
import {
  type ChosenSession,
  keyOfRunName,
  removeKeyFromWordFile,
  sentBackLineOf,
  sessionFileOfNewestRun,
  wholeBriefFileOf,
  wholeBriefOf,
} from './send-back-of-an-ended-agent.ts';
import { siblingCommandEntry, } from './sibling-command-entry.ts';
import { sessionPathOfAStart, } from './the-session-path-of-a-start.ts';
import { turnCapOfASendBack, } from './turn-cap-of-a-send-back.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

/**
 The command's own name, which the recursion guard reads and the help names.
 */
const COMMAND = 'send-back-an-ended-agent';

/**
 The brief file's name inside the state folder for a turn-cap continuation, which the whole brief stands beside.
 */
const TURN_CAP_BRIEF_FILE_NAME = 'turn-cap-continue.md';

/**
 Writes a file whole, by renaming a file beside it into place.

 @param file - the file's path

 @param text - the text to write

 @example
 ```ts
 await writeWholeFile({ file: '/state/a.whole.md', text: 'text' },);
 ```
 */
async function writeWholeFile({
  file,
  text,
}: {
  readonly file: string;
  readonly text: string;
},): Promise<void> {
  await mkdir(
    dirname(file,),
    { recursive: true, },
  );
  /**
   The file written beside the target.
   */
  const candidate = `${file}.${String(pid,)}`;
  await writeFile(
    candidate,
    text,
    { encoding: 'utf8', },
  );
  await rename(
    candidate,
    file,
  );
}

// The word that asks for help goes to the command as an argument, and the command answers it before it reads an option
// or touches anything: a task runner may append a word its usage spec does not claim to the task's text, so this is the
// only place it can land.
if (usageWasAsked({
  words: argv.slice(2,),
  usage: SEND_BACK_USAGE,
},)) {
  process.exitCode = 0;
  process.exit(0,);
}

refuseWhenStartedByItself({
  command: COMMAND,
  environment: env,
},);

/**
 What this run of the command was asked for.
 */
const options = parseSendBackOptions(argv.slice(2,),);

/**
 The checkout the agent's branch belongs to.
 */
const checkoutFolder = options.checkoutFolder ?? await checkoutFolderOf({ from: process.cwd(), },);

/**
 The brief file whose title and task the whole brief is made from.
 */
const briefFile = options.turnCapContinue
  ? join(
    options.stateFolder ?? process.cwd(),
    TURN_CAP_BRIEF_FILE_NAME,
  )
  : (options.briefFile ?? '');

/**
 The new brief's text.
 */
const brief = options.turnCapContinue
  ? TURN_CAP_CONTINUE_BRIEF
  : await readOrdinaryFile(briefFile,);

/**
 The whole brief, which the launch unit's driver hands the new attempt.
 */
const wholeBrief = wholeBriefOf({ brief, },);

/**
 The whole brief's file, beside the brief it was made from.
 */
const promptFile = wholeBriefFileOf(briefFile,);

await writeWholeFile({
  file: promptFile,
  text: wholeBrief,
},);

/**
 Reads the session file of the newest attempt that has one, or the one-line refusal when no attempt has one.

 @returns the newest attempt's session, or the refusal as one line

 @example
 ```ts
 const read = await sessionChoiceOrFailure();
 ```
 */
async function sessionChoiceOrFailure(): Promise<{
  readonly chosen?: ChosenSession;

  /**
   The refusal as one line, when no attempt had a session.
   */
  readonly failure?: string;
}> {
  try {
    return {
      chosen: await sessionFileOfNewestRun({
        runsFolder: options.runsFolder,
        name: options.name,
      },),
    };
  }
  catch (error) {
    return {
      failure: caughtValueText(error,)
        .replaceAll(
        '\n',
        ' ',
        )
        .trim(),
    };
  }
}

/**
 Reads the session file the new attempt resumes, or prints one plain line and exits when no attempt of the name has one.

 @returns the session file

 @example
 ```ts
 const sessionFile = await sessionFileOrRefusal();
 ```
 */
async function sessionFileOrRefusal(): Promise<string> {
  /**
   The newest attempt that has a session, or the refusal as one line.
   */
  const read = await sessionChoiceOrFailure();
  /**
   The newest attempt with a session, or the refusal as one line.
   */
  const {
    chosen,
    failure,
  } = read;
  if (chosen === undefined) {
    process.stderr
      .write(`${failure ?? 'no session'}\n`,);
    process.exit(1,);
    return '';
  }
  for (const line of chosen.skipped) {
    process.stderr
      .write(`${line}\n`,);
  }
  return chosen.sessionFile;
}

/**
 The session file the new attempt resumes.
 */
const sessionFile = await sessionFileOrRefusal();

/**
 Reads the branch of the ended run, or the branch the caller named, and makes its missing worktree, reporting a refusal as one
 plain line rather than a stack trace.

 @param commandOptions - the command's options, whose state folder and brief file name its records

 @param checkout - the checkout the branch and worktree belong to

 @returns the branch, or empty text when a line was printed and the status set

 @example
 ```ts
 const branch = await branchOrRefusal({ commandOptions: options, checkout: checkoutFolder, });
 ```
 */
async function branchOrRefusal({
  commandOptions,
  checkout,
}: {
  readonly commandOptions: ReturnType<typeof parseSendBackOptions>;
  readonly checkout: string;
},): Promise<string> {
  try {
    /**
     The branch the ended agent works on.
     */
    const branch = commandOptions.branch ?? await branchOfAnAgent({
      checkoutFolder: checkout,
      name: commandOptions.name,
      stateFolder: commandOptions.stateFolder,
      ...((commandOptions.briefFile === undefined) ? {} : { briefFile: commandOptions.briefFile, }),
      run: runCommandWithChildProcess,
    },);
    await ensureWorktreeOfAnEndedAgent({
      checkoutFolder: checkout,
      name: commandOptions.name,
      branch,
      git: gitRunnerOf({ run: runCommandWithChildProcess, },),
    },);
    return branch;
  }
  catch (error) {
    /**
     The refusal as one line.
     */
    const shown = caughtValueText(error,);
    /**
     The refusal with its line breaks joined.
     */
    const line = shown.replaceAll(
      '\n',
      ' ',
    );
    process.stderr
      .write(`${line}\n`,);
    process.exitCode = 1;
    return '';
  }
}

/**
 The branch the agent goes back to, with its worktree made when the branch exists and the worktree is gone.
 */
const branch = await branchOrRefusal({
  commandOptions: options,
  checkout: checkoutFolder,
},);
if (branch === '') {
  process.exit(1,);
}

/**
 The cap the new attempt gets.
 */
const turnCap = options.turnCap ?? await turnCapOfASendBack({
  runsFolder: options.runsFolder,
  now: Date.now(),
},);

/**
 The `PATH` the session's own processes get.
 */
const sessionPath = await sessionPathOfAStart({
  run: runCommandWithChildProcess,
  checkoutFolder,
},);

/**
 This package's worktree launcher entry.
 */
const launcherEntry = await siblingCommandEntry({
  folder: import.meta.dirname,
  command: 'start-pi-run-in-a-worktree',
},);

/**
 The command that asks the manager for the launch unit.
 */
const launch = sendBackLaunchCommandOf({
  run: {
    checkoutFolder,
    runsFolder: options.runsFolder,
    name: options.name,
    newRunNumber: options.newRunNumber,
    branch,
    promptFile,
    sessionFile,
    turnCap,
    cpuPercent: RUN_UNIT_CPU_PERCENT,
    memory: RUN_UNIT_MEMORY,
    taskCount: RUN_UNIT_TASK_COUNT,
    wallSeconds: RUN_WALL_SECONDS,
    provider: SEND_BACK_PROVIDER,
    model: SEND_BACK_MODEL,
  },
  unit: {
    name: sendBackLaunchUnitNameOf({
      name: options.name,
      newRunNumber: options.newRunNumber,
    },),
    cpuPercent: LAUNCH_UNIT_CPU_PERCENT,
    memory: LAUNCH_UNIT_MEMORY,
    taskCount: LAUNCH_UNIT_TASK_COUNT,
    ioWeight: LAUNCH_UNIT_IO_WEIGHT,
  },
  sessionPath,
  home: env.HOME ?? homedir(),
  node: execPath,
  launcherEntry,
},);

/**
 What the manager's launcher command answered.
 */
const launched = await runCommandWithChildProcess({
  command: launch.command,
  words: launch.words,
},);

/**
 The key this run stands under in the session's files.
 */
const key = keyOfRunName({ name: options.name, },);
for (const fileName of [
  HANDLED_FILE_NAME,
  ENDED_NOT_MERGED_FILE_NAME,
]) {
  // oxlint-disable-next-line eslint/no-await-in-loop -- two state files are cleared in turn, each with its own read and write; see doc/lint/sequential-awaits.md
  await removeKeyFromWordFile({
    file: stateFileIn({
      folder: options.stateFolder,
      name: fileName,
    },),
    key,
  },);
}

/**
 What the launcher command complained about, which the sent-back line keeps.
 */
const complaint = (launched.stderr === '') ? (launched.problem ?? '') : launched.stderr;

process.stdout
  .write(`${sentBackLineOf({
    branch,
    turnCap,
    status: launched.status,
    stderr: complaint,
  },)}\n`,);
process.exitCode = (launched.status === 0) ? 0 : 1;
