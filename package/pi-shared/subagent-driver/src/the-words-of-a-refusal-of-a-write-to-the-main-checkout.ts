/**
 The words a refused write to the main checkout answers with.

 One sentence, built here and nowhere else, so a person who meets a refusal reads one shape whether the call was an `edit`, a `write`
 or a shell command: the path the call named, that it is the main checkout's copy, the worktree's copy of the same path, that reading
 the main checkout stays allowed, and that nothing was written.

 @module
 */

import type { MainCheckoutGuard, } from './main-checkout-guard-of-a-run.ts';

//region Types

/**
 The folders a refusal names: the main checkout the call may not change, and the worktree this run changes instead.
 */
type TheFoldersARefusalNames = Extract<MainCheckoutGuard, { readonly armed: true }>;

/**
 What one refusal's sentence says the call was.
 */
type ARefusalSentence = {
  /**
   The words that name the path, as in `The edit call's path`: the subject the sentence carries before the quoted path.
   */
  readonly subject: string;

  /**
   The path the call named, so a reader sees the spelling the call used.
   */
  readonly given: string;

  /**
   What the reader is told to do instead, as in `edit that copy instead`.
   */
  readonly advice: string;
};

//endregion Types

//region The sentence

/**
 Builds the one sentence every refusal of a write to the main checkout answers with.

 @param subject - the words naming the path, as `The edit call's path`
 
 @param given - the path as the call gave it

 @param guard - the folders this run may not change

 @param copy - the worktree's copy of the same path

 @param advice - what the reader is told to do instead

 @returns the refusal's words

 @example
 ```ts
 const words = theRefusalSentence({ subject: "The write call's path", given: '/repo/a.ts', guard, copy: '/repo/pi-a/a.ts', advice: 'write that copy instead', });
 ```
 */
function theRefusalSentence({
  subject,
  given,
  guard,
  copy,
  advice,
}: ARefusalSentence & {
  readonly guard: TheFoldersARefusalNames;
  readonly copy: string;
},): string {
  return `this run may not change the main checkout. ${subject} "${given}" is the main checkout's copy of that path, under ${guard.mainCheckout}. This run works in the worktree ${guard.worktree}, so the worktree's copy of the same path is ${copy}: ${advice}. Reading the main checkout's copy of a path stays allowed. Nothing was written.`;
}

/**
 The words a refused `edit` or `write` call answers with: the path as the call gave it, that it is the main checkout's copy, the
 worktree's copy of the same path, and that reading the main checkout stays allowed.

 @param toolName - the tool the model asked for

 @param given - the path as the call gave it

 @param guard - the guard of this run

 @param copy - the worktree's copy of the same path

 @returns the refusal's words

 @example
 ```ts
 const words = refusalWords({ toolName: 'edit', given: '/repo/a.ts', guard, copy: '/repo/pi-a/a.ts', });
 ```
 */
export function refusalWords({
  toolName,
  given,
  guard,
  copy,
}: {
  readonly toolName: string;
  readonly given: string;
  readonly guard: TheFoldersARefusalNames;
  readonly copy: string;
},): string {
  return theRefusalSentence({
    subject: `The ${toolName} call's path`,
    given,
    guard,
    copy,
    advice: `${toolName} that copy instead`,
  },);
}

/**
 The words a refused shell command answers with: the path the command writes, that it is the main checkout's copy, the worktree's copy
 of the same path, and that reading the main checkout stays allowed.

 The advice names the copy rather than the command: a shell command that writes the main checkout may have done other work in the same
 line, so what a reader rewrites is the write and not the whole line.

 @param given - the path the command writes, as the analyzer reports the word

 @param guard - the guard of this run

 @param copy - the worktree's copy of the same path

 @returns the refusal's words

 @example
 ```ts
 const words = refusalWordsForAShellCommand({ given: '/repo/a.ts', guard, copy: '/repo/pi-a/a.ts', });
 ```
 */
export function refusalWordsForAShellCommand({
  given,
  guard,
  copy,
}: {
  readonly given: string;
  readonly guard: TheFoldersARefusalNames;
  readonly copy: string;
},): string {
  return theRefusalSentence({
    subject: 'The path this shell command writes',
    given,
    guard,
    copy,
    advice: 'write that copy instead',
  },);
}

//endregion The sentence
