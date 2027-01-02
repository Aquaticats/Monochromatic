/**
 Constants and pattern predicates for the Bash output filter.
 
 Contains threshold values, resolved path constants, and named predicates
 that identify noise lines to strip from tool output. Predicates replace
 the previous regex arrays so the filter stays out of the
 `no-restricted-syntax/no-regex` rule.
 
 @module
 */

import { realpath, } from 'node:fs/promises';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  isDigit,
  isWhitespace,
} from '@monochromatic-dev/agent-harness-shared-text-scan/ts';

//region Constants

/**
 Lines beyond this length are truncated with an ellipsis marker.
 */
const MAX_LINE_LENGTH = 500;

/**
 Minimum consecutive identical lines before collapsing to `(xN)` notation.
 */
const DEDUP_THRESHOLD = 3;

/**
 Characters a collapsed run keeps before its `(xN)` count.
 A collapse replaces the whole run with this many of the character plus the count;
 `collapseRepeatedChars` in `filter-transforms.ts` owns what counts as long enough to collapse.
 */
const MAX_REPEATED_CHARS = 3;

/**
 Sentinel for path prefixes that are unavailable in the current environment.
 A unique symbol avoids using an empty string as an out-of-band value.
 */
const PATH_PREFIX_ABSENT: unique symbol = Symbol('bash-output-filter/path-prefix-absent',);

/**
 Module logger for path resolution.
 */
const loggerForPaths = tagged({ tag: 'bash-output-filter-paths', },);

/**
 Path prefix used by path-collapsing transforms, or {@link PATH_PREFIX_ABSENT}
 when no safe prefix is available.
 */
type PathPrefix = string | typeof PATH_PREFIX_ABSENT;

/**
 The four prefixes one call's output collapses, taken from its own folder and home.

 A caller builds one for each event instead of reading the process folder at module load:
 a standing service answers many sessions from folders that are not its own.
 */
type PathCollapseContext = Readonly<{
  readonly cwdPrefix: PathPrefix;
  readonly altCwdPrefix: PathPrefix;
  readonly homePrefix: PathPrefix;
  readonly realHomePrefix: PathPrefix;
}>;

/**
 Adds a trailing slash to a directory path when absent.
 
 @param path - directory path to normalize
 
 @returns path with a trailing slash
 */
function withTrailingSlash(path: string,): string {
  return path.endsWith('/',) ? path : `${path}/`;
}

/**
 Resolves the canonical home directory path, following symlinks. On Fedora
 Atomic, `/home` is a symlink to `/var/home`, so `$HOME` has one spelling while
 its real path has another. Tools differ in which form they emit.
 
 @param homePrefix - the home folder as given, or {@link PATH_PREFIX_ABSENT} when absent
 
 @returns alternate real home path, or {@link PATH_PREFIX_ABSENT} when absent or equal
 */
async function resolveRealHome(homePrefix: PathPrefix,): Promise<PathPrefix> {
  if (homePrefix === PATH_PREFIX_ABSENT)
    return PATH_PREFIX_ABSENT;
  try {
    /**
     Canonical home path resolved through filesystem metadata.
     */
    const resolved = await realpath(homePrefix,);
    return resolved === homePrefix ? PATH_PREFIX_ABSENT : resolved;
  }
  catch (error: unknown) {
    // Collapsing is then disabled rather than guessed at, and the caught value
    // still shows why the alternate spelling is unavailable.
    tagged({
      tag: resolveRealHome.name,
      l: loggerForPaths,
    },)
      .debug(`home directory has no second spelling: ${String(error,)}`,);
    return PATH_PREFIX_ABSENT;
  }
}

/**
 Builds the call-folder spelling that swaps the two home-folder spellings.

 @param cwdPrefix - call folder with a trailing slash

 @param homePrefix - home folder as given

 @param realHomePrefix - canonical home folder's other spelling

 @returns alternating call-folder prefix, or the absent sentinel

 @example
 ```ts
 alternateCwdPrefixOf({ cwdPrefix: '/var/home/me/repo/', homePrefix: '/home/me', realHomePrefix: '/var/home/me' }); // '/home/me/repo/'
 ```
 */
function alternateCwdPrefixOf({
  cwdPrefix,
  homePrefix,
  realHomePrefix,
}: {
  readonly cwdPrefix: PathPrefix;
  readonly homePrefix: PathPrefix;
  readonly realHomePrefix: PathPrefix;
},): PathPrefix {
  if ((cwdPrefix === PATH_PREFIX_ABSENT)
    || (realHomePrefix === PATH_PREFIX_ABSENT)
    || (homePrefix === PATH_PREFIX_ABSENT))
    return PATH_PREFIX_ABSENT;
  if (cwdPrefix.startsWith(`${realHomePrefix}/`,))
    return `${homePrefix}${cwdPrefix.slice(realHomePrefix.length,)}`;
  if (cwdPrefix.startsWith(`${homePrefix}/`,))
    return `${realHomePrefix}${cwdPrefix.slice(homePrefix.length,)}`;
  return PATH_PREFIX_ABSENT;
}

/**
 Reads the path prefixes one call's output collapses from its own folder and home.

 @param cwd - folder the call runs in, from its event

 @param home - the account home folder, or undefined when the environment names none

 @returns prefixes for this call's folder and home

 @example
 ```ts
 await pathCollapseContextOf({ cwd: '/repo', home: '/home/me' });
 ```
 */
async function pathCollapseContextOf({
  cwd,
  home,
}: {
  readonly cwd: string;
  readonly home?: string;
},): Promise<PathCollapseContext> {
  /**
   Home folder as given, or absent when the environment names none.
   */
  const homePrefix: PathPrefix = ((home === undefined) || (home === ''))
    ? PATH_PREFIX_ABSENT
    : home;
  /**
   Canonical home folder's other spelling, when it has one.
   */
  const realHomePrefix = await resolveRealHome(homePrefix,);
  /**
   Call folder with a trailing slash, or absent when it is empty.
   */
  const cwdPrefix: PathPrefix = (cwd === '') ? PATH_PREFIX_ABSENT : withTrailingSlash(cwd,);
  /**
   Alternate call-folder spelling by swapping the two home spellings.
   */
  const altCwdPrefix = alternateCwdPrefixOf({
    cwdPrefix,
    homePrefix,
    realHomePrefix,
  },);
  return {
    cwdPrefix,
    altCwdPrefix,
    homePrefix,
    realHomePrefix,
  };
}

//endregion

//region Git boilerplate predicates

/**
 Git verbs that introduce the per-file mode noise lines.
 */
const GIT_FILE_MODE_VERBS: readonly string[] = [
  'create',
  'delete',
  'copy',
  'rename',
  'mode change',
];

/**
 Whether `line` is a git per-file mode line (`/^ (create|delete|copy|rename|mode change) mode /`).
 These repeat once per file and carry no information the model needs.
 
 @param line - candidate output line
 
 @returns whether the line is a git per-file mode boilerplate
 
 @example
 ```ts
 isGitFileModeLine(' create mode 100644 foo.ts'); // true
 isGitFileModeLine('hello world');                // false
 ```
 */
function isGitFileModeLine(line: string,): boolean {
  return GIT_FILE_MODE_VERBS.some(function matchesVerb(verb,): boolean {
    return line.startsWith(` ${verb} mode `,);
  },);
}

/**
 Literal prefixes for git transport progress lines whose presence alone identifies the noise.
 */
const GIT_TRANSPORT_PROGRESS_PREFIXES: readonly string[] = [
  'Enumerating objects:',
  'Counting objects:',
  'Compressing objects:',
  'Delta compression',
  'Writing objects:',
  'Resolving deltas:',
  'Unpacking objects:',
];

/**
 Whether `line` begins with one of the literal git transport-progress prefixes.
 
 @param line - candidate output line
 
 @returns whether the line starts with a known progress prefix
 
 @example
 ```ts
 hasGitTransportPrefix('Counting objects: 100% (4/4)'); // true
 ```
 */
function hasGitTransportPrefix(line: string,): boolean {
  return GIT_TRANSPORT_PROGRESS_PREFIXES.some(
    function startsWithPrefix(prefix,): boolean {
      return line.startsWith(prefix,);
    },
  );
}

/**
 Literal prefix for git `Total <N>` summary lines whose first character after the space must be a digit.
 */
const TOTAL_PROGRESS_PREFIX = 'Total ';

/**
 Whether `line` is a git `Total <count>` progress summary (`/^Total \d+/`).
 
 @param line - candidate output line
 
 @returns whether the line starts with `Total ` and a digit
 
 @example
 ```ts
 isTotalProgressLine('Total 1234'); // true
 isTotalProgressLine('Total foo');  // false
 ```
 */
function isTotalProgressLine(line: string,): boolean {
  if (!line.startsWith(TOTAL_PROGRESS_PREFIX,))
    return false;
  return isDigit(line.charAt(TOTAL_PROGRESS_PREFIX.length,),);
}

/**
 Literal prefix for git's `remote: ...` progress lines emitted by the server.
 */
const REMOTE_PROGRESS_PREFIX = 'remote: ';

/**
 Recognised verbs that follow `remote: ` for transport-progress noise.
 */
const REMOTE_PROGRESS_VERBS: readonly string[] = [
  'Enumerating',
  'Counting',
  'Compressing',
  'Resolving',
  'Writing',
  'Total',
  'Unpacking',
];

/**
 Whether `line` is a `remote: <verb>` progress line streamed from the
 server side of a git transport.
 
 @param line - candidate output line
 
 @returns whether the line matches the `remote:` progress shape
 
 @example
 ```ts
 isRemoteProgressLine('remote: Compressing objects: 100%'); // true
 isRemoteProgressLine('remote: Hello');                     // false
 ```
 */
function isRemoteProgressLine(line: string,): boolean {
  if (!line.startsWith(REMOTE_PROGRESS_PREFIX,))
    return false;
  /**
   Tail of the line after the `remote: ` prefix; checked against the verb list.
   */
  const rest = line.slice(REMOTE_PROGRESS_PREFIX.length,);
  return REMOTE_PROGRESS_VERBS.some(function startsWithVerb(verb,): boolean {
    return rest.startsWith(verb,);
  },);
}

/**
 Predicates that classify git transport-progress lines. A line that matches
 any of these should be stripped from the filtered output.
 */
const GIT_TRANSPORT_PROGRESS_PREDICATES: readonly ((line: string,) => boolean)[] = [
  hasGitTransportPrefix,
  isTotalProgressLine,
  isRemoteProgressLine,
];

//endregion

export {
  DEDUP_THRESHOLD,
  GIT_TRANSPORT_PROGRESS_PREDICATES,
  isGitFileModeLine,
  MAX_LINE_LENGTH,
  MAX_REPEATED_CHARS,
  PATH_PREFIX_ABSENT,
  pathCollapseContextOf,
};

export type {
  PathCollapseContext,
  PathPrefix,
};
