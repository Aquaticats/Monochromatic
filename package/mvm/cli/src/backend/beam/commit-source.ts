/**
 Which commit a Beam run works on, and the host checks before any machine is made.

 Only what is pushed to the public repository can be fetched by a machine: the
 command refuses a worktree with uncommitted changes, asks the configured remote
 whether it holds the commit, and refuses with the push command when it does not.
 The remote URL is stripped of credentials before it is handed to the machine.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';
import { once, } from 'node:events';

import { VM_PREFIX, } from '../../config.ts';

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
 Longest one host Git query may take before the run treats it as unanswered.
 */
const GIT_QUERY_TIMEOUT_MS = 60_000;

//endregion Constants

//region Shape

/**
 One commit a machine can fetch from its anonymous remote.
 */
export type CommitSource = {
  /**
   Full hash the machine checks before running anything.
   */
  readonly commit: string;
  /**
   Remote URL without credentials, query or fragment.
   */
  readonly remoteUrl: string;
};

//endregion Shape

//region Small reads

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
 What one host Git query answered.
 */
type GitAnswer = {
  readonly status: number;
  readonly stdout: string;
};

/**
 Runs one promptless Git query in a checkout and answers its status and stdout.
 
 @param root - checkout the query runs in
 @param args - Git words after `-C <root>`
 @returns the command's status and standard output

 @example
 ```ts
 await gitQueryOf({ root: '/work', args: ['rev-parse', 'HEAD'] });
 ```
 */
async function gitQueryOf({
  root,
  args,
}: {
  readonly root: string;
  readonly args: readonly string[];
},): Promise<GitAnswer> {
  /**
   Child process running Git.
   */
  const child = startProcess(
    'git',
    [
      '-C',
      root,
      ...args,
    ],
    {
      env: {
        ...process.env,
        GIT_ASKPASS: '',
        GIT_CONFIG_NOSYSTEM: '1',
        GIT_TERMINAL_PROMPT: '0',
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Standard output collected from the child.
   */
  const chunks: Buffer[] = [];
  child.stdout
    .on(
      'data',
      function collect(chunk: Buffer,): void {
        chunks.push(chunk,);
      },
    );
  /**
   Timer that kills a query that never answers.
   */
  const timer = setTimeout(
    function stopStuckQuery(): void {
      child.kill('SIGKILL',);
    },
    GIT_QUERY_TIMEOUT_MS,
  );
  try {
    /**
     Exit code the child reported, or 1 when a signal ended it.
     */
    const [code,] = await once(
      child,
      'close',
    );
    return {
      status: (typeof code === 'number') ? code : 1,
      stdout: Buffer.concat(chunks,)
        .toString('utf8',),
    };
  }
  finally {
    clearTimeout(timer,);
  }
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
async function remoteUrlOf({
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
  return (answer.status === 0) ? answer.stdout.trim() : '';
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
async function remoteNameOf({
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
  for (const key of keys) {
    // oxlint-disable-next-line no-await-in-loop -- settings are read in Git's own order and the first answers
    /**
     Answer of this one setting query.
     */
    const answer = await gitQueryOf({
      args: [
        'config',
        '--get',
        key,
      ],
      root,
    },);
    /**
     Trimmed setting value.
     */
    const value = (answer.status === 0) ? answer.stdout.trim() : '';
    if ((value.length > 0) && (value !== '.'))
      return value;
  }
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
    .filter(function named(line: string,): boolean {
      return line.length > 0;
    },);
  if (names.includes('origin',))
    return 'origin';
  return names[0] ?? '';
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
 The anonymous URL of a configured remote, with userinfo, query and fragment removed.
 
 SSH and Git URLs become HTTPS; a local path or file URL is refused.

 @param url - remote URL as the repository configures it
 @returns the anonymous URL, or `undefined` when the machine cannot fetch it anonymously

 @example
 ```ts
 anonymousRemoteUrlOf('git@example.invalid:owner/repo.git'); // 'https://example.invalid/owner/repo.git'
 ```
 */
export function anonymousRemoteUrlOf(url: string,): string | undefined {
  /**
   Configured URL without surrounding whitespace.
   */
  const trimmed = url.trim();
  if (trimmed.length === 0)
    return undefined;
  if (!trimmed.includes('://',)) {
    /**
     Where the colon separating host from path stands.
     */
    const colon = trimmed.indexOf(':',);
    if (colon <= 0)
      return undefined;
    /**
     The account and host part before the colon.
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
     The host after the account and before the colon.
     */
    const host = (at === (-1)) ? before : before.slice(at + 1,);
    if ((host.length === 0) || /[\s/:@]/u.test(host,))
      return undefined;
    /**
     Repository path after the colon with leading slashes removed.
     */
    const path = withoutLeadingSlashesOf(trimmed.slice(colon + 1,),);
    if (path.length === 0)
      return undefined;
    return `https://${host}/${path}`;
  }
  if (!URL.canParse(trimmed,))
    return undefined;
  /**
   Parsed configured URL.
   */
  const parsed = new URL(trimmed,);
  if (!['http:', 'https:', 'ssh:', 'git:',].includes(parsed.protocol,))
    return undefined;
  /**
   The scheme the machine fetches over.
   */
  const scheme = (parsed.protocol === 'http:') ? 'http:' : 'https:';
  /**
   Authority without credentials.
   */
  const authority = ((parsed.protocol === 'http:') || (parsed.protocol === 'https:'))
    ? parsed.host
    : parsed.hostname;
  if ((authority.length === 0) || (parsed.pathname === '/'))
    return undefined;
  return `${scheme}//${authority}${parsed.pathname}`;
}

/**
 The remote's refs as one `git ls-remote` answer gave them, or `undefined` when it did not answer.
 
 @param root - checkout whose configured remote is asked
 @param remote - remote name
 @returns every printed sha, or `undefined` when the remote did not answer

 @example
 ```ts
 await remoteRefsOf({ root: '/work', remote: 'origin' });
 ```
 */
async function remoteRefsOf({
  root,
  remote,
}: {
  readonly root: string;
  readonly remote: string;
},): Promise<ReadonlySet<string> | undefined> {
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
    return undefined;
  /**
   Every sha the remote listed.
   */
  const shas = new Set<string>();
  for (const line of answer.stdout.split('\n',)) {
    /**
     First whitespace-separated word of the line.
     */
    const word = line.trim()
      .split(/\s+/u,)[0] ?? '';
    if (isFullCommitHashOf(word,))
      shas.add(word,);
  }
  return shas;
}

/**
 Whether the remote's refs prove the commit is published.
 
 A ref at the commit proves it, and so does a remote-tracking ref or tag the
 remote still lists and which contains the commit.

 @param root - checkout whose remote-tracking refs are read
 @param remote - remote name
 @param commit - full commit hash
 @param shas - shas the remote listed
 @returns whether the commit is pushed

 @example
 ```ts
 await isPublishedAtRemoteOf({ root: '/work', remote: 'origin', commit, shas });
 ```
 */
async function isPublishedAtRemoteOf({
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
 @param branch - local branch that holds the commit, when one does
 @param commit - full commit hash
 @returns a plain `git push` command

 @example
 ```ts
 pushCommandOf({ branch: 'main', commit, remote: 'origin' }); // 'git push origin main'
 ```
 */
function pushCommandOf({
  remote,
  commit,
  branch,
}: {
  readonly remote: string;
  readonly commit: string;
  readonly branch?: string;
},): string {
  if (branch !== undefined)
    return `git push ${remote} ${branch}`;
  return `git push ${remote} ${commit}:refs/heads/run-commit-${commit}`;
}

/**
 A local branch that holds one commit, for the push command a refusal names.
 
 @param root - checkout whose local branches are read
 @param commit - full commit hash
 @returns branch name, or `undefined` when no local branch holds it

 @example
 ```ts
 await branchHoldingOf({ root: '/work', commit });
 ```
 */
async function branchHoldingOf({
  root,
  commit,
}: {
  readonly root: string;
  readonly commit: string;
},): Promise<string | undefined> {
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
    return undefined;
  return answer.stdout
    .split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .find(function named(line: string,): boolean {
      return line.length > 0;
    },);
}

//endregion Small reads

//region Preflight

/**
 Reads the worktree's commit and the anonymous remote URL the machine fetches it from.
 
 Refuses a worktree with uncommitted changes, a commit the remote does not hold,
 and a remote that did not answer or cannot be fetched anonymously.

 @param root - worktree to read
 @returns the commit hash and anonymous remote URL

 @throws Error when the worktree has uncommitted changes, has no full commit, names no remote, the remote does not answer, the commit is not pushed, or the URL cannot be fetched anonymously

 @example
 ```ts
 const source = await commitSourceOf({ root: '/work' });
 ```
 */
export async function commitSourceOf({ root, }: { readonly root: string; },): Promise<CommitSource> {
  /**
   Answer of the worktree status query.
   */
  const status = await gitQueryOf({
    args: [
      'status',
      '--porcelain',
      '--untracked-files=normal',
    ],
    root,
  },);
  if (status.status !== 0)
    throw new Error(`the worktree at '${root}' could not be read by git status, so no machine is made`,);
  if (status.stdout.trim().length > 0)
    throw new Error(
      `the worktree at '${root}' has changes that are not committed, and only a pushed commit is checked out on the machine: commit and push the changes, or clean the worktree, then run this again`,
    );
  /**
   Answer of the HEAD commit query.
   */
  const head = await gitQueryOf({
    args: [
      'rev-parse',
      '--verify',
      'HEAD^{commit}',
    ],
    root,
  },);
  /**
   Full hash Git printed.
   */
  const commit = head.stdout.trim();
  if ((head.status !== 0) || (!isFullCommitHashOf(commit,)))
    throw new Error(`the worktree at '${root}' names no full commit at HEAD, so no machine is made`,);
  /**
   Current branch's short name, empty on a detached HEAD.
   */
  const branchAnswer = await gitQueryOf({
    args: [
      'symbolic-ref',
      '--quiet',
      '--short',
      'HEAD',
    ],
    root,
  },);
  /**
   Current branch name, or empty text on a detached HEAD.
   */
  const branch = (branchAnswer.status === 0) ? branchAnswer.stdout.trim() : '';
  /**
   Remote a plain push of this branch uses.
   */
  const remote = await remoteNameOf({
    branch,
    root,
  },);
  if (remote.length === 0)
    throw new Error(`the worktree at '${root}' names no remote, so no machine is made: add a remote that holds the pushed commit`,);
  /**
   Refs the remote answered, or nothing when it did not answer.
   */
  const shas = await remoteRefsOf({
    remote,
    root,
  },);
  if (shas === undefined)
    throw new Error(`the remote '${remote}' did not answer, so no machine is made: check the remote and run this again`,);
  /**
   Whether the remote holds the commit.
   */
  const published = await isPublishedAtRemoteOf({
    commit,
    remote,
    root,
    shas,
  },);
  if (!published) {
    /**
     A local branch holding the commit, when one does.
     */
    const holding = await branchHoldingOf({
      commit,
      root,
    },);
    throw new Error(
      `the commit ${commit} is not pushed to '${remote}', so no machine is made: push it with '${
        pushCommandOf({
          branch: (holding === undefined) ? branch : holding,
          commit,
          remote,
        },)
      }' and run this again`,
    );
  }
  /**
   Configured URL of the remote.
   */
  const configuredUrl = await remoteUrlOf({
    remote,
    root,
  },);
  /**
   The anonymous URL the machine can fetch, or nothing when it cannot fetch one.
   */
  const remoteUrl = anonymousRemoteUrlOf(configuredUrl,);
  if (remoteUrl === undefined)
    throw new Error(`the remote '${remote}' has no URL that a machine can fetch anonymously, so no machine is made`,);
  return {
    commit,
    remoteUrl,
  };
}

/**
 The full machine name Beam knows one unprefixed name by.
 
 @param name - name without mvm's prefix
 @returns full machine name

 @example
 ```ts
 fullBeamNameOf('dev-01'); // 'mvm-dev-01'
 ```
 */
export function fullBeamNameOf(name: string,): string {
  return `${VM_PREFIX}${name}`;
}

//endregion Preflight
