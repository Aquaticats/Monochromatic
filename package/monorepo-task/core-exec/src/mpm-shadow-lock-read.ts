/**
 Reading the toolchain lock for this repository's tool, and naming this machine's platform the way the lock does.

 The names the lock, the plan, the store and the exposure link go by, and which of them a folder holds, live in
 `mpm-shadow-lock-layout.ts`, so that the rename from `mpm-shadow` to `chromapm` has one owner.

 Imports only `node:` modules, like the rest of the bootstrap, so that it runs from source on a checkout that has no
 `node_modules` yet (see `mpm-shadow-lock-logic.ts`).

 @module
 */

import { readdir, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  CURRENT_LINK_NAME,
  type ToolchainLayout,
  upgradeCommandOf,
} from './mpm-shadow-lock-layout.ts';

//region Names: the tool and the failure

/**
 Path of the lock of the tree at `root`, in the layout that tree holds.

 @param root - Repository root

 @param layout - The era whose lock file the tree holds

 @returns Absolute path of its lock file

 @example
 ```ts
 const lockFile = lockFilePath({ root: '/repo', layout: PRIMARY_LAYOUT, },);
 ```
 */
export function lockFilePath(
  {
    root,
    layout,
  }: {
    readonly root: string;
    readonly layout: ToolchainLayout;
  },
): string {
  return join(
    root,
    layout.lockFileName,
  );
}

/**
 The note that says a newer copy runs than the lock names, which lock it compared, and how to move that lock.

 The lock's path is part of the note because a repository of worktrees holds one lock each: the version pair alone does not
 say which worktree is behind, and the copy that runs can come from any worktree. The upgrade command names the id the lock
 holds the tool's row under, because that is the row the command moves.

 @param lockFile - Path of the lock the note compared

 @param lockedVersion - The version the lock names

 @param usedVersion - The version of the copy that runs

 @param toolId - The id the lock holds this tool's row under

 @returns The note, one line

 @example
 ```ts
 log(olderLockNote({ lockFile: '/repo/chromapm.lock.json', lockedVersion: '0.3.0', usedVersion: '0.3.1', toolId: 'chromapm', },),);
 ```
 */
export function olderLockNote(
  {
    lockFile,
    lockedVersion,
    usedVersion,
    toolId,
  }: {
    readonly lockFile: string;
    readonly lockedVersion: string;
    readonly usedVersion: string;
    readonly toolId: string;
  },
): string {
  return `locked at ${lockedVersion} in ${lockFile}, ${usedVersion} runs; upgrade that lock with: ${
     upgradeCommandOf(toolId,)}`;
}

/**
 The lock's row for this tool could not be found, or its copy could not be fetched, installed or trusted.

 @example
 ```ts
 throw new ChromapmLockError('chromapm.lock.json has no "chromapm" tool',);
 ```
 */
export class ChromapmLockError extends Error {
  /**
   Names the failure for logs and tests
   */
  override readonly name = 'ChromapmLockError';
}

//endregion Names: the tool and the failure

//region The lock: version and archive row

/**
 What the lock records for the tool's archive of one platform.

 @example
 ```ts
 const row: ArchiveRow = { url: 'https://example.invalid/chromapm.tar.gz', sha256: 'ab12', };
 ```
 */
export type ArchiveRow = {
  /**
   Download address of the release archive
   */
  readonly url: string;
  /**
   Lowercase hex SHA-256 of the archive
   */
  readonly sha256: string;
};

/**
 The tool as the lock records it, for one platform.

 `archive.found` is false when the lock holds no archive row for the platform.

 @example
 ```ts
 const locked: LockedChromapm = { toolId: 'chromapm', version: '0.3.0', archive: { found: false, }, };
 ```
 */
export type LockedChromapm = {
  /**
   The id the lock holds this tool's row under, which is the id its upgrade command names
   */
  readonly toolId: string;
  /**
   Version the lock names
   */
  readonly version: string;
  /**
   The archive row for the asked platform, or a note that there is none
   */
  readonly archive: {
    readonly found: true;
    readonly row: ArchiveRow
  } | { readonly found: false; };
};

/**
 One id a lock can hold this tool's row under, with whatever is there under it.

 @example
 ```ts
 const row: ToolRow = { toolId: 'chromapm', row: { version: '0.3.0', }, };
 ```
 */
type ToolRow = {
  readonly toolId: string;
  readonly row: unknown;
};

/**
 Whether a parsed JSON value is a plain object.

 @param value - Parsed JSON

 @returns True for an object that is not an array and not null

 @example
 ```ts
 isRecord({ a: 1, },); // true
 ```
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Parses the text of the lock.

 @param lockText - Content of the lock file

 @param lockFileName - Name of that lock file, which every refusal quotes

 @returns The parsed value, whose shape the caller checks

 @throws ChromapmLockError when the text is not JSON

 @example
 ```ts
 const lock = parseLockText({ lockText: '{"tools":{}}', lockFileName: 'chromapm.lock.json', },);
 ```
 */
function parseLockText(
  {
    lockText,
    lockFileName,
  }: {
    readonly lockText: string;
    readonly lockFileName: string;
  },
): unknown {
  try {
    return JSON.parse(lockText,);
  }
  catch (error) {
    throw new ChromapmLockError(
      `${lockFileName} is not valid JSON (${String(error,)})`,
      { cause: error, },
    );
  }
}

/**
 Reads this tool's row out of the text of a lock.

 The ids looked for are the tree's own: `chromapm` in a tree of the era since the rename, and the two spellings the era
 before it wrote, so a lock keeps working while either of those is present.

 @param lockText - Content of the lock file

 @param lockFileName - Name of that lock file, which every refusal quotes

 @param toolIds - The ids this tree's lock can hold the tool's row under, its own era's only

 @param platformId - The lock's platform id, for example `linux-x64`

 @returns The locked id, version and the archive row for the platform

 @throws ChromapmLockError when the text is not JSON, holds no row for this tool, or the row has no version

 @example
 ```ts
 const locked = readLockedChromapm({ lockText, lockFileName: 'chromapm.lock.json', toolIds: PRIMARY_LAYOUT.toolIds, platformId: 'linux-x64', },);
 ```
 */
export function readLockedChromapm(
  {
    lockText,
    lockFileName,
    toolIds,
    platformId,
  }: {
    readonly lockText: string;
    readonly lockFileName: string;
    readonly toolIds: readonly string[];
    readonly platformId: string;
  },
): LockedChromapm {
  /**
   Parsed lock; its shape is checked below.
   */
  const lock = parseLockText({
    lockText,
    lockFileName,
  },);
  if ((!isRecord(lock,)) || (!isRecord(lock.tools,)))
    throw new ChromapmLockError(`${lockFileName} has no "tools" object`,);
  /**
   The row this tool is recorded under, and its id.
   */
  const found = toolIds.map(function rowOf(toolId,): ToolRow {
    return {
      toolId,
      row: isRecord(lock.tools,) ? lock.tools[toolId] : undefined,
    };
  },)
    .find(function isRecorded(entry,) {
      return isRecord(entry.row,);
    },);
  if (found === undefined)
    throw new ChromapmLockError(
      `${lockFileName} has no row for this tool under ${
        toolIds.map(function quoted(toolId,) {
          return `"${toolId}"`;
        },)
          .join(' or ',)}`,
    );
  /**
   The tool's row.
   */
  const tool = found.row;
  if (!isRecord(tool,))
    throw new ChromapmLockError(`${lockFileName} has no row for this tool`,);
  /**
   The version the lock records.
   */
  const {version} = tool;
  if (((typeof version) !== 'string') || (version === ''))
    throw new ChromapmLockError(`the "${found.toolId}" row of ${lockFileName} has no version`,);
  /**
   The archive rows by platform id.
   */
  const {artifacts} = tool;
  /**
   The row for this platform.
   */
  const row = isRecord(artifacts,) ? artifacts[platformId] : {};
  if (isRecord(row,) && ((typeof row.url) === 'string')
    && ((typeof row.sha256) === 'string'))
    return {
      toolId: found.toolId,
      version,
      archive: {
        found: true,
        row: {
          url: row.url,
          sha256: row.sha256
            .toLowerCase(),
        },
      },
    };
  return {
    toolId: found.toolId,
    version,
    archive: { found: false, },
  };
}

//endregion The lock: version and archive row

//region The platform: the lock's id for this machine

/**
 The lock's platform id for a machine.

 @param platform - Node's `process.platform`

 @param arch - Node's `process.arch`

 @param musl - Whether the machine's C library is musl (only a Linux machine is asked)

 @returns For example `linux-x64`, `linux-arm64-musl` or `macos-arm64`

 @example
 ```ts
 lockPlatformId({ platform: 'linux', arch: 'x64', musl: false, },); // 'linux-x64'
 ```
 */
export function lockPlatformId(
  {
    platform,
    arch,
    musl,
  }: {
    readonly platform: string;
    readonly arch: string;
    readonly musl: boolean;
  },
): string {
  /**
   Operating system names the lock uses where Node's differ.
   */
  const systemNames: Readonly<Record<string, string>> = {
    darwin: 'macos',
    win32: 'windows',
  };
  /**
   The operating system part of the id.
   */
  const system = systemNames[platform] ?? platform;
  /**
   The C library suffix, only for Linux.
   */
  const suffix = (platform === 'linux') && musl ? '-musl' : '';
  return `${system}-${arch}${suffix}`;
}

/**
 Whether `/lib` holds a musl loader (`ld-musl-<arch>.so.1`), which is how a musl Linux is told from a glibc one.

 @returns True on a musl machine; false on glibc, and when `/lib` cannot be read

 @example
 ```ts
 const musl = await hasMuslLoader();
 ```
 */
async function hasMuslLoader(): Promise<boolean> {
  try {
    return (await readdir('/lib',)).some(function isMuslLoader(name,) {
      return name.startsWith('ld-musl-',);
    },);
  }
  catch (error) {
    // No readable /lib: the machine counts as glibc, whose rows the lock has for every Linux platform it lists.
    console.error(`[toolchain] could not read /lib to tell musl from glibc: ${String(error,)}`,);
    return false;
  }
}

/**
 The lock's platform id of this machine.

 @returns For example `linux-x64`

 @example
 ```ts
 const platformId = await hostLockPlatformId();
 ```
 */
export async function hostLockPlatformId(): Promise<string> {
  return lockPlatformId({
    platform: process.platform,
    arch: process.arch,
    musl: (process.platform === 'linux') && await hasMuslLoader(),
  },);
}

//endregion The platform: the lock's id for this machine

//region The program's own answer

/**
 Extracts the version from the first line `<program> --version` prints (`chromapm 0.3.0`).

 The banner must begin with the tree's own program name: a copy of the other era's program at a path this tree looks at is
 not this tree's program, whatever version it prints.

 @param output - Standard output of `--version`

 @param programName - The name this tree's program answers to

 @returns The version, or an empty string when the output is not that line

 @example
 ```ts
 parseVersionOutput({ output: 'chromapm 0.3.0\n', programName: PROGRAM_NAME, },); // '0.3.0'
 ```
 */
export function parseVersionOutput(
  {
    output,
    programName,
  }: {
    readonly output: string;
    readonly programName: string;
  },
): string {
  /**
   The words of the first line.
   */
  const words = output.trim()
    .split('\n',)[0]
    ?.trim()
    .split(' ',)
    ?? [];
  return ((words[0] === programName) && (words.length === 2)) ? (words[1] ?? '') : '';
}

//endregion The program's own answer

//region Versions and the toolchain root

/**
 How many numeric parts of a version order it (`major.minor.patch`).
 */
const CORE_PARTS = 3;

/**
 The first three numeric parts of a version, missing or non-numeric parts counting as 0 (`0.2.1-rc.1` is `[0, 2, 1]`).

 @param version - Version text

 @returns Three numbers

 @example
 ```ts
 numericCore('0.2.10',); // [0, 2, 10]
 ```
 */
function numericCore(version: string,): readonly number[] {
  /**
   The text before the first `-` or `+`.
   */
  const core = version.split('+',)[0]
    ?.split('-',)[0]
    ?? '';
  /**
   The parts as whole numbers, a part that is not a number counting as 0.
   */
  const parts = core.split('.',)
    .map(function toNumber(piece,) {
      return Math.trunc(Number(piece,),) || 0;
    },);
  return Array.from(
    { length: CORE_PARTS, },
    function partAt(
      _unused,
      index,
    ) {
      return parts[index] ?? 0;
    },
  );
}

/**
 The pre-release text of a version: after the first `-` and before any `+`.

 @param version - Version text

 @returns An empty list for a release, else a list holding the text (empty for `1.0.0-`)

 @example
 ```ts
 preReleaseOf('0.2.2-rc.1+build',); // ['rc.1']
 ```
 */
function preReleaseOf(version: string,): readonly string[] {
  return version.includes('-',) ? [version.slice(version.indexOf('-',) + 1,)
    .split('+',)[0]
    ?? '',] : [];
}

/**
 Whether a pre-release identifier is made of ASCII digits only.

 @param identifier - One dot-separated pre-release identifier

 @returns True for a non-empty run of digits

 @example
 ```ts
 isNumericIdentifier('10',); // true
 ```
 */
function isNumericIdentifier(identifier: string,): boolean {
  return (identifier !== '')
    && Array.from(identifier,)
      .every(function isDigit(character,) {
        return (character >= '0') && (character <= '9');
      },);
}

/**
 Orders two pre-release identifiers by SemVer 2.0.0: two numeric ones as numbers, a numeric one below an alphanumeric one, two
 alphanumeric ones by ASCII (UTF-16 code unit) order.

 @param left - Identifier from the first version

 @param right - Identifier from the second version

 @returns A negative number, 0, or a positive number

 @example
 ```ts
 compareIdentifiers({ left: '2', right: '10', },); // negative
 ```
 */
function compareIdentifiers(
  {
    left,
    right,
  }: {
    readonly left: string;
    readonly right: string;
  },
): number {
  if (isNumericIdentifier(left,) && isNumericIdentifier(right,))
    return Number(left,) - Number(right,);
  if (isNumericIdentifier(left,))
    return -1;
  if (isNumericIdentifier(right,))
    return 1;
  if (left === right)
    return 0;
  return left < right ? -1 : 1;
}

/**
 Orders two pre-release texts by SemVer 2.0.0 (`rc.2` is below `rc.10`, `alpha` below `alpha.1`): identifier by identifier, and when
 all shared ones are equal the text with more identifiers is newer.

 @param left - Pre-release text of the first version

 @param right - Pre-release text of the second version

 @returns A negative number, 0, or a positive number

 @example
 ```ts
 comparePreRelease({ left: 'rc.2', right: 'rc.10', },); // negative
 ```
 */
function comparePreRelease(
  {
    left,
    right,
  }: {
    readonly left: string;
    readonly right: string;
  },
): number {
  /**
   The dot-separated identifiers of the first text.
   */
  const leftIdentifiers = left.split('.',);
  /**
   The dot-separated identifiers of the second text.
   */
  const rightIdentifiers = right.split('.',);
  /**
   The first identifier pair that differs, if any.
   */
  const firstDifference = leftIdentifiers.map(function compareAt(
    identifier,
    index,
  ) {
    return index < rightIdentifiers.length
      ? compareIdentifiers({
        left: identifier,
        right: rightIdentifiers[index] ?? '',
      },)
      : 0;
  },)
    .find(function differs(delta,) {
      return delta !== 0;
    },);
  return firstDifference ?? (leftIdentifiers.length - rightIdentifiers.length);
}

/**
 Orders two versions: by the numeric core as numbers (`0.2.10` is newer than `0.2.9`), then a release above its own
 pre-release, as the program does (`version.rs`, `compare_versions`), and then pre-release texts by SemVer 2.0.0 precedence
 (`rc.2` below `rc.10`), where the program compares them as plain text. The repository has SemVer comparisons in
 `package/config/pnpr/src/version-order.ts` and `package/dependency-catalog/core-rust/src/semver.ts`; this module cannot import a
 workspace package because it must run before `pnpm install`, so it carries the same rule.

 @param left - First version

 @param right - Second version

 @returns A negative number when `left` is older, 0 when equal, a positive number when newer

 @example
 ```ts
 compareVersions({ left: '0.2.10', right: '0.2.9', },); // 1
 ```
 */
export function compareVersions(
  {
    left,
    right,
  }: {
    readonly left: string;
    readonly right: string;
  },
): number {
  /**
   The first numeric difference, if any.
   */
  const byCore = numericCore(left,)
    .map(function difference(
      part,
      index,
    ) {
      return part - (numericCore(right,)[index] ?? 0);
    },)
    .find(function isDifferent(delta,) {
      return delta !== 0;
    },);
  if (byCore !== undefined)
    return byCore;
  /**
   The pre-release text of the left version, none for a release.
   */
  const [leftPre,] = preReleaseOf(left,);
  /**
   The pre-release text of the right version, none for a release.
   */
  const [rightPre,] = preReleaseOf(right,);
  if ((leftPre === undefined) && (rightPre === undefined))
    return 0;
  if (leftPre === undefined)
    return 1;
  if (rightPre === undefined)
    return -1;
  return comparePreRelease({
    left: leftPre,
    right: rightPre,
  },);
}

/**
 Refuses a version that is not one plain directory name, because it is joined onto the toolchain root and a crafted lock must
 not reach outside the tool's directory (`segment.rs`, `check_version`): empty, `.`, `..`, a separator, NUL, a leading dot,
 and `current`.

 @param version - Version text from the lock

 @throws ChromapmLockError when the version could not be a directory name

 @example
 ```ts
 checkVersionName('0.2.1',);
 ```
 */
export function checkVersionName(version: string,): void {
  if (
    (version === '') || (version === '.')
      || (version === '..')
      || version.includes('/',)
      || version.includes('\\',)
      || version.includes('\0',)
      || version.startsWith('.',)
      || (version === CURRENT_LINK_NAME)
  ) {
    throw new ChromapmLockError(
      `the version "${version}" that the lock names for this tool is not one plain directory name, so nothing is installed under it`,
    );
  }
}

/**
 The data home the tool keeps its toolchain roots in: `$XDG_DATA_HOME`, else `$HOME/.local/share` (`$USERPROFILE` when there
 is no `$HOME`) (`scope.rs`, `data_home`).

 @param environment - Environment variables

 @returns Absolute path of the data home

 @throws ChromapmLockError when neither the data home nor a home directory can be found

 @example
 ```ts
 const dataHome = dataHomeOf(process.env,);
 ```
 */
function dataHomeOf(environment: Readonly<NodeJS.ProcessEnv>,): string {
  /**
   The explicit data home, if the variable is set and not empty.
   */
  const explicit = environment.XDG_DATA_HOME;
  if ((explicit !== undefined) && (explicit !== ''))
    return explicit;
  /**
   The home directory.
   */
  const home = environment.HOME ?? environment.USERPROFILE;
  if ((home === undefined) || (home === ''))
    throw new ChromapmLockError('neither HOME nor USERPROFILE nor XDG_DATA_HOME is set, so the toolchain root cannot be found',);
  return join(
    home,
    '.local',
    'share',
  );
}

/**
 The toolchain root the installer installs into for a worktree: `<data home>/monochromatic-dev/toolchain`
 (`scope.rs`, `repo_scope`). A fetched copy is installed here.

 @param environment - Environment variables

 @returns Absolute path of the toolchain root

 @throws ChromapmLockError when neither the data home nor a home directory can be found

 @example
 ```ts
 const root = toolchainRootOf(process.env,);
 ```
 */
export function toolchainRootOf(environment: Readonly<NodeJS.ProcessEnv>,): string {
  return join(
    dataHomeOf(environment,),
    'monochromatic-dev',
    'toolchain',
  );
}

/**
 Every toolchain root a copy of this repository's tool can sit in: the repository root `toolchain` and the machine-global
 `toolchain-global`, in the order the tool lists them (`scope.rs`, `toolchain_roots`). The owner's rule is that this
 repository's tools are one set across both roots and the newest copy wins wherever it is.

 @param environment - Environment variables

 @returns Absolute paths of the two roots

 @throws ChromapmLockError when neither the data home nor a home directory can be found

 @example
 ```ts
 const roots = toolchainRootsOf(process.env,); // ['.../monochromatic-dev/toolchain', '.../monochromatic-dev/toolchain-global']
 ```
 */
export function toolchainRootsOf(environment: Readonly<NodeJS.ProcessEnv>,): readonly string[] {
  /**
   The directory that holds both roots.
   */
  const base = join(
    dataHomeOf(environment,),
    'monochromatic-dev',
  );
  return [
    join(
      base,
      'toolchain',
    ),
    join(
      base,
      'toolchain-global',
    ),
  ];
}

//endregion Versions and the toolchain root
