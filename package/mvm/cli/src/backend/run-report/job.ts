/**
 Naming the job a run report belongs to: its repository, the package folder the
 caller stood in, and the command with full commit hashes and temporary machine
 names replaced by placeholders, so runs of the same job share one record file.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  basename,
  relative,
  resolve,
} from 'node:path';

import { folderGitReadsRunIn, } from '../../folder-git-reads-run-in.ts';
import { gitQueryOf, } from '../run-commit/commit-git-query.ts';
import { anonymousRemoteUrlOf, } from '../run-commit/commit-remote.ts';

//region Constants

/**
 Length of the hexadecimal commit identity a record's job keeps.
 */
const JOB_HASH_HEX_LENGTH = 16;

/**
 Shortest commit hash prefix treated as a commit named in a command.
 */
const SHORT_COMMIT_PREFIX_LENGTH = 7;

/**
 Longest commit hash prefix tried before only the full hash is replaced.
 */
const LONG_COMMIT_PREFIX_LENGTH = 12;

/**
 Digits in a full Git object hash, both SHA-1 and SHA-256 forms.
 */
const FULL_COMMIT_HASH_MIN_LENGTH = 40;

/**
 Longest Git object hash spelling treated as a full commit hash.
 */
const FULL_COMMIT_HASH_MAX_LENGTH = 64;

/**
 Placeholder a normalized command carries where a commit hash stood.
 */
export const COMMIT_PLACEHOLDER = '<commit>';

/**
 Placeholder a normalized command carries where a temporary machine name stood.
 */
export const MACHINE_PLACEHOLDER = '<machine>';

//endregion Constants

//region Shapes

/**
 Identity of one job a run belongs to.
 */
export type RunJob = {
  /**
   Repository the job runs in: its anonymous remote URL when known, else the
   checkout folder's name.
   */
  readonly repository: string;
  /**
   Folder of the package relative to the checkout top, `.` at the top.
   */
  readonly packageFolder: string;
  /**
   Command line with commit hashes and temporary machine names removed.
   */
  readonly command: string;
};

//endregion Shapes

//region Normalizing the command

/**
 Escapes one literal for use inside a regular expression.

 @param literal - text to escape

 @returns text with every regex metacharacter escaped

 @example
 ```ts
 regexEscaped('a.b'); // 'a\.b'
 ```
 */
function regexEscaped(literal: string,): string {
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- escaping every regex metacharacter needs the character class; one scan over the short token
  return literal.replaceAll(
    /[.*+?^${}()|[\]\\]/gu,
    String.raw`\$&`,
  );
}

/**
 Replaces every whole-token occurrence of one literal with a placeholder.

 @param placeholder - text to put where the token stood

 @param text - text to change

 @param token - literal token to replace

 @returns changed text

 @example
 ```ts
 replaceToken({ placeholder: '<machine>', text: 'mvm-wt-1', token: 'wt-1' });
 ```
 */
function replaceToken({
  placeholder,
  text,
  token,
}: {
  readonly placeholder: string;
  readonly text: string;
  readonly token: string;
},): string {
  if (token === '')
    return text;
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- whole-token matching needs lookaround boundaries; the token length bounds one linear scan
  return text.replaceAll(
    new RegExp(
      `(?<![A-Za-z0-9_-])${regexEscaped(token)}(?![A-Za-z0-9_-])`,
      'gu',
    ),
    placeholder,
  );
}

/**
 Removes commit hashes and temporary machine names from a command line.

 @param words - command words as the caller typed them

 @param commit - full commit the run checked out, when it named one

 @param temporaryNames - ephemeral names the run generated or knows, if any

 @returns the normalized command text

 @example
 ```ts
 normalisedCommand({ commit: 'a'.repeat(40), temporaryNames: ['wt-e1a2b3c4'], words: ['git', 'show', 'a'.repeat(40)] });
 // 'git show <commit>'
 ```
 */
export function normalisedCommand({
  commit,
  temporaryNames = [],
  words,
}: {
  readonly commit?: string;
  readonly temporaryNames?: readonly string[];
  readonly words: readonly string[];
},): string {
  /**
   Command words joined with single spaces before normalization.
   */
  let text = words.join(' ',);
  if ((commit !== undefined) && (commit.length >= SHORT_COMMIT_PREFIX_LENGTH)) {
    /**
     Commit spellings the command may carry: the full hash and its short forms.
     */
    const prefixes = new Set<string>([
      commit,
      ...Array.from(
        {
          length: Math.max(
            0,
            (Math.min(
              LONG_COMMIT_PREFIX_LENGTH,
              commit.length,
            ) - SHORT_COMMIT_PREFIX_LENGTH) + 1,
          ),
        },
        function commitPrefixAt(
          _unused,
          index,
        ): string {
          return commit.slice(
            0,
            SHORT_COMMIT_PREFIX_LENGTH + index,
          );
        },
      ),
    ],);
    for (const prefix of prefixes) {
      text = replaceToken({
        placeholder: COMMIT_PLACEHOLDER,
        text,
        token: prefix,
      },);
    }
  }
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- a whole-token hash of 40 to 64 hex digits needs boundary lookarounds; one bounded scan per command
  text = text.replaceAll(
    new RegExp(
      `(?<![A-Za-z0-9_-])[0-9a-f]{${String(FULL_COMMIT_HASH_MIN_LENGTH,)},${String(FULL_COMMIT_HASH_MAX_LENGTH,)}}(?![A-Za-z0-9_-])`,
      'gu',
    ),
    COMMIT_PLACEHOLDER,
  );
  for (const name of temporaryNames) {
    text = replaceToken({
      placeholder: MACHINE_PLACEHOLDER,
      text,
      token: name,
    },);
    text = replaceToken({
      placeholder: MACHINE_PLACEHOLDER,
      text,
      token: `mvm-${name}`,
    },);
  }
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- generated machine names share a fixed eight-digit suffix pattern; one bounded scan per command
  text = text.replaceAll(
    /\b(?:mvm-)?(?:ephemeral|wt)-[0-9a-f]{8}\b/gu,
    MACHINE_PLACEHOLDER,
  );
  return text;
}

//endregion Normalizing the command

//region Job identity

/**
 Reads the repository identity of one checkout folder.

 @param checkoutTop - checkout top folder

 @param knownRemoteUrl - anonymous remote URL the run already resolved, when it has one

 @returns the repository word a job record carries
 */
async function repositoryNameOf({
  checkoutTop,
  knownRemoteUrl,
}: {
  readonly checkoutTop: string;
  readonly knownRemoteUrl?: string;
},): Promise<string> {
  if ((knownRemoteUrl !== undefined) && (knownRemoteUrl !== ''))
    return knownRemoteUrl;
  /**
   Answer of the configured remote URL read.
   */
  const remote = await gitQueryOf({
    args: [
      'config',
      '--get',
      'remote.origin.url',
    ],
    root: checkoutTop,
  },);
  if (remote.status === 0) {
    /**
     Anonymous form of the configured remote URL.
     */
    const anonymous = anonymousRemoteUrlOf(remote.stdout
      .trim(),);
    if (anonymous.kind === 'anonymous')
      return anonymous.url;
  }
  return basename(checkoutTop,);
}

/**
 Derives the job identity of one run from its working folder and command.

 @param cwd - folder the command was started in

 @param words - command words

 @param commit - known full commit hash, when the run has one

 @param knownRemoteUrl - known anonymous remote URL, when the run resolved one

 @param temporaryNames - temporary machine names the run generated

 @returns the job identity

 @example
 ```ts
 const job = await jobOfRun({ cwd: process.cwd(), words: ['uname'] });
 ```
 */
export async function jobOfRun({
  cwd,
  temporaryNames,
  words,
  commit,
  knownRemoteUrl,
}: {
  readonly cwd: string;
  readonly temporaryNames?: readonly string[];
  readonly words: readonly string[];
  readonly commit?: string;
  readonly knownRemoteUrl?: string;
},): Promise<RunJob> {
  /**
   Checkout top folder the command stands in.
   */
  const checkoutTop = await folderGitReadsRunIn({ folder: cwd, },);
  /**
   Resolved working folder the package folder is measured from.
   */
  const resolvedCwd = resolve(cwd,);
  /**
   Package folder relative to the checkout top, `.` at the top itself.
   */
  const relativeFolder = relative(
    checkoutTop,
    resolvedCwd,
  );
  return {
    command: normalisedCommand({
      ...(commit === undefined ? {} : { commit, }),
      ...(temporaryNames === undefined ? {} : { temporaryNames, }),
      words,
    }),
    packageFolder: (relativeFolder === '') ? '.' : relativeFolder,
    repository: await repositoryNameOf({
      checkoutTop,
      ...(knownRemoteUrl === undefined ? {} : { knownRemoteUrl, }),
    },),
  };
}

/**
 Stable file key of one job, derived from its repository, package folder and
 normalized command.

 @param job - job identity

 @returns lowercase hexadecimal key

 @example
 ```ts
 const key = jobKeyOf({ command: 'uname', packageFolder: '.', repository: 'https://example.invalid/owner/repo.git' });
 ```
 */
export function jobKeyOf(job: RunJob,): string {
  return createHash('sha256',)
    .update(JSON.stringify([
      job.repository,
      job.packageFolder,
      job.command,
    ],),)
    .digest('hex',)
    .slice(
    0,
    JOB_HASH_HEX_LENGTH,
    );
}

//endregion Job identity
