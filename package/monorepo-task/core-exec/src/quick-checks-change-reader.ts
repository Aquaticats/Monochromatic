/**
 Reading one checkout's change for the quick-checks command: its repository root, the commit the change starts after, the
 paths it touches, each changed file's old and new text for the program-word selectors, and the dependency graph the
 pushed checks close their coverage over.

 The base commit is the caller's, or the merge base of `origin/main` and `HEAD` read from the checkout's own history;
 this module never fetches. Every read goes through an injected Git runner, so a unit test can answer a change without a
 repository.

 @module
 */

import {
  access,
} from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';

import { SelectionError, } from './ci-push-checks-error.ts';
import {
  changedPathsOf,
  commitOf,
  fileTextOf,
  fileTextsOf,
  mergeBaseOf,
} from './ci-push-checks-git.ts';
import { manifestsOf, } from './ci-push-checks-manifest-reads.ts';
import {
  type DependencyGraph,
  manifestGraphOf,
} from './ci-push-checks-manifests.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
  type ProgramRequest,
  type ProgramRun,
  type ProgramRunner,
} from './ci-push-checks-types.ts';
import {
  runProgram as runStepProgram,
} from './github-actions-step-support-program.ts';
import { rustToolchainVersionChangedOf, } from './quick-checks-selection.ts';
import type {
  ChangeView,
  QuickCheck,
} from './quick-checks-types.ts';

//region Constants

/**
 The file whose presence marks the repository root.
 */
const ROOT_MARKER = 'pants.toml';

/**
 The revision the default base is the merge base with.
 */
const MAIN_REFERENCE = 'origin/main';

/**
 The lock file whose Rust version selects the toolchain check.
 */
const TOOL_LOCK_PATH = 'chromapm.lock.json';

//endregion Constants

//region The checkout and its Git runner

/**
 Whether a path exists.

 @param path - the absolute path to ask about

 @returns whether the path exists

 @example
 ```ts
 await pathExists('/repo/pants.toml');
 ```
 */
async function pathExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    // A path that does not exist answers falsely, which is the only failure this walk treats as absence.
    void String(error,);
    return false;
  }
}

/**
 The repository root at or above one folder.

 @param start - the absolute folder the walk starts at

 @returns the absolute repository root

 @throws {@link SelectionError} when no folder above holds the repository marker

 @example
 ```ts
 await repositoryRootOf('/repo/package');
 ```
 */
export async function repositoryRootOf(start: string,): Promise<string> {
  /**
   Every folder from the starting one up to the filesystem root, nearest first.
   */
  const folders: string[] = [];
  /**
   The folder the walk has reached.
   */
  let current = resolve(start,);
  while (current !== dirname(current,)) {
    folders.push(current,);
    current = dirname(current,);
  }
  folders.push(current,);
  /**
   Whether each folder holds the repository marker.
   */
  const markers = await Promise.all(folders.map(function markerOf(folder: string,): Promise<boolean> {
    return pathExists(join(
      folder,
      ROOT_MARKER,
    ),);
  },),);
  /**
   The index of the nearest folder holding the marker, or none.
   */
  const foundAt = markers.indexOf(true,);
  /**
   The nearest folder holding the marker, when one does.
   */
  const found = folders[foundAt];
  if (found === undefined) {
    throw new SelectionError(`${start} is not inside a repository holding ${ROOT_MARKER}`,);
  }
  return found;
}

/**
 The Git program every read of a change goes through, started in the repository root.

 @param root - the repository root

 @returns the runner

 @throws {@link SelectionError} when Git cannot be started

 @example
 ```ts
 gitRunnerOf({ root: '/repo' });
 ```
 */
export function gitRunnerOf({
  root,
}: {
  readonly root: string;
},): ProgramRunner {
  return async function runGit(request: ProgramRequest,): Promise<ProgramRun> {
    /**
     What Git answered, with both streams captured.
     */
    const result = await runStepProgram({
      file: request.program,
      args: request.args,
      cwd: root,
      captureStdout: true,
      captureStderr: true,
      reportStartFailure: false,
      ...(request.input === undefined ? {} : { input: request.input, }),
    },);
    if (result.startErrorCode !== undefined) {
      throw new SelectionError(`${request.program} could not be started: ${result.startErrorCode}`,);
    }
    return {
      code: result.status,
      stdout: result.stdout,
      stderr: result.stderr,
    };
  };
}

//endregion The checkout and its Git runner

//region The base and the changed paths

/**
 The base commit named on the command line.

 @param args - the arguments after the program's name

 @returns the commit the caller named, or nothing when it named none

 @throws {@link SelectionError} when an argument is unknown or `--base` has no value

 @example
 ```ts
 requestedBaseOf(['--base', 'origin/main']);
 ```
 */
export function requestedBaseOf(args: readonly string[],): Absence<string> {
  if (args.length === 0) return NOTHING_FOUND;
  /**
   The flag, its commit and every argument after them.
   */
  const [first = '', second = '', ...rest] = args;
  if (first !== '--base') throw new SelectionError(`unknown argument: ${first}`,);
  if (second === '') throw new SelectionError('--base needs one commit to compare against',);
  if (second.startsWith('--',)) throw new SelectionError('--base needs one commit to compare against',);
  if (rest.length > 0) throw new SelectionError('--base needs one commit to compare against',);
  return present(second,);
}

/**
 The commit the change is compared against: the caller's commit, or the merge base with `origin/main` without fetching.

 @param requested - the caller's base, or nothing when it named none

 @param runner - the Git program every read goes through

 @param headCommit - the commit under test

 @returns the base commit's full identifier

 @throws {@link SelectionError} when the commit is unknown or `origin/main` shares no history with the head

 @example
 ```ts
 await baseCommitOf({ requested: NOTHING_FOUND, runner, headCommit: head });
 ```
 */
export async function baseCommitOf({
  requested,
  runner,
  headCommit,
}: {
  readonly requested: Absence<string>;
  readonly runner: ProgramRunner;
  readonly headCommit: string;
},): Promise<string> {
  if (requested.present) {
    /**
     The commit the caller named, resolved in this checkout.
     */
    const found = await commitOf({
      runner,
      revision: requested.value,
    },);
    if (!found.present) {
      throw new SelectionError(`--base names no commit this checkout holds: ${requested.value}`,);
    }
    return found.value;
  }
  /**
   The merge base of `origin/main` and the head, or nothing when they share no commit.
   */
  const base = await mergeBaseOf({
    runner,
    left: MAIN_REFERENCE,
    right: headCommit,
  },);
  if (!base.present) {
    throw new SelectionError(`this checkout shares no commit with ${MAIN_REFERENCE}, and the command does not fetch; pass --base <commit>`,);
  }
  return base.value;
}

/**
 Every program word the quick-checks table asks a changed file's text for, lowercased and once each.

 @param checks - the quick-checks table

 @returns the words to look for

 @example
 ```ts
 programWordsOf(QUICK_CHECKS);
 ```
 */
function programWordsOf(checks: readonly QuickCheck[],): ReadonlySet<string> {
  /**
   The words looked for in changed files' text, lowercased.
   */
  const words = new Set<string>();
  for (const check of checks) {
    /**
     The selector that says what calls for this check.
     */
    const selector = check.calledBy;
    if (selector.kind !== 'changed-files-name-a-program') continue;
    for (const word of selector.programs) {
      words.add(word.toLowerCase(),);
    }
  }
  return words;
}

/**
 The changed paths whose old or new text names one of the program words.

 @param runner - the Git program every read goes through

 @param base - the commit the change starts after

 @param head - the commit under test

 @param changedPaths - the changed repository-relative paths

 @param words - the program words to look for, lowercased

 @returns the changed paths that name a program

 @example
 ```ts
 await pathsNamingProgramsOf({ runner, base, head, changedPaths, words });
 ```
 */
async function pathsNamingProgramsOf({
  runner,
  base,
  head,
  changedPaths,
  words,
}: {
  readonly runner: ProgramRunner;
  readonly base: string;
  readonly head: string;
  readonly changedPaths: readonly string[];
  readonly words: ReadonlySet<string>;
},): Promise<ReadonlySet<string>> {
  /**
   The paths that name a program word.
   */
  const naming = new Set<string>();
  if ((words.size === 0) || (changedPaths.length === 0)) return naming;
  /**
   Each changed file's text at the head, or no entry for a file the head deleted.
   */
  const headTexts = await fileTextsOf({
    runner,
    commit: head,
    paths: changedPaths,
  },);
  /**
   Each changed file's text at the base, or no entry for a file the base did not hold.
   */
  const baseTexts = await fileTextsOf({
    runner,
    commit: base,
    paths: changedPaths,
  },);
  for (const path of changedPaths) {
    /**
     The file's old and new texts, whichever of them the commit holds.
     */
    const texts = [
      headTexts.get(path,),
      baseTexts.get(path,),
    ];
    for (const text of texts) {
      if (text === undefined) continue;
      /**
       The text lowercased, so a program name written in any case is found.
       */
      const lower = text.toLowerCase();
      if ([...words,].some(function isNamed(word: string,): boolean {
        return lower
          .includes(word,);
      },)) {
        naming.add(path,);
        break;
      }
    }
  }
  return naming;
}

//endregion The base and the changed paths

//region The whole change

/**
 Everything the quick-checks command reads about one change before it chooses and runs its checks.

 @example
 ```ts
 const { change, graph } = await readChangeOf({ runner, requested: NOTHING_FOUND, checks: QUICK_CHECKS });
 ```
 */
export type ReadChange = {
  /**
   What the change touches and holds.
   */
  readonly change: ChangeView;
  /**
   The dependency graph of the head's manifests.
   */
  readonly graph: DependencyGraph;
};

/**
 Read one checkout's change from the head's commit tree, its history and its manifests.

 @param runner - the Git program every read goes through

 @param requested - the caller's base, or nothing when it named none

 @param checks - the quick-checks table

 @returns the change view and the dependency graph

 @throws {@link SelectionError} when the head or the base cannot be read

 @example
 ```ts
 await readChangeOf({ runner, requested: NOTHING_FOUND, checks: QUICK_CHECKS });
 ```
 */
export async function readChangeOf({
  runner,
  requested,
  checks,
}: {
  readonly runner: ProgramRunner;
  readonly requested: Absence<string>;
  readonly checks: readonly QuickCheck[];
},): Promise<ReadChange> {
  /**
   The commit under test.
   */
  const head = await commitOf({
    runner,
    revision: 'HEAD',
  },);
  if (!head.present) throw new SelectionError('this checkout has no HEAD commit to check',);
  /**
   The commit the change is compared against.
   */
  const base = await baseCommitOf({
    requested,
    runner,
    headCommit: head.value,
  },);
  /**
   The changed paths between the base and the head.
   */
  const changedPaths = await changedPathsOf({
    runner,
    from: base,
    to: head.value,
  },);
  /**
   Every manifest the head holds, whose dependency graph closes the path coverage.
   */
  const manifests = await manifestsOf({
    commit: head.value,
    runner,
  },);
  /**
   The changed paths whose old or new text names a program the table asks for.
   */
  const pathsNamingPrograms = await pathsNamingProgramsOf({
    runner,
    base,
    head: head.value,
    changedPaths,
    words: programWordsOf(checks,),
  },);
  /**
   The lock text at the base, or nothing when the base holds none.
   */
  const baseLock = await fileTextOf({
    runner,
    commit: base,
    path: TOOL_LOCK_PATH,
  },);
  /**
   The lock text at the head, or nothing when the head holds none.
   */
  const headLock = await fileTextOf({
    runner,
    commit: head.value,
    path: TOOL_LOCK_PATH,
  },);
  return {
    change: {
      changedPaths: new Set(changedPaths,),
      pathsNamingPrograms,
      rustToolchainVersionChanged: changedPaths
        .includes(TOOL_LOCK_PATH,)
        && rustToolchainVersionChangedOf({
          baseLockText: baseLock.present ? baseLock.value : '',
          headLockText: headLock.present ? headLock.value : '',
        },),
      baseCommit: base,
      headCommit: head.value,
    },
    graph: manifestGraphOf(manifests,),
  };
}

//endregion The whole change
