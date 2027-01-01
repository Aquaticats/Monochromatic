/**
 The check that every test task, lint task and inspection is run by a job or stands on the list of tasks no job runs, and
 that the list names no task a job runs and no task that is gone.

 It judges a tree that holds the list, which is this repository; another tree, such as a test's planted one, has no list
 and is not judged.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import { targetsIn, } from './ci-push-checks-build-targets.ts';
import { CRATE_TEST_EXEMPTIONS, } from './ci-push-checks-rust-tests-exemptions.data.ts';
import {
  lintAndInspectTaskNamesOf,
  testTaskNamesOf,
} from './ci-push-checks-test-tasks.ts';
import { tasksJobsRun, } from './ci-push-checks-test-tasks-jobs-run.ts';
import {
  isListedTestTask,
  isNamedBy,
  TEST_TASK_LIST_PATH,
  type TestTaskRunAsAProgram,
  type TestTasksNoJobRuns,
} from './ci-push-checks-test-tasks-no-job-runs.ts';
import {
  TEST_TASKS_NO_JOB_RUNS,
  TEST_TASKS_RUN_AS_A_PROGRAM,
} from './ci-push-checks-test-tasks-no-job-runs.data.ts';
import { PACKAGE_TEST_EXEMPTIONS, } from './ci-push-checks-tested-package-exemptions.data.ts';
import { pantsTargetAddressOf, } from './pants-task-invocation.ts';
import type { CheckoutTree, } from './package-test-kinds-tree.ts';

//region Constants


/**
 The folders whose files are read as workflows.
 */
const WORKFLOW_FOLDERS: readonly string[] = [
  '.github/workflows/',
  '.github/actions/',
];

/**
 The name of a file that declares targets.
 */
const BUILD_FILE_NAME = 'BUILD';

/**
 The name of a crate's manifest.
 */
const CARGO_MANIFEST_NAME = 'Cargo.toml';

//endregion Constants

//region Shapes

/**
 One thing wrong between the test tasks, the jobs and the list.
 */
export type TestTaskFinding = {
  /**
   That no job runs the task and no entry names it, that an entry names a task a job runs, or that a member or program
   entry names no task any more.
   */
  readonly problem: 'no-job-runs-it' | 'listed-and-run' | 'listed-and-gone';
  /**
   The task's Pants address, or the member as written.
   */
  readonly task: string;
  /**
   The entry's reason, or where its program stands; empty for a task no entry names.
   */
  readonly entry: string;
};

/**
 What the check found.
 */
export type TestTaskCheckResult = {
  /**
   How many tasks of the check there are.
   */
  readonly tasks: number;
  /**
   How many of them a job runs by name.
   */
  readonly run: number;
  /**
   Everything wrong.
   */
  readonly findings: readonly TestTaskFinding[];
};

//endregion Shapes

//region Reading a tree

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
  return path.slice(
    0,
    Math.max(
      0,
      path.lastIndexOf('/',),
    ),
  );
}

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
 Each file's text by its path.

 @param tree - the checkout

 @param paths - the files

 @returns each path with its text

 @example
 ```ts
 await textsByPath({ tree, paths: ['BUILD'] });
 ```
 */
async function textsByPath({
  tree,
  paths,
}: {
  readonly tree: CheckoutTree;
  readonly paths: readonly string[];
},): Promise<ReadonlyMap<string, string>> {
  /**
   Each path with its text.
   */
  const texts = await Promise.all(paths.map(async function readFile(path: string,): Promise<readonly [
    string,
    string,
  ]> {
    return [
      path,
      await tree.textOf(path,),
    ];
  },),);
  return new Map(texts,);
}

//endregion Reading a tree

//region The check

/**
 Judges the test tasks of a tree against what the jobs run and what the list names.

 @param tree - the checkout

 @param groups - the list of tasks no job runs

 @param programs - the tasks a job runs without naming them

 @param coveredElsewhere - the Pants addresses another list leaves out with its own reason, which count as listed here

 @returns the counts and every finding

 @example
 ```ts
 await checkTestTasks({ tree });
 ```
 */
export async function checkTestTasks({
  tree,
  groups = TEST_TASKS_NO_JOB_RUNS,
  programs = TEST_TASKS_RUN_AS_A_PROGRAM,
  coveredElsewhere = [
    ...CRATE_TEST_EXEMPTIONS,
    ...PACKAGE_TEST_EXEMPTIONS,
  ].map(function addressOfExemption(exemption,): string {
    return pantsTargetAddressOf({ task: exemption.task, },);
  },),
}: {
  readonly tree: CheckoutTree;
  readonly groups?: readonly TestTasksNoJobRuns[];
  readonly programs?: readonly TestTaskRunAsAProgram[];
  readonly coveredElsewhere?: readonly string[];
},): Promise<TestTaskCheckResult> {
  /**
   The `BUILD` files' texts, by folder.
   */
  const buildTexts = new Map([...await textsByPath({
    tree,
    paths: tree.paths
      .filter(function isBuildFileOfTheWorkspace(path: string,): boolean {
        // The paused and the deprecated packages lie outside `package/`: nothing builds, lints or tests them.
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
   Every task of the tree the check accounts for: test tasks, lint tasks and inspections.
   */
  const tasks = [...buildTexts,].flatMap(function testTasksOfFile([folder, text,]: readonly [
    string,
    string,
  ],): readonly string[] {
    /**
     The file's targets.
     */
    const targets = targetsIn(text,);
    return [
      ...testTaskNamesOf({ targets, },),
      ...lintAndInspectTaskNamesOf({ targets, },),
    ].map(function addressOfName(name: string,): string {
      return `//${folder}:${name}`;
    },);
  },)
    .toSorted(function byAddress(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
  /**
   Every target the jobs run.
   */
  const run = tasksJobsRun({
    buildTexts,
    workflowTexts: [...(await textsByPath({
      tree,
      paths: tree.paths
        .filter(function isWorkflow(path: string,): boolean {
          return WORKFLOW_FOLDERS.some(function holds(folder: string,): boolean {
            return path.startsWith(folder,);
          },) && (path.endsWith('.yml',) || path.endsWith('.yaml',));
        },),
    },)).values(),],
    cargoFolders: new Set(tree.paths
      .filter(function isManifest(path: string,): boolean {
        return nameOf(path,) === CARGO_MANIFEST_NAME;
      },)
      .map(folderOf,),),
    isListed: function isOnTheList(address: string,): boolean {
      return isListedTestTask({
        address,
        groups,
        programs,
      },);
    },
  },);
  /**
   The tasks some entry names.
   */
  const listed = new Set<string>(coveredElsewhere,);
  /**
   Everything wrong with the list's groups.
   */
  const ofGroups = groups.flatMap(function findingsOfGroup(group: TestTasksNoJobRuns,): readonly TestTaskFinding[] {
    return group.tasks
      .flatMap(function findingsOfMember(member: string,): readonly TestTaskFinding[] {
        /**
         The tasks the member names.
         */
        const named = tasks.filter(function isNamed(address: string,): boolean {
          return isNamedBy({
            address,
            member,
          },);
        },);
        for (const address of named) listed.add(address,);
        if (named.length === 0) return [{
          problem: 'listed-and-gone',
          task: member,
          entry: group.reason,
        },];
        return named.filter(function isRun(address: string,): boolean {
          return run.has(address,);
        },)
          .map(function listedAndRun(address: string,): TestTaskFinding {
            return {
              problem: 'listed-and-run',
              task: address,
              entry: group.reason,
            };
          },);
      },);
  },);
  /**
   The workflows and programs the program entries name, by path.
   */
  const programTexts = await textsByPath({
    tree,
    paths: [...new Set(programs.map(function fileOfEntry(entry: TestTaskRunAsAProgram,): string {
      return entry.file;
    },),),].filter(function isHeld(path: string,): boolean {
      return tree.paths
        .includes(path,);
    },),
  },);
  /**
   Everything wrong with the program entries.
   */
  const ofPrograms = programs.flatMap(function findingsOfProgram(program: TestTaskRunAsAProgram,): readonly TestTaskFinding[] {
    listed.add(program.task,);
    /**
     Where the entry says the program runs.
     */
    const entry = `${program.file} holding ${JSON.stringify(program.text,)}`;
    if ((!tasks.includes(program.task,)) || (!(programTexts.get(program.file,) ?? '').includes(program.text,))) return [{
      problem: 'listed-and-gone',
      task: program.task,
      entry,
    },];
    return run.has(program.task,)
      ? [{
        problem: 'listed-and-run',
        task: program.task,
        entry,
      },]
      : [];
  },);
  return {
    tasks: tasks.length,
    run: tasks.filter(function isRun(address: string,): boolean {
      return run.has(address,);
    },)
      .length,
    findings: [
      ...tasks.filter(function isUnaccounted(address: string,): boolean {
        return (!run.has(address,)) && (!listed.has(address,));
      },)
        .map(function unaccounted(address: string,): TestTaskFinding {
          return {
            problem: 'no-job-runs-it',
            task: address,
            entry: '',
          };
        },),
      ...ofGroups,
      ...ofPrograms,
    ],
  };
}

//endregion The check

//region Saying what was found

/**
 The words for one finding.

 @param finding - the finding

 @returns what is wrong and what to do

 @example
 ```ts
 testTaskMessageOf({ problem: 'no-job-runs-it', task: '//package/a/b:test.fuzz' });
 ```
 */
export function testTaskMessageOf(finding: TestTaskFinding,): string {
  if (finding.problem === 'no-job-runs-it') {
    return `${finding.task}: no job of any workflow runs this task. Make a job run it, or name it in ${TEST_TASK_LIST_PATH} with what keeps it out.`;
  }
  if (finding.problem === 'listed-and-run') {
    return `${finding.task}: a job runs this task, and ${TEST_TASK_LIST_PATH} says none does (${finding.entry}). Take it out of that entry.`;
  }
  return `${finding.task}: an entry of ${TEST_TASK_LIST_PATH} names no task, or its program is gone (${finding.entry}). Take the entry out or name what stands there now.`;
}

/**
 Judges the tree and reports.

 @param tree - the checkout

 @returns whether it refused anything

 @throws Error when a file cannot be read

 @example
 ```ts
 await reportTestTasks({ tree: await checkoutTreeOf({ root: process.cwd() }) });
 ```
 */
export async function reportTestTasks({ tree, }: { readonly tree: CheckoutTree; },): Promise<boolean> {
  if (!tree.paths
    .includes(TEST_TASK_LIST_PATH,)) return false;
  /**
   What the check found.
   */
  const result = await checkTestTasks({ tree, },);
  if (result.findings
    .length
    === 0) {
    console.log(`test tasks: of ${String(result.tasks,)} tasks a job runs ${String(result.run,)}, and the rest are listed with what keeps them out`,);
    return false;
  }
  console.error(result.findings
    .map(testTaskMessageOf,)
    .join('\n\n',),);
  console.error(`\ntest tasks: ${String(result.findings
    .length,)} finding(s) over ${String(result.tasks,)} tasks`,);
  return true;
}

//endregion Saying what was found
