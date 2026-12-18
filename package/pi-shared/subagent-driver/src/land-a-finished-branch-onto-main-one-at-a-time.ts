#!/usr/bin/env node
/**
 `land-a-finished-branch-onto-main-one-at-a-time`: lands one finished branch on `main` in the main checkout, or a line of
 settings files in turn, or commits named paths on main, all under one lock. See `README.md` for the settings shape, modes,
 options and printed words.

 The command replaces the coordinating session's scratch scripts `land-in-line.py`, `land.py` and `commit-on-main.py`, keeping
 their settings shape and printed words so the session moves by changing only the command it runs.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  argv,
  env,
} from 'node:process';
import { refuseWhenStartedByItself, } from './a-round-tool-that-starts-another.ts';
import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import { commitOnMain, } from './committing-on-main.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { gitRunnerOf, } from './git-command.ts';
import { landSpecificationsInLine, } from './landing-a-line-of-branches.ts';
import {
  type LandingContext,
  landOneBranch,
} from './landing-one-branch.ts';
import {
  type Report,
  timedLineOf,
} from './landing-report.ts';
import { parseLandingSettings, } from './landing-settings.ts';
import {
  defaultLandingLockOf,
  withLandingLock,
} from './lock-of-a-landing.ts';
import {
  LANDING_USAGE,
  parseLandingCommandOptions,
} from './parse-landing-command-options.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

/**
 The command's own name, which the recursion guard reads and the help names.
 */
const COMMAND = 'land-a-finished-branch-onto-main-one-at-a-time';

/**
 The parts below the home directory of the session state folder the scratch scripts read, which holds `handled.txt`,
 `ended-and-not-merged-yet.txt` and each check's log.

 The folder is named when the caller names none so the coordinating session can switch to this command without changing its
 settings or where its state lives; a caller with state elsewhere names it with `--state-folder`.
 */
const DEFAULT_STATE_FOLDER_PARTS: readonly string[] = [
  'temp',
  'agent',
  'small-code-repairs-2026-12-15',
];

/**
 Writes one line to standard output.

 @param line - the line, with its newline
 */
function report(line: string,): void {
  process.stdout
    .write(line,);
}

/**
 Writes one refused landing's line to standard error.

 @param line - the line, with its newline
 */
function errorReport(line: string,): void {
  process.stderr
    .write(line,);
}

// The word that asks for help goes to the command as an argument, and the command answers it before it reads an option
// or touches anything: mise appends a word its task's usage spec does not claim to the task's text, and `--help` is
// mise's own flag, so this is the only place it can land.
if (usageWasAsked({
  words: argv.slice(2,),
  usage: LANDING_USAGE,
},)) {
  process.exitCode = 0;
  process.exit(0,);
}

refuseWhenStartedByItself({
  command: COMMAND,
  environment: env,
},);

/**
 Reads all of standard input as UTF-8 text.

 @returns the input text

 @example
 ```ts
 const text = await standardInputText();
 ```
 */
async function standardInputText(): Promise<string> {
  process.stdin
    .setEncoding('utf8',);
  /**
   The chunks of input read so far.
   */
  const chunks: string[] = [];
  for await (const chunk of process.stdin) {
    chunks.push(String(chunk,),);
  }
  return chunks.join('',);
}

try {
  /**
   What this invocation was asked for.
   */
  const options = parseLandingCommandOptions(argv.slice(2,),);
  /**
   The account's home folder.
   */
  const home = env.HOME ?? homedir();
  /**
   The main checkout the landing changes.
   */
  const checkoutFolder = options.checkoutFolder
    ?? await checkoutFolderOf({ from: process.cwd(), },);
  /**
   The folder of Pi runs.
   */
  const runsFolder = options.runsFolder ?? join(
    home,
    ...DEFAULT_RUNS_FOLDER_IN_HOME,
  );
  /**
   The state folder holding the session's files and check logs.
   */
  const stateFolder = options.stateFolder ?? join(
    home,
    ...DEFAULT_STATE_FOLDER_PARTS,
  );
  /**
   The lock directory every landing and commit on main takes.
   */
  const lockFolder = options.lockFile ?? defaultLandingLockOf({ checkoutFolder, },);
  /**
   How one git question is run.
   */
  const git = gitRunnerOf({ run: runCommandWithChildProcess, },);
  /**
   The folders, commands and reports every landing uses.
   */
  const context: LandingContext = {
    checkoutFolder,
    runsFolder,
    stateFolder,
    repository: options.repository,
    checkTimeoutMilliseconds: options.checkTimeoutSeconds * MILLISECONDS_PER_SECOND,
    git,
    run: runCommandWithChildProcess,
    report,
    errorReport,
  };
  if (options.mode === 'commit') {
    /**
     The commit's subject.
     */
    const subject = options.positionals[0] ?? '';
    process.exitCode = await withLandingLock({
      lockFolder,
      waitSeconds: options.lockWaitSeconds,
      run: async function commitUnderLock() {
        return await commitOnMain({
          subject,
          paths: options.positionals
            .slice(1,),
          checkoutFolder,
          git,
          report,
        },);
      },
    },);
  }
  else if (options.mode === 'line') {
    process.exitCode = await landSpecificationsInLine({
      specifications: options.positionals,
      context,
      lockFolder,
      waitSeconds: options.lockWaitSeconds,
    },);
  }
  else {
    /**
     The settings file's text, read from standard input.
     */
    const settingsText = await standardInputText();
    /**
     What the landing was asked to do.
     */
    const settings = parseLandingSettings({ text: settingsText, },);
    /**
     What the landing ended with.
     */
    const outcome = await withLandingLock({
      lockFolder,
      waitSeconds: options.lockWaitSeconds,
      run: async function landUnderLock() {
        return await landOneBranch({
          settings,
          context,
        },);
      },
    },);
    process.exitCode = outcome.status;
  }
}
catch (error) {
  errorReport(`${timedLineOf({ line: caughtValueText(error,), },)}\n`,);
  process.exitCode = 1;
}
