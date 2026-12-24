/**
 What one range of a review spans, asked of git: the commit its diff starts from, the commit it ends at, and how many commits and
 changed files lie between them. A review's brief says it, so a reviewer can check that what it reads is the whole change and not
 one commit of it.

 @module
 */

import {
  type GitQuestion,
  ReviewGitError,
  outputOfGit,
} from './material-of-a-review.ts';

/**
 What one range of a review spans.
 */
export type SpanOfARange = {
  /**
   The range, as `git diff` takes it.
   */
  readonly range: string;

  /**
   The commit the range's diff starts from, which for `a...b` is where the two parted.
   */
  readonly from: string;

  /**
   The commit the range's diff ends at.
   */
  readonly to: string;

  /**
   How many commits the end holds that the start side does not.
   */
  readonly commits: number;

  /**
   How many files the range's diff under the reviewed folder holds.
   */
  readonly files: number;
};

/**
 Reads the two ends a range names and whether its diff starts where they parted. An end left out is `HEAD`, as git reads it.

 @param range - `a..b` or `a...b`

 @returns the two ends and whether the range has three dots

 @throws ReviewGitError when the range names no two ends

 @example
 ```ts
 const ends = endsOfARange('v1...fix/a',);
 ```
 */
function endsOfARange(range: string,): {
  readonly left: string;
  readonly right: string;
  readonly fromWhereTheyParted: boolean;
} {
  /**
   Where the dots begin. No name of a commit holds two dots in a row.
   */
  const dots = range.indexOf('..',);
  if (dots === (-1)) {
    throw new ReviewGitError(
      `the range ${range} names no two ends: give it as <from>..<to> or <from>...<to>, because git compares a single commit with the working tree`,
    );
  }
  /**
   Whether a third dot follows.
   */
  const fromWhereTheyParted = range.charAt(dots + '..'.length,) === '.';
  /**
   How long the dots between the two ends are.
   */
  const dotsLength = (fromWhereTheyParted ? '...' : '..').length;
  return {
    left: range.slice(
      0,
      dots,
    )
      || 'HEAD',
    right: range.slice(dots + dotsLength,) || 'HEAD',
    fromWhereTheyParted,
  };
}

/**
 Asks git what one range spans.

 @param git - how one git question is run

 @param checkoutFolder - the checkout the range is read from

 @param range - what changed, as `git diff` takes it

 @param source - the folder whose changes are reviewed

 @returns the range's ends, commits and files

 @throws ReviewGitError when the range names no two ends, or git did not answer with a success

 @example
 ```ts
 const span = await spanOfARange({ git, checkoutFolder: '/repo', range: 'v1...fix/a', source: 'package/a/src', },);
 ```
 */
export async function spanOfARange({
  git,
  checkoutFolder,
  range,
  source,
}: {
  readonly git: GitQuestion;
  readonly checkoutFolder: string;
  readonly range: string;
  readonly source: string;
}): Promise<SpanOfARange> {
  /**
   The two ends, and where the diff starts from.
   */
  const ends = endsOfARange(range,);

  /**
   Asks git in the checkout.

   @param words - git's words

   @returns what git printed, without the space around it
   */
  async function ask(words: readonly string[],): Promise<string> {
    return (await outputOfGit({
      git,
      checkoutFolder,
      words,
    },)).trim();
  }

  /**
   The commit the first end names.
   */
  const start = await ask([
    'rev-parse',
    '--verify',
    `${ends.left}^{commit}`,
  ],);
  /**
   The commit the second end names.
   */
  const to = await ask([
    'rev-parse',
    '--verify',
    `${ends.right}^{commit}`,
  ],);
  /**
   The files of the diff, each name ended by a zero byte; deleted and renamed files are among them.
   */
  const names = await outputOfGit({
    git,
    checkoutFolder,
    words: [
      'diff',
      '--name-only',
      '-z',
      range,
      '--',
      source,
    ],
  },);
  /**
   How many commits the second end holds that the first does not.
   */
  const commits = await ask([
    'rev-list',
    '--count',
    `${start}..${to}`,
  ],);
  return {
    range,
    from: ends.fromWhereTheyParted
      ? await ask([
        'merge-base',
        start,
        to,
      ],)
      : start,
    to,
    commits: Number(commits,),
    files: names.split('\0',)
      .filter(function isPath(name,) {
        return name !== '';
      },)
      .length,
  };
}
