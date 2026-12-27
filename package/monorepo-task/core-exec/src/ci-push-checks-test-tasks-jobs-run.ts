/**
 Which tasks the jobs of the workflows run, worked out from the same places the jobs take their tasks from: the words of
 the workflow and action files, the catalogue and the other lists the jobs' programs hold, and the choices the package
 tests job and the Rust tests job make from the `BUILD` files.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import { ANDROID_APP_TASKS, } from './ci-push-checks-android-app-tasks.ts';
import {
  addressOf,
  targetsIn,
  type BuildTarget,
} from './ci-push-checks-build-targets.ts';
import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import { CONTAINER_TEST_EXEMPTIONS, } from './ci-push-checks-container-tests.data.ts';
import { testableContainerTasksOf, } from './ci-push-checks-container-tests-targets.ts';
import { FUZZ_TASK_EXEMPTIONS, } from './ci-push-checks-fuzz.data.ts';
import { lintTasksClippyCovers, } from './ci-push-checks-lint-tasks-clippy-covers.ts';
import {
  lintTasksGradleCompileCovers,
  lintTasksOxlintWrapperCovers,
} from './ci-push-checks-lint-tasks-other-checks-cover.ts';
import { toolsNeededBy, } from './ci-push-checks-package-tests-runner-needs.ts';
import { PACKAGE_TEST_RUNNER_NEEDS, } from './ci-push-checks-tested-package-runner-needs.data.ts';
import { testableFuzzTasksOf, } from './ci-push-checks-fuzz-targets.ts';
import { DRIFT_CHECKS, } from './ci-push-checks-drift-check-logic.ts';
import {
  PLAYWRIGHT_TEST_KINDS,
  type PlaywrightTestKind,
} from './ci-push-checks-browser-tests-kinds.ts';
import {
  leftOutAddressesOf,
  packageTasksOf,
} from './ci-push-checks-package-tests-targets.ts';
import { oxlintTaskNamesOf, } from './ci-push-checks-task-programs.ts';
import { isPackageFolder, } from './ci-push-checks-per-package-record-state.ts';
import { OTHER_CHECKS_TASKS, } from './ci-push-checks-plan-package-inputs.ts';
import { isRustLintCrateFolder, } from './ci-push-checks-rust-lint-check.ts';
import { inspectTaskAddressesOf, } from './ci-push-checks-rust-tests-inspections.ts';
import { crateLintTargetsOf, } from './ci-push-checks-rust-lint-job-targets.ts';
import { CRATE_TEST_EXEMPTIONS, } from './ci-push-checks-rust-tests-exemptions.data.ts';
import {
  CRATE_WINDOW_TEST_TARGET_NAME,
  crateTestTargetNameOf,
} from './ci-push-checks-rust-tests-other-checks.ts';
import { testedCratesOf, } from './ci-push-checks-rust-tests-targets.ts';
import { PACKAGE_TEST_EXEMPTIONS, } from './ci-push-checks-tested-package-exemptions.data.ts';
import {
  PANTS_PROGRAM,
  pantsTargetAddressOf,
} from './pants-task-invocation.ts';

//region The tasks named by words

/**
 What separates the words of a line of a workflow that could be a task's address.
 */
const WORD_ENDS: readonly string[] = [
  '\t',
  '"',
  '\'',
];

/**
 Every task a workflow or action file names, as the runner would be given it: each word starting with `//` and holding a
 colon, on a line that is no comment.

 @param text - the file's text

 @returns each word as a Pants address, whether or not a target of that name exists

 @example
 ```ts
 addressesNamedIn('        run: pants export-codegen //package/a/b:test:unit\n'); // ['//package/a/b:test.unit']
 ```
 */
export function addressesNamedIn(text: string,): readonly string[] {
  return text.split('\n',)
    .filter(function isNoComment(line: string,): boolean {
      return !line.trimStart()
        .startsWith('#',);
    },)
    .flatMap(function wordsOfLine(line: string,): readonly string[] {
      return WORD_ENDS.reduce(
        function splitAt(
          words: readonly string[],
          end: string,
        ): readonly string[] {
          return words.flatMap(function splitWord(word: string,): readonly string[] {
            return word.split(end,);
          },);
        },
        line.split(' ',),
      );
    },)
    .filter(function isAddress(word: string,): boolean {
      return word.startsWith('//',) && word.includes(':',);
    },)
    .map(function addressOfWord(word: string,): string {
      return pantsTargetAddressOf({ task: word, },);
    },);
}

/**
 The tasks the jobs' programs name: the catalogue's, the Android app's host checks, the Playwright tasks of the browser
 tests job and what the drift checks run through Pants. The tasks the package tests job leaves to other jobs' steps are not taken from its list of them: they count only
 while a workflow names them, so a step that drops one turns the check red.

 @returns each as a Pants address

 @example
 ```ts
 addressesNamedByPrograms().includes('//package/config/pnpr:check.config'); // true
 ```
 */
function addressesNamedByPrograms(): readonly string[] {
  return [
    ...PLAYWRIGHT_TEST_KINDS.map(function taskOfKind(kind: PlaywrightTestKind,): string {
      return kind.task;
    },),
    ...ANDROID_APP_TASKS.map(function taskOfHostCheck(hostCheck: { readonly task: string; },): string {
      return hostCheck.task;
    },),
    ...DRIFT_CHECKS.flatMap(function tasksOfDriftCheck(check,): readonly string[] {
      return check.commands
        .filter(function isPants(command,): boolean {
          return command.file === PANTS_PROGRAM;
        },)
        .flatMap(function addressOfCommand(command,): readonly string[] {
          return command.args
            .filter(function isAddress(word: string,): boolean {
              return word.startsWith('//',);
            },);
        },);
    },),
    ...CHECK_CATALOGUE.flatMap(function taskOfCheck(check,): readonly string[] {
      return check.task === undefined ? [] : [check.task,];
    },),
  ].map(function addressOfTask(task: string,): string {
    return pantsTargetAddressOf({ task, },);
  },);
}

//endregion The tasks named by words

//region Everything the jobs run

/**
 Every target the jobs run, as Pants addresses: the ones they name or choose, through their execution dependencies and the
 Pants goals they start everything those run, and the lint tasks of a crate that its Clippy covers.

 @param buildTexts - each tracked `BUILD` file's text by its folder, the root's under the empty folder

 @param workflowTexts - the text of every workflow and composite action

 @param cargoFolders - every folder that holds a `Cargo.toml`

 @param isListed - whether the list names an address, which the package tests job then does not run by name

 @returns each address

 @example
 ```ts
 tasksJobsRun({ buildTexts, workflowTexts, cargoFolders, isListed: () => false });
 ```
 */
export function tasksJobsRun({
  buildTexts,
  workflowTexts,
  cargoFolders,
  isListed,
}: {
  readonly buildTexts: ReadonlyMap<string, string>;
  readonly workflowTexts: readonly string[];
  readonly cargoFolders: ReadonlySet<string>;
  readonly isListed: (address: string,) => boolean;
},): ReadonlySet<string> {
  /**
   Each `BUILD` file's targets, read once.
   */
  const parsed = new Map<string, ReadonlyMap<string, BuildTarget>>();
  /**
   The targets of one folder's `BUILD` file, none for a folder without one.

   @param folder - the folder, empty for the root

   @returns its targets

   @example
   ```ts
   targetsOf('package/a/core');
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
   Each package folder's `BUILD` text, as the package and crate checks read them.
   */
  const packageBuildTexts = new Map([...buildTexts,].filter(function isOfPackage([folder,]: readonly [
    string,
    string,
  ],): boolean {
    return isPackageFolder(folder,);
  },),);
  /**
   What the container tests job runs, chosen from the same inputs the plan gives it.
   */
  const containerTasks = testableContainerTasksOf({
    buildFiles: packageBuildTexts,
    rootBuildText: buildTexts.get('',) ?? '',
    otherChecksTasks: OTHER_CHECKS_TASKS,
    exemptions: CONTAINER_TEST_EXEMPTIONS,
  },);
  /**
   What the fuzz job runs, chosen from the same inputs the plan gives it.
   */
  const fuzzTasks = testableFuzzTasksOf({
    buildFiles: packageBuildTexts,
    rootBuildText: buildTexts.get('',) ?? '',
    otherChecksTasks: OTHER_CHECKS_TASKS,
    exemptions: FUZZ_TASK_EXEMPTIONS,
  },);
  /**
   What the package tests job leaves to others.
   */
  const leftOutAddresses = leftOutAddressesOf({
    otherChecksTasks: OTHER_CHECKS_TASKS,
    exemptions: PACKAGE_TEST_EXEMPTIONS,
    containerTasks,
    fuzzTasks,
  },);
  /**
   What the package tests job runs of each package: its choice is the job's own.
   */
  const packageTasks = [...packageBuildTexts.keys(),].flatMap(function tasksOfPackage(folder: string,): readonly string[] {
    return packageTasksOf({
      folder,
      targets: targetsOf(folder,),
      leftOutAddresses,
      isListed,
      tools: [...toolsNeededBy({
        folder,
        needs: PACKAGE_TEST_RUNNER_NEEDS,
      },),],
    },)
      .targetNames
      .map(function addressOfName(name: string,): string {
        return `//${folder}:${name}`;
      },);
  },);
  /**
   What the Oxlint job runs: every Oxlint task each package's `BUILD` file declares, chosen by what its targets run.
   */
  const oxlintTasks = [...packageBuildTexts.keys(),].flatMap(function oxlintTasksOfPackage(folder: string,): readonly string[] {
    return oxlintTaskNamesOf({ targets: targetsOf(folder,), },)
      .map(function addressOfOxlint(name: string,): string {
        return `//${folder}:${name}`;
      },);
  },);
  /**
   What the Rust lint job runs: each crate's Clippy targets, Windows Clippy target included, and its format check.
   */
  const rustLintTasks = [...cargoFolders,].filter(function isRustLintCrate(folder: string,): boolean {
    return isRustLintCrateFolder(folder,);
  },)
    .flatMap(function lintTargetsOfCrate(folder: string,): readonly string[] {
      /**
       The lint targets of the crate's `BUILD` file.
       */
      const lintTargets = crateLintTargetsOf({
        folder,
        buildText: buildTexts.get(folder,) ?? '',
      },);
      return [
        ...lintTargets.clippyTasks,
        ...(lintTargets.formatTask === '' ? [] : [lintTargets.formatTask,]),
        ...lintTargets.extraLintTasks,
      ].map(function addressOfTask(task: string,): string {
        return pantsTargetAddressOf({ task, },);
      },);
    },);
  /**
   The repository linter tasks the lint and closure jobs run: each task whose name says it is the repository linter.
   */
  const repositoryLinterTasks = [...buildTexts,].flatMap(function linterTasksOfFile([folder, text,]: readonly [
    string,
    string,
  ],): readonly string[] {
    return targetsIn(text,)
      .has('lint.monochromatic-lint',)
      ? [`//${folder}:lint.monochromatic-lint`,]
      : [];
  },);
  /**
   The empty graph: which crates the Rust tests job runs does not depend on who depends on whom.
   */
  const noGraph = {
    folderOfName: new Map<string, string>(),
    declares: new Map<string, readonly string[]>(),
  };
  /**
   What the Rust tests job would test.
   */
  const tested = testedCratesOf({
    buildFiles: packageBuildTexts,
    rootBuildText: buildTexts.get('',) ?? '',
    cargoFolders,
    cargoGraph: noGraph,
    graph: noGraph,
    otherChecks: CHECK_CATALOGUE,
    exemptions: CRATE_TEST_EXEMPTIONS,
  },);
  /**
   The test task of each of those crates, its window test when it declares one, and its inspections that the list does
   not leave out, which the same job runs.
   */
  const crates = [...tested.tested
    .keys(),]
    .flatMap(function taskOfCrate(folder: string,): readonly string[] {
      /**
       The crate's targets.
       */
      const targets = targetsOf(folder,);
      /**
       The name of the crate's test target.
       */
      const name = crateTestTargetNameOf({ targets, },);
      if (!name.present) return [];
      /**
       The crate's test task and its window test when it declares one.
       */
      const started = [
        name.value,
        ...(targets.has(CRATE_WINDOW_TEST_TARGET_NAME,) ? [CRATE_WINDOW_TEST_TARGET_NAME,] : []),
      ].map(function addressOfName(task: string,): string {
        return `//${folder}:${task}`;
      },);
      return [
        ...started,
        ...inspectTaskAddressesOf({
          folder,
          buildText: buildTexts.get(folder,) ?? '',
          isListed,
        },),
      ];
    },);
  /**
   The targets reached so far.
   */
  const run = new Set<string>();
  /**
   The addresses still to follow.
   */
  const pending = [
    ...workflowTexts.flatMap(addressesNamedIn,),
    ...addressesNamedByPrograms(),
    ...packageTasks,
    ...oxlintTasks,
    ...rustLintTasks,
    ...repositoryLinterTasks,
    ...crates,
    ...containerTasks.tested
      .keys(),
    ...fuzzTasks.tested
      .keys(),
  ];
  while (pending.length > 0) {
    /**
     The next address to follow.
     */
    const address = pending.pop() ?? '';
    if (run.has(address,)) continue;
    /**
     The address as a folder and a name. A word of a workflow can look like an address and name no target.
     */
    const at = addressOf({
      from: '',
      address,
    },);
    /**
     The target, when one of that name exists.
     */
    const target = targetsOf(at.folder,)
      .get(at.name,);
    if (target === undefined) continue;
    run.add(address,);
    for (const dependency of [
      ...target.dependencies,
      ...target.invokes,
    ]) {
      /**
       The dependency as a folder and a name.
       */
      const next = addressOf({
        from: at.folder,
        address: dependency,
      },);
      pending.push(`//${next.folder}:${next.name}`,);
    }
  }
  /**
   The crates whose Clippy a job runs.
   */
  const cratesWithClippy = [...cargoFolders,].filter(function hasClippyRun(folder: string,): boolean {
    return run.has(`//${folder}:lint.clippy`,);
  },);
  return run.union(lintTasksClippyCovers({
    crates: cratesWithClippy,
    targetsOf,
    run,
    cargoFolders,
  },),)
    .union(lintTasksOxlintWrapperCovers({
      folders: [...packageBuildTexts.keys(),],
      targetsOf,
      run,
    },),)
    .union(lintTasksGradleCompileCovers({
      folders: [...packageBuildTexts.keys(),],
      targetsOf,
      run,
    },),);
}

//endregion Everything the jobs run
