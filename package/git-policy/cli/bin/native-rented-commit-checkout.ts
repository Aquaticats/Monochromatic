/**
 The lines a rented machine's shell runs to check out one exact commit from its anonymous remote.

 The repository keeps its `.git` folder between calls so an unchanged file keeps its modification time and Cargo
 compiles only what changed. `git fetch --depth=1` asks for the full commit hash, the URL has every credential removed,
 and the full hash is compared with `HEAD` before anything builds.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import { shellQuote, } from './mvm-guest-command-line.ts';
import { gitProgram, } from './native-gate-paths.ts';

/**
 The environment a machine's shell exports so its Git fetch is anonymous: no prompt program, no terminal prompt, no
 global or system configuration that could carry a credential helper, and no LFS smudge download.

 @returns the export lines, one per variable

 @example
 ```ts
 anonymousGitEnvironmentLinesOf(); // ["export GIT_ASKPASS=''", ...]
 ```
 */
export function anonymousGitEnvironmentLinesOf(): readonly string[] {
  return [
    `export GIT_ASKPASS=${shellQuote('',)}`,
    'export GIT_TERMINAL_PROMPT=0',
    'export GIT_CONFIG_GLOBAL=/dev/null',
    'export GIT_CONFIG_NOSYSTEM=1',
    'export GIT_LFS_SKIP_SMUDGE=1',
  ];
}

/**
 The line that takes the anonymous Git environment back once the checkout has proved its commit, so the commands the
 same shell runs next (a build, a test run) see the machine's ordinary Git environment: a test that reads
 `GIT_CONFIG_GLOBAL` or `GIT_CONFIG_NOSYSTEM` from its own process would otherwise meet the fetch's isolation.

 @returns one `unset` line naming every variable the export lines set

 @example
 ```ts
 anonymousGitEnvironmentUnsetLineOf(); // "unset GIT_ASKPASS GIT_TERMINAL_PROMPT ..."
 ```
 */
export function anonymousGitEnvironmentUnsetLineOf(): string {
  /**
   The variable names, read from the export lines so the two lists cannot drift apart.
   */
  const names = anonymousGitEnvironmentLinesOf()
    .map(function exportedName(line: string,): string {
      return line.slice('export '.length,)
        .split('=',)[0]
        ?? '';
    },);
  return `unset ${names.join(' ',)}`;
}

/**
 One Git command inside the machine's tree, with any account wrapper a gate script puts before it.

 @param prefix - words before `git`, empty for a script already running as the account

 @param repositoryDir - the tree folder inside the machine

 @param args - the Git words after `-C <repositoryDir>`

 @returns one shell line

 @example
 ```ts
 gitLineOf({ prefix: '', repositoryDir: '/m/repository', args: ['rev-parse', 'HEAD'] });
 ```
 */
function gitLineOf({
  prefix,
  repositoryDir,
  args,
}: {
  readonly prefix: string;
  readonly repositoryDir: string;
  readonly args: readonly string[];
},): string {
  return `${prefix}${gitProgram} -C ${repositoryDir} ${args.join(' ',)}`;
}

/**
 The lines a machine's shell runs to make its tree checkout one exact commit, or to verify it already is that commit.

 The folder is kept between calls so unchanged files keep their times. The fetch is shallow and anonymous, a working
 tree left dirty by an earlier run is reset and cleaned, and the last test compares `HEAD` with the full hash.

 @param repositoryDir - the tree folder inside the machine

 @param remoteUrl - the anonymous remote URL

 @param commit - the full commit hash

 @param gitPrefix - words a root-run script puts before every Git command, empty for the account's own script

 @param beforeInitLines - lines run inside the folder's replacement when it holds no `.git`, such as the gate's `chown`

 @returns the lines, in the order the shell runs them

 @example
 ```ts
 commitCheckoutLinesOf({ repositoryDir: '/m/repository', remoteUrl: 'https://example.invalid/owner/repo.git', commit });
 ```
 */
export function commitCheckoutLinesOf({
  repositoryDir,
  remoteUrl,
  commit,
  gitPrefix = '',
  beforeInitLines = [],
}: {
  readonly repositoryDir: string;
  readonly remoteUrl: string;
  readonly commit: string;
  readonly gitPrefix?: string;
  readonly beforeInitLines?: readonly string[];
},): readonly string[] {
  /**
   Every preceding line indented inside the folder-replacement block.
   */
  const prepared = beforeInitLines.map(function indented(line: string,): string {
    return `  ${line}`;
  },);
  /**
   The full hash quoted as one shell word.
   */
  const quotedCommit = shellQuote(commit,);
  /**
   The quoted remote URL as one shell word.
   */
  const quotedRemoteUrl = shellQuote(remoteUrl,);
  /**
   Every Git line the script runs, each built once so no argument object sits inside a template.
   */
  const initLine = gitLineOf({
    prefix: gitPrefix,
    repositoryDir,
    args: [
      'init',
      '--quiet',
    ],
  },);
  /**
   The line that asks whether the repository has an origin remote.
   */
  const getUrlLine = gitLineOf({
    prefix: gitPrefix,
    repositoryDir,
    args: [
      'remote',
      'get-url',
      'origin',
    ],
  },);
  /**
   The line that adds the anonymous origin remote when none exists.
   */
  const addRemoteLine = gitLineOf({
    prefix: gitPrefix,
    repositoryDir,
    args: [
      'remote',
      'add',
      'origin',
      quotedRemoteUrl,
    ],
  },);
  /**
   The line that points an existing origin remote at the anonymous URL.
   */
  const setUrlLine = gitLineOf({
    prefix: gitPrefix,
    repositoryDir,
    args: [
      'remote',
      'set-url',
      'origin',
      quotedRemoteUrl,
    ],
  },);
  /**
   The line that reads the commit `HEAD` names.
   */
  const headLine = gitLineOf({
    prefix: gitPrefix,
    repositoryDir,
    args: [
      'rev-parse',
      'HEAD',
    ],
  },);
  /**
   The line that fetches the full commit shallowly from the anonymous remote.
   */
  const fetchLine = gitLineOf({
    prefix: gitPrefix,
    repositoryDir,
    args: [
      'fetch',
      '--quiet',
      '--depth=1',
      'origin',
      quotedCommit,
    ],
  },);
  /**
   The line that detaches `HEAD` at the full commit.
   */
  const checkoutLine = gitLineOf({
    prefix: gitPrefix,
    repositoryDir,
    args: [
      'checkout',
      '--quiet',
      '--force',
      '--detach',
      quotedCommit,
    ],
  },);
  /**
   The line that resets tracked files and the index to the full commit.
   */
  const resetLine = gitLineOf({
    prefix: gitPrefix,
    repositoryDir,
    args: [
      'reset',
      '--hard',
      '--quiet',
      quotedCommit,
    ],
  },);
  /**
   The line that removes untracked and ignored files left from another tree.
   */
  const cleanLine = gitLineOf({
    prefix: gitPrefix,
    repositoryDir,
    args: [
      'clean',
      '--force',
      '-x',
      '--quiet',
    ],
  },);
  return [
    ...anonymousGitEnvironmentLinesOf(),
    `if ! test -d ${repositoryDir}/.git; then`,
    `  rm --recursive --force ${repositoryDir}`,
    `  mkdir --parents ${repositoryDir}`,
    ...prepared,
    `  ${initLine}`,
    'fi',
    `if ! ${getUrlLine} > /dev/null 2>&1; then`,
    `  ${addRemoteLine}`,
    'else',
    `  ${setUrlLine}`,
    'fi',
    `if test "$(${headLine} 2>/dev/null)" != ${quotedCommit}; then`,
    `  ${fetchLine}`,
    `  ${checkoutLine}`,
    'fi',
    resetLine,
    cleanLine,
    `if test "$(${headLine})" != ${quotedCommit}; then`,
    `  rm --recursive --force ${repositoryDir}`,
    '  exit 1',
    'fi',
    anonymousGitEnvironmentUnsetLineOf(),
  ];
}

/**
 The guest script that checks out one exact commit in the machine, with the anonymous Git environment around it.

 @param repositoryDir - the tree folder inside the machine

 @param remoteUrl - the anonymous remote URL

 @param commit - the full commit hash

 @returns the script, one line per step

 @example
 ```ts
 commitFetchScriptOf({ repositoryDir: '/home/ubuntu/git-policy-cli-rented/repository', remoteUrl, commit });
 ```
 */
export function commitFetchScriptOf({
  repositoryDir,
  remoteUrl,
  commit,
}: {
  readonly repositoryDir: string;
  readonly remoteUrl: string;
  readonly commit: string;
},): string {
  return [
    'set -eu',
    ...commitCheckoutLinesOf({
      repositoryDir,
      remoteUrl,
      commit,
    },),
    `printf '%s\\n' 'RENTED-MACHINE: checked out commit ${commit}'`,
    '',
  ].join('\n',);
}
