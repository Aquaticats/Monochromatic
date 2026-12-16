/**
 The branches of finished rounds that the integration lacks: the rounds whose own prompt names a branch, whose run folders hold a
 summary, and whose branch no merge on `origin/main` names.

 A round that ended and whose branch nobody merged is work that stands still until a person merges it, and the scratch helper a
 session used to list them is named in the old task description as not ported (`gh issue view 6370`, "finished branches an
 integration lacks"). The reading of a branch and of a merge is the one a wait already makes, so a listing and a hold never
 disagree about what "merged" means.

 @module
 */

/**
 The end of a round's prompt file's name, which is the file a round's branch is read from.
 */
const PROMPT_FILE_SUFFIX = '-prompt.md';

/**
 The word a resumed round's prompt holds, which names the same branch as the prompt it resumes.
 */
const RESUME_WORD = '-resume-';

/**
 One finished round the integration does not hold.
 */
export type UnmergedBranch = {
  /**
   The round's name, as its prompt file names it.
   */
  readonly round: string;

  /**
   The branch the round's prompt names.
   */
  readonly branch: string;

  /**
   How many of the round's run folders hold a summary.
   */
  readonly summaries: number;
};
/**
 One round as the runs folder was read for it.
 */
type ReadRound = {
  /**
   The round's name.
   */
  readonly round: string;

  /**
   How many of its run folders hold a summary.
   */
  readonly summaries: number;

  /**
   The branch its prompt names, or nothing when no prompt of it names one.
   */
  readonly branch?: string;
};

/**
 One round whose prompt names a branch, which is the only kind a merge can be read for.
 */
type ReadRoundWithABranch = ReadRound & { readonly branch: string };

/**
 Reads the round a prompt file's name belongs to.

 @param fileName - entry of a runs folder

 @returns the round's name, or nothing when the entry is no round's prompt

 @example
 ```ts
 const { round } = promptedRoundOf({ fileName: 'a-round-prompt.md' },);
 ```
 */
export function promptedRoundOf({ fileName, }: { readonly fileName: string },): { readonly round?: string } {
  if (!fileName.endsWith(PROMPT_FILE_SUFFIX,)) {
    return {};
  }
  /**
   The round's name, which is the file's name without the suffix its prompts carry.
   */
  const round = fileName.slice(
    0,
    -PROMPT_FILE_SUFFIX.length,
  );
  // A resume's prompt names the same branch as the prompt it resumes, so the round it belongs to is read once.
  return ((round === '') || round.includes(RESUME_WORD,)) ? {} : { round, };
}

/**
 Reads the line one unmerged branch prints.

 @param round - the round's name

 @param branch - the branch its prompt names

 @param summaries - how many of the round's run folders hold a summary

 @returns the line

 @example
 ```ts
 const line = unmergedLineOf({ round: 'a-round', branch: 'feat/a', summaries: 2 },);
 ```
 */
export function unmergedLineOf({
  round,
  branch,
  summaries,
}: UnmergedBranch,): string {
  return `UNMERGED: ${round} (${branch}, ${String(summaries,)} run${((summaries === 1) ? '' : 's')} ended)`;
}

/**
 Reads the line that says a finished round's prompt names no branch, so whether the integration holds it cannot be read at all.

 @param round - the round's name

 @returns the line

 @example
 ```ts
 const line = noBranchLineOf('a-round');
 ```
 */
export function noBranchLineOf(round: string,): string {
  return `${round}: no prompt of it names a branch, so whether the integration holds it cannot be read`;
}

/**
 Says whether a round was read with a branch, which is the only kind a merge can be asked about.

 @param read - the round as it was read

 @returns whether its prompt names a branch

 @example
 ```ts
 const merges = reads.filter(namedABranch);
 ```
 */
function namedABranch(read: ReadRound,): read is ReadRoundWithABranch {
  return read.branch !== undefined;
}

/**
 Reads the branches of finished rounds that the integration lacks.

 @param prompts - entries of the runs folder

 @param branchOf - reads the branch a round's own prompt names

 @param summariesOf - reads how many of a round's run folders hold a summary

 @param mergeOf - reads the merge of a branch on the integration

 @returns one entry per finished round whose branch no merge names, the finished rounds no prompt names a branch for, and how
 many rounds finished

 @example
 ```ts
 const listed = await unmergedBranchesOf({ prompts, branchOf, summariesOf, mergeOf },);
 ```
 */
export async function unmergedBranchesOf({
  prompts,
  branchOf,
  summariesOf,
  mergeOf,
}: {
  readonly prompts: readonly string[];
  readonly branchOf: (round: string) => Promise<{ readonly branch?: string }>;
  readonly summariesOf: (round: string) => Promise<number>;
  readonly mergeOf: (branch: string) => Promise<{ readonly merge?: string }>;
},): Promise<{
  readonly unmerged: readonly UnmergedBranch[];
  readonly noBranch: readonly string[];
  readonly finished: number;
}> {
  /**
   The rounds the runs folder holds a prompt of, once each and in the folder's own order.
   */
  const rounds = prompts.flatMap(function roundOf(fileName,) {
    /**
     The round the entry belongs to, or nothing when the entry is no round's prompt.
     */
    const { round } = promptedRoundOf({ fileName, },);
    return (round === undefined) ? [] : [round,];
  },);
  /**
   What each round was read as, each round read once and independently of the others.
   */
  const reads: readonly ReadRound[] = await Promise.all(rounds
    .map(async function readRound(round,): Promise<ReadRound> {
      /**
       How many of the round's run folders hold a summary.
       */
      const summaries = await summariesOf(round,);
      /**
       The branch its prompt names.
       */
      const { branch } = await branchOf(round,);
      return {
        round,
        summaries,
        ...((branch === undefined) ? {} : { branch, }),
      };
    },));
  /**
   The rounds that finished, which are the ones a summary was written for.
   */
  const ended = reads.filter(function ended(read,) {
    return read.summaries > 0;
  },);
  /**
   The finished rounds a merge can be asked about, each with its branch.
   */
  const finishable = ended.filter(namedABranch,);
  /**
   Every finished round a merge was asked about, with whether a merge names its branch.
   */
  const merged = await Promise.all(finishable.map(async function merged(read,): Promise<{
    readonly read: ReadRoundWithABranch;
    readonly merged: boolean;
  }> {
    /**
     The merge of that branch on the integration.
     */
    const { merge } = await mergeOf(read.branch,);
    return {
      read,
      merged: merge !== undefined,
    };
  },));
  return {
    unmerged: merged.filter(function notMerged(found,) {
      return !found.merged;
    },)
      .map(function unmergedOf(found,): UnmergedBranch {
        return {
          round: found.read
            .round,
          branch: found.read
            .branch,
          summaries: found.read
            .summaries,
        };
      },),
    noBranch: ended.filter(function notNamed(read,) {
      return !namedABranch(read,);
    },)
      .map(function nameOf(read,) {
        return read.round;
      },),
    finished: ended.length,
  };
}
