/**
 Naming of the machines, templates and disks a `run-commit` makes: words from
 the worktree's folder (or branch) or from the caller's `--prefix`, cut at a
 word boundary, plus a short hash or random part that keeps runs apart.

 Provider name rules, read from their documentation:

 - Beam machine and template names: at most 24 lowercase letters, digits and
   hyphens for the full machine name including `mvm-`, starting and ending
   with a letter or digit (`https://docs.beam.cloud/v2/vm/configuration`, read
   on 2026-12-23).
 - Google Compute Engine instance and disk names: at most 63 lowercase
   letters, digits and hyphens for `mvm-<name>`, starting with a letter and
   ending with a letter or digit
   (`https://cloud.google.com/compute/docs/instances/naming-rules`, read on
   2026-12-25); disks use the same rule.
 - AWS names: lowercase letters, digits and hyphens, at most 51 characters
   after `mvm-` (`AWS_MAX_NAME_LENGTH`, `../aws/machine-settings.ts`).
 - Labels on Google Cloud machines and disks: lowercase letters, digits,
   underscores and hyphens, at most 63 characters, starting with a lowercase
   letter (`https://cloud.google.com/docs/labeling-resources`, read on
   2026-12-25).

 The name never contains an account name, a folder path, an address or an
 e-mail address: only words derived from the folder's own name or the branch.

 @module
 */

import {
  createHash,
  randomBytes,
} from 'node:crypto';
import { realpath, } from 'node:fs/promises';
import { basename, } from 'node:path';

import { gitQueryOf, } from './commit-git-query.ts';
import {
  cutAtAWord,
  normaliseRunCommitPrefix,
  wordsOf,
} from './run-commit-name-words.ts';

export { normaliseRunCommitPrefix, } from './run-commit-name-words.ts';

//region Constants

/**
 Prefix the default name carries when the caller names none and the worktree
 yields no usable word. Kept from older mvm so an old name is still recognised.
 */
export const DEFAULT_RUN_COMMIT_PREFIX = 'wt-';

/**
 Longest template name after `mvm-`: Beam allows 24 lowercase letters, digits
 and hyphens for the full name, and mvm validates the template name with
 `mvm-` in front, so 20 keeps it valid
 (`https://docs.beam.cloud/v2/vm/configuration`).
 */
export const TEMPLATE_NAME_MAX_CHARS = 20;

/**
 Longest machine name before mvm's own `mvm-` prefix: Beam allows 24
 lowercase letters, digits and hyphens for the full name including `mvm-`
 (`https://docs.beam.cloud/v2/vm/configuration`, read on 2026-12-23), the
 tightest of the providers, so 20 keeps every provider valid.
 */
export const MACHINE_NAME_MAX_CHARS = 20;

/**
 Hexadecimal characters kept from the SHA-256 digest of the worktree path.
 */
const WORKTREE_HASH_HEX_LENGTH = 12;

/**
 Hexadecimal characters of the worktree digest a derived template name carries.
 */
const TEMPLATE_HASH_HEX_LENGTH = 8;

/**
 Random bytes in the suffix of one ephemeral run-commit machine name.
 */
const EPHEMERAL_NAME_RANDOM_BYTES = 4;

/**
 Letters a machine name's random part starts with, so a derived word never runs
 into the random digits.
 */
const EPHEMERAL_NAME_MARKER = 'e';

//endregion Constants

//region Prefix and name

/**
 The worktree's folder name, or its branch when the folder name folds away to
 nothing (a non-ASCII or punctuation-only folder).

 @param root - directory inside the worktree

 @param top - worktree top-level folder Git printed

 @returns folded words, or empty when neither yields one

 @throws Error when Git cannot name the worktree or its branch
 */
async function worktreeWordsOf({
  root,
  top,
}: {
  readonly root: string;
  readonly top: string;
},): Promise<string> {
  /**
   Folded words of the worktree folder's own name, never its path.
   */
  const folderWords = wordsOf(basename(top,),);
  if (folderWords !== '')
    return folderWords;
  /**
   Branch name Git answered.
   */
  const branch = await gitQueryOf({
    args: [
      'rev-parse',
      '--abbrev-ref',
      'HEAD',
    ],
    root,
  },);
  if (branch.status !== 0)
    return '';
  return wordsOf(branch.stdout
    .trim(),);
}

/**
 The words a derived template name carries before its last hyphen and digest.

 @param templateName - template name

 @returns words before the digest, empty when the name has no digest part

 @example
 ```ts
 worktreeWordsOfTemplateName('fix-lint-0123abcd'); // 'fix-lint'
 ```
 */
export function worktreeWordsOfTemplateName(templateName: string,): string {
  /**
   Where the digest part starts.
   */
  const markerAt = templateName.lastIndexOf('-',);
  return (markerAt <= 0) ? '' : templateName.slice(
    0,
    markerAt,
  );
}

/**
 The ephemeral machine name one run uses: the caller's folded words or the
 worktree's, cut at a word boundary to fit the provider limit, then a marker
 and eight random hexadecimal digits.

 @param prefix - optional caller words, defaulting to the worktree's words

 @param worktreeWords - folded words of the worktree, used when no prefix is given

 @returns a valid lowercase DNS-label machine name without mvm's prefix

 @throws Error when a given prefix folds away to nothing

 @example
 ```ts
 ephemeralRunCommitMachineNameOf({ prefix: 'qd' }); // 'qd-e1a2b3c4'
 ```
 */
export function ephemeralRunCommitMachineNameOf({
  prefix,
  worktreeWords = '',
}: {
  readonly prefix?: string;
  readonly worktreeWords?: string;
} = {},): string {
  /**
   Random hexadecimal suffix, keeping concurrent runs apart.
   */
  const suffix = randomBytes(EPHEMERAL_NAME_RANDOM_BYTES,)
    .toString('hex',);
  /**
   Folded words without the trailing hyphen.
   */
  const given = (prefix === undefined)
    ? ''
    : normaliseRunCommitPrefix(prefix,)
      .slice(
      0,
      -1,
      );
  /**
   Words used before the random part.
   */
  const words = (given === '')
    ? ((worktreeWords === '') ? DEFAULT_RUN_COMMIT_PREFIX.slice(
      0,
      -1,
    ) : worktreeWords)
    : given;
  /**
   Most characters the words may take beside the marker, hyphen and eight random digits.
   */
  const budget = (MACHINE_NAME_MAX_CHARS - EPHEMERAL_NAME_MARKER.length) - 1
    - (EPHEMERAL_NAME_RANDOM_BYTES * 2);
  /**
   Words cut at a word boundary to the budget.
   */
  const head = cutAtAWord({
    budget,
    words,
  },);
  return `${(head === '') ? 'run' : head}-${EPHEMERAL_NAME_MARKER}${suffix}`;
}

/**
 The worktree template name derived from its folder or branch words plus the
 worktree path's digest, so the same worktree finds its warm template again and
 another worktree never does.

 @param root - any directory inside the worktree

 @param prefix - optional caller words; a two-letter prefix keeps the old shape of that round

 @returns a valid lowercase DNS-label name within Beam's template limit

 @throws Error when Git cannot name the worktree or a given prefix folds away to nothing

 @example
 ```ts
 await worktreeMachineNameOf({ root: '/work', prefix: 'qd' }); // 'qd-01234567'
 ```
 */
export async function worktreeMachineNameOf({
  root,
  prefix,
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
   Digest whose leading characters keep two worktrees apart.
   */
  const digest = createHash('sha256',)
    .update(canonical,)
    .digest('hex',)
    .slice(
    0,
    TEMPLATE_HASH_HEX_LENGTH,
    );
  /**
   Folded words the name carries: the caller's when given, else the worktree's.
   */
  const given = (prefix === undefined)
    ? ''
    : normaliseRunCommitPrefix(prefix,)
      .slice(
      0,
      -1,
      );
  /**
   Folded worktree words, read only when the caller gave none.
   */
  const worktreeWords = (given === '')
    ? await worktreeWordsOf({
      root,
      top,
    },)
    : '';
  /**
   Words before the digest.
   */
  const words = (given === '')
    ? ((worktreeWords === '') ? DEFAULT_RUN_COMMIT_PREFIX.slice(
      0,
      -1,
    ) : worktreeWords)
    : given;
  /**
   Most characters the words may take beside the hyphen and digest.
   */
  const budget = (TEMPLATE_NAME_MAX_CHARS - TEMPLATE_HASH_HEX_LENGTH) - 1;
  /**
   Words cut at a word boundary to the budget.
   */
  const head = cutAtAWord({
    budget,
    words,
  },);
  return `${(head === '') ? 'run' : head}-${digest}`;
}

/**
 The name an older mvm gives this worktree's template: `wt-` and twelve digest
 characters, or a round's two lowercase letters and a hyphen before them. A
 newer mvm looks this name up so a warm template made yesterday is still found.

 @param root - any directory inside the worktree

 @param prefix - optional two-letter prefix

 @returns the legacy template name

 @throws Error when Git cannot name the worktree or the prefix is invalid

 @example
 ```ts
 await legacyWorktreeMachineNameOf({ root: '/work' }); // 'wt-0123456789ab'
 ```
 */
export async function legacyWorktreeMachineNameOf({
  root,
  prefix,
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
  /**
   Legacy prefix: the old `wt-`, or a two-letter round's letters and hyphen.
   */
  const legacyPrefix = (prefix === undefined)
    ? DEFAULT_RUN_COMMIT_PREFIX
    : normaliseRunCommitPrefix(prefix,);
  return `${legacyPrefix}${digest}`;
}

//endregion Prefix and name
