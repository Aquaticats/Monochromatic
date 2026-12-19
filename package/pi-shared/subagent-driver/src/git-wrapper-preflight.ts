/**
 The preflight a launcher runs before it starts a session: which `git` the session's own `PATH` resolves to, and whether that
 program is this repository's Git policy wrapper.

 A session whose `git` resolves to the system binary never runs the wrapper, so it loses every commit policy, the guards against
 discarding work, and the automatic push after each commit, and no wrapper can notice its own absence: `git --version` prints
 the same text through both programs, so it is no identity signal. `git monochromatic-git-policy-cli --help` prints the policy
 namespace help only when the wrapper answers it, measured 2026-11-11 in this checkout at 72 milliseconds, exit 0, its first line
 `Usage: git monochromatic-git-policy-cli <command> [options]`.

 A slow answer is not a wrong one, and this question is asked on a machine whose disk is busy. On 2026-11-29 one launcher was
 starting twenty-five rounds while about forty others ran, and two of them were refused with "`monochromatic-git-policy-cli
 --help` did not answer within 10000 milliseconds" while the wrapper was there and working
 (`doc/troubleshooting/pi-run-starts-that-ended-without-a-run.md`, "A start refused because the wrapper answered
 slowly"). Measured the same evening at a load average of 46 to 68 with I/O pressure two thirds of the time, one real answer took
 1163.3 ms against 5.1 ms for the same question in a folder outside any repository, and the wrapper's own walk over the
 repository's Git directories is what the answer paid. So the three endings are told apart here:

 - it answered with the policy namespace help, and the session runs, however long that took;
 - it answered something else, or could not be run at all, and it is not this wrapper, so the session is refused;
 - it had not answered when the wait ran out, and nothing is known about which program it is, so the session is refused with a
 sentence that says so and names the way to wait longer.

 The wait announces itself once it passes {@link GIT_WRAPPER_PREFLIGHT_SILENCE_MILLISECONDS}, because a silent wait cannot be
 told from a hang, and the line it prints is what tells a reader where the seconds went.

 Issue 1768 and `doc/troubleshooting/git-policy-wrapper-launcher-path.md` record why the check belongs to the launcher that builds
 the child environment, what it must report, and the owner's rule that nothing waits forever.

 @module
 */

import {
  stat,
} from 'node:fs/promises';
import { errorCodeOf, } from './error-code-of.ts';
import { GIT_ENVIRONMENT, } from './git-command.ts';
import { programOnAPath, } from './program-on-a-path.ts';
import type {
  CommandOutput,
  RunCommand,
} from './run-command.ts';

//region Constants

/**
 The command word the wrapper answers with the policy namespace help.
 */
export const WRAPPER_COMMAND = 'monochromatic-git-policy-cli';

/**
 The line the wrapper's help starts with, which is the whole identity signal this preflight reads.

 Measured on 2026-11-11 in this checkout. The command word alone is not enough: a repository's own git may alias that word, and
 the system git's help for an alias prints something else. A release that rewords this line refuses every launch, which is loud and
 one constant to update, while a weaker signal would start sessions without the wrapper in silence.
 */
const WRAPPER_HELP_LINE = `Usage: git ${WRAPPER_COMMAND} <command> [options]`;

/**
 Milliseconds of silence after which the launcher says it is still waiting for the wrapper's answer.

 Measured: the slowest real answer this question took was 1163.3 ms on 2026-11-29 at a load average of 46 to 68 with the disk
 busy two thirds of the time, and plain Git's own `--help` took 3.2 ms in the same rounds. Five seconds is four times the slowest
 answer measured here, so a line at this threshold is news rather than noise, and it reaches an operator while the wait is still
 going on instead of after it has ended.
 */
export const GIT_WRAPPER_PREFLIGHT_SILENCE_MILLISECONDS = 5_000;

/**
 Milliseconds the wrapper may take to answer the question before the wait ends and nothing is known about which program it is.

 A bound that refuses a round is a bound someone has to measure, and this one is measured against the machine rather than the
 program: the slowest answer measured here was 1163.3 ms (2026-11-29, load average 46 to 68, disk busy two thirds of the time),
 and the same evening's worktree adds took up to eleven minutes, which is the shape of wait a busy disk gives. Three minutes is
 155 times the slowest answer measured and still ends the question, and a caller who knows the machine needs longer passes
 --wait-for-the-git-wrapper, which asks again rather than refusing.

 This bound is not a verdict about the program: an answer that arrives after it is still the wrapper, and the sentence that ends
 the wait says so.
 */
export const GIT_WRAPPER_PREFLIGHT_ANSWER_MILLISECONDS = 180_000;

/**
 What the wrapper is asked, as one question: the policy namespace, and the flag that makes it print its help instead of running a
 policy.
 */
const WRAPPER_QUESTION: readonly string[] = [
  WRAPPER_COMMAND,
  '--help',
];

/**
 Variables the question is asked under. A session starts unattended, so the help must reach this process rather than wait on a
 terminal or hand itself to a pager.
 */
const PREFLIGHT_ENVIRONMENT: Readonly<Record<string, string>> = {
  ...GIT_ENVIRONMENT,
  GIT_PAGER: 'cat',
  PAGER: 'cat',
};

/**
 What a reader does about a refusal, named once because every refusal ends with it: the folder holding the wrapper's `git` link in
 a checkout, the task that makes that link, and where it has to sit.
 */
const WRAPPER_FIX = 'The wrapper is the `git` link in `.cache/monochromatic-git-policy-cli-bin` under the checkout, which '
  + '`pants --no-pantsd export-codegen //:chromapm.install` makes; put that folder before the system one on the PATH the session gets.';

/**
 What a session loses when its `git` is not the wrapper, in one sentence every refusal carries.
 */
const WHAT_A_SESSION_LOSES = 'a session started with that git commits past every repository policy, past the guards against '
  + 'discarding work, and without the automatic push after each commit';

/**
 Where a wait like this one is measured, named with the backticks a reader of the refusal needs to find it.
 */
const WAIT_MEASURED_IN = '`doc/troubleshooting/pi-run-starts-that-ended-without-a-run.md`';

//endregion Constants

//region Refusals

/**
 A session was not started because the `git` it would run is not this repository's Git policy wrapper.
 */
export class GitWrapperPreflightError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'GitWrapperPreflightError';
}

/**
 A session was not started because the `git` it would run had not answered the question in the time the wait allowed.

 This is its own class because it is its own finding: the program may well be the wrapper, and it may answer a second later. A
 reader who reads this as "the wrong git" would go and fix a PATH that is right.
 */
export class GitWrapperPreflightUnansweredError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'GitWrapperPreflightUnansweredError';
}

/**
 Says what a refused question answered, as far as a reader needs it: the status, and whatever the program printed of its own
 complaint. It never says how long the answer took, because a wait that ran out is {@link GitWrapperPreflightUnansweredError}'s
 finding rather than this one's.

 @param answer - what the question answered

 @returns what the refusal says the program did

 @example
 ```ts
 const shown = answerOf({ answer: { status: 1, stdout: '', stderr: 'not a git command', }, },);
 ```
 */
function answerOf({ answer, }: { readonly answer: CommandOutput },): string {
  /**
   What the program printed of its own complaint, which a status alone does not say: its failure when it never ran, its
   standard error when it wrote one, and otherwise what it printed.
   */
  const printed = (answer.problem
    ?? answer.stderr
      .trim())
    || answer.stdout
      .trim();
  /**
   The program's own words, when it printed any.
   */
  const detail = (printed === '') ? '' : `: ${printed}`;
  // A command that never reached an exit never ran at all, and that is said in words rather than as a status nobody saw.
  if (answer.status === (-1)) {
    return `could not be run${detail}`;
  }
  return `answered ${String(answer.status,)}${detail}`;
}

/**
 The line a wait says when the wrapper has not answered yet.

 @param elapsedMilliseconds - how long the answer has been outstanding

 @param wrapperPath - the program the question was asked of, which a reader needs to know which `git` is the slow one

 @returns the line, without its newline

 @example
 ```ts
 const line = stillWaitingLine({ elapsedMilliseconds: 5_000, wrapperPath: '/repo/.cache/monochromatic-git-policy-cli-bin/git', },);
 ```
 */
function stillWaitingLine({
  elapsedMilliseconds,
  wrapperPath,
}: {
  readonly elapsedMilliseconds: number;
  readonly wrapperPath: string
},): string {
  return `${wrapperPath} had not answered \`${WRAPPER_COMMAND} --help\` after ${String(
    elapsedMilliseconds,
  )} milliseconds, and it is the wrapper this session's \`git\` resolves to; still waiting, because a slow answer is not a wrong `
    + 'one, and the usual cause is a busy disk rather than a wrong program.';
}

//endregion Refusals

//region The folder the session would work in

/**
 Whether a folder is there, which is the premise of every question about a session that would work in it.

 A folder the operating system says is not there is an answer; any other failure of the look is one this module does not own, and
 it is thrown rather than read as an absence.

 @param folder - the folder to look at

 @returns whether that folder is there

 @throws whatever the look failed with, other than `ENOENT`

 @example
 ```ts
 const there = await folderIsThere({ folder: '/repo', },);
 ```
 */
async function folderIsThere({ folder, }: { readonly folder: string },): Promise<boolean> {
  try {
    return (await stat(folder,)).isDirectory();
  }
  catch (error) {
    /**
     Why the folder could not be looked at.
     */
    const code = errorCodeOf(error,);
    // A folder that is not there is the refusal itself; anything else about it is a failure this module does not own and lets
    // through.
    if (code !== 'ENOENT') {
      throw error;
    }
    return false;
  }
}

//endregion The folder the session would work in

//region Asking

/**
 Asks the question and says once that it is still waiting, so a wait that lasts is visible while it lasts.

 @param run - how one command is run, which a test replaces

 @param wrapperPath - the program the question is asked of

 @param workingFolder - the folder the question is asked in

 @param sessionPath - the `PATH` the session would get, which the question's own process is given

 @param silenceMilliseconds - after this much silence the wait says it is still waiting

 @param answerMilliseconds - how long one answer may take

 @param announce - where the line goes, or nothing when the caller names no place

 @returns what the program answered, which is an answer that never came when the bound ended it

 @example
 ```ts
 const answer = await askWhileSayingStillWaiting({ run, wrapperPath, workingFolder, sessionPath, silenceMilliseconds, answerMilliseconds, announce, },);
 ```
 */
async function askWhileSayingStillWaiting({
  run,
  wrapperPath,
  workingFolder,
  sessionPath,
  silenceMilliseconds,
  answerMilliseconds,
  announce,
}: {
  readonly run: RunCommand;
  readonly wrapperPath: string;
  readonly workingFolder: string;
  readonly sessionPath: string;
  readonly silenceMilliseconds: number;
  readonly answerMilliseconds: number;
  readonly announce?: (line: string,) => void;
},): Promise<CommandOutput> {
  /**
   The question, which is one command's whole answer.
   */
  const asking = run({
    command: wrapperPath,
    words: [...WRAPPER_QUESTION,],
    folder: workingFolder,
    environment: {
      ...PREFLIGHT_ENVIRONMENT,
      PATH: sessionPath,
    },
    timeoutMilliseconds: answerMilliseconds,
  },);
  /**
   The one line the wait says, armed to run only if the answer has not come by then.
   */
  const saying = setTimeout(
    function sayItIsStillWaiting() {
      announce?.(stillWaitingLine({
        elapsedMilliseconds: silenceMilliseconds,
        wrapperPath,
      },),);
    },
    silenceMilliseconds,
  );
  // A timer of this process must not be the reason a launcher stays alive: the answer is what the caller waits for, and the
  // line is only worth saying while that answer is still owed.
  saying.unref();
  /**
   The timer, cleared however the answer ends, which this binding's own scope is what does.
   */
  using _theTimerIsCleared = {
    [Symbol.dispose](): void {
      clearTimeout(saying,);
    },
  };
  return await asking;
}

//endregion Asking

//region The preflight

/**
 Refuses to go on when the `git` a session would run is not the wrapper, and answers with the program when it is.

 @param run - how one command is run, which a test replaces

 @param sessionPath - the `PATH` the session would get, searched as the session's own processes search it, or nothing when the
 session would get no `PATH` at all

 @param workingFolder - the folder the session would work in, which a relative or empty entry of that `PATH` is taken against

 @param silenceMilliseconds - after this much silence the launcher says it is still waiting, which a test shortens

 @param answerMilliseconds - how long one answer to the question may take, which a test shortens

 @param waitForAnAnswer - whether a wait that runs out asks again instead of ending the question, which is what a caller who knows
 the machine is busy passes

 @param announce - where a line of progress goes, which is the launcher's standard error and a test's own list

 @returns the path of the `git` the session would run, which is the wrapper

 @throws GitWrapperPreflightError when that `git` answered as something other than the wrapper, naming it and what it answered

 @throws GitWrapperPreflightUnansweredError when the question ran out of time unanswered, naming the way to wait longer

 @example
 ```ts
 const git = await refuseUnlessTheWrapperAnswersGit({ run: runCommandWithChildProcess, sessionPath, workingFolder, announce, },);
 ```
 */
export async function refuseUnlessTheWrapperAnswersGit({
  run,
  sessionPath,
  workingFolder,
  silenceMilliseconds = GIT_WRAPPER_PREFLIGHT_SILENCE_MILLISECONDS,
  answerMilliseconds = GIT_WRAPPER_PREFLIGHT_ANSWER_MILLISECONDS,
  waitForAnAnswer = false,
  announce,
}: {
  readonly run: RunCommand;
  readonly sessionPath?: string;
  readonly workingFolder: string;
  readonly silenceMilliseconds?: number;
  readonly answerMilliseconds?: number;
  readonly waitForAnAnswer?: boolean;
  readonly announce?: (line: string,) => void;
},): Promise<string> {
  if (sessionPath === undefined) {
    throw new GitWrapperPreflightError(
      `The session was not started: it would get no PATH at all, so its git would come from whichever folders the system falls back to, and those hold no wrapper of this repository's. ${WRAPPER_FIX}`,
    );
  }
  /**
   Whether the folder the session would work in is there, which is the premise of every question about it.
   */
  const theFolderIsThere = await folderIsThere({ folder: workingFolder, },);
  if (!theFolderIsThere) {
    throw new GitWrapperPreflightError(
      `The session was not started: ${workingFolder} is the folder it would work in, and that is not a folder that is there. ${WRAPPER_FIX}`,
    );
  }
  /**
   The program the session's own search would find under the name `git`.
   */
  const resolvedPath = await programOnAPath({
    name: 'git',
    path: sessionPath,
    folder: workingFolder,
  },);
  if ((typeof resolvedPath) === 'symbol') {
    /**
     The PATH a reader should look at, which an empty one searches only the folder the session works in.
     */
    const searched = (sessionPath === '')
      ? 'empty, so it searches only the folder the session works in'
      : sessionPath;
    throw new GitWrapperPreflightError(
      `The session was not started: no folder of the PATH it would get holds a git this user may run. That PATH was ${searched}. Only this repository's Git policy wrapper answers for git here: ${WHAT_A_SESSION_LOSES}. ${WRAPPER_FIX}`,
    );
  }
  for (let answersWaitedFor = 1;; answersWaitedFor += 1) {
    /**
     What that program answered when asked for the policy namespace help.
     */
    // The question is asked again only once the answer to the last one is known, so the waits cannot overlap; see
    // doc/lint/sequential-awaits.md.
    /* oxlint-disable-next-line eslint/no-await-in-loop -- one answer, then the next question, because whether to ask again is what that answer says */
    const answer = await askWhileSayingStillWaiting({
      run,
      wrapperPath: resolvedPath,
      workingFolder,
      sessionPath,
      silenceMilliseconds,
      answerMilliseconds,
      ...(announce === undefined ? {} : { announce, }),
    },);
    /**
     Whether that answer is the policy namespace help, which only the wrapper prints.
     */
    const answeredTheWrapper = (answer.status === 0)
      && answer.stdout
        .includes(WRAPPER_HELP_LINE,);
    if (answeredTheWrapper) {
      return resolvedPath;
    }
    /**
     Whether the wait this function set is what ended the question, which is the one finding that says nothing about the
     program: any other ending is a program that ran and answered, or a program that could not run at all.
     */
    const ranOutOfTime = answer.killedByItsOwnBound === true;
    if (!ranOutOfTime) {
      /**
       What that question answered, which the refusal names so a reader can tell a silent program from a wrong one.
       */
      const answered = answerOf({ answer, },);
      throw new GitWrapperPreflightError(
        `The session was not started: ${resolvedPath} is the git it would run in ${workingFolder}, and \`${WRAPPER_COMMAND} --help\` ${answered}. Only this repository's Git policy wrapper answers that question with the policy namespace help, and ${WHAT_A_SESSION_LOSES}. ${WRAPPER_FIX} The PATH searched was: ${sessionPath}`,
      );
    }
    if (waitForAnAnswer) {
      announce?.(
        `${resolvedPath} had still not answered \`${WRAPPER_COMMAND} --help\` after ${String(
          answerMilliseconds,
        )} milliseconds in answer ${String(
          answersWaitedFor,
        )}; asking again, which is what --wait-for-the-git-wrapper does.`,
      );
      continue;
    }
    throw new GitWrapperPreflightUnansweredError(
      `The session was not started: ${resolvedPath} is the git it would run in ${workingFolder}, and \`${WRAPPER_COMMAND} --help\` had not answered after ${String(
        answerMilliseconds,
      )} milliseconds. A wrapper that answers slowly is not a wrong one, and this question cannot tell a slow wrapper from a program that never answers, so no session was started on the guess that it is either. Start the round again with --wait-for-the-git-wrapper to wait as long as the machine needs, and read ${WAIT_MEASURED_IN}, which is where a wait like this is measured: the answer this question owes is one line the wrapper prints, so a machine that cannot give it in three minutes has something other than the wrapper to answer for. ${WRAPPER_FIX} The PATH searched was: ${sessionPath}`,
    );
  }
}

//endregion The preflight
