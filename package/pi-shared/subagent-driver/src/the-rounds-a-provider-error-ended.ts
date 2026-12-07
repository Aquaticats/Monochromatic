/**
 The rounds a provider error ended, read out of the runs folder: which of them the rule names, the resume prompt written for each, and
 the one batch list that starts them all.

 A round's newest run is the highest numbered folder of its name, so a folder a start left behind is no run: on 2026-11-30 thirty-two
 starts left a folder holding only the launcher's note, and one of them hid the round it belonged to, because the folder looked newer
 than the run that had ended. A folder holding neither a summary nor a byte of feed is therefore read as no run at all.

 A round whose branch was merged and which holds nothing since is done, and starting it again spends a writer on nothing: on
 2026-12-01 a round merged at 11:55:56 whose last run had ended on a pool cut was started again after its merge. Its own merge owner
 read its report before merging it.

 A worktree that was removed after its run ended is made again by the launcher from the round's branch, so the round is resumed all
 the same when its branch stands; what it had not committed is then gone, and the prompt says so.

 The ending itself is read from the summary here rather than through `endingOfANewestRun`, and that is deliberate: the answer there
 folds every end the pool cut into one, by the two texts the gate counts a cut by, and a round the pool held with
 `There is no eligible <pool> member:` is a round this command resumes. The same text is a cut for the gate that paces the starts and
 a provider error for the resume, which is the session's own reading of it: a hold of a short while asks for another try, a full pool
 asks for a later pass.

 @module
 */

import {
  readdir,
  rename,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
} from 'node:path';
import {
  PROVIDER_ERROR_WINDOW_SECONDS,
  batchLineOf,
  endedByAPoolCut,
  leftForAPerson,
  leftForAPersonLineOf,
  mergedAlreadyLineOf,
  noBatchEntryLineOf,
  noWorktreeLineOf,
  nothingToResumeLineOf,
  providerErrorKindOf,
  resumesLineOf,
  stateUnreadableLineOf,
  whyOf,
} from './a-provider-error-that-ends-a-round.ts';
import {
  RoundStateUnreadableError,
  resumeEntryOf,
  roundStandingNow,
} from './a-resume-of-one-ended-round.ts';
import {
  type BatchEntry,
  batchEntriesIn,
} from './batch-list.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { worktreeOfARound, } from './frames-of-a-round.ts';
import { writeBatchFileWhole, } from './how-many-cut-rounds-may-start-again.ts';
import { batchListNameOf, } from './name-of-a-batch-list.ts';
import { RUN_FEED_FILE_NAME, } from './names-in-a-run-folder.ts';
import {
  isThere,
  SUMMARY_FILE_NAME,
} from './newest-finished-run-of-a-name.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';
import {
  mergeLogCallOf,
  mergeOfBranch,
} from './rounds-that-merged.ts';
import type { RunCommand, } from './run-command.ts';
import { unitNameOfGiven, } from './running-pi-units.ts';
import type { GitRunner, } from './worktree-of-a-run.ts';

//region The names and figures a run folder and a batch list carry

/**
 The character between a round's name and the number of one attempt.
 */
const ATTEMPT_SEPARATOR = '-';

/**
 What a batch list's name begins with.
 */
const LIST_START = 'batch-of-';

/**
 The extension a batch list's name ends with.
 */
const LIST_EXTENSION = '.json';

/**
 What a resumed round's prompt name carries after `<name>-resume-<number>`, which is the name the session's own helper gave it. A
 resumed round's prompt carries `-resume-`, which the reading of a round's own branch leaves out.
 */
const PROMPT_SUFFIX = '-after-a-members-server-errors-prompt.md';

/**
 The words a batch list's name carries after the moment it was written, which say what the list holds.
 */
const BATCH_SUFFIX = 'after-a-members-server-errors';

/**
 The commit `origin/main` names, which a merged round's branch is counted against.
 */
const INTEGRATION = 'origin/main';

/**
 The words `git status --short` is asked a worktree with, which is how many paths it holds with changes nobody committed.
 */
const STATUS_WORDS: readonly string[] = ['status', '--short'];

/**
 The words a worktree is asked for the tip of its branch with.
 */
const TIP_WORDS: readonly string[] = ['log', '--format=%h', '-n', '1'];

/**
 How many digits a two-digit part of a time has.
 */
const TWO_DIGITS = 2;

/**
 How many minutes an hour holds, which a zone's offset is written in.
 */
const MINUTES_PER_HOUR = 60;

/**
 A run's number, which is the digits a run folder's name ends with.
 */
const DIGITS_ONLY = /^\d+$/;

//endregion The names and figures a run folder and a batch list carry

/**
 A moment as this machine's own time zone reads it, in the parts a line and a name are written with.
 */
export type LocalMoment = {
  /**
   The day, as `YYYY-MM-DD`.
   */
  readonly day: string;

  /**
   The time of day, as `HH:MM`.
   */
  readonly clock: string;

  /**
   The time of day without its separators, as `HHMMSS`.
   */
  readonly stamp: string;

  /**
   How far this zone stands from UTC, as `+HH:MM` or `-HH:MM`.
   */
  readonly offset: string;
};

/**
 Pads a number to two digits, which every part of a time is written in.

 @param value - the number

 @returns the number as two digits or more

 @example
 ```ts
 const hours = padded(9);
 ```
 */
function padded(value: number,): string {
  return String(value,)
    .padStart(
      TWO_DIGITS,
      '0',
    );
}

/**
 Reads a moment as this machine's own time zone writes it.

 @param milliseconds - the moment, in milliseconds since the epoch

 @returns the day, the clock time, the stamp and the offset

 @example
 ```ts
 const moment = localMomentOf({ milliseconds: Date.now() },);
 ```
 */
export function localMomentOf({ milliseconds, }: { readonly milliseconds: number },): LocalMoment {
  /**
   The moment as a date in this zone.
   */
  const at = new Date(milliseconds,);
  /**
   How far this zone stands east of UTC, in minutes, which is the negative of the distance the date reports.
   */
  const eastMinutes = -at.getTimezoneOffset();
  /**
   That distance without its sign.
   */
  const distance = Math.abs(eastMinutes,);
  /**
   The offset's sign, which a zone west of UTC writes as a minus.
   */
  const sign = (eastMinutes < 0) ? '-' : '+';
  // The date's own months are counted from zero, which is why one is added here.
  const month = at.getMonth() + 1;
  return {
    day: `${String(at.getFullYear(),)}-${padded(month,)}-${padded(at.getDate(),)}`,
    clock: `${padded(at.getHours(),)}:${padded(at.getMinutes(),)}`,
    stamp: `${padded(at.getHours(),)}${padded(at.getMinutes(),)}${padded(at.getSeconds(),)}`,
    offset: `${sign}${padded(Math.trunc(distance / MINUTES_PER_HOUR,),)}:${padded(distance % MINUTES_PER_HOUR,)}`,
  };
}

/**
 How one run of a round ended, as the summary it left says.
 */
type EndedRun = {
  /**
   When the driver last wrote the summary, in milliseconds.
   */
  readonly writtenAtMilliseconds: number;

  /**
   Why the run ended.
   */
  readonly endReason: string;

  /**
   The error the run ended on, or an empty string for a summary that names none.
   */
  readonly modelError: string;
};

/**
 Reads how one run ended, from the summary it left.

 A summary that is not there, is not JSON, or is no record of an end reason is no ending at all: a round's newest run is then not
 read, and in the count of a round's ends such a summary is one end, which is the reading the session's own helper made of it.

 @param summaryPath - the summary's path

 @returns the ending, or nothing when the file is no record of one

 @example
 ```ts
 const { ended } = await endedRunIn({ summaryPath: '/runs/a-1/summary.json' },);
 ```
 */
async function endedRunIn({ summaryPath, }: { readonly summaryPath: string },): Promise<{
  readonly ended?: EndedRun
}> {
  try {
    /**
     When the driver last wrote the summary, which is when its run ended.
     */
    const written = await stat(summaryPath,);
    /**
     The summary as the driver wrote it, of any shape.
     */
    const summary: unknown = JSON.parse(await readOrdinaryFile(summaryPath,),);
    if (((typeof summary) !== 'object') || (summary === null)) {
      return {};
    }
    if (!(('endReason' in summary) && ((typeof summary.endReason) === 'string'))) {
      return {};
    }
    return {
      ended: {
        writtenAtMilliseconds: written.mtimeMs,
        endReason: summary.endReason,
        modelError: (('modelError' in summary) && ((typeof summary.modelError) === 'string'))
          ? summary.modelError
          : '',
      },
    };
  }
  catch {
    return {};
  }
}

/**
 Reads the round and the run number one entry of the runs folder names, or nothing when the entry is no run folder of a round.

 @param entry - the runs folder's entry

 @returns the round's name and the run's number

 @example
 ```ts
 const { name, number } = runOf({ entry: 'a-round-2' },);
 ```
 */
export function runOf({ entry, }: { readonly entry: string },): {
  readonly name?: string;
  readonly number?: number
} {
  /**
   Where the digits of the number begin, which is after the last separator of the entry's name.
   */
  const separator = entry.lastIndexOf(ATTEMPT_SEPARATOR,);
  if (separator <= 0) {
    return {};
  }
  /**
   The digits the entry's name ends with.
   */
  const digits = entry.slice(separator + ATTEMPT_SEPARATOR.length,);
  if ((digits === '') || (!DIGITS_ONLY.test(digits,))) {
    return {};
  }
  return {
    name: entry.slice(
      0,
      separator,
    ),
    number: Number(digits,),
  };
}

/**
 Says whether a folder holds a run: a summary, or a feed with a byte in it.

 @param folder - the run folder

 @returns whether a run wrote anything there

 @example
 ```ts
 const ran = await heldARun({ folder: '/runs/a-1' },);
 ```
 */
async function heldARun({ folder, }: { readonly folder: string },): Promise<boolean> {
  if (await isThere(join(
    folder,
    SUMMARY_FILE_NAME,
  ),)) {
    return true;
  }
  try {
    return (await stat(join(
      folder,
      RUN_FEED_FILE_NAME,
    ),)).size > 0;
  }
  catch {
    // A feed that is not there is a start that wrote none, which is the folder this reads as no run at all.
    return false;
  }
}

/**
 Compares two names the way a listing of a folder is ordered, so that a pass reads its rounds in one order twice running.

 @param left - one name

 @param right - the other name

 @returns a negative number, zero or a positive one, as the first name stands before, with, or after the second

 @example
 ```ts
 const order = namesInOrder('a-round', 'b-round');
 ```
 */
function namesInOrder(left: string, right: string,): number {
  if (left === right) {
    return 0;
  }
  return (left < right) ? (-1) : 1;
}

/**
 Reads the highest numbered run folder of each round in the runs folder, of the folders that hold a run at all.

 A folder holding neither a summary nor a byte of feed is a start the driver refused, which is no run, and it is left out here: on
 2026-11-30 thirty-two such folders stood, and one of them hid the round it belonged to from the session's own helper.

 @param runsFolder - the folder the driver writes one run folder per run into

 @returns the newest run's number, by the round's name, in the order the rounds are named

 @example
 ```ts
 const newest = await newestRunsIn({ runsFolder: '/runs' },);
 ```
 */
export async function newestRunsIn({ runsFolder, }: { readonly runsFolder: string },): Promise<
  ReadonlyMap<string, number>
> {
  /**
   The runs folder's entries, in the order their names stand.
   */
  const entries = (await readdir(
    runsFolder,
    { withFileTypes: true, },
  )).toSorted(function inOrder(left, right,) {
    return namesInOrder(
      left.name,
      right.name,
    );
  },);
  /**
   Whether each entry holds a run.
   */
  const ran = await Promise.all(entries.map(function holdsARun(entry,) {
    return entry.isDirectory()
      ? heldARun({ folder: join(
        runsFolder,
        entry.name,
      ), },)
      : false;
  },));
  /**
   The newest run of each round.
   */
  const newest = new Map<string, number>();
  entries.forEach(function takeNewest(entry, index,) {
    if (ran[index] !== true) {
      return;
    }
    /**
     The round and the run number the entry's name carries.
     */
    const run = runOf({ entry: entry.name, },);
    if ((run.name === undefined) || (run.number === undefined)) {
      return;
    }
    /**
     The newest run of that name read before this entry.
     */
    const held = newest.get(run.name,);
    if ((held === undefined) || (run.number > held)) {
      newest.set(
        run.name,
        run.number,
      );
    }
  },);
  return newest;
}

/**
 Reads the batch entry of every round a list names as its own, which is every entry no list names as a resume.

 @param runsFolder - the folder the runs folder's batch lists lie in

 @returns one entry per round, the last list that names a round's own entry winning

 @example
 ```ts
 const entries = await ownEntriesIn({ runsFolder: '/runs' },);
 ```
 */
export async function ownEntriesIn({ runsFolder, }: { readonly runsFolder: string },): Promise<
  ReadonlyMap<string, BatchEntry>
> {
  /**
   The batch lists of the runs folder, in the order their names stand.
   */
  const lists = (await readdir(runsFolder,))
    .filter(function isABatchList(entry,) {
      return entry.startsWith(LIST_START,) && entry.endsWith(LIST_EXTENSION,);
    },)
    .toSorted(namesInOrder,);
  /**
   The entries of each list, of which a list this reading cannot read holds none: the session's own helper skipped such a list rather
   than end a pass over it.
   */
  const listed = await Promise.all(lists.map(async function entriesIn(list,) {
    try {
      return batchEntriesIn({
        shown: await readOrdinaryFile(join(
          runsFolder,
          list,
        ),),
        listFile: list,
      },);
    }
    catch {
      return [];
    }
  },));
  /**
   The entry each round's own start was written with.
   */
  const own = new Map<string, BatchEntry>();
  for (const entry of listed.flat()) {
    if (((typeof entry.name) === 'string') && (entry.name !== '') && (entry.sessionOf === undefined)) {
      own.set(
        entry.name,
        entry,
      );
    }
  }
  return own;
}

/**
 Reads the prompt a resumed round is given: why its run ended, what its worktree stands at, and what it does before going on.

 @param ended - the clock time and the day its run ended at, with the zone

 @param why - the sentence naming what ended it

 @param where - the sentence naming the worktree and its branch's tip

 @returns the prompt

 @example
 ```ts
 const prompt = resumeAfterAProviderErrorPromptOf({ ended: '13:34 on 2026-11-30 (-05:00)', why, where },);
 ```
 */
export function resumeAfterAProviderErrorPromptOf({
  ended,
  why,
  where,
}: {
  readonly ended: string;
  readonly why: string;
  readonly where: string;
},): string {
  return `Your run ended at ${ended} because ${why}, not because anything of yours failed. Nothing in your task has changed, and nothing asks you to make up for the pause: the task wants the best result.

${where} Your scratch folder kept its \`keep/\` subfolder; if the rest of it is gone, make again whatever you need there.

Before you go on, look at where you stood: \`git status --short\` and \`git log --oneline -n 5\` in your worktree; the diff of what you had not committed; the files under your scratch folder's \`keep/\`; whether any note lies unread in your run folder's \`inbox/\`; and whether any command of yours still runs (stop what you no longer need, by its process number, and only what you started). Then commit what stands, saying in the message if it is unfinished, and merge \`origin/main\` into your branch, since rounds have merged since you started.

Read \`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md\` as it stands on \`origin/main\`: it holds the rules every Pi brief carries, and rules have been added to it since you started.

Then go on with your task from where you stood, and end with the report your brief asks for. Say in the report, in one line, that the run was ended by a provider's error and resumed.
`;
}

/**
 What this command was asked for: the folder the runs lie in, the checkout whose git answers what became of a round's branch, and the
 two seams it asks the machine through.
 */
export type ProviderErrorResumesRequest = {
  /**
   The folder the driver writes one run folder per run into.
   */
  readonly runsFolder: string;

  /**
   The repository the rounds belong to.
   */
  readonly checkoutFolder: string;

  /**
   The clock the six hours are read from, in milliseconds.
   */
  readonly nowMilliseconds: number;

  /**
   How one command of the machine is run, which a test replaces.
   */
  readonly run: RunCommand;

  /**
   How one question of git is asked, which a test replaces.
   */
  readonly git: GitRunner;
};

/**
 What one round came to, as the line the command prints for it.
 */
type RoundAnswer = {
  /**
   The line, or nothing when the round is not named and nothing is said about it.
   */
  readonly line?: string;

  /**
   The batch entry that resumes the round, when it is named.
   */
  readonly entry?: BatchEntry;
};

/**
 Reads what became of one round the rule asks about: the line it is named with, the line that leaves it for somebody else, or nothing.

 @param request - the folders, the clock and the two seams

 @param own - the batch entry of each round's own start, by the round's name

 @param name - the round's name

 @param newestRun - the number of its newest run

 @returns the line, and the entry that resumes the round when it is named

 @example
 ```ts
 const answer = await answerOfRound({ request, own, name: 'a-round', newestRun: 2 },);
 ```
 */
async function answerOfRound({
  request,
  own,
  name,
  newestRun,
}: {
  readonly request: ProviderErrorResumesRequest;
  readonly own: ReadonlyMap<string, BatchEntry>;
  readonly name: string;
  readonly newestRun: number;
},): Promise<RoundAnswer> {
  /**
   How the round's newest run ended.
   */
  const { ended, } = await endedRunIn({ summaryPath: join(
    request.runsFolder,
    `${name}${ATTEMPT_SEPARATOR}${String(newestRun,)}`,
    SUMMARY_FILE_NAME,
  ), },);
  if ((ended === undefined)
    || (ended.endReason !== 'model-error')
    || (ended.writtenAtMilliseconds < (request.nowMilliseconds - (PROVIDER_ERROR_WINDOW_SECONDS * MILLISECONDS_PER_SECOND)))) {
    return {};
  }
  /**
   Which of the five provider errors it ended on, or nothing when it ended on another.
   */
  const { kind, } = providerErrorKindOf({ modelError: ended.modelError, },);
  if (kind === undefined) {
    return {};
  }
  // The unit is asked about before the batch entry is: a round that runs is named by nobody, whether a list knows it or not.
  try {
    if ((await roundStandingNow({
      run: request.run,
      unitName: unitNameOfGiven({ name, },),
    },)) === 'running') {
      return {};
    }
  }
  catch (error) {
    if (!(error instanceof RoundStateUnreadableError)) {
      throw error;
    }
    return { line: stateUnreadableLineOf({
      name,
      said: error.message,
    },), };
  }
  /**
   How many of the round's ends were neither a provider's own error nor the pool's cut.
   */
  const endsThatWereNoPoolCut = await countEndsThatWereNoPoolCut({
    runsFolder: request.runsFolder,
    name,
    newestRun,
  },);
  if (leftForAPerson({ endsThatWereNoPoolCut, },)) {
    return { line: leftForAPersonLineOf({ name, },), };
  }
  /**
   The batch entry of the round's own start, when a list names one.
   */
  const entry = own.get(name,);
  if (entry === undefined) {
    return { line: noBatchEntryLineOf({ name, },), };
  }
  /**
   The merge that holds everything the round has, when one does.
   */
  const merged = await mergedWithNothingSince({
    request,
    name,
    branch: entry.branch,
  },);
  if (merged !== undefined) {
    return { line: mergedAlreadyLineOf({
      name,
      merge: merged,
    },), };
  }
  /**
   Where the round's worktree stands and what its branch's tip is, or nothing when neither is left.
   */
  const standing = await standingOfRound({
    request,
    name,
    branch: entry.branch,
  },);
  if (standing === undefined) {
    return { line: noWorktreeLineOf({ name, },), };
  }
  /**
   The moment the run ended, as this zone writes it.
   */
  const moment = localMomentOf({ milliseconds: ended.writtenAtMilliseconds, },);
  /**
   The resume prompt's file name, which the batch entry names.
   */
  const prompt = `${name}${ATTEMPT_SEPARATOR}resume${ATTEMPT_SEPARATOR}${String(newestRun + 1,)}${PROMPT_SUFFIX}`;
  await writeFileWhole({
    file: join(
      request.runsFolder,
      prompt,
    ),
    text: resumeAfterAProviderErrorPromptOf({
      ended: `${moment.clock} on ${moment.day} (${moment.offset})`,
      why: whyOf({
        kind,
        modelError: ended.modelError,
      },),
      where: standing.said,
    },),
  },);
  return {
    line: resumesLineOf({
      name,
      ended: moment.clock,
      run: newestRun,
      uncommitted: standing.uncommitted,
    },),
    entry: resumeEntryOf({
      entry,
      prompt,
      finishedRun: `${name}${ATTEMPT_SEPARATOR}${String(newestRun,)}`,
    },),
  };
}

/**
 Counts a round's ends that were neither a provider's own error nor the pool's cut, over every one of its run folders.

 @param runsFolder - the folder the runs lie in

 @param name - the round's name

 @param newestRun - the number of its newest run

 @returns how many of the round's ends were no pool cut

 @example
 ```ts
 const ends = await countEndsThatWereNoPoolCut({ runsFolder: '/runs', name: 'a-round', newestRun: 3 },);
 ```
 */
async function countEndsThatWereNoPoolCut({
  runsFolder,
  name,
  newestRun,
}: {
  readonly runsFolder: string;
  readonly name: string;
  readonly newestRun: number;
},): Promise<number> {
  /**
   The number of every run folder the round has.
   */
  const numbers = Array.from(
    { length: newestRun, },
    function numberOf(_, index,) {
      return index + 1;
    },
  );
  /**
   Whether each of those run folders ended on something that was no pool cut.
   */
  const counted = await Promise.all(numbers.map(async function endOf(number,) {
    /**
     How that run ended.
     */
    const { ended, } = await endedRunIn({ summaryPath: join(
      runsFolder,
      `${name}${ATTEMPT_SEPARATOR}${String(number,)}`,
      SUMMARY_FILE_NAME,
    ), },);
    return (ended === undefined) || (!endedByAPoolCut({ modelError: ended.modelError, },));
  },));
  return counted.filter(function isNoPoolCut(count,) {
    return count;
  },).length;
}

/**
 Reads the merge of a round's branch, and says whether the round holds nothing since that merge.

 @param request - the folders and the seam git is asked through

 @param name - the round's name

 @param branch - the branch its work is on

 @returns the merge commit's hash when the round holds nothing since it, or nothing at all

 @example
 ```ts
 const merged = await mergedWithNothingSince({ request, name: 'a-round', branch: 'feat/a-round' },);
 ```
 */
async function mergedWithNothingSince({
  request,
  name,
  branch,
}: {
  readonly request: ProviderErrorResumesRequest;
  readonly name: string;
  readonly branch: string;
},): Promise<string | undefined> {
  /**
   What the log answered about the newest merge of that branch.
   */
  const logged = await request.git({
    folder: request.checkoutFolder,
    words: mergeLogCallOf({ branch, },).words,
  },);
  if (logged.status !== 0) {
    return undefined;
  }
  /**
   The merge commit's hash, when a merge names that branch.
   */
  const { merge, } = mergeOfBranch({ logOutput: logged.stdout, },);
  if (merge === undefined) {
    return undefined;
  }
  /**
   How many commits the branch holds that the integration lacks.
   */
  const counted = await request.git({
    folder: request.checkoutFolder,
    words: [
      'rev-list',
      '--count',
      `${INTEGRATION}..${branch}`,
    ],
  },);
  if (counted.stdout.trim() !== '0') {
    return undefined;
  }
  /**
   Where the round's worktree stands.
   */
  const worktree = worktreeOfARound({
    checkoutFolder: request.checkoutFolder,
    name,
  },);
  if (!(await isThere(worktree,))) {
    return merge;
  }
  /**
   What its worktree holds that nobody committed.
   */
  const status = await request.git({
    folder: worktree,
    words: STATUS_WORDS,
  },);
  return (status.stdout.trim() === '') ? merge : undefined;
}

/**
 Reads where a round's worktree stands and what its branch's tip is.

 A round whose worktree was removed still stands when its branch does, because the launcher makes the worktree again from the
 branch; a round left with neither is not resumed, since there is nowhere for its work to go.

 @param request - the folders and the seam git is asked through

 @param name - the round's name

 @param branch - the branch its work is on

 @returns how many paths its worktree holds with changes nobody committed, and what the prompt says of the worktree and the tip

 @example
 ```ts
 const standing = await standingOfRound({ request, name: 'a-round', branch: 'feat/a-round' },);
 ```
 */
async function standingOfRound({
  request,
  name,
  branch,
}: {
  readonly request: ProviderErrorResumesRequest;
  readonly name: string;
  readonly branch: string;
},): Promise<{
  readonly uncommitted: number;
  readonly said: string;
} | undefined> {
  /**
   Where the round's worktree stands.
   */
  const worktree = worktreeOfARound({
    checkoutFolder: request.checkoutFolder,
    name,
  },);
  if (!(await isThere(worktree,))) {
    /**
     What git answered about a branch of that name, whose last line is its tip.
     */
    const answered = await request.git({
      folder: request.checkoutFolder,
      words: [
        'rev-parse',
        '--short',
        '--verify',
        '--quiet',
        `refs/heads/${branch}`,
      ],
    },);
    /**
     The lines that answer holds, of which the last is the tip when the branch stands.
     */
    const tips = answered.stdout
      .split('\n',)
      .filter(function isALine(line,) {
        return line.trim() !== '';
      },);
    /**
     The tip, which is the last line a branch's name gives.
     */
    const tip = tips.at(-1,);
    if (tip === undefined) {
      return undefined;
    }
    return {
      uncommitted: 0,
      said: `Your worktree was removed after your run ended, and this run makes it again from your branch, whose tip is the commit \`${tip.trim()}\`: everything you committed is there, and a file you had not committed is not.`,
    };
  }
  /**
   What the worktree holds that nobody committed.
   */
  const status = await request.git({
    folder: worktree,
    words: STATUS_WORDS,
  },);
  /**
   How many paths those are.
   */
  const uncommitted = status.stdout
    .split('\n',)
    .filter(function isAPath(line,) {
      return line.trim() !== '';
    },).length;
  /**
   What the worktree's log answered about its tip.
   */
  const logged = await request.git({
    folder: worktree,
    words: TIP_WORDS,
  },);
  return {
    uncommitted,
    said: `This session, your worktree and your branch are as you left them: the worktree holds ${String(uncommitted,)} paths with changes you had not committed, and its tip is the commit \`${logged.stdout.trim()}\`.`,
  };
}

/**
 Writes a file whole, under a dotted name that is then renamed into place, so a launcher reads a whole prompt or none.

 @param file - the file's path, which is written over

 @param text - what the file holds

 @example
 ```ts
 await writeFileWhole({ file: '/runs/a-resume-2-after-a-members-server-errors-prompt.md', text },);
 ```
 */
async function writeFileWhole({
  file,
  text,
}: {
  readonly file: string;
  readonly text: string;
},): Promise<void> {
  /**
   Where the file is written before its name is given to it.
   */
  const dotted = join(
    dirname(file,),
    `.${basename(file,)}`,
  );
  await writeFile(
    dotted,
    text,
    'utf8',
  );
  await rename(
    dotted,
    file,
  );
}

/**
 Reads the lines one pass of this command prints, writes the resume prompt of every round it names, and writes the batch list that
 starts them.

 @param request - the folders, the clock and the two seams

 @returns the lines to print, in the order a reader reads them

 @example
 ```ts
 const lines = await resumesOfProviderErrors({ runsFolder: '/runs', checkoutFolder: '/repo', nowMilliseconds: Date.now(), run, git },);
 ```
 */
export async function resumesOfProviderErrors(request: ProviderErrorResumesRequest,): Promise<
  readonly string[]
> {
  /**
   The newest run of each round the runs folder holds, in the order the rounds are named.
   */
  const newest = await newestRunsIn({ runsFolder: request.runsFolder, },);
  /**
   The batch entry of each round's own start.
   */
  const own = await ownEntriesIn({ runsFolder: request.runsFolder, },);
  /**
   What became of each round, in that same order.
   */
  const answers = await Promise.all(Array.from(newest,).map(async function answerOf([name, newestRun,]) {
    return await answerOfRound({
      request,
      own,
      name,
      newestRun,
    },);
  },));
  /**
   The rounds this pass named.
   */
  const named = answers.flatMap(function entryOf(answer,) {
    return (answer.entry === undefined) ? [] : [answer.entry,];
  },);
  /**
   The lines about the rounds this pass names or leaves, in the order they were read.
   */
  const lines = answers.flatMap(function lineOf(answer,) {
    return (answer.line === undefined) ? [] : [answer.line,];
  },);
  if (named.length === 0) {
    return [...lines, nothingToResumeLineOf(),];
  }
  /**
   The moment this pass writes its batch list, as this zone writes it.
   */
  const moment = localMomentOf({ milliseconds: request.nowMilliseconds, },);
  /**
   The batch list's name, which the loop reads and hands to the launcher.
   */
  const batch = `rounds-resumed-at-${moment.stamp}-${BATCH_SUFFIX}`;
  await writeBatchFileWhole({
    file: join(
      request.runsFolder,
      batchListNameOf({
        day: moment.day,
        batch,
      },),
    ),
    entries: named,
  },);
  return [...lines, batchLineOf({ batch, },),];
}
