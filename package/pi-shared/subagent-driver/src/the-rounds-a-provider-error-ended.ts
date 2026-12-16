/**
 The rounds a provider error ended, read out of the runs folder: which of them the rule names, the resume prompt written for each, and
 the one batch list that starts them all.

 The ending itself is read from a summary here rather than through `endingOfANewestRun`, and that is deliberate: the answer there
 folds every end the pool cut into one, by the two texts the gate counts a cut by, and a round the pool held with
 `There is no eligible <pool> member:` is a round this command resumes. The same text is a cut for the gate that paces the starts and
 a provider error for the resume, which is the session's own reading of it: a hold of a short while asks for another try, a full pool
 asks for a later pass.

 What the runs folder and git each answer is read by a module of its own (`a-runs-folder-read-for-a-resume.ts` and
 `where-a-rounds-work-stands.ts`), so this holds the order of the questions and the batch list written once they are answered.

 @module
 */

import {
  rename,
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
  type NewestRun,
  summaryEndingIn,
  newestRunsIn,
  ownEntriesIn,
} from './a-runs-folder-read-for-a-resume.ts';
import {
  RoundStateUnreadableError,
  resumeEntryOf,
  roundStandingNow,
} from './a-resume-of-one-ended-round.ts';
import {
  localMomentOf,
  resumeAfterAProviderErrorPromptOf,
} from './a-resume-prompt-for-a-provider-ended-round.ts';
import type { BatchEntry, } from './batch-list.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { writeBatchFileWhole, } from './how-many-cut-rounds-may-start-again.ts';
import { batchListNameOf, } from './name-of-a-batch-list.ts';
import { SUMMARY_FILE_NAME, } from './newest-finished-run-of-a-name.ts';
import type { RunCommand, } from './run-command.ts';
import { unitNameOfGiven, } from './running-pi-units.ts';
import {
  mergedWithNothingSince,
  whereTheWorkStands,
} from './where-a-rounds-work-stands.ts';
import type { GitRunner, } from './worktree-of-a-run.ts';

/**
 The character between a round's name and the number of one attempt.
 */
const ATTEMPT_SEPARATOR = '-';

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
 What one round is asked about, which is the pass's own request and the round it is for.
 */
type OneRound = {
  /**
   The folders, the clock and the two seams.
   */
  readonly request: ProviderErrorResumesRequest;

  /**
   The batch entry of each round's own start, by the round's name.
   */
  readonly own: ReadonlyMap<string, BatchEntry>;

  /**
   The round's name.
   */
  readonly name: string;

  /**
   The number of its newest run.
   */
  readonly newestRun: number;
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
}: OneRound,): Promise<RoundAnswer> {
  /**
   How the round's newest run ended.
   */
  const { read, } = await summaryEndingIn({ summaryPath: join(
    request.runsFolder,
    `${name}${ATTEMPT_SEPARATOR}${String(newestRun,)}`,
    SUMMARY_FILE_NAME,
  ), },);
  if (read === undefined) {
    return {};
  }
  if (read.endReason !== 'model-error') {
    return {};
  }
  if (read.writtenAtMilliseconds < (request.nowMilliseconds - (PROVIDER_ERROR_WINDOW_SECONDS * MILLISECONDS_PER_SECOND))) {
    return {};
  }
  /**
   Which of the five provider errors it ended on, or nothing when it ended on another.
   */
  const { kind, } = providerErrorKindOf({ modelError: read.modelError, },);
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
  const { merge, } = await mergedWithNothingSince({
    checkoutFolder: request.checkoutFolder,
    git: request.git,
    name,
    branch: entry.branch,
  },);
  if (merge !== undefined) {
    return { line: mergedAlreadyLineOf({
      name,
      merge,
    },), };
  }
  /**
   Where the round's worktree stands and what its branch's tip is, or nothing when neither is left.
   */
  const { work, } = await whereTheWorkStands({
    checkoutFolder: request.checkoutFolder,
    git: request.git,
    name,
    branch: entry.branch,
  },);
  if (work === undefined) {
    return { line: noWorktreeLineOf({ name, },), };
  }
  /**
   The moment the run ended, as this zone writes it.
   */
  const moment = localMomentOf({ milliseconds: read.writtenAtMilliseconds, },);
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
        modelError: read.modelError,
      },),
      where: work.said,
    },),
  },);
  return {
    line: resumesLineOf({
      name,
      ended: moment.clock,
      run: newestRun,
      uncommitted: work.uncommitted,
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
    function numberOf(
      _,
      index,
    ) {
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
    const { read, } = await summaryEndingIn({ summaryPath: join(
      runsFolder,
      `${name}${ATTEMPT_SEPARATOR}${String(number,)}`,
      SUMMARY_FILE_NAME,
    ), },);
    return (read === undefined) || (!endedByAPoolCut({ modelError: read.modelError, },));
  },));
  return counted.filter(function isNoPoolCut(count,) {
    return count;
  },)
    .length;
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
  const answers = await Promise.all(newest.map(async function answerOfRoundOf(one: NewestRun,) {
    return await answerOfRound({
      request,
      own,
      name: one.name,
      newestRun: one.number,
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
    return [
      ...lines,
      nothingToResumeLineOf(),
    ];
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
  return [
    ...lines,
    batchLineOf({ batch, },),
  ];
}
