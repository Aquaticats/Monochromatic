/**
 A program runner that answers from a test's own table and records every call, so a test drives the release programs
 without `git`, `gh`, `curl` or a network. A call no answer covers throws: a program that starts something a test did not
 expect fails that test instead of reading an empty success.

 The answers `gh` gives here are built from `fixture/gh-answers-about-release-branches.json`, which holds what GitHub
 answered on throwaway branches.

 @module
 */

import { maximumShaLength } from './constants.ts';
import captured from './fixture/gh-answers-about-release-branches.json' with { type: 'json' };
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';

/**
 One rule of a stand-in: the words a call starts with, and what it answers.
 */
export type StandInRule = {
  /**
   Words the call's program and arguments, joined by single spaces, must contain.
   */
  readonly when: string;
  /**
   Answers in the order the calls come; the last one repeats.
   */
  readonly answers: readonly ProgramResult[];
};

/**
 A runner with the calls it was asked for.
 */
export type StandInRunner = {
  readonly run: (call: ProgramCall) => Promise<ProgramResult>;
  /**
   Every call as its program and arguments joined by single spaces, in order.
   */
  readonly calls: readonly string[];
};

/**
 A finished call that succeeded.

 @param stdout - what the program printed

 @returns the result

 @example
 ```ts
 succeeded('ok');
 ```
 */
export function succeeded(stdout = ''): ProgramResult {
  return {
    status: 0,
    stdout,
    stderr: '',
  };
}

/**
 A finished `gh api` call that succeeded with a JSON body.

 @param body - value the call printed as JSON

 @returns the result

 @example
 ```ts
 answered({ status: 'ahead' });
 ```
 */
export function answered(body: unknown): ProgramResult {
  return succeeded(JSON.stringify(body));
}

/**
 What `gh api` leaves behind for a reference that does not exist.
 */
export const refNotFound: ProgramResult = {
  status: 1,
  stdout: JSON.stringify(captured.refNotFound),
  stderr: captured.refNotFoundErrorText,
};

/**
 What `gh api` leaves behind for the deletion of a reference that does not exist, which is another status than a read
 of one.
 */
export const deleteOfMissingRef: ProgramResult = {
  status: 1,
  stdout: JSON.stringify(captured.deleteOfMissingRef),
  stderr: captured.deleteOfMissingRefErrorText,
};

/**
 What `gh api` leaves behind for a reference that exists already.
 */
export const refAlreadyExists: ProgramResult = {
  status: 1,
  stdout: JSON.stringify(captured.refAlreadyExists),
  stderr: captured.refAlreadyExistsErrorText,
};

/**
 What `gh api` answers for a branch or tag that points to a commit.

 @param commit - full object name the reference points to

 @returns the result

 @example
 ```ts
 refAt('a'.repeat(40));
 ```
 */
export function refAt(commit: string): ProgramResult {
  return answered({
    object: {
      type: 'commit',
      sha: commit,
    },
  });
}

/**
 What a comparison of two commits answers.

 @param status - how the later commit stands to the earlier one

 @param files - paths the comparison lists

 @returns the result

 @example
 ```ts
 compared({ status: 'ahead', files: ['a'] });
 ```
 */
export function compared({
  status,
  files = [],
}: {
  readonly status: string;
  readonly files?: readonly string[];
}): ProgramResult {
  return answered({
    status,
    files: files.map(function entryOf(filename) {
      return { filename };
    }),
  });
}

/**
 A runner that answers each call by the first rule whose words the call contains.

 @param rules - rules in the order they are tried

 @returns the runner and the calls it saw

 @example
 ```ts
 const { run, calls } = standInRunner([{ when: 'gh api', answers: [succeeded()] }]);
 ```
 */
export function standInRunner(rules: readonly StandInRule[]): StandInRunner {
  /**
   Calls so far.
   */
  const calls: string[] = [];
  /**
   How often each rule has answered.
   */
  const used = new Map<StandInRule, number>();
  return {
    calls,
    run: function run(call: ProgramCall): Promise<ProgramResult> {
      /**
       The call as one line.
       */
      const line = [
        call.program,
        ...call.args,
      ].join(' ');
      calls.push(line);
      /**
       The first rule that covers the call.
       */
      const rule = rules.find(function covers(candidate) {
        return line.includes(candidate.when);
      });
      if (rule === undefined)
        throw new Error(`The stand-in has no answer for: ${line}`);
      /**
       Which of the rule's answers this call gets.
       */
      const turn = used.get(rule) ?? 0;
      used.set(
        rule,
        turn + 1,
      );
      /**
       The answer.
       */
      const answer = rule.answers[Math.min(
        turn,
        rule.answers
          .length
          - 1,
      )];
      if (answer === undefined)
        throw new Error(`The stand-in rule ${rule.when} has no answers.`);
      return Promise.resolve(answer);
    },
  };
}

/**
 Git and GitHub answer a merge of a commit into a branch that goes through: the branch lacks the commit, Git merges the
 two without a conflict, no manifest of the merged tree pins another version, and GitHub makes the tree and a commit it
 signs and moves the branch.

 @param base - branch merged into

 @param baseHead - commit the branch is at

 @returns the rules of one merge

 @example
 ```ts
 mergingRules({ base: 'main', baseHead: 'c'.repeat(40) });
 ```
 */
export function mergingRules({
  base,
  baseHead,
}: {
  readonly base: string;
  readonly baseHead: string;
}): readonly StandInRule[] {
  /**
   Made-up object name of the merged tree.
   */
  const mergedTree = 'e'.repeat(maximumShaLength);
  return [
    {
      when: `git/ref/heads/${base}`,
      answers: [refAt(baseHead)],
    },
    {
      when: '/compare/',
      answers: [compared({
        status: 'diverged',
        files: [],
      })],
    },
    {
      when: 'git fetch',
      answers: [succeeded()],
    },
    {
      when: 'git merge-tree',
      answers: [succeeded(`${mergedTree}\n`)],
    },
    {
      when: 'git grep',
      answers: [{
        status: 1,
        stdout: '',
        stderr: '',
      }],
    },
    {
      when: 'git rev-parse',
      answers: [succeeded(`${'f'.repeat(maximumShaLength)}\n`)],
    },
    {
      when: 'git diff-tree',
      answers: [succeeded()],
    },
    {
      when: '/git/trees ',
      answers: [answered({ sha: mergedTree })],
    },
    {
      when: '/git/commits ',
      answers: [answered(captured.commitByJobToken)],
    },
    {
      when: '--method=PATCH',
      answers: [succeeded(JSON.stringify(captured.refUpdated))],
    },
  ];
}
