#!/usr/bin/env node
/**
 `wait-for-a-github-run`: waits, bounded, for one GitHub run to be over by reading the shared list that
 `keep-the-list-of-github-runs` writes, then prints the run's line and ends with the run's outcome. See `README.md` for the
 options.

 It takes either `--run=<id>` for a run whose number is known or `--commit=<hash>` for the push run of a branch whose commit
 is, or contains, the asked commit. A newer push replaces a waiting push run before any job starts, so `--commit` passes over
 those cancelled runs and waits for the next covering run. It asks GitHub nothing while a run goes. When the list calls a run
 completed it asks GitHub once for the run's `run_attempt` and `status`, believes the list only when its entry is no older than
 that answer, and waits on when the run started again; if GitHub does not answer, it says so and goes on by the list.

 When a run ended with a conclusion other than success, its end asks GitHub for the run's jobs and the job logs, and prints
 every red check by name with its job's number and the first lines that say what is red. Beside each job named by its number
 it prints the command that repeats that job. When the list's first line is older
 than some asks in a row should take, nobody is renewing the list, so this command ends with its own status and says since when
 nobody has written it and how to start the writer. That is the failure the scratch writer's disappearance left on
 2026-12-26: a loop reading a list that stands still never ends.

 @module
 */

import {
  homedir,
} from 'node:os';
import {
  argv,
  env,
} from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import {
  commitWaitStateOf,
  coveringRunsOfList,
  resolvedCommitHashOf,
} from './covering-runs-of-a-commit-wait.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import {
  DEFAULT_GITHUB_REPOSITORY,
  NO_GITHUB_RUNS_LIST,
  STALE_ASKS_IN_A_ROW,
  githubRunFieldsOfLine,
  githubRunLineWithAttempt,
  githubRunStateOfLine,
  parseGithubRunsList,
  readGithubRunsListOrNothing,
} from './github-runs-list.ts';
import {
  askGithubFor,
  githubRunCurrentStateOfAnswer,
  type GithubRunCurrentState,
} from './github-run-answer.ts';
import { failureReportOfRun, } from './github-run-failure-report.ts';
import {
  graceOfRunningWriter,
  startGithubRunsWriterIfNeeded,
  writerStartStateOf,
} from './github-runs-writer-start.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';
import {
  USAGE,
  waitOptionsOfWords,
} from './wait-for-a-github-run-options.ts';

/**
 The status this command ends with when the run completed with success.
 */
export const WAIT_RUN_SUCCEEDED_STATUS: number = 0;

/**
 The status this command ends with when the run completed with another conclusion.
 */
export const WAIT_RUN_OTHER_CONCLUSION_STATUS: number = 1;

/**
 The status this command ends with when the list has stopped being renewed.
 */
export const WAIT_RUN_STALE_LIST_STATUS: number = 2;

/**
 The status this command ends with when the deadline passes before the run is over.
 */
export const WAIT_RUN_DEADLINE_STATUS: number = 3;

/**
 The status this command ends with when the local repository does not know the commit it was asked to wait for.
 */
export const WAIT_RUN_UNKNOWN_COMMIT_STATUS: number = 4;

/**
 The absence of a chosen run line yet.
 */
const NO_CHOSEN_RUN: unique symbol = Symbol('the shared GitHub runs list holds no chosen run line yet');

/**
 How many characters of a failed check's explanation the wait prints.
 */
const CHECK_FAILURE_CHARACTERS: number = 300;

/**
 Turns a failed check of GitHub into the one-line reason the wait prints.

 @param error - what was thrown

 @returns its text on one line, bounded

 @example
 ```ts
 const reason = checkFailureReasonOf(new Error('gh: Bad Gateway'));
 ```
 */
function checkFailureReasonOf(error: unknown,): string {
  /**
   The failure's text on one line.
   */
  const oneLine = String(error,)
    .replaceAll(
    '\n',
    ' ',
    );
  return oneLine.slice(
    0,
    CHECK_FAILURE_CHARACTERS,
  );
}

/**
 Asks GitHub once for the attempt and status of one run.

 @param runId - the run's number

 @returns what GitHub answers now

 @throws Error when GitHub does not answer or answers no attempt and status

 @example
 ```ts
 const current = await askGithubCurrentRunStateOf({ runId: 52630554518 });
 ```
 */
async function askGithubCurrentRunStateOf({ runId, }: { readonly runId: number },): Promise<GithubRunCurrentState> {
  /**
   The API path of this one run.
   */
  const path = `repos/${DEFAULT_GITHUB_REPOSITORY}/actions/runs/${String(runId,)}`;
  /**
   What GitHub answered about this run.
   */
  const answer = await askGithubFor({ path, },);
  return githubRunCurrentStateOfAnswer({ answer, },);
}

/**
 One run line chosen from the shared list, with its run number.
 */
type ChosenRun = {
  /**
   The run's number.
   */
  readonly id: number;

  /**
   The run's line from the shared list.
   */
  readonly line: string;
};
// The word that asks for help goes to the command as an argument, and the command answers it before it reads an option
// or touches anything: a task runner may append a word its usage spec does not claim to the task's text, so this is the
// only place it can land.
if (usageWasAsked({
  words: argv.slice(2,),
  usage: USAGE,
},)) {
  process.exit(0,);
}

/**
 The words this run of the command was given.
 */
const words = argv.slice(2,);

/**
 What this command line asks the wait to do.
 */
const waitOptions = waitOptionsOfWords({ words, },);

/**
 The run-number or commit wait to perform.
 */
const { request, } = waitOptions;

/**
 The shared list's file.
 */
const { file, } = waitOptions;

/**
 How long this wait may take, in seconds.
 */
const { deadlineSeconds, } = waitOptions;

/**
 How long to wait between two looks, in seconds.
 */
const { periodSeconds, } = waitOptions;

/**
 Seconds between two asks of GitHub, which sets how old a list may be before nobody is renewing it.
 */
const { secondsBetweenAsks, } = waitOptions;

/**
 How old the list's first line may be before this command says nobody is renewing the list.
 */
const staleAfterMilliseconds = STALE_ASKS_IN_A_ROW
  * secondsBetweenAsks
  * MILLISECONDS_PER_SECOND;

/**
 When this wait must be over, as milliseconds since the epoch.
 */
const deadline = Date.now() + (deadlineSeconds * MILLISECONDS_PER_SECOND);

/**
 Looks at the shared list until the run is over, the list goes stale or the deadline passes.

 When the list is absent or stale the wait starts the writer unit once, gives a started writer the same grace a stale list has
 today, and only counts the list stale again after that grace. A writer that still runs then keeps the wait going until the
 deadline, since GitHub can refuse its asks for a while. A refusal of systemd-run is shown with its words and the command
 to type; a refusal from a guarded run's stand-in ends a stale wait at once, as it did before this command started the writer.

 @returns the status this command ends with

 @example
 ```ts
 const status = await waitForRun();
 ```
 */
async function waitForRun(): Promise<number> {
  /**
   The full hash of the asked commit when this wait follows a commit.
   */
  const askedCommitHash = (request.mode === 'commit')
    ? await resolvedCommitHashOf({ commit: request.commit, },)
    : '';
  if ((request.mode === 'commit') && (askedCommitHash === '')) {
    process.stderr
      .write(`the local repository does not know commit "${request.commit}" yet: git rev-parse --verify ${request.commit}^{commit} did not answer a commit\n`,);
    return WAIT_RUN_UNKNOWN_COMMIT_STATUS;
  }
  /**
   The writer this wait may start once and the grace it grants.
   */
  const writer = writerStartStateOf();
  /**
   The covering run caches and last cancelled run this wait carries between its looks.
   */
  const commitWaitState = commitWaitStateOf();
  /**
   The attempt GitHub answered for each run this wait already checked, by the run's number.
   */
  const awaitedAttemptOfRun = new Map<number, number>();
  /* oxlint-disable eslint/no-await-in-loop -- one look, a wait, then the next look: the wait is what keeps this command from
     spinning on the file, and a promise per look would read it in a tight loop. See doc/lint/sequential-awaits.md. */
  for (;;) {
    /**
     The list as it stands right now, or nothing when nobody has written it yet.
     */
    const shown = await readGithubRunsListOrNothing({ file, },);
    /**
     When this look read the clock.
     */
    const now = Date.now();
    /**
     The run line this look chose, or NO_CHOSEN_RUN before it chose one.
     */
    let chosenRun: ChosenRun | typeof NO_CHOSEN_RUN = NO_CHOSEN_RUN;
    /**
     The reason a stale list prints, empty while the list is fresh or absent.
     */
    let staleReason = '';
    if (shown !== NO_GITHUB_RUNS_LIST) {
      /**
       The list's header and lines.
       */
      const list = parseGithubRunsList({ shown, },);
      if (list.askedAtMilliseconds !== undefined) {
        /**
         How long ago the list's first line was written.
         */
        const age = now - list.askedAtMilliseconds;
        if (age > staleAfterMilliseconds) {
          /**
           How many seconds old the list is, rounded to a whole second.
           */
          const ageSeconds = Math.round(age / MILLISECONDS_PER_SECOND,);
          staleReason = `the list ${file} has stopped being renewed: nobody has written it since ${list.askedAtText} (${String(ageSeconds,)} s ago, older than ${String(STALE_ASKS_IN_A_ROW,)} asks of ${String(secondsBetweenAsks,)} s)`;
        }
      }
      if (request.mode === 'run') {
        /**
         The run's line as the list holds it, when it holds one.
         */
        const foundLine = list.runs
          .get(request.runId,);
        if (foundLine !== undefined) {
          chosenRun = {
            id: request.runId,
            line: githubRunLineWithAttempt({ line: foundLine, }),
          };
        }
      }
      else {
        /**
         What this look found among the runs covering the asked commit.
         */
        const look = await coveringRunsOfList({
          list,
          askedHash: askedCommitHash,
          commitText: request.commit,
          workflow: request.workflow,
          branch: request.branch,
          state: commitWaitState,
        },);
        for (const notice of look.notices) process.stderr
          .write(`${notice}\n`,);
        /**
         The first covering run that is not cancelled, when this look found one.
         */
        const { chosen, } = look;
        if (chosen !== undefined) {
          chosenRun = {
            id: chosen.id,
            line: githubRunLineWithAttempt({ line: chosen.line, }),
          };
        }
      }
      if (chosenRun !== NO_CHOSEN_RUN) {
        /**
         The run's own status and conclusion.
         */
        const state = githubRunStateOfLine({ line: chosenRun.line, },);
        if (state.status === 'completed') {
          /**
           The attempt the list's entry carries.
           */
          const { attempt: listAttempt, } = githubRunFieldsOfLine({ line: chosenRun.line, },);
          /**
           The attempt GitHub answered this wait is waiting for, when it already checked this run.
           */
          const awaitedAttempt = awaitedAttemptOfRun.get(chosenRun.id,);
          /**
           Whether the list's completed entry is no older than what GitHub answered about the run.
           */
          let completedIsCurrent = true;
          if (awaitedAttempt !== undefined) {
            completedIsCurrent = listAttempt >= awaitedAttempt;
          }
          else {
            try {
              /**
               What GitHub answers now about the run's attempt and status.
               */
              const currentState = await askGithubCurrentRunStateOf({ runId: chosenRun.id, },);
              if ((currentState.status !== 'completed') || (listAttempt < currentState.attempt)) {
                awaitedAttemptOfRun.set(
                  chosenRun.id,
                  currentState.attempt,
                );
                completedIsCurrent = false;
              }
            }
            catch (error) {
              process.stderr
                .write(`GitHub did not answer whether run ${String(chosenRun.id,)} has started again: ${checkFailureReasonOf(error,)}; going on by the list\n`,);
            }
          }
          if (completedIsCurrent) {
            process.stdout
              .write(`${chosenRun.line}\n`,);
            if (state.conclusion === 'success') return WAIT_RUN_SUCCEEDED_STATUS;
            if ((request.mode === 'run') && (state.conclusion === 'cancelled')) {
              /**
               The cancelled run's fields as its line holds them.
               */
              const fields = githubRunFieldsOfLine({ line: chosenRun.line, },);
              if ((fields.event === 'push') && (fields.branch !== '')) {
                process.stdout
                  .write(`run ${String(fields.id,)} was cancelled as a push run of branch ${fields.branch}; wait for its commit instead with --commit=${fields.commit} --workflow=${fields.workflow} --branch=${fields.branch}\n`,);
              }
            }
            /**
             What failed in the red run, and what GitHub did not answer.
             */
            const report = await failureReportOfRun({ runId: chosenRun.id, },);
            for (const line of report.lines) process.stdout
              .write(`${line}\n`,);
            for (const problem of report.problems) process.stderr
              .write(`${problem}\n`,);
            return WAIT_RUN_OTHER_CONCLUSION_STATUS;
          }
        }
      }
    }
    /**
     Whether the list's first line is older than some asks in a row should take.
     */
    const stale = staleReason !== '';
    /**
     Whether a refused writer start ends this wait stale now.
     */
    const writerStart = await startGithubRunsWriterIfNeeded({
      writer,
      file,
      listAbsent: shown === NO_GITHUB_RUNS_LIST,
      stale,
      staleReason,
      deadline,
      staleAfterMilliseconds,
      home: env.HOME ?? homedir(),
    },);
    if (writerStart.refusedStale) return WAIT_RUN_STALE_LIST_STATUS;
    /**
     When this look is over, after a start that may have spent some of the wait.
     */
    const afterStart = Date.now();
    /**
     What is left before the deadline, which counts on during the start.
     */
    const left = deadline - afterStart;
    if (left <= 0) {
      if (request.mode === 'run') {
        /**
         The run line when the list holds it, or why it holds none.
         */
        const detail = (chosenRun === NO_CHOSEN_RUN)
          ? `the list ${file} holds no line for it`
          : chosenRun.line;
        process.stderr
          .write(`the deadline passed after ${String(deadlineSeconds,)} s and run ${String(request.runId,)} is not over: ${detail}\n`,);
      }
      else if (chosenRun !== NO_CHOSEN_RUN) {
        process.stderr
          .write(`the deadline passed after ${String(deadlineSeconds,)} s and run ${String(chosenRun.id,)} covering commit ${request.commit} is not over: ${chosenRun.line}\n`,);
      }
      else {
        /**
         The last cancelled covering run, when one was seen.
         */
        const cancelled = commitWaitState.lastCancelled;
        if (cancelled !== undefined) {
          process.stderr
            .write(`the deadline passed after ${String(deadlineSeconds,)} s and no run of ${request.workflow} on ${request.branch} covering commit ${request.commit} is over: the last cancelled run was ${String(cancelled.id,)}: ${cancelled.line}\n`,);
        }
        else {
          process.stderr
            .write(`the deadline passed after ${String(deadlineSeconds,)} s and the list ${file} holds no run of ${request.workflow} on ${request.branch} covering commit ${request.commit}\n`,);
        }
      }
      return WAIT_RUN_DEADLINE_STATUS;
    }
    if (stale && (afterStart >= writer.graceUntil)) {
      /**
       Whether the list's writer still runs, so a later ask of it can renew the list.
       */
      const goesOn = await graceOfRunningWriter({
        writer,
        staleReason,
        deadline,
        staleAfterMilliseconds,
      },);
      if (!goesOn) {
        process.stderr
          .write(`${staleReason}; start it with ${writer.commandLine}\n`,);
        return WAIT_RUN_STALE_LIST_STATUS;
      }
    }
    await wait(Math.min(
      periodSeconds * MILLISECONDS_PER_SECOND,
      left,
    ),);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

process.exitCode = await waitForRun();
