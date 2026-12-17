/**
 Reading the anonymous remote URL, its refs and the push command for one
 worktree's commit.

 @module
 */

import { gitQueryOf, } from './commit-git-query.ts';

//region Constants

/**
 Git's SHA-1 commit hash width in hexadecimal characters.
 */
const SHA1_HEX_LENGTH = 40;

/**
 Git's SHA-256 commit hash width in hexadecimal characters.
 */
const SHA256_HEX_LENGTH = 64;

/**
 Hexadecimal digits a commit hash is written with.
 */
const HEX_DIGITS = '0123456789abcdef';

/**
 Sentinel saying the remote answered no refs.
 */
export const REMOTE_UNANSWERED: unique symbol = Symbol('the remote did not answer its ref list',);

/**
 Sentinel saying no local branch holds a commit.
 */
export const NO_BRANCH: unique symbol = Symbol('NO_BRANCH holds no commit',);

//endregion Constants

//region Hash and text

/**
 Whether one text is a full Git commit hash.

 @param text - candidate hash

 @returns whether it is 40 or 64 lowercase hexadecimal characters

 @example
 ```ts
 isFullCommitHashOf('a'.repeat(40)); // true
 ```
 */
export function isFullCommitHashOf(text: string,): boolean {
  if ((text.length !== SHA1_HEX_LENGTH) && (text.length !== SHA256_HEX_LENGTH))
    return false;
  for (const character of text) {
    if (!HEX_DIGITS.includes(character,))
      return false;
  }
  return true;
}

/**
 One text with every leading slash removed.

 @param text - text to trim

 @returns text from its first non-slash character

 @example
 ```ts
 withoutLeadingSlashesOf('/owner/repo'); // 'owner/repo'
 ```
 */
function withoutLeadingSlashesOf(text: string,): string {
  /**
   Where the first character that is not a slash stands.
   */
  const at = text
    .split('',)
    .findIndex(function notASlash(character: string,): boolean {
      return character !== '/';
    },);
  return (at === (-1)) ? '' : text.slice(at,);
}

/**
 The first whitespace-separated word of one line.

 @param line - line to read

 @returns first word, or empty text when the line has none

 @example
 ```ts
 firstWordOf('abc refs/heads/main'); // 'abc'
 ```
 */
function firstWordOf(line: string,): string {
  for (let index = 0; index < line.length; index += 1) {
    if ((line[index] === ' ') || (line[index] === '\t'))
      return line.slice(
        0,
        index,
      );
  }
  return line;
}

/**
 Whether a host holds a character an scp-like host cannot.

 @param host - candidate host

 @returns whether the host is empty or holds whitespace or a separator

 @example
 ```ts
 isNoScpHostOf('example.invalid'); // false
 ```
 */
function isNoScpHostOf(host: string,): boolean {
  if (host.length === 0)
    return true;
  for (const character of host) {
    if (
      (character === ' ')
        || (character === '\t')
        || (character === '/')
        || (character === ':')
        || (character === '@')
    )
      return true;
  }
  return false;
}

//endregion Hash and text

//region Remote URL

/**
 The remote URL with credentials, query and fragment removed, or the refusal of
 one the machine cannot fetch anonymously.
 */
export type AnonymousRemoteUrl =
  | {
    /**
     The machine can fetch this URL with no credential.
     */
    readonly kind: 'anonymous';
    /**
     The URL without credentials, query or fragment.
     */
    readonly url: string;
  }
    | {
    /**
     The URL is local or unsupported.
     */
      readonly kind: 'refused';
    };

/**
 The host and path of an scp-like Git URL, or the statement that the text is not one.

 @param text - the trimmed URL text

 @returns its host and path, or no scp-like URL

 @example
 ```ts
 scpPartsOf('git@example.invalid:owner/repo.git');
 ```
 */
function scpPartsOf(text: string,): {
  readonly kind: 'scp';
  readonly path: string;
} | { readonly kind: 'not-scp'; } {
  /**
   Where the colon separating host from path stands.
   */
  const colon = text.indexOf(':',);
  if (colon <= 0)
    return { kind: 'not-scp', };
  /**
   The part before the colon, holding an optional account and the host.
   */
  const before = text.slice(
    0,
    colon,
  );
  /**
   Where the optional account's at sign stands.
   */
  const at = before.lastIndexOf('@',);
  /**
   The host after the account and before the colon.
   */
  const host = (at === (-1)) ? before : before.slice(at + 1,);
  if (isNoScpHostOf(host,))
    return { kind: 'not-scp', };
  /**
   The repository path with leading slashes removed.
   */
  const path = withoutLeadingSlashesOf(text.slice(colon + 1,),);
  if (path.length === 0)
    return { kind: 'not-scp', };
  return {
    kind: 'scp',
    path,
  };
}

/**
 The anonymous URL of a configured remote, with userinfo, query and fragment removed.

 SSH and Git URLs become HTTPS; a local path or file URL answers refused.

 @param url - remote URL as the repository configures it

 @returns the anonymous URL or the refusal

 @example
 ```ts
 anonymousRemoteUrlOf('git@example.invalid:owner/repo.git'); // { kind: 'anonymous', url: 'https://example.invalid/owner/repo.git' }
 ```
 */
export function anonymousRemoteUrlOf(url: string,): AnonymousRemoteUrl {
  /**
   Configured URL without surrounding whitespace.
   */
  const trimmed = url.trim();
  if (trimmed.length === 0)
    return { kind: 'refused', };
  if (!trimmed.includes('://',)) {
    /**
     The scp-like host and path, when the text is one.
     */
    const scp = scpPartsOf(trimmed,);
    if (scp.kind === 'not-scp')
      return { kind: 'refused', };
    /**
     The host part of the scp-like URL.
     */
    const colon = trimmed.indexOf(':',);
    /**
     The part before the colon, holding an optional account.
     */
    const before = trimmed.slice(
      0,
      colon,
    );
    /**
     Where the optional account's at sign stands.
     */
    const at = before.lastIndexOf('@',);
    /**
     The host alone.
     */
    const host = (at === (-1)) ? before : before.slice(at + 1,);
    return {
      kind: 'anonymous',
      url: `https://${host}/${scp.path}`,
    };
  }
  if (!URL.canParse(trimmed,))
    return { kind: 'refused', };
  /**
   Parsed configured URL.
   */
  const parsed = new URL(trimmed,);
  /**
   Whether the scheme is HTTP or HTTPS.
   */
  const isHttp = (parsed.protocol === 'http:') || (parsed.protocol === 'https:');
  /**
   Whether the scheme is one rewritten to HTTPS.
   */
  const isSshOrGit = (parsed.protocol === 'ssh:') || (parsed.protocol === 'git:');
  if ((!isHttp) && (!isSshOrGit))
    return { kind: 'refused', };
  /**
   The scheme the machine fetches over.
   */
  const scheme = (parsed.protocol === 'http:') ? 'http:' : 'https:';
  /**
   Authority without credentials; an SSH or Git port is dropped with the rewrite.
   */
  const authority = isHttp ? parsed.host : parsed.hostname;
  if ((authority.length === 0) || (parsed.pathname === '/'))
    return { kind: 'refused', };
  return {
    kind: 'anonymous',
    url: `${scheme}//${authority}${parsed.pathname}`,
  };
}

/**
 Reads the configured remote URL of one remote name.

 @param root - checkout to read

 @param remote - remote name

 @returns the URL, or empty text when the setting is absent

 @example
 ```ts
 await remoteUrlOf({ root: '/work', remote: 'origin' });
 ```
 */
export async function remoteUrlOf({
  root,
  remote,
}: {
  readonly root: string;
  readonly remote: string;
},): Promise<string> {
  /**
   Answer of `git config --get remote.<name>.url`.
   */
  const answer = await gitQueryOf({
    args: [
      'config',
      '--get',
      `remote.${remote}.url`,
    ],
    root,
  },);
  return (answer.status === 0) ? answer.stdout
    .trim() : '';
}

/**
 Reads the remote a plain push of the worktree's branch would use.

 @param root - checkout to read

 @param branch - current branch's short name, or empty text on a detached HEAD

 @returns the remote name, or empty text when the repository names none

 @example
 ```ts
 await remoteNameOf({ root: '/work', branch: 'main' });
 ```
 */
export async function remoteNameOf({
  root,
  branch,
}: {
  readonly root: string;
  readonly branch: string;
},): Promise<string> {
  /**
   Candidate settings in Git's push order.
   */
  const keys: readonly string[] = [
    ...((branch.length > 0) ? [`branch.${branch}.pushRemote`,] : []),
    'remote.pushDefault',
    ...((branch.length > 0) ? [`branch.${branch}.remote`,] : []),
  ];
  /**
   Values of the candidate settings, in order.
   */
  const values = await Promise.all(keys.map(function readKey(key: string,): Promise<string> {
    return gitQueryOf({
      args: [
        'config',
        '--get',
        key,
      ],
      root,
    },)
      .then(function valueOf(answer,) {
        return (answer.status === 0) ? answer.stdout
          .trim() : '';
      },);
  },),);
  /**
   The first setting value that names a remote other than the local repository.
   */
  const named = values.find(function namesARemote(value: string,): boolean {
    return (value.length > 0) && (value !== '.');
  },);
  if (named !== undefined)
    return named;
  /**
   Answer of `git remote`, one name per line.
   */
  const remotes = await gitQueryOf({
    args: ['remote',],
    root,
  },);
  if (remotes.status !== 0)
    return '';
  /**
   Every remote name the repository holds.
   */
  const names = remotes.stdout
    .split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .filter(function namedLine(line: string,): boolean {
      return line.length > 0;
    },);
  if (names.includes('origin',))
    return 'origin';
  return names[0] ?? '';
}

//endregion Remote URL

//region Refs and push

/**
 Ask the remote for its refs with a promptless `git ls-remote`.

 @param root - checkout whose configured remote is asked

 @param remote - remote name

 @returns every sha the remote listed, or {@link REMOTE_UNANSWERED}

 @example
 ```ts
 await remoteRefsOf({ root: '/work', remote: 'origin' });
 ```
 */
export async function remoteRefsOf({
  root,
  remote,
}: {
  readonly root: string;
  readonly remote: string;
},): Promise<ReadonlySet<string> | typeof REMOTE_UNANSWERED> {
  /**
   Answer of the promptless ref listing.
   */
  const answer = await gitQueryOf({
    args: [
      'ls-remote',
      '--refs',
      remote,
    ],
    root,
  },);
  if (answer.status !== 0)
    return REMOTE_UNANSWERED;
  /**
   Every sha the remote listed.
   */
  const shas = new Set<string>();
  for (const line of answer.stdout
    .split('\n',)) {
    /**
     First word of the line.
     */
    const word = firstWordOf(line.trim(),);
    if (isFullCommitHashOf(word,))
      shas.add(word,);
  }
  return shas;
}

/**
 Whether the remote's answered refs prove the commit is published.

 A remote ref at the commit proves it, and so does a remote-tracking ref or tag
 whose tip the remote still lists and which contains the commit.

 @param root - checkout whose remote-tracking refs are read

 @param remote - remote name

 @param commit - full commit hash

 @param shas - every sha the remote listed

 @returns whether the commit is pushed

 @example
 ```ts
 await isPublishedAtRemoteOf({ root: '/work', remote: 'origin', commit, shas });
 ```
 */
export async function isPublishedAtRemoteOf({
  root,
  remote,
  commit,
  shas,
}: {
  readonly root: string;
  readonly remote: string;
  readonly commit: string;
  readonly shas: ReadonlySet<string>;
},): Promise<boolean> {
  if (shas.has(commit,))
    return true;
  /**
   Answer of the containing-ref query.
   */
  const answer = await gitQueryOf({
    args: [
      'for-each-ref',
      '--contains',
      commit,
      '--format=%(objectname)',
      `refs/remotes/${remote}`,
      'refs/tags',
    ],
    root,
  },);
  if (answer.status !== 0)
    return false;
  return answer.stdout
    .split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .some(function listed(sha: string,): boolean {
      return shas.has(sha,);
    },);
}

/**
 The command a person runs to push the commit.

 @param remote - remote name

 @param commit - full commit hash

 @param branch - local branch that holds the commit, when one does

 @returns a plain `git push` command

 @example
 ```ts
 pushCommandOf({ branch: 'main', commit, remote: 'origin' }); // 'git push origin main'
 ```
 */
export function pushCommandOf({
  remote,
  commit,
  branch,
}: {
  readonly remote: string;
  readonly commit: string;
  readonly branch: string;
},): string {
  if (branch.length > 0)
    return `git push ${remote} ${branch}`;
  return `git push ${remote} ${commit}:refs/heads/run-commit-${commit}`;
}

/**
 A local branch that holds one commit, for the push command a refusal names.

 @param root - checkout whose local branches are read

 @param commit - full commit hash

 @returns branch name, or {@link NO_BRANCH} when none holds it

 @example
 ```ts
 await branchHoldingOf({ root: '/work', commit });
 ```
 */
export async function branchHoldingOf({
  root,
  commit,
}: {
  readonly root: string;
  readonly commit: string;
},): Promise<string | typeof NO_BRANCH> {
  /**
   Answer naming local branches that contain the commit.
   */
  const answer = await gitQueryOf({
    args: [
      'for-each-ref',
      '--contains',
      commit,
      '--format=%(refname:short)',
      'refs/heads',
    ],
    root,
  },);
  if (answer.status !== 0)
    return NO_BRANCH;
  /**
   The first branch name Git printed.
   */
  const first = answer.stdout
    .split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .find(function named(line: string,): boolean {
      return line.length > 0;
    },);
  return first ?? NO_BRANCH;
}

//endregion Refs and push
