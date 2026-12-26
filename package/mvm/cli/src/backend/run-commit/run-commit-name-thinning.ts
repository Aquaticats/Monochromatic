/**
 Branch kind, package scope and small words left out of worktree words.

 @module
 */

import { stat, } from 'node:fs/promises';
import { basename, } from 'node:path';

import { gitQueryOf, } from './commit-git-query.ts';
import { nameLimitsOfProvider, } from './place-name-limits.ts';
import {
  normaliseRunCommitPrefix,
  templateNameFor,
  wordsOf,
  worktreeDigestOf,
} from './run-commit-name-words.ts';


/**
 Branch kinds that say nothing about the work.
 */
const BRANCH_KIND_WORDS: ReadonlySet<string> = new Set([
  'build',
  'chore',
  'ci',
  'docs',
  'feat',
  'feature',
  'fix',
  'perf',
  'refactor',
  'style',
  'test',
]);

/**
 Small words that say nothing about the work.
 */
const SMALL_WORDS: ReadonlySet<string> = new Set([
  'a',
  'an',
  'and',
  'are',
  'as',
  'at',
  'by',
  'for',
  'in',
  'is',
  'its',
  'of',
  'on',
  'that',
  'the',
  'to',
  'with',
]);

/**
 Whether a directory entry names a folder under .

 @param parent - folder that may hold it

 @param name - folder name to look for

 @returns whether  is a directory
 */
async function isPackageFolderNamed({
  name,
  parent,
}: {
  readonly name: string;
  readonly parent: string;
},): Promise<boolean> {
  try {
    return (await stat(`${parent}/${name}`,)).isDirectory();
  }
  catch (error: unknown) {
    if (Error.isError(error,))
      return false;
    throw error;
  }
}

/**
 Drops the leading branch kind, the package scope that follows it when more
 words follow, and small words.

 @param top - worktree top-level folder, whose  folder names the scopes

 @param tokens - folded worktree words

 @returns the remaining words, or the original tokens when all were dropped
 */
async function thinnedTokensOf({
  tokens,
  top,
}: {
  readonly tokens: readonly string[];
  readonly top: string;
},): Promise<string> {
  /**
   Tokens after the leading branch kind, when it has one.
   */
  const afterKind = (tokens.length > 0) && BRANCH_KIND_WORDS.has(tokens[0] ?? '')
    ? tokens.slice(1,)
    : tokens;
  /**
   Scope words: the leading tokens that name folders under `package/`, walked
   one folder depth per token.
   */
  const scope: string[] = [];
  /**
   Current folder under `package/` the walk stands in.
   */
  const walk = { folder: `${top}/package`, };
  for (let index = 0; index < afterKind.length;) {
    /**
     Words of the shortest folder under the current one, or none.
     */
    let matched: readonly string[] = [];
    for (let width = 1; (index + width) <= afterKind.length; width++) {
      // oxlint-disable-next-line no-await-in-loop -- one folder depth per word of the scope
      if (await isPackageFolderNamed({
        name: afterKind.slice(
          index,
          index + width,
        )
          .join('-',),
        parent: walk.folder,
      },))
        matched = afterKind.slice(
          index,
          index + width,
        );
      else continue;
      break;
    }
    if (matched.length === 0)
      break;
    scope.push(...matched,);
    walk.folder = `${walk.folder}/${matched.join('-',)}`;
    index += matched.length;
  }
  /**
   Whether words follow the scope, so the scope is dropped.
   */
  const scopeIsPrefix = (scope.length > 0) && (afterKind.length > scope.length);
  /**
   Tokens with the scope removed.
   */
  const withoutScope = scopeIsPrefix ? afterKind.slice(scope.length,) : afterKind;
  /**
   Tokens left after kind, scope and small words.
   */
  const kept = withoutScope.filter(function isMeaningful(token,) {
    return (!SMALL_WORDS.has(token,)) && (!BRANCH_KIND_WORDS.has(token,));
  },);
  return (kept.length > 0) ? kept.join('-',) : tokens.join('-',);
}

/**
 Reads the worktree's words: the branch's words when a branch names one, else
 the folder's own name, with the branch kind, package scope and small words
 left out.

 @param root - any directory inside the worktree

 @param prefix - optional caller words, which come first and are not thinned

 @returns folded words separated by hyphens

 @throws Error when Git cannot name the worktree

 @example
 
 */
export async function runCommitWordsOf({
  root,
  prefix,
}: {
  readonly root: string;
  readonly prefix?: string;
},): Promise<string> {
  if (prefix !== undefined)
    return normaliseRunCommitPrefix(prefix,)
      .slice(
      0,
      -1,
      );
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
   Branch name Git answered, empty when detached or unreadable.
   */
  const branchAnswer = await gitQueryOf({
    args: [
      'rev-parse',
      '--abbrev-ref',
      'HEAD',
    ],
    root,
  },);
  /**
   Branch name the query printed, empty when it failed.
   */
  const branch = (branchAnswer.status === 0) ? branchAnswer.stdout
    .trim() : '';
  /**
   Source text: the branch when it names one, else the folder's own name.
   */
  const source = ((branch === '') || (branch === 'HEAD')
    || (branch === 'main')
    || (branch === 'master'))
    ? basename(top,)
    : branch;
  /**
   Folded tokens of the source.
   */
  const folded = wordsOf(source,);
  /**
   Folded tokens of the folder, used when the branch folds away to nothing.
   */
  const fallback = wordsOf(basename(top,),);
  /**
   Folded tokens used for thinning.
   */
  const tokens = (folded !== '') ? folded.split('-',) : fallback.split('-',);
  if (tokens[0] === '')
    return 'run';
  return await thinnedTokensOf({
    tokens,
    top,
  },);
}

//region Template name at one place

/**
 One worktree's template name at one provider place.

 @param root - any directory inside the worktree

 @param provider - provider word

 @param prefix - optional caller words

 @returns the template name for that place

 @throws Error when Git cannot name the worktree or a prefix folds away to nothing

 @example
 
 */
export async function worktreeTemplateNameForPlaceOf({
  prefix,
  provider,
  root,
}: {
  readonly prefix?: string;
  readonly provider: string;
  readonly root: string;
},): Promise<string> {
  /**
   Folded words of the worktree or the caller.
   */
  const words = await runCommitWordsOf({
    root,
    ...(prefix === undefined ? {} : { prefix, }),
  },);
  /**
   Digest keeping worktrees apart.
   */
  const digest = await worktreeDigestOf({ root, },);
  return templateNameFor({
    digest,
    limits: nameLimitsOfProvider(provider,),
    words,
  },);
}

//endregion Template name at one place
