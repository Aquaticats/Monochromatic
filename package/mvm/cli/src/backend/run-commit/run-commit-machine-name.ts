/**
 The template name a run without `--name` uses: a stable hash of the worktree's
 canonical path, so the same worktree finds its warm template again and another
 worktree never does, while the name shows no account or folder path.

 @module
 */

import {
  createHash,
  randomBytes,
} from 'node:crypto';
import { realpath, } from 'node:fs/promises';

import { gitQueryOf, } from './commit-git-query.ts';

//region Constants

/**
 Prefix the default name carries when the caller names none.
 */
export const DEFAULT_RUN_COMMIT_PREFIX = 'wt-';

/**
 Hexadecimal characters kept from the SHA-256 digest of the worktree path.

 Twelve hexadecimal characters keep a generated name short and the chance of
 two worktrees sharing one negligible for dozens of callers, without spelling
 any provider's name-length limit here.
 */
const WORKTREE_HASH_HEX_LENGTH = 12;

/**
 Random bytes in the suffix of one ephemeral run-commit machine name.
 */
const EPHEMERAL_NAME_RANDOM_BYTES = 4;

//endregion Constants

//region Prefix and name

/**
 Normalises a two-letter machine-name prefix, with or without its hyphen.

 @param prefix - two lowercase ASCII letters, optionally followed by a hyphen

 @returns the prefix with its hyphen

 @throws Error when the text is not exactly two lowercase letters

 @example
 ```ts
 normaliseRunCommitPrefix('qd'); // 'qd-'
 normaliseRunCommitPrefix('qd-'); // 'qd-'
 ```
 */
export function normaliseRunCommitPrefix(prefix: string,): string {
  /**
   Prefix without a trailing hyphen.
   */
  const letters = prefix.endsWith('-',)
    ? prefix.slice(
      0,
      -1,
    )
    : prefix;
  if (letters.length !== 2)
    throw new Error(`run-commit --prefix needs exactly two lowercase letters, and '${prefix}' is not one`,);
  for (const character of letters) {
    if ((character < 'a') || (character > 'z'))
      throw new Error(`run-commit --prefix needs exactly two lowercase letters, and '${prefix}' is not one`,);
  }
  return `${letters}-`;
}

/**
 The ephemeral machine name one run uses, under the caller's two-letter prefix.

 @param prefix - optional two-letter prefix, defaulting to `wt`

 @returns a lowercase DNS-label name ending in a random suffix

 @throws Error when the prefix is not exactly two lowercase letters

 @example
 ```ts
 ephemeralRunCommitMachineNameOf({ prefix: 'qd' }); // 'qd-e1a2b3c4'
 ```
 */
export function ephemeralRunCommitMachineNameOf({
  prefix = DEFAULT_RUN_COMMIT_PREFIX,
}: {
  readonly prefix?: string;
} = {},): string {
  /**
   Random hexadecimal suffix, keeping concurrent runs apart.
   */
  const suffix = randomBytes(EPHEMERAL_NAME_RANDOM_BYTES,)
    .toString('hex',);
  return `${normaliseRunCommitPrefix(prefix,)}e${suffix}`;
}

/**
 The template name derived from one worktree's canonical path, used for its
 prepared Beam template.

 @param root - any directory inside the worktree

 @param prefix - optional two-letter prefix, defaulting to `wt`

 @returns a lowercase DNS-label name under the machine-name length limit

 @throws Error when Git cannot name the worktree or the prefix is invalid

 @example
 ```ts
 await worktreeMachineNameOf({ root: '/work', prefix: 'qd' }); // 'qd-0123456789ab'
 ```
 */
export async function worktreeMachineNameOf({
  root,
  prefix = DEFAULT_RUN_COMMIT_PREFIX,
}: {
  readonly root: string;
  readonly prefix?: string;
},): Promise<string> {
  /**
   What Git answered for the worktree's top-level folder.
   */
  const answer = await gitQueryOf({
    args: [
      'rev-parse',
      '--show-toplevel',
    ],
    root,
  },);
  /**
   The worktree's top-level folder as Git prints it.
   */
  const top = answer.stdout
    .trim();
  if ((answer.status !== 0) || (top.length === 0))
    throw new Error(`the directory '${root}' is not inside a Git worktree, so run-commit cannot derive a machine name`,);
  /**
   The canonical path of the worktree, so a symlinked spelling maps to the same name.
   */
  const canonical = await realpath(top,);
  /**
   The digest whose first characters name the machine.
   */
  const digest = createHash('sha256',)
    .update(canonical,)
    .digest('hex',)
    .slice(
    0,
    WORKTREE_HASH_HEX_LENGTH,
    );
  return `${normaliseRunCommitPrefix(prefix,)}${digest}`;
}

//endregion Prefix and name
