/**
 What one branch adds to another, as git writes it: three answers the scan reads,
 and the reads that ask git for them.

 Every read is one `git` call in the folder the scan names, which is the top of the
 checkout the scan was started in (`./folder-git-reads-run-in.ts`): this repository's
 wrapper refuses a Git command run below that top, and a read named with it covers the
 branch's whole tree. No read touches a branch: git is asked what one side adds to
 another, which is the whole of what a scan reads.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { spawn, } from './spawn.ts';

/**
 Logger root for the scan's git reads, whose lines count what it read and never
 name it.
 */
const l = tagged({ tag: 'mvm-scan-a-branch', },);

//region What a branch adds

/**
 One branch's own text, as three answers from git: the lines it adds, the names of
 the files it makes, and the messages of the commits it holds.
 */
export type BranchText = {
  /**
   What `git diff --unified=0` printed for the branch against its base.
   */
  readonly diff: string;
  /**
   What `git diff --name-only --diff-filter=A` printed for the same range.
   */
  readonly names: string;
  /**
   What `git log --format=@%h%n%B` printed for the commits the branch adds.
   */
  readonly log: string;
};

/**
 The base a branch is read against when the caller names none, which is the
 remote's main: a branch is published as what it adds to main.
 */
export const DEFAULT_BASE_REF = 'origin/main';

/**
 The side of the range a scan reads when the caller names none.
 */
export const DEFAULT_HEAD_REF = 'HEAD';

/**
 How long one git read may take before it is stopped: a branch's diff is read
 inside a round's own command, and a read that hangs holds the round.
 */
const GIT_READ_MILLISECONDS = 120_000;

/**
 What to tell a caller whose git is missing, which is the only reason a read of a
 repository fails before it answers.
 */
const GIT_REMEDY = 'install git and put it on PATH';

//endregion What a branch adds

//region The reads

/**
 One git read's words.
 */
type GitRead = {
  readonly args: readonly string[];
};

/**
 The three reads a scan makes of one repository: the branch's added lines, the
 names of the files it makes, and its commits' messages.
 
 @param base - the side the branch is read against

 @param head - the side the branch stands at

 @param repo - the folder git is asked about, which is the top of the checkout the
 branch stands in, so a path is read as the branch's own tree reads it
 
 @returns the three reads, each with its own words

 @example
 ```ts
 theGitReads({ base: 'origin/main', head: 'HEAD', repo: '/work/tree' });
 ```
 */
function theGitReads({
  base,
  head,
  repo,
}: {
  readonly base: string;
  readonly head: string;
  readonly repo: string;
},): readonly GitRead[] {
  return [
    {
      args: [
        '-C',
        repo,
        'diff',
        '--unified=0',
        '--no-color',
        '--no-ext-diff',
        '--no-textconv',
        `${base}...${head}`,
      ],
    },
    {
      args: [
        '-C',
        repo,
        'diff',
        '--name-only',
        '--no-color',
        '--diff-filter=A',
        `${base}...${head}`,
      ],
    },
    {
      args: [
        '-C',
        repo,
        'log',
        '--format=@%h%n%B',
        `${base}..${head}`,
      ],
    },
  ];
}

/**
 Reads what one branch adds to another, through git in the folder named.
 
 @param base - the side the branch is read against

 @param head - the side the branch stands at

 @param repo - the folder git is asked about
 
 @returns the branch's added lines, new file names and commit messages
 
 @throws Error when git cannot answer or does not know one side of the range,
 which the command reports as its refusal
 
 @example
 ```ts
 const branch = await gitWhatTheBranchAdds({ repo: '/work/tree', base: 'origin/main', head: 'HEAD' });
 ```
 */
export async function gitWhatTheBranchAdds({
  base,
  head,
  repo,
}: {
  readonly base: string;
  readonly head: string;
  readonly repo: string;
},): Promise<BranchText> {
  /**
   Logger scoped to this read, so a slow or refused git is attributable.
   */
  const rl = tagged({
    tag: gitWhatTheBranchAdds.name,
    l,
  },);
  rl.debug(`reading what ${head} adds to ${base} in ${repo}`,);
  /**
   Each read's own words, in the order the answers are read back.
   */
  const reads = theGitReads({
    base,
    head,
    repo,
  },);
  /**
   The three answers, read at once: git reads one repository, and each read stands
   alone.
   */
  const answers = await Promise.all(reads.map(async function readOne(read,) {
    return await spawn({
      args: read.args,
      command: 'git',
      deadlineMs: GIT_READ_MILLISECONDS,
      notFoundRemedy: GIT_REMEDY,
    },);
  },),);
  /**
   The added lines, the new file names and the commit messages, in that order.
   */
  const [diff, names, log,] = answers;
  /**
   Each answer as the branch's own text, or the empty string where git answered
   nothing.
   */
  return {
    diff: diff ?? '',
    log: log ?? '',
    names: names ?? '',
  };
}

//endregion The reads
