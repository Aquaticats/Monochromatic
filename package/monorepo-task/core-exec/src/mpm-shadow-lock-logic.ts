/**
 Finding, and when needed fetching, the copy of this repository's toolchain tool a lock names.

 The root `toolchain:*` tasks run the tool, and the copy on a developer's `PATH` can be older than the lock: a plan field
 that a newer copy writes (for example `tools.chromapm.options.tagPrefix`) is "not a known field" to an older one, which
 exits 2 before doing anything. So these tasks do not run whatever `PATH` offers. The owner's rule ("At least the lock's
 version"):

 - Run the newest installed copy of this repository's tool whose version is at or above the lock's. Copies are looked for
   under both exposure links (`.cache/toolchain-bin/chromapm` and the older `.cache/toolchain-bin/mpm-shadow`), and in the
   finished version folders of both store folders of both toolchain roots. When the copy that runs is newer than the lock, a
   note says so, names the lock file it compared (a repository of worktrees holds one lock each) and the upgrade command that
   moves that lock.
 - Only when no such copy exists, fetch the lock's archive for this platform, check it against the SHA-256 beside it, and
   install it into the toolchain root as the program's own installer does (`mpm-shadow-lock-install.ts`).
 - A copy older than the lock never runs.

 The same fetch-and-check steps are in `.github/actions/repo-tools-setup/action.yml` for CI, which runs `repo-tools-setup.ts`
 beside this module (also from source, with the Node already on `PATH`); this module is the developer-machine counterpart. It
 and its sibling modules import only `node:` modules, so that they run from source on a checkout that has no `node_modules`
 yet.

 A platform the lock has no archive row for (the tool's row is Linux-only) cannot be fetched, so there the copy on `PATH` is
 used and a note says so.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  type VersionAnswer,
  VERSION_TIMEOUT_MS,
  versionOf,
} from './mpm-shadow-lock-fetch.ts';
import {
  findProgramUnder,
  isFinishedVersion,
  listVersionNames,
  SEARCH_DEPTH,
} from './mpm-shadow-lock-folder.ts';
import { installLockedArchive, } from './mpm-shadow-lock-install.ts';
import {
  EXPOSURE_LINKS,
  pathExists,
  PROGRAM_NAMES,
  type ToolchainLayout,
  TOOL_DIRECTORY_NAMES,
} from './mpm-shadow-lock-layout.ts';
import {
  ChromapmLockError,
  compareVersions,
  lockFilePath,
  olderLockNote,
  readLockedChromapm,
} from './mpm-shadow-lock-read.ts';

/**
 Where the copy to run came from.

 `toolchain-bin` is an exposure link the tool maintains in the worktree, `toolchain-root` a finished version folder of a
 toolchain root, `downloaded` the lock's archive fetched, checked and installed now, and `path` the copy from `PATH` because
 the lock has no archive row for this platform.

 @example
 ```ts
 const source: ChromapmSource = 'downloaded';
 ```
 */
export type ChromapmSource = 'toolchain-bin' | 'toolchain-root' | 'downloaded' | 'path';

/**
 The copy to run and where it came from.

 @example
 ```ts
 const copy: ResolvedChromapm = { binary: '/repo/.cache/toolchain-bin/chromapm', source: 'toolchain-bin', version: '0.3.0', };
 ```
 */
export type ResolvedChromapm = {
  /**
   Absolute path of the copy to run, or the program's name when it is found through `PATH`
   */
  readonly binary: string;
  /**
   Where it came from
   */
  readonly source: ChromapmSource;
  /**
   The version of the copy that runs: the lock's version or a newer one
   */
  readonly version: string;
};

/**
 Inputs of {@link resolveLockedChromapm}.

 @example
 ```ts
 const options: ResolveOptions = { root: '/repo', layout: PRIMARY_LAYOUT, toolchainRoot, platformId: 'linux-x64', download: downloadBytes, log: console.error, };
 ```
 */
export type ResolveOptions = {
  /**
   Repository root, where the lock and `.cache` are
   */
  readonly root: string;
  /**
   The tree's layout, which names its lock file and the store a fetched copy goes in
   */
  readonly layout: ToolchainLayout;
  /**
   The toolchain root a fetched copy is installed into
   */
  readonly toolchainRoot: string;
  /**
   Every toolchain root a copy can sit in (the repository root and the machine-global one); the newest copy wins wherever it is
   */
  readonly scannedRoots: readonly string[];
  /**
   The lock's platform id of this machine
   */
  readonly platformId: string;
  /**
   Fetches an archive's bytes
   */
  readonly download: (url: string,) => Promise<Uint8Array>;
  /**
   Prints one note for the person running the task (standard error, so that standard output stays the program's)
   */
  readonly log: (line: string,) => void;
};

/**
 An installed copy of the tool that printed its version.

 @example
 ```ts
 const candidate: Candidate = { binary: '/x/chromapm', version: '0.3.1', source: 'toolchain-root', };
 ```
 */
type Candidate = {
  readonly binary: string;
  readonly version: string;
  readonly source: 'toolchain-bin' | 'toolchain-root';
};

/**
 What one of the program's names answered when it was asked through `PATH`.

 @example
 ```ts
 const answer: NamedAnswer = { name: 'chromapm', answer: { usable: false, reason: 'ENOENT', }, };
 ```
 */
type NamedAnswer = {
  readonly name: string;
  readonly answer: VersionAnswer;
};

/**
 What a look at the installed copies found.

 @example
 ```ts
 const found: Candidates = { candidates: [], notes: [], };
 ```
 */
type Candidates = {
  /**
   Copies that print a version, the exposure links first, then each store's newest first
   */
  readonly candidates: readonly Candidate[];
  /**
   Why other copies were passed over
   */
  readonly notes: readonly string[];
};

/**
 Reads the text of the tree's lock.

 @param lockFile - Path of the lock

 @returns The lock's text

 @throws ChromapmLockError when the file cannot be read

 @example
 ```ts
 const lockText = await readLockText('/repo/chromapm.lock.json',);
 ```
 */
async function readLockText(lockFile: string,): Promise<string> {
  try {
    return await readFile(
      lockFile,
      'utf8',
    );
  }
  catch (error) {
    throw new ChromapmLockError(
      `could not read ${lockFile} (${String(error,)})`,
      { cause: error, },
    );
  }
}

/**
 Asks one existing program for its version.

 @param binary - Path of the program

 @param label - How the notes name it

 @param source - Where it was found

 @returns The candidate when it printed a version, else the note on why it was passed over

 @example
 ```ts
 const asked = await askVersion({ binary, label: '.cache/toolchain-bin/chromapm', source: 'toolchain-bin', },);
 ```
 */
async function askVersion(
  {
    binary,
    label,
    source,
  }: {
    readonly binary: string;
    readonly label: string;
    readonly source: 'toolchain-bin' | 'toolchain-root';
  },
): Promise<{ readonly candidate: Candidate; } | { readonly note: string; }> {
  /**
   What the program says it is.
   */
  const answer = await versionOf({
    binary,
    timeoutMs: VERSION_TIMEOUT_MS,
  },);
  if (answer.usable)
    return { candidate: {
      binary,
      version: answer.version,
      source,
    }, };
  return { note: `${label} does not run (${answer.reason})`, };
}

/**
 What each version folder of one store folder says, as candidates or as the reasons they were passed over.

 @param toolDirectory - A store folder of a toolchain root

 @returns What every version folder there answered

 @example
 ```ts
 const asked = await askStore(join(toolchainRoot, TOOL_DIRECTORY_NAME,),);
 ```
 */
async function askStore(toolDirectory: string,): Promise<readonly ({ readonly candidate: Candidate; } | { readonly note: string; })[]> {
  /**
   The names of its version folders, newest first.
   */
  const names = await listVersionNames(toolDirectory,);
  return await Promise.all(names.map(async function askFolder(name,) {
    /**
     The version folder.
     */
    const folder = join(
      toolDirectory,
      name,
    );
    /**
     Path of the program, empty when the install did not finish.
     */
    const binary = (await isFinishedVersion(folder,)) ? await findProgramUnder({
      directory: folder,
      depth: SEARCH_DEPTH,
    },) : '';
    if (binary === '')
      return { note: `${folder} is not a finished install`, };
    return await askVersion({
      binary,
      label: folder,
      source: 'toolchain-root',
    },);
  },),);
}

/**
 Looks at the copies installed for this repository: each exposure link in the worktree, and every finished version folder of
 both store folders of every toolchain root.

 @param root - Repository root

 @param scannedRoots - Every toolchain root a copy can sit in

 @returns The copies that print a version and the reasons the others were passed over

 @example
 ```ts
 const { candidates, notes, } = await gatherCandidates({ root, scannedRoots, },);
 ```
 */
async function gatherCandidates(
  {
    root,
    scannedRoots,
  }: {
    readonly root: string;
    readonly scannedRoots: readonly string[];
  },
): Promise<Candidates> {
  /**
   Each exposure link that is there, asked; both eras' links can name a copy.
   */
  const linkAsked = await Promise.all(EXPOSURE_LINKS.map(async function askLink(relativeLink,) {
    if (!(await pathExists(join(
      root,
      relativeLink,
    ),)))
      return [];
    return [await askVersion({
      binary: join(
        root,
        relativeLink,
      ),
      label: relativeLink,
      source: 'toolchain-bin',
    },),];
  },),);
  /**
   Every store folder of every root, asked.
   */
  const rootAsked = await Promise.all(scannedRoots.flatMap(function storesOf(scannedRoot,) {
    return TOOL_DIRECTORY_NAMES.map(function underRoot(name,) {
      return join(
        scannedRoot,
        name,
      );
    },);
  },)
    .map(function askEach(toolDirectory,) {
      return askStore(toolDirectory,);
    },),);
  /**
   Everything that was asked, the links first.
   */
  const asked = [
    ...linkAsked.flat(),
    ...rootAsked.flat(),
  ];
  return {
    candidates: asked.flatMap(function candidatesOf(entry,) {
      return 'candidate' in entry ? [entry.candidate,] : [];
    },),
    notes: asked.flatMap(function notesOf(entry,) {
      return 'note' in entry ? [entry.note,] : [];
    },),
  };
}

/**
 The last resort on a platform for which the lock has no archive row and no installed copy is at or above the lock's version:
 the copy on `PATH`, but only when it prints a version at or above the lock's. A copy older than the lock never runs here
 either.

 @param lockedVersion - The version the lock names

 @param lockFile - Path of the lock, named in the note of a copy that runs

 @param toolId - The id the lock holds this tool's row under, named in that note's upgrade command

 @param programName - The program's name in this tree, which the notes and refusals use

 @param platformId - The lock's platform id of this machine

 @param passedOver - Why the installed copies were passed over, for the message when this one is refused too

 @param log - Prints one note for the person running the task

 @returns The `PATH` copy as the one to run

 @throws ChromapmLockError when no copy on `PATH` runs or any of them is older than the lock's version

 @example
 ```ts
 const copy = await usePathCopy({ lockedVersion: '0.3.0', lockFile: '/repo/chromapm.lock.json', toolId: 'chromapm', programName: 'chromapm', platformId: 'macos-arm64', passedOver: [], log, },);
 ```
 */
async function usePathCopy(
  {
    lockedVersion,
    lockFile,
    toolId,
    programName,
    platformId,
    passedOver,
    log,
  }: {
    readonly lockedVersion: string;
    readonly lockFile: string;
    readonly toolId: string;
    readonly programName: string;
    readonly platformId: string;
    readonly passedOver: readonly string[];
    readonly log: (line: string,) => void;
  },
): Promise<ResolvedChromapm> {
  /**
   What each name the program has said through `PATH`, in the order the names are tried.
   */
  const answers = await Promise.all(PROGRAM_NAMES.map(async function askName(name,): Promise<NamedAnswer> {
    return {
      name,
      answer: await versionOf({
        binary: name,
        timeoutMs: VERSION_TIMEOUT_MS,
      },),
    };
  },),);
  /**
   The copies that run and are at or above the lock's version.
   */
  const usable = answers.filter(function isUsable(entry,) {
    return entry.answer
      .usable
      && (compareVersions({
        left: entry.answer
          .usable ? entry.answer
            .version : '',
        right: lockedVersion,
      },) >= 0);
  },);
  /**
   Why no copy can run, for the refusals.
   */
  const context = `${lockFile} has no ${programName} archive for ${platformId}, so none can be fetched${
     passedOver.length === 0 ? '' : ` (${passedOver.join('; ',)})`}`;
  /**
   Why each name was refused, for the message when none of them can run.
   */
  const refused = answers.map(function describe(entry,) {
    return `${entry.name} on PATH ${entry.answer
      .usable
      ? `is ${entry.answer
        .version}, older than the lock's ${lockedVersion}, which never runs`
      : `does not run (${entry.answer
        .reason})`}`;
  },);
  /**
   The first name that can run, the primary one first.
   */
  const [best,] = usable;
  if (best === undefined) {
    throw new ChromapmLockError(
      `${context}, and no ${PROGRAM_NAMES.join(' or ',)} on PATH can run it (${refused.join('; ',)}); install ${programName} ${lockedVersion} or newer, or run \`${programName} setup\``,
    );
  }
  /**
   The version of the copy that runs.
   */
  const usedVersion = best.answer
    .usable ? best.answer
      .version : '';
  log(`${context}, so ${best.name} on PATH (${usedVersion}) is used`,);
  if (compareVersions({
    left: usedVersion,
    right: lockedVersion,
  },) > 0)
    log(
      olderLockNote({
        lockFile,
        lockedVersion,
        usedVersion,
        toolId,
      },),
    );
  return {
    binary: best.name,
    source: 'path',
    version: usedVersion,
  };
}

/**
 Finds the copy to run: the newest installed one at or above the version the tree's lock names, else the lock's archive
 fetched, checked and installed.

 @param root - Repository root

 @param layout - The tree's layout, which names its lock file and the store a fetched copy goes in

 @param toolchainRoot - The toolchain root a fetched copy is installed into

 @param scannedRoots - Every toolchain root a copy can sit in: the repository root and the machine-global one

 @param platformId - The lock's platform id of this machine

 @param download - Fetches an archive's bytes

 @param log - Prints one note for the person running the task

 @returns The copy to run and where it came from

 @throws ChromapmLockError when the lock cannot be read, or a needed download fails its SHA-256 or version check

 @example
 ```ts
 const copy = await resolveLockedChromapm({ root, layout, toolchainRoot, scannedRoots, platformId: 'linux-x64', download: downloadBytes, log: console.error, },);
 ```
 */
export async function resolveLockedChromapm(
  {
    root,
    layout,
    toolchainRoot,
    scannedRoots,
    platformId,
    download,
    log,
  }: ResolveOptions,
): Promise<ResolvedChromapm> {
  /**
   Path of the lock this run compares, named in every note and in every failure that names a version.
   */
  const lockFile: string = lockFilePath({
    root,
    layout,
  },);
  /**
   What the lock names for this platform.
   */
  const locked = readLockedChromapm({
    lockText: await readLockText(lockFile,),
    lockFileName: layout.lockFileName,
    platformId,
  },);
  /**
   The installed copies that print a version, and the reasons the others were passed over.
   */
  const {
    candidates,
    notes,
  } = await gatherCandidates({
    root,
    scannedRoots,
  },);
  /**
   The copies that are at or above the lock's version, the newest first; an exposure link wins a tie because it comes first.
   */
  const eligible = candidates.filter(function isAtOrAboveLock(candidate,) {
    return compareVersions({
      left: candidate.version,
      right: locked.version,
    },) >= 0;
  },)
    .toSorted(function newestFirst(
      left,
      right,
    ) {
      return compareVersions({
        left: right.version,
        right: left.version,
      },);
    },);
  /**
   The copy that runs, when there is one.
   */
  const [best,] = eligible;
  if (best !== undefined) {
    if (compareVersions({
      left: best.version,
      right: locked.version,
    },) > 0)
      log(
        olderLockNote({
          lockFile,
          lockedVersion: locked.version,
          usedVersion: best.version,
          toolId: locked.toolId,
        },),
      );
    return {
      binary: best.binary,
      source: best.source,
      version: best.version,
    };
  }
  /**
   Why no installed copy runs: those that print a version are older than the lock.
   */
  const older = candidates.map(function describeOlder(candidate,) {
    return `${candidate.binary} is ${layout.programName} ${candidate.version}, older than the lock's ${locked.version}, and never runs`;
  },);
  /**
   Every reason a copy was passed over.
   */
  const passedOver = [
    ...older,
    ...notes,
  ];
  if (!locked.archive
    .found) {
    return await usePathCopy({
      lockedVersion: locked.version,
      lockFile,
      toolId: locked.toolId,
      programName: layout.programName,
      platformId,
      passedOver,
      log,
    },);
  }
  /**
   The passed-over copies as one clause, empty when there were none.
   */
  const clause = passedOver.length === 0 ? '' : ` (${passedOver.join('; ',)})`;
  log(`${lockFile} names ${layout.programName} ${locked.version} and no installed copy is at that version or above${clause}; fetching its archive for ${platformId}`,);
  /**
   The new copy, installed into the toolchain root.
   */
  const binary = await installLockedArchive({
    toolchainRoot,
    layout,
    version: locked.version,
    row: locked.archive
      .row,
    download,
    log,
  },);
  log(`fetched and verified ${layout.programName} ${locked.version} (SHA-256 ${locked.archive
    .row
    .sha256}), running ${binary}`,);
  return {
    binary,
    source: 'downloaded',
    version: locked.version,
  };
}
