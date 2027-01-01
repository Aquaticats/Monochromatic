/**
 Fetching a branch of origin for the dispatch of a named commit, which does not ask how the local branch stands.

 @module
 */

import { formatCommandLine, } from './command-line.ts';
import {
  buildDefaultBranchCall,
  buildFetchCall,
  type ContainmentRunner,
  type OriginContainment,
  parseDefaultBranch,
  uncheckedVerdict,
} from './origin-containment.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';

/**
 A branch that was fetched, or why it was not.
 */
export type FetchedBranch = Exclude<OriginContainment, { readonly kind: 'lacking'; }>;

/**
 Ask origin which branch is its default.

 @param root - absolute repository root

 @param step - prints a call and runs it

 @returns the branch, or the verdict that says why it is unknown
 */
async function defaultBranchOf({
  root,
  step,
}: {
  readonly root: string;
  readonly step: (call: ProgramCall,) => Promise<ProgramResult>;
},): Promise<FetchedBranch> {
  /**
   The call that names the default branch.
   */
  const call = buildDefaultBranchCall(root,);
  /**
   How it ended.
   */
  const result = await step(call,);
  if (result.status !== 0)
    return uncheckedVerdict({
      call,
      result,
    },);
  /**
   The default branch, when origin named one.
   */
  const named = parseDefaultBranch(result.stdout,);
  return named.found
    ? {
      kind: 'contained',
      branch: named.value,
    }
    : {
      kind: 'unchecked',
      command: formatCommandLine(call,),
      reason: named.reason,
    };
}

/**
 Fetch a branch of origin, or origin's default branch: a release of a named commit does not publish what the local branch
 holds.

 @param root - absolute repository root, where `git` runs

 @param branch - branch to fetch; absent to fetch origin's default branch

 @param run - runs a program call and reports its status and output

 @param print - prints one line

 @returns the branch fetched, or the verdict that says why it could not be

 @example
 ```ts
 await fetchOriginBranch({ root: '/repo', run, print: console.log });
 ```
 */
export async function fetchOriginBranch({
  root,
  branch,
  run,
  print,
}: {
  readonly root: string;
  readonly branch?: string;
  readonly run: ContainmentRunner;
  readonly print: (line: string,) => void;
},): Promise<FetchedBranch> {
  /**
   Print a call, then run it.

   @param call - the call

   @returns how it ended
   */
  async function step(call: ProgramCall,): Promise<ProgramResult> {
    print(`$ ${formatCommandLine(call,)}`,);
    return await run(call,);
  }

  /**
   The branch to fetch.
   */
  const target: FetchedBranch = branch === undefined
    ? await defaultBranchOf({
      root,
      step,
    },)
    : {
      kind: 'contained',
      branch,
    };
  if (target.kind !== 'contained')
    return target;
  /**
   The call that refreshes the remote-tracking copy of the branch.
   */
  const fetchCall = buildFetchCall({
    root,
    branch: target.branch,
  },);
  /**
   How the fetch ended.
   */
  const fetchResult = await step(fetchCall,);
  return fetchResult.status === 0
    ? target
    : uncheckedVerdict({
      call: fetchCall,
      result: fetchResult,
    },);
}
