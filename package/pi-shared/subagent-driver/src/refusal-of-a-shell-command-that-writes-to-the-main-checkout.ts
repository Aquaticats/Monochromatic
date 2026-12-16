/**
 The refusal a shell command meets when it writes a path of the main checkout of the repository a run works in.

 Reading the main checkout with a shell command stays allowed, and so does every path of some worktree of the repository, every path
 outside it, and every command of a session the driver did not start in a worktree. What is refused is one thing: a command that
 writes the checkout itself, whose copy belongs to another session and whose edits block merges for everyone.

 The command's words come from the analyzer this repository ships (`src/paths-a-shell-command-writes.ts`), and each path it writes is
 read the way the `edit` and `write` guard reads a tool call's path: every `..` segment and every symbolic link resolved before the
 folders are compared. The words of the refusal are the ones those two tools answer with
 (`src/the-words-of-a-refusal-of-a-write-to-the-main-checkout.ts`), so a person meets one shape and not two.

 @module
 */

import { homedir, } from 'node:os';
import {
  join,
  relative,
} from 'node:path';
import {
  isAWorktreesOwnPath,
  type MainCheckoutGuard,
} from './main-checkout-guard-of-a-run.ts';
import {
  isInside,
  resolveWithSymbolicLinks,
} from './path-with-symbolic-links-resolved.ts';
import {
  type APathAShellCommandWrites,
  pathsAShellCommandWrites,
} from './paths-a-shell-command-writes.ts';
import { isRecord, } from './read-pi-fields.ts';
import {
  type MainCheckoutRefusal,
  NOT_REFUSED,
} from './refusal-of-a-write-to-the-main-checkout.ts';
import { refusalWordsForAShellCommand, } from './the-words-of-a-refusal-of-a-write-to-the-main-checkout.ts';

//region Sentinels

/**
 What one path a shell command writes comes to when the guard refuses nothing of it: a symbol, because this repository models absence
 with one rather than with a nullish union.
 */
const NO_WRITE_TO_REFUSE: unique symbol = Symbol('pi-shared-subagent-driver/a-shell-command-write-outside-the-main-checkout',);

//endregion Sentinels

//region Types

/**
 What one path a shell command writes comes to, once every symbolic link in it is read.
 */
type AWriteOfTheMainCheckout = {
  /**
   The path as the command spelled it, which the refusal names.
   */
  readonly given: string;

  /**
   The worktree's copy of the same path, which the refusal offers instead.
   */
  readonly copy: string;
};

//endregion Types

//region The decision

/**
 Says whether a path a shell command writes is the main checkout itself or lies inside it.

 `isInside` answers no for the folder itself, which is right for a tool call that names one path and wrong here: a command can name the
 checkout in one word, as `git -C <main checkout> commit` does, and that word changes the checkout as surely as one below it does.

 @param guard - the folders this run may not change

 @param path - a path already resolved through the file system

 @returns whether writing this path writes the main checkout

 @example
 ```ts
 const writes = isTheMainCheckoutItselfOrInside({ guard, path: '/repo', });
 ```
 */
function isTheMainCheckoutItselfOrInside({
  guard,
  path,
}: {
  readonly guard: Extract<MainCheckoutGuard, { readonly armed: true }>;
  readonly path: string;
},): boolean {
  if (path === guard.mainCheckout) {
    return true;
  }
  return isInside({
    folder: guard.mainCheckout,
    path,
  },);
}

/**
 Says whether one path a shell command writes lies in the main checkout and is no worktree's own copy.

 @param written - one path the command writes, with the word that spelled it

 @param guard - the folders this run may not change

 @returns where that write stands, or {@link NO_WRITE_TO_REFUSE} when the guard refuses nothing of it

 @example
 ```ts
 const write = await aWriteOfTheMainCheckout({ written, guard, });
 ```
 */
async function aWriteOfTheMainCheckout({
  written,
  guard,
}: {
  readonly written: APathAShellCommandWrites;
  readonly guard: Extract<MainCheckoutGuard, { readonly armed: true }>;
},): Promise<AWriteOfTheMainCheckout | typeof NO_WRITE_TO_REFUSE> {
  /**
   Where the path points once every `..` segment and every symbolic link is applied.
   */
  const resolved = await resolveWithSymbolicLinks({ path: written.absolute, },);
  /**
   Whether the path is the main checkout or lies inside it at all.
   */
  const inTheMainCheckout = isTheMainCheckoutItselfOrInside({
    guard,
    path: resolved,
  },);
  /**
   Whether the path is some worktree's own copy, which no refusal covers.
   */
  const inAWorktree = isAWorktreesOwnPath({
    guard,
    path: resolved,
  },);
  if ((!inTheMainCheckout) || inAWorktree) {
    return NO_WRITE_TO_REFUSE;
  }
  return {
    given: written.given,
    copy: join(
      guard.worktree,
      relative(
        guard.mainCheckout,
        resolved,
      ),
    ),
  };
}

/**
 Decides whether one shell command writes the main checkout of the repository the run works in.

 @param input - the `bash` call's arguments, of any shape because they come from a model

 @param cwd - the folder the session works in

 @param guard - the guard of this run

 @param home - the home folder a `~` path is read from, which a test names for its own disposable home

 @returns the refusal of the first path in the command that writes the main checkout, or {@link NOT_REFUSED} for every command this
 guard allows

 @example
 ```ts
 const refusal = await refusalOfAShellCommand({ input: { command: 'cp a.ts /repo/b.ts' }, cwd: '/repo/pi-a', guard, });
 ```
 */
export async function refusalOfAShellCommand({
  input,
  cwd,
  guard,
  home = homedir(),
}: {
  readonly input: unknown;
  readonly cwd: string;
  readonly guard: MainCheckoutGuard;
  readonly home?: string;
},): Promise<MainCheckoutRefusal | typeof NOT_REFUSED> {
  if (!guard.armed) {
    return NOT_REFUSED;
  }
  if (!isRecord(input,)) {
    return NOT_REFUSED;
  }
  /**
   The command this call would run.
   */
  const { command, } = input;
  // A call with no command is one Pi's own bash tool refuses, and it names nothing this guard could compare.
  if ((typeof command) !== 'string') {
    return NOT_REFUSED;
  }
  /**
   Every path the command writes, in the order the shell would reach them.
   */
  const writes = pathsAShellCommandWrites({
    command,
    cwd,
    home,
  },);
  /**
   What each of those writes comes to, with every symbolic link read.
   */
  const judged = await Promise.all(writes.map(async function judgeOne(written,) {
    return await aWriteOfTheMainCheckout({
      written,
      guard,
    },);
  },),);
  /**
   The first write of the command that the guard refuses, which is the one the refusal names.
   */
  const refused = judged.find(function isRefused(one,) {
    return one !== NO_WRITE_TO_REFUSE;
  },);
  if (refused === undefined) {
    return NOT_REFUSED;
  }
  return {
    block: true,
    reason: refusalWordsForAShellCommand({
      given: refused.given,
      guard,
      copy: refused.copy,
    },),
  };
}

//endregion The decision
