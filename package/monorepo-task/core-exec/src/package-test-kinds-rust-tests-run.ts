/**
 Which crates hold Rust tests that no push check runs.

 A crate's own test task is not enough: another check's task may run the same suite under another name, and a task that
 runs Cargo tests from a parent folder or through a script runs the crate's tests too. A task that only runs another
 crate's tests after itself runs none of its own. The Windows checks run their crates' tests without a Pants task, so the
 crates those checks select count as tested too.

 @module
 */

import { posix, } from 'node:path';

import {
  addressOf,
  targetsIn,
  type BuildTarget,
} from './ci-push-checks-build-targets.ts';
import { isRustCrateFolder, } from './ci-push-checks-rust-crates.ts';
import {
  isTestTaskName,
} from './ci-push-checks-test-tasks.ts';
import { tasksJobsRun, } from './ci-push-checks-test-tasks-jobs-run.ts';
import { isOnTheList, } from './ci-push-checks-test-tasks-no-job-runs.ts';
import { WINDOWS_CRATE_TEST_GROUPS, } from './ci-push-checks-windows-crate-tests-groups.data.ts';
import {
  crateFolderOf,
} from './package-test-kinds-rust-declarations.ts';
import type { Repository, } from './package-test-kinds-repository.ts';
import { givenByBlock, } from './package-test-kinds-tasks.ts';
import {
  FIXTURE_CATEGORY,
  packageFolderOf,
} from './package-test-kinds-test-files.ts';
import {
  textsOf,
  type CheckoutTree,
} from './package-test-kinds-tree.ts';
import { typeScriptFactsOf, } from './package-test-kinds-typescript.ts';

//region Constants

/**
 The kind an entry of the excuse list names to leave a crate whose Rust tests no push check runs.
 */
export const RUST_TESTS_NOT_RUN_EXCUSE_KIND = 'rust-tests-not-run';

/**
 The name of a file that declares targets.
 */
const BUILD_FILE_NAME = 'BUILD';

/**
 The name of a crate's manifest.
 */
const CARGO_MANIFEST_NAME = 'Cargo.toml';

/**
 The folders whose files are read as workflows.
 */
const WORKFLOW_FOLDERS: readonly string[] = [
  '.github/workflows/',
  '.github/actions/',
];

/**
 The endings a script a task starts by path can have.
 */
const SCRIPT_ENDINGS: readonly string[] = [
  '.ts',
  '.js',
  '.mjs',
  '.cjs',
];

//endregion Constants

//region Reading one target

/**
 The last part of one path.

 @param path - repository-relative path

 @returns the file's name

 @example
 ```ts
 nameOf('package/a/b/BUILD'); // 'BUILD'
 ```
 */
function nameOf(path: string,): string {
  return path.slice(path.lastIndexOf('/',) + 1,);
}

/**
 The folder of one path, empty for a path at the root.

 @param path - repository-relative path

 @returns the folder

 @example
 ```ts
 folderOf('package/a/b/BUILD'); // 'package/a/b'
 ```
 */
function folderOf(path: string,): string {
  return path.includes('/',) ? path.slice(
    0,
    path.lastIndexOf('/',),
  ) : '';
}

/**
 The folder a target's program runs in: the `workdir` its `BUILD` block gives, or its own folder.

 @param folder - the folder of the target's `BUILD` file

 @param target - the target

 @returns a path from the repository root

 @example
 ```ts
 workdirOf({ folder: 'package/a/b', target });
 ```
 */
function workdirOf({
  folder,
  target,
}: {
  readonly folder: string;
  readonly target: BuildTarget;
},): string {
  /**
   Where the `workdir` line begins in the target's own text.
   */
  const opening = '\n    workdir="';
  /**
   The target's own text.
   */
  const { text, } = target;
  /**
   Where its value begins.
   */
  const at = text.indexOf(opening,);
  if (at === (-1)) return folder;
  /**
   Where its value ends.
   */
  const end = text.indexOf(
    '"',
    at + opening.length,
  );
  /**
   The folder the target names.
   */
  const raw = text.slice(
    at + opening.length,
    end === (-1) ? undefined : end,
  );
  if (raw.startsWith('/',)) return raw.slice(1,);
  if ((raw === '.') || (raw === '')) return folder;
  return posix.normalize(posix.join(
    folder,
    raw,
  ),);
}

/**
 Whether one target's words run `cargo test` or `cargo nextest run`.

 @param groups - what the target's programs are given

 @returns whether they test

 @example
 ```ts
 runsCargoTestsInGroups({ groups: [['cargo', 'nextest', 'run',],], }); // true
 ```
 */
function runsCargoTestsInGroups({ groups, }: { readonly groups: readonly (readonly string[])[]; },): boolean {
  for (const [index, group,] of groups.entries()) {
    /**
     The last word of the group before it.
     */
    const previousLast = groups[index - 1]
      ?.at(-1,);
    for (let at = 0; at < group.length; at += 1) {
      /**
       The word at the cursor.
       */
      const word = group[at];
      if ((word === 'nextest') && (group[at + 1] === 'run')) return true;
      if ((word === 'test')
        && ((group[at - 1] === 'cargo')
          || ((at === 0) && (previousLast === 'cargo')))) return true;
    }
  }
  return false;
}

/**
 Whether a word can name a script file a task starts.

 @param word - one word of a target

 @returns whether it ends as a script does

 @example
 ```ts
 isScriptWord('bin/test-suite.ts'); // true
 ```
 */
function isScriptWord(word: string,): boolean {
  return SCRIPT_ENDINGS.some(function endsAsScript(ending: string,): boolean {
    return word.endsWith(ending,);
  },);
}

/**
 The path a word names from the folder its target runs in, when it names a script.

 @param folder - the folder the target runs in

 @param word - one word of the target

 @returns the path from the repository root, or an empty string

 @example
 ```ts
 scriptPathOf({ folder: 'package/a/b', word: 'bin/run.ts' }); // 'package/a/b/bin/run.ts'
 ```
 */
function scriptPathOf({
  folder,
  word,
}: {
  readonly folder: string;
  readonly word: string;
},): string {
  if (!isScriptWord(word,)) return '';
  /**
   The word without a `--switch=` before it.
   */
  const value = word.slice(word.lastIndexOf('=',) + 1,);
  if (value.startsWith('/',)) return posix.normalize(value.slice(1,),);
  if (value.startsWith('package/',)) return posix.normalize(value,);
  return posix.normalize(posix.join(
    folder,
    value,
  ),);
}

/**
 Every crate folder at or below one folder.

 @param folder - the folder

 @param crates - every crate folder asked

 @returns the crate folders below it, or every crate for the root

 @example
 ```ts
 cratesBelow({ folder: 'package/a', crates: new Set(['package/a/b']) }); // ['package/a/b']
 ```
 */
function cratesBelow({
  folder,
  crates,
}: {
  readonly folder: string;
  readonly crates: ReadonlySet<string>;
},): readonly string[] {
  if (folder === '') return [...crates,];
  return [...crates,].filter(function isBelow(crate: string,): boolean {
    return (crate === folder) || crate.startsWith(`${folder}/`,);
  },);
}

//endregion Reading one target

//region The crates no push check tests

/**
 The crate folders whose Rust tests no push check runs.

 A crate is asked when its `Cargo.toml` has a package name and it is no fixture or test's own crate, and it holds a Rust
 test file. A task a push check runs covers it when the task's own work, never only what it depends on, runs Cargo tests
 in that crate, runs a script that starts Cargo tests there, or when a Windows crate-test check selects the crate.

 @param tree - the checkout

 @param repository - the loaded repository

 @returns the crate folders, ordered

 @throws Error when a file cannot be read

 @example
 ```ts
 await rustCratesWithoutRunTestsOf({ tree, repository });
 ```
 */
export async function rustCratesWithoutRunTestsOf({
  tree,
  repository,
}: {
  readonly tree: CheckoutTree;
  readonly repository: Repository;
},): Promise<readonly string[]> {
  /**
   Every crate asked: a package with a name, outside fixtures and tests.
   */
  const crateFolders = new Set([...repository.crates
    .keys(),].filter(function isAsked(folder: string,): boolean {
      /**
       The crate's manifest.
       */
      const manifest = repository.crates
        .get(folder,);
      /**
       Whether its manifest names a package.
       */
      const named = (manifest?.name ?? '') !== '';
      return named
        && isRustCrateFolder(folder,)
        && (!folder.startsWith(`package/${FIXTURE_CATEGORY}/`,));
    },),);
  /**
   The Rust test files of each crate asked.
   */
  const testsByCrate = new Map<string, string[]>();
  for (const [path, language,] of repository.testFiles) {
    if (language !== 'rust') continue;
    /**
     The crate the test file belongs to.
     */
    const crate = crateFolderOf({
      testFile: path,
      folder: packageFolderOf(path,),
      cargoFolders: crateFolders,
    },);
    if (!crateFolders.has(crate,)) continue;
    testsByCrate.set(
      crate,
      [
        ...(testsByCrate.get(crate,) ?? []),
        path,
      ],
    );
  }
  if (testsByCrate.size === 0) return [];
  /**
   Each `BUILD` file's text, by the root's empty folder or the file's own.
   */
  const buildTexts = new Map([...await textsOf({
    tree,
    paths: tree.paths
      .filter(function isBuild(path: string,): boolean {
        return (nameOf(path,) === BUILD_FILE_NAME)
          && ((path === BUILD_FILE_NAME) || path.startsWith('package/',));
      },),
  },),].map(function byFolder([path, text,]: readonly [
    string,
    string,
  ],): readonly [
    string,
    string,
  ] {
    return [
      folderOf(path,),
      text,
    ];
  },),);
  /**
   Each workflow and action file's text.
   */
  const workflowTexts = [...(await textsOf({
    tree,
    paths: tree.paths
      .filter(function isWorkflow(path: string,): boolean {
        return WORKFLOW_FOLDERS.some(function holds(folder: string,): boolean {
          return path.startsWith(folder,);
        },)
          && (path.endsWith('.yml',) || path.endsWith('.yaml',));
      },),
  },)).values(),];
  /**
   Every folder that holds a crate.
   */
  const cargoFolders = new Set(tree.paths
    .filter(function isManifest(path: string,): boolean {
      return nameOf(path,) === CARGO_MANIFEST_NAME;
    },)
    .map(folderOf,),);
  /**
   Every target a job of the push checks runs.
   */
  const jobsRun = tasksJobsRun({
    buildTexts,
    workflowTexts,
    cargoFolders,
    isListed: isOnTheList,
  },);
  /**
   Each folder's targets, read once.
   */
  const parsed = new Map<string, ReadonlyMap<string, BuildTarget>>();
  /**
   The targets of one folder's `BUILD` file.

   @param folder - the folder

   @returns its targets

   @example
   ```ts
   targetsOf('package/a/b');
   ```
   */
  function targetsOf(folder: string,): ReadonlyMap<string, BuildTarget> {
    /**
     The targets an earlier read gave.
     */
    const held = parsed.get(folder,);
    if (held !== undefined) return held;
    /**
     This folder's targets.
     */
    const targets = targetsIn(buildTexts.get(folder,) ?? '',);
    parsed.set(
      folder,
      targets,
    );
    return targets;
  }
  /**
   Whether one script a task starts runs Cargo tests.
   */
  const scriptVerdicts = new Map<string, boolean>();
  /**
   Whether one script of the checkout starts Cargo tests.

   @param path - the script's path

   @returns whether it names Cargo tests

   @example
   ```ts
   await scriptRunsCargoTests('package/a/b/bin/run.ts');
   ```
   */
  async function scriptRunsCargoTests(path: string,): Promise<boolean> {
    /**
     The answer an earlier read gave.
     */
    const held = scriptVerdicts.get(path,);
    if (held !== undefined) return held;
    if (!tree.paths
      .includes(path,)) {
      scriptVerdicts.set(
        path,
        false,
      );
      return false;
    }
    /**
     What the script declares.
     */
    const facts = typeScriptFactsOf({ sourceText: await tree.textOf(path,), },);
    /**
     Its identifiers and literals.
     */
    const {
      identifiers,
      literals,
    } = facts;
    /**
     Whether the script names Cargo tests.
     */
    const answer = identifiers.has('nextest',)
      || literals.includes('nextest',)
      || (literals.includes('cargo',) && literals.includes('test',));
    scriptVerdicts.set(
      path,
      answer,
    );
    return answer;
  }
  /**
   The crates a push check runs tests of.
   */
  const covered = new Set<string>(WINDOWS_CRATE_TEST_GROUPS.flatMap(function cratesOfGroup(group,): readonly string[] {
    return group.crates;
  },),);
  /**
   The crates each task a push check runs covers.
   */
  const coveredByJobs = await Promise.all([...jobsRun,]
    .map(async function cratesCoveredBy(address: string,): Promise<readonly string[]> {
      /**
       The folder and name the address names.
       */
      const {
        folder,
        name,
      } = addressOf({
        from: '',
        address,
      },);
      /**
       The target, when the folder's file declares one of that name.
       */
      const target = targetsOf(folder,)
        .get(name,);
      if (target === undefined) return [];
      /**
       The folder the target's program runs in.
       */
      const workdir = workdirOf({
        folder,
        target,
      },);
      /**
       Every crate asked at or below that folder.
       */
      const below = cratesBelow({
        folder: workdir,
        crates: crateFolders,
      },)
        .filter(function hasTests(crate: string,): boolean {
          return testsByCrate.has(crate,);
        },);
      if (below.length === 0) return [];
      /**
       What the target's programs are given.
       */
      const given = givenByBlock({ block: target.text, },);
      /**
       Whether the target's own work says it runs Cargo tests.
       */
      const testsInWords = runsCargoTestsInGroups({ groups: given.groups, },);
      /**
       The script paths the target's words name, when its words do not run Cargo tests directly.
       */
      const scriptPaths = (testsInWords || (!isTestTaskName(name,)))
        ? []
        : given.groups
          .flat()
          .map(function pathOfWord(word: string,): string {
            return scriptPathOf({
              folder: workdir,
              word,
            },);
          },)
          .filter(function isScript(path: string,): boolean {
            return path !== '';
          },);
      /**
       Whether any of those scripts starts Cargo tests.
       */
      const scriptVerdictsOfTarget = await Promise.all(scriptPaths
        .map(scriptRunsCargoTests,),);
      return testsInWords || scriptVerdictsOfTarget.some(Boolean,)
        ? below
        : [];
    },),);
  for (const crates of coveredByJobs) {
    for (const crate of crates) covered.add(crate,);
  }
  return [...testsByCrate.keys(),]
    .filter(function isUncovered(crate: string,): boolean {
      return !covered.has(crate,);
    },)
    .toSorted(function byFolder(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
}

//endregion The crates no push check tests
