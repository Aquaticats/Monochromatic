/**
 Reads what one pass of the resume command said about the rounds a provider error ended.

 `a-pass-of-the-resume-loop.ts` re-exports these beside the lines a pass writes and the rounds it finds silent.

 @module
 */

//region Constants

/**
 The start of the line `resume-every-round-a-provider-error-ended` prints for each round it resumes.
 */
const RESUMES_LEAD = 'resumes:';

/**
 The start of the line that names the batch list the rounds it named are written to.
 */
const BATCH_LEAD = 'BATCH ';

//endregion Constants

//region What one pass of the resume command said

/**
 What the resume command of this package said about the rounds a provider error ended.
 */
export type ResumeAnswer = {
  /**
   How many rounds it named, which is how many entries the batch list it wrote holds.
   */
  readonly rounds: number;

  /**
   The batch list's name, as its `BATCH` line printed it, absent when it wrote no such line.
   */
  readonly batch?: string;
};

/**
 Reads what `resume-every-round-a-provider-error-ended` printed: the rounds it named, and the batch list it wrote for them.

 A pass that names no round prints `nothing to resume`, which is a line of its own and no batch: the numbers a cut round's line
 carries are then printed by nobody, and the gate reads the loop's silence rather than a count of nothing.

 @param printed - what the command printed on its standard output

 @returns the count of rounds it named and the batch it wrote

 @example
 ```ts
 const answer = resumeAnswerOf({ printed: 'resumes: a | ended 17:50\nBATCH rounds-resumed-at-175045\n' },);
 ```
 */
export function resumeAnswerOf({ printed, }: { readonly printed: string },): ResumeAnswer {
  /**
   The lines that hold something, in the order the command printed them.
   */
  const lines = printed.split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .filter(function saysSomething(line,) {
      return line !== '';
    },);
  /**
   The line that names the batch list, when the command wrote one.
   */
  const named = lines.find(function namesTheBatch(line,) {
    return line.startsWith(BATCH_LEAD,);
  },);
  /**
   The lines that name one round each.
   */
  const resumed = lines.filter(function resumesOne(line,) {
    return line.startsWith(RESUMES_LEAD,);
  },);
  return {
    rounds: resumed.length,
    ...((named === undefined) ? {} : { batch: named.slice(BATCH_LEAD.length,), }),
  };
}

//endregion What one pass of the resume command said
