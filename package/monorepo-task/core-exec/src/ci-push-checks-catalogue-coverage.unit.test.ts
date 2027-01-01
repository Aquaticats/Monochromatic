/**
 The catalogue against the repository it describes: every pattern names something, and every check reads what its tasks
 declare they read.

 A pattern that names no tracked file selects nothing and says nothing about it, which is how `playwright.config.ts`
 stayed in the shared inputs after the file was split in two. A task whose input no pattern covers is a check that stays
 green while that input breaks it.

 These suites read this checkout's own tracked files, manifests, `BUILD` files and workflow. The plan's matching and
 dependency walk are the built program's.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { EXCLUDE_GAMES, } from '../dist/final/node/ci-push-checks-ignored-range-testing.mjs';
import { spawnSync, } from 'node:child_process';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { parse, } from 'yaml';

import { declaredInputsOf, } from './ci-push-checks-declared-task-inputs-fixture.ts';
import {
  anyPathMatches,
  CHECK_CATALOGUE,
  committedPluginBundlesOf,
  coverageOf,
  coveredFoldersOf,
  folderOfPath,
  manifestGraphOf,
  pathMatches,
  patternsOfCheck,
  SHARED_INPUT_PATTERNS,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region This checkout

/**
 The checkout these suites read.
 */
const ROOT = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 Every path Git tracks in this checkout.

 @returns each tracked path

 @example
 ```ts
 trackedPathsOfCheckout();
 ```
 */
function trackedPathsOfCheckout(): readonly string[] {
  /**
   What `git ls-files` answered.
   */
  const listed = spawnSync(
    'git',
    [
      'ls-files',
      '-z',
      '--',
      EXCLUDE_GAMES,
    ],
    {
      cwd: ROOT,
      encoding: 'utf8',
      maxBuffer: Number.MAX_SAFE_INTEGER,
    },
  );
  if (listed.status !== 0) throw new Error(`git ls-files failed: ${listed.stderr}`,);
  return listed.stdout
    .split('\0',)
    .filter(function isPath(path: string,): boolean {
      return path !== '';
    },);
}

/**
 Every tracked path, read once.
 */
const TRACKED = trackedPathsOfCheckout();

/**
 The tracked paths each pattern matches, read once per pattern.
 */
const PATHS_BY_PATTERN = new Map<string, ReadonlySet<string>>();

/**
 The tracked paths one pattern matches.

 @param pattern - the pattern to match

 @returns each tracked path it reads
 */
function pathsMatching(pattern: string,): ReadonlySet<string> {
  const cached = PATHS_BY_PATTERN.get(pattern,);
  if (cached !== undefined) return cached;
  const matched = new Set(TRACKED.filter(function matches(path: string,): boolean {
    return pathMatches({
      path,
      pattern,
    },);
  },),);
  PATHS_BY_PATTERN.set(
    pattern,
    matched,
  );
  return matched;
}

/**
 The tracked paths any of some patterns matches.

 @param patterns - the patterns to match

 @returns each tracked path any pattern reads
 */
function pathsMatchingAny(patterns: readonly string[],): ReadonlySet<string> {
  const matched = new Set<string>();
  for (const pattern of patterns) for (const path of pathsMatching(pattern,)) matched.add(path,);
  return matched;
}

/**
 The dependency graph over this checkout's own manifests.
 */
const GRAPH = manifestGraphOf(
  await Promise.all(TRACKED
    .filter(function isManifest(path: string,): boolean {
      return path.startsWith('package/',) && (path.endsWith('/package.json',) || path.endsWith('/Cargo.toml',));
    },)
    .map(async function manifestOf(path: string,) {
      return {
        path,
        text: await readFile(
          join(
            ROOT,
            path,
          ),
          'utf8',
        ),
      };
    },),),
);

//endregion This checkout

//region The tasks the workflow gives a check

/**
 The command a workflow step starts one Pants task with.
 */
const TASK_COMMAND = 'pants --no-pantsd export-codegen ';

/**
 One step of the workflow, as far as these suites read it.
 */
type WorkflowStep = {
  /**
   The step's identifier, which a check's own step shares with the check.
   */
  readonly id?: string;
  /**
   The command the step runs.
   */
  readonly run?: string;
  /**
   The step's variables, whose `TASKS` lists one task on a line.
   */
  readonly env?: { readonly TASKS?: string; };
};

/**
 Every step of the workflow this checkout holds.
 */
const STEPS: readonly WorkflowStep[] = Object
  .values((parse(await readFile(
    join(
      ROOT,
      '.github',
      'workflows',
      'push-checks.yml',
    ),
    'utf8',
  ),) as { readonly jobs: Readonly<Record<string, { readonly steps?: readonly WorkflowStep[]; }>>; }).jobs,)
  .flatMap(function stepsOfJob(job,): readonly WorkflowStep[] {
    return job.steps ?? [];
  },);

/**
 The tasks one check's steps start, and the one the catalogue names.

 @param id - the check's own identifier

 @param named - the task the catalogue names, when it names one

 @returns each task once

 @example
 ```ts
 tasksOf({ id: 'logger-fuzz', named: '//package/logger/core.fuzz:test:unit' });
 ```
 */
function tasksOf({
  id,
  named,
}: {
  readonly id: string;
  readonly named: string;
},): readonly string[] {
  /**
   The tasks found so far.
   */
  const tasks = new Set<string>(named === '' ? [] : [named,],);
  for (const step of STEPS) {
    if (step.id !== id) continue;
    for (const line of (step.env?.TASKS ?? '').split('\n',)) {
      /**
       The task a line of the list names, which stands before the words it forwards.
       */
      const [task,] = line.trim()
        .split(' ',);
      if ((task !== undefined) && (task !== '')) tasks.add(task,);
    }
    /**
     The command the step runs, when it runs one.
     */
    const command = step.run ?? '';
    if (command.startsWith(TASK_COMMAND,)) tasks.add(command.slice(TASK_COMMAND.length,)
      .trim(),);
  }
  return [...tasks,];
}

//endregion The tasks the workflow gives a check

//region What a task declares and no check reads

/**
 Inputs the generated `BUILD` files declare on every task of a package, and no task a check runs loads.
 */
const DECLARED_BY_EVERY_TASK_AND_NOT_READ: readonly string[] = [
  // The shared Oxlint configuration and its rule plugins: inputs of a lint, which the Oxlint check selects for itself.
  // The semantic bridge's host tasks were read for this under issue 1845 and load neither folder.
  'package/config/oxlint/',
  'package/oxlint-plugin/',
];

/**
 Inputs one check's tasks declare and do not load, by check.
 */
const DECLARED_AND_NOT_READ_BY: Readonly<Record<string, readonly string[]>> = {
  // The compose-from-slint Kotlin suites' tasks declare `//:gitignore`, and neither `./gradlew test` loads it.
  'compose-from-slint-kotlin-tests': [
    '.gitignore',
  ],
  // The generated `BUILD` file declares these root files for every task of the linter's package, and `./gradlew test`
  // loads none of them.
  'linter-kotlin': [
    '.browserslistrc',
    '.gitignore',
    'browserslist-data.lock.json',
    'oxlint.config.ts',
    'pnpm-lock.yaml',
    'pnpm-workspace.yaml',
    'unit_test_exempt_packages.json',
  ],
  // The instrumented tasks' generated `BUILD` rows declare the same root files, which the Android build loads none of.
  'music-player-android-device-tests': [
    '.browserslistrc',
    '.gitignore',
    'browserslist-data.lock.json',
    'oxlint.config.ts',
    'pnpm-lock.yaml',
    'pnpm-workspace.yaml',
    'unit_test_exempt_packages.json',
  ],
  // The generated `BUILD` file declares the release workflow, the forwarded-argument runner and the root lint and
  // workspace configuration for every task of the desktop app, and the keyboard suite's task loads none of them.
  'music-player-desktop-e2e': [
    '.browserslistrc',
    '.github/workflows/music-player-release.yml',
    '.gitignore',
    'browserslist-data.lock.json',
    'oxlint.config.ts',
    'package/monorepo-task/core-exec/src/tsrs-filter.ts',
    'unit_test_exempt_packages.json',
  ],
  // The same task declarations as the keyboard suite's task, and the sound tests' task loads none of them either.
  'music-player-desktop-sound': [
    '.browserslistrc',
    '.github/workflows/music-player-release.yml',
    '.gitignore',
    'browserslist-data.lock.json',
    'oxlint.config.ts',
    'package/monorepo-task/core-exec/src/tsrs-filter.ts',
    'unit_test_exempt_packages.json',
  ],
};

//endregion What a task declares and no check reads

//region The words of a failure

/**
 The places some paths sit in, so a failure names each package folder or root file once rather than every file in it.

 @param paths - repository-relative paths

 @returns each package folder, or each path outside `package/`, once

 @example
 ```ts
 placesOf(['package/a/b/src/x.ts', 'package/a/b/src/y.ts', 'BUILD']); // ['package/a/b/', 'BUILD']
 ```
 */
function placesOf(paths: readonly string[],): readonly string[] {
  return [...new Set(paths.map(function placeOf(path: string,): string {
    /**
     The package folder the path sits in, when it sits in one.
     */
    const folder = folderOfPath(path,);
    return folder.present ? `${folder.value}/` : path;
  },),),];
}

//endregion The words of a failure

await describe({
  name: '',
  children: [
    describe({
      name: 'every pattern written without a wildcard',
      children: [
        {
          id: 'the shared inputs',
          reads: SHARED_INPUT_PATTERNS,
        },
        ...CHECK_CATALOGUE,
      ]
        .map(function namesSomething(entry,) {
          return it({
            name: `of ${entry.id} names a tracked file`,
            fn: async function everyLiteralPatternNamesAFile() {
              /**
               The patterns that name one path or folder, and select nothing.
               */
              const dead = entry.reads
                .filter(function isLiteral(pattern: string,): boolean {
                  return !(pattern.includes('*',) || pattern.includes('?',));
                },)
                .filter(function namesNothing(pattern: string,): boolean {
                  return !TRACKED.some(function isNamed(path: string,): boolean {
                    return pathMatches({
                      path,
                      pattern,
                    },);
                  },);
                },);
              expect(dead,).toEqual([],);
            },
          },);
        },),
    },),
    describe({
      name: 'a check reads what its tasks declare',
      children: CHECK_CATALOGUE
        .filter(function selectedByWhatItReads(check,): boolean {
          // A check of the whole tree, or of every run, cannot miss an input, and Oxlint and the closure rule select
          // their packages by their own rules.
          if (check.wholeTree || check.alwaysRun) return false;
          return tasksOf({
            id: check.id,
            named: check.task ?? '',
          },)
            .length > 0;
        },)
        .map(function readsItsInputs(check,) {
          return it({
            name: `${check.id} is selected by every tracked file its tasks declare`,
            fn: async function everyDeclaredInputSelectsTheCheck() {
              /**
               The globs the check's tasks and everything they run after declare.
               */
              const declared = await declaredInputsOf({
                root: ROOT,
                tasks: tasksOf({
                  id: check.id,
                  named: check.task ?? '',
                },),
              },);
              expect(declared.length,).toBeGreaterThan(0,);
              /**
               The patterns that select the check.
               */
              const patterns = patternsOfCheck({
                check,
                graph: GRAPH,
              },);
              /**
               The patterns of what these tasks declare and do not load.
               */
              const excused = [
                ...DECLARED_BY_EVERY_TASK_AND_NOT_READ,
                ...DECLARED_AND_NOT_READ_BY[check.id] ?? [],
              ];
              /**
               The tracked paths these patterns and excused patterns select.
               */
              const selected = pathsMatchingAny([
                ...patterns,
                ...excused,
              ],);
              /**
               The tracked paths the tasks declare.
               */
              const declaredPaths = pathsMatchingAny(declared,);
              /**
               The declared files a change to which would not start the check.
               */
              const missed = TRACKED.filter(function isMissed(path: string,): boolean {
                return declaredPaths.has(path,) && (!selected.has(path,));
              },);
              expect(placesOf(missed,),).toEqual([],);
            },
          },);
        },),
    },),
    describe({
      name: patternsOfCheck.name,
      children: [
        it({
          name: 'a folder of packages brings in what every package in it declares',
          fn: async function aFolderOfPackagesClosesOverEachOne() {
            /**
             A check that names a folder of packages rather than one package.
             */
            const check = CHECK_CATALOGUE.find(function isFsId(entry,): boolean {
              return entry.id === 'fs-id-linux';
            },);
            if (check === undefined) throw new Error('the catalogue names no fs-id-linux check',);
            /**
             A graph where a package of that folder declares a crate outside it, which declares a further one.
             */
            const graph = manifestGraphOf([
              {
                path: 'package/fs-id/core-rust/Cargo.toml',
                text: '[dependencies]\nvolumes = { path = "../../volumes/core-rust" }\n',
              },
              {
                path: 'package/volumes/core-rust/Cargo.toml',
                text: '[dependencies]\nbytes = { path = "../../bytes/core-rust" }\n',
              },
            ],);
            expect(coverageOf({
              check,
              graph,
              changed: {
                start: 'base',
                paths: new Set([
                  'package/volumes/core-rust/src/lib.rs',
                  'package/bytes/core-rust/src/lib.rs',
                  'package/unrelated/core-rust/src/lib.rs',
                ],),
              },
            },).matched,).toEqual([
              'package/volumes/core-rust/src/lib.rs',
              'package/bytes/core-rust/src/lib.rs',
            ],);
          },
        },),
        it({
          name: 'starts each root lint task for the paths its task reads',
          fn: async function rootLintTaskReads() {
            /**
             Each root lint check and one path its task reads and one it leaves unread.
             */
            const cases: readonly { readonly id: string; readonly reads: readonly string[]; readonly unread: readonly string[]; }[] = [
              {
                id: 'lint-agents-rules',
                reads: [
                  'AGENTS.md',
                  '.agents/skills/css/SKILL.md',
                  'package/monorepo-task/core-exec/README.md',
                  'package/git-policy/cli/doc/a-bound-socket-refuses-the-clones-unmount-2026-12-01.md',
                  'forbidden-strings.append.txt',
                ],
                unread: ['package/logger/core/src/wait.ts',],
              },
              {
                id: 'lint-forced-removal-record-amendments',
                reads: [
                  'doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md',
                  'doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md',
                  'package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/holder_endings.rs',
                  'package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_never_end_set.rs',
                ],
                unread: [
                  'doc/decision/other.md',
                  'package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/other.rs',
                ],
              },
              {
                id: 'lint-pnpm-overrides',
                reads: [
                  'pnpm-workspace.yaml',
                  'pnpm-lock.yaml',
                  'package/logger/core/package.json',
                ],
                unread: ['package/logger/core/src/wait.ts',],
              },
              {
                id: 'lint-skills',
                reads: ['.agents/skills/css/SKILL.md',],
                unread: [
                  'AGENTS.md',
                  'package/logger/core/README.md',
                ],
              },
            ];
            for (const entry of cases) {
              /**
               The catalogue's check of this id.
               */
              const check = CHECK_CATALOGUE.find(function isThis(candidate,): boolean {
                return candidate.id === entry.id;
              },);
              if (check === undefined) throw new Error(`the catalogue names no ${entry.id}`,);
              /**
               The patterns that select the check.
               */
              const patterns = patternsOfCheck({
                check,
                graph: GRAPH,
              },);
              for (const path of entry.reads) {
                expect(anyPathMatches({
                  path,
                  patterns,
                },),).toBe(true,);
              }
              for (const path of entry.unread) {
                expect(anyPathMatches({
                  path,
                  patterns,
                },),).toBe(false,);
              }
            }
            /**
             The whole-tree cache-folder check.
             */
            const wholeTree = CHECK_CATALOGUE.find(function isWholeTree(candidate,): boolean {
              return candidate.id === 'lint-chromapm-cache-folder-names';
            },);
            if (wholeTree === undefined) throw new Error('the catalogue names no lint-chromapm-cache-folder-names check',);
            expect(wholeTree.wholeTree,).toBe(true,);
            expect(coverageOf({
              check: wholeTree,
              graph: GRAPH,
              changed: {
                start: 'base',
                paths: new Set(['package/logger/core/src/wait.ts',],),
              },
            },).matched,).toEqual(['package/logger/core/src/wait.ts',],);
          },
        },),
        it({
          name: 'starts plugin-bundles for every folder a committed plugin build reads',
          fn: async function everyBundleFolderSelectsTheCheck() {
            /**
             The check that rebuilds every committed plugin bundle.
             */
            const check = CHECK_CATALOGUE.find(function isPluginBundles(entry,): boolean {
              return entry.id === 'plugin-bundles';
            },);
            if (check === undefined) throw new Error('the catalogue names no plugin-bundles check',);
            /**
             Every folder a committed bundle's own build reads, as the check's program computes them.
             */
            const folders = committedPluginBundlesOf({ trackedPaths: TRACKED, },)
              .flatMap(function foldersOfBuild(bundle,): readonly string[] {
                return coveredFoldersOf({
                  subjects: [bundle.plugin,],
                  graph: GRAPH,
                },);
              },);
            expect(folders.length,).toBeGreaterThan(0,);
            /**
             The patterns that start the check.
             */
            const patterns = patternsOfCheck({
              check,
              graph: GRAPH,
            },);
            expect([...new Set(folders,),].filter(function doesNotStart(folder: string,): boolean {
              return !anyPathMatches({
                path: `${folder}/package.json`,
                patterns,
              },);
            },),).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
