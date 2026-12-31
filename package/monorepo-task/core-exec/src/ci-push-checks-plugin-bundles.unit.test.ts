/**
 Controls for the push check that builds every committed plugin bundle and compares it with its commit.

 The discovery, selection, report and build-order cases use stand-in Git and task runners, so no case needs a checkout or a
 bundler. One end-to-end case runs the step's checked-in program against a real Git repository and a stand-in task runner.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { spawnSync, } from 'node:child_process';
import { readFileSync, } from 'node:fs';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { fixtureGitEnvironment, } from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  builtFilesToKeep,
  bundleFilePathWithinFolder,
  BUILD_ROOT_INPUTS,
  buildsAffectedByChangedPaths,
  CHECK_CATALOGUE,
  checkCommittedPluginBundles,
  committedPluginBundlesOf,
  coverageOf,
  type DependencyGraph,
  type ManifestFile,
  PLUGIN_BUNDLES_ARTIFACT_FOLDER,
  PLUGIN_BUNDLES_TAKE_COMMAND,
  pluginBuildCommandOf,
  pluginBuildTaskOf,
  pluginNameOf,
  type PluginBundleProgramAnswer,
  type PluginBundleProgramRequest,
  type PluginBundleProgramRunner,
  statusEntriesOf,
  WHOLE_TREE_START,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import { gitIn, } from './ci-push-checks-chooser-fixture.ts';

//region Fixtures

/**
 The plugin folder the fixtures build.
 */
const GUARDRAIL = 'package/claude-code-plugin/guardrail';

/**
 The built folder under the guardrail plugin.
 */
const GUARDRAIL_BUNDLE = `${GUARDRAIL}/bundle/node`;

/**
 One committed bundle file of the guardrail plugin.
 */
const GUARDRAIL_FILE = `${GUARDRAIL_BUNDLE}/index.mjs`;

/**
 A plugin folder outside the Claude Code cluster, which discovery must find without a list entry.
 */
const OTHER_PLUGIN = 'package/other/plugin';

/**
 The built folder under the other plugin.
 */
const OTHER_BUNDLE = `${OTHER_PLUGIN}/bundle/node`;

/**
 One committed bundle file of the other plugin.
 */
const OTHER_FILE = `${OTHER_BUNDLE}/index.mjs`;

/**
 A workspace package folder that is not a committed build.
 */
const UNRELATED_PACKAGE = 'package/unrelated/core';

/**
 The stop-reminder plugin, whose committed bundle the same check covers beside the guardrail one.
 */
const STOP_REMINDER = 'package/claude-code-plugin/stop-reminder';

/**
 The built folder under the stop-reminder plugin.
 */
const STOP_REMINDER_BUNDLE = `${STOP_REMINDER}/bundle/node`;

/**
 One committed bundle file of the stop-reminder plugin.
 */
const STOP_REMINDER_FILE = `${STOP_REMINDER_BUNDLE}/index.mjs`;

/**
 A workspace dependency of the stop-reminder plugin.
 */
const CLAUDE_CODE_PLUGIN_SOURCE = 'package/claude-code-plugin/source';

/**
 A dependency folder of the Claude Code plugin source package.
 */
const TERMINAL_TITLE = 'package/agent-harness-shared/terminal-title';

/**
 A commit name the range cases compare against.
 */
const SINCE_COMMIT = 'a'.repeat(40,);

/**
 Whether one path exists in the fixture.

 @param path - path to look for

 @returns whether a folder entry stands there
 */
async function pathExists(path: string,): Promise<boolean> {
  /**
   The folder entry, when one stands there.
   */
  const found = await stat(path, { throwIfNoEntry: false, },);
  return found !== undefined;
}

/**
 The status a program ends with when its work carried through.
 */
const OK_STATUS = 0;

/**
 The status a program ends with when it failed.
 */
const FAILED_STATUS = 1;

/**
 The status Git ends with when it refuses a comparison.
 */
const GIT_REFUSAL_STATUS = 128;

/**
 The manifest paths and texts the range cases read, which give each build its workspace dependency graph.
 */
const MANIFESTS: readonly ManifestFile[] = [
  {
    path: `${GUARDRAIL}/package.json`,
    text: '{"name":"@monochromatic-dev/claude-code-plugin-guardrail","dependencies":{"@monochromatic-dev/claude-code-plugin-source":"workspace:*"}}\n',
  },
  {
    path: 'package/claude-code-plugin/source/package.json',
    text: '{"name":"@monochromatic-dev/claude-code-plugin-source","dependencies":{"@monochromatic-dev/agent-harness-shared-terminal-title":"workspace:*"}}\n',
  },
  {
    path: `${OTHER_PLUGIN}/package.json`,
    text: '{"name":"@fixture/other-plugin","dependencies":{}}\n',
  },
  {
    path: `${TERMINAL_TITLE}/package.json`,
    text: '{"name":"@monochromatic-dev/agent-harness-shared-terminal-title","dependencies":{}}\n',
  },
];

/**
 A graph with no declarations, for the direct-selection cases.
 */
const NO_DECLARATIONS: DependencyGraph = {
  folderOfName: new Map<string, string>(),
  declares: new Map<string, readonly string[]>(),
};

/**
 The paths that make up the tracked listing the check cases read.
 */
const TRACKED_PATHS: readonly string[] = [
  GUARDRAIL_FILE,
  `${GUARDRAIL_BUNDLE}/index.d.mts`,
  `${GUARDRAIL}/src/index.ts`,
  OTHER_FILE,
  `${OTHER_PLUGIN}/src/index.ts`,
  ...MANIFESTS.map(function pathOf(manifest: ManifestFile,): string {
    return manifest.path;
  },),
];

/**
 The tracked listing as `git ls-files -z` writes it.
 */
const TRACKED_LISTING = `${TRACKED_PATHS.join('\0',)}\0`;

/**
 The plugin-bundles check the catalogue declares.
 */
function pluginBundlesCheck(): PushCheck {
  for (const check of CHECK_CATALOGUE) {
    if (check.id === 'plugin-bundles') return check;
  }
  throw new Error('the catalogue holds no plugin-bundles check',);
}

/**
 A stand-in Git that answers the tracked listing, a diff and each folder's status.

 @param options - the answers it gives and the status each call ends with

 @returns the runner and the requests it recorded

 @example
 ```ts
 const { runGit } = recordingGit({ listing: TRACKED_LISTING });
 ```
 */
function recordingGit({
  listing,
  listingStatus = OK_STATUS,
  diff = '',
  diffStatus = OK_STATUS,
  statuses = new Map<string, PluginBundleProgramAnswer>(),
}: {
  readonly listing: string;
  readonly listingStatus?: number;
  readonly diff?: string;
  readonly diffStatus?: number;
  readonly statuses?: ReadonlyMap<string, PluginBundleProgramAnswer>;
},): {
  readonly runGit: PluginBundleProgramRunner;
  readonly requests: PluginBundleProgramRequest[]
} {
  /**
   The requests Git was asked, in order.
   */
  const requests: PluginBundleProgramRequest[] = [];
  return {
    requests,
    runGit: async function answer(request,) {
      requests.push(request,);
      /**
       The Git subcommand being asked.
       */
      const [verb,] = request.args;
      if (verb === 'ls-files') return { status: listingStatus, stdout: listing, };
      if (verb === 'diff') return { status: diffStatus, stdout: diff, };
      if (verb === 'status') {
        /**
         The folder Git was asked about, which is the last argument after `--`.
         */
        const folder = request.args.at(-1,) ?? '';
        return statuses.get(folder,)
          ?? {
            status: OK_STATUS,
            stdout: '',
          };
      }
      throw new Error(`the stand-in Git has no answer for ${String(verb,)}`,);
    },
  };
}

/**
 A stand-in task runner that answers each task and records the tasks it was asked.

 @param answers - task name to answer; a task not named succeeds with no output

 @returns the runner and the requests it recorded

 @example
 ```ts
 const { runBuild } = recordingBuilds({});
 ```
 */
function recordingBuilds({
  answers = new Map<string, PluginBundleProgramAnswer>(),
}: {
  readonly answers?: ReadonlyMap<string, PluginBundleProgramAnswer>;
},): {
  readonly runBuild: PluginBundleProgramRunner;
  readonly requests: PluginBundleProgramRequest[]
} {
  /**
   The build requests, in order.
   */
  const requests: PluginBundleProgramRequest[] = [];
  return {
    requests,
    runBuild: async function answer(request,) {
      requests.push(request,);
      return answers.get(request.args.at(-1) ?? '',)
        ?? {
          status: OK_STATUS,
          stdout: '',
        };
    },
  };
}

/**
 Reads the fixture manifest text for one path.

 @param path - repository-relative manifest path

 @returns the manifest's text

 @throws Error when the fixture holds no manifest at that path
 */
async function readFixtureManifest(path: string,): Promise<string> {
  for (const manifest of MANIFESTS) {
    if (manifest.path === path) return manifest.text;
  }
  throw new Error(`the fixture holds no manifest at ${path}`,);
}

/**
 Runs the check with stand-ins and collects what it printed.

 @param options - the Git and task-runner stand-ins and the range

 @returns the status, printed lines, error lines, and the requests made

 @example
 ```ts
 await runCheck({ listing: TRACKED_LISTING });
 ```
 */
async function runCheck({
  since = WHOLE_TREE_START,
  listing = TRACKED_LISTING,
  listingStatus,
  diff,
  diffStatus,
  statuses,
  buildAnswers,
  keepBuilt,
}: {
  readonly since?: string;
  readonly listing?: string;
  readonly listingStatus?: number;
  readonly diff?: string;
  readonly diffStatus?: number;
  readonly statuses?: ReadonlyMap<string, PluginBundleProgramAnswer>;
  readonly buildAnswers?: ReadonlyMap<string, PluginBundleProgramAnswer>;
  readonly keepBuilt?: (request: {
    readonly bundle: { readonly plugin: string; readonly folder: string; };
    readonly entries: readonly { readonly status: string; readonly path: string; }[];
  },) => Promise<void>;
},): Promise<{
  readonly status: number;
  readonly printed: readonly string[];
  readonly errors: readonly string[];
  readonly gitRequests: readonly PluginBundleProgramRequest[];
  readonly buildRequests: readonly PluginBundleProgramRequest[];
}> {
  /**
   The stand-in Git and its requests.
   */
  const git = recordingGit({
    listing,
    ...listingStatus === undefined ? {} : { listingStatus, },
    ...diff === undefined ? {} : { diff, },
    ...diffStatus === undefined ? {} : { diffStatus, },
    ...statuses === undefined ? {} : { statuses, },
  },);
  /**
   The stand-in task runner and its requests.
   */
  const build = recordingBuilds(
    buildAnswers === undefined ? {} : { answers: buildAnswers, },
  );
  /**
   The lines the check printed.
   */
  const printed: string[] = [];
  /**
   The error lines the check printed.
   */
  const errors: string[] = [];
  /**
   The status the check ended with.
   */
  const status = await checkCommittedPluginBundles({
    cwd: '/fixture',
    since,
    readText: readFixtureManifest,
    runGit: git.runGit,
    runBuild: build.runBuild,
    ...(keepBuilt === undefined ? {} : { keepBuilt, }),
    print: function keep(line,) {
      printed.push(line,);
    },
    printError: function keepError(line,) {
      errors.push(line,);
    },
  },);
  return {
    status,
    printed,
    errors,
    gitRequests: git.requests,
    buildRequests: build.requests,
  };
}

//endregion Fixtures

//region Discovery and selection

//region The real-checkout fixture

/**
 The stand-in task runner that writes the replacement bytes into the fixture's committed bundle.

 It is a stand-in and no claim about a real bundler rests on it: it always exits zero unless asked otherwise, and records
 the task it was given.
 */
const STAND_IN_TASK_RUN = `#!/usr/bin/env node
import { writeFileSync } from 'node:fs';

if (process.env.STAND_IN_TASK_RUN_FAIL === '1') {
  console.error('stand-in build failure');
  process.exit(1);
}
const replacement = process.env.STAND_IN_TASK_RUN_REPLACEMENT ?? '';
const bundle = process.env.STAND_IN_TASK_RUN_BUNDLE ?? '';
if (replacement !== '' && bundle !== '') writeFileSync(bundle, replacement);
`;

/**
 A throwaway Git repository holding one committed plugin bundle and a stand-in task runner.

 @returns the fixture; declare it with `await using`
 */
async function createRepositoryFixture(): Promise<AsyncDisposable & {
  readonly folder: string;
  readonly checkout: string;
  readonly bundleFile: string;
}> {
  /**
   The fixture's own folder, under the harness scratch root.
   */
  const folder = await mkdtemp(join(scratchRoot(), 'ci-push-checks-plugin-bundles-',),);
  await chmod(folder, 0o700,);
  /**
   The checkout the program runs in.
   */
  const checkout = join(folder, 'checkout',);
  /**
   The folder holding the stand-in task runner.
   */
  const standIn = join(folder, 'stand-in',);
  await mkdir(checkout, { recursive: true, },);
  await mkdir(standIn, { mode: 0o700, },);
  await mkdir(join(folder, 'home',),);
  await mkdir(join(folder, 'runtime',),);
  await writeFile(join(standIn, 'pants',), STAND_IN_TASK_RUN,);
  await chmod(join(standIn, 'pants',), 0o755,);
  /**
   The committed bundle file's path inside the checkout.
   */
  const bundleFile = join(checkout, GUARDRAIL_FILE,);
  await mkdir(join(checkout, GUARDRAIL_BUNDLE,), { recursive: true, },);
  await writeFile(bundleFile, 'export const value = 1;\n',);
  await gitIn({
    folder,
    checkout,
    args: ['init', '--quiet', '--initial-branch=main', '.',],
  },);
  await gitIn({
    folder,
    checkout,
    args: ['add', '--', GUARDRAIL_FILE,],
  },);
  /**
   The tree this fixture's first commit writes.
   */
  const tree = (await gitIn({
    folder,
    checkout,
    args: ['write-tree',],
  },)).stdout.trim();
  /**
   The commit itself, made without the account's commit service.
   */
  const commit = (await gitIn({
    folder,
    checkout,
    args: ['commit-tree', tree, '-m', 'fixture',],
  },)).stdout.trim();
  await gitIn({
    folder,
    checkout,
    args: ['update-ref', 'refs/heads/main', commit,],
  },);
  return {
    folder,
    checkout,
    bundleFile,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

//endregion The real-checkout fixture


await describe({
  name: '',
  children: [
    describe({
      name: 'the committed build discovery',
      children: [
        it({
          name: 'finds every tracked build folder from Git\'s paths, including one outside the Claude Code cluster that no list names',
          fn: async () => {
            /**
             Every committed build the fixture paths name.
             */
            const bundles = committedPluginBundlesOf({
              trackedPaths: [
                GUARDRAIL_FILE,
                `${GUARDRAIL_BUNDLE}/index.d.mts`,
                `${GUARDRAIL}/src/index.ts`,
                OTHER_FILE,
                'package/some/core/dist/final/node/index.mjs',
                'doc/example/dist/notes.md',
              ],
            },);
            expect(bundles,).toStrictEqual([
              {
                plugin: 'package/claude-code-plugin/guardrail',
                folder: GUARDRAIL_BUNDLE,
                files: [
                  `${GUARDRAIL_BUNDLE}/index.d.mts`,
                  GUARDRAIL_FILE,
                ],
              },
              {
                plugin: 'package/other/plugin',
                folder: OTHER_BUNDLE,
                files: [OTHER_FILE,],
              },
              {
                plugin: 'package/some/core',
                folder: 'package/some/core/dist',
                files: ['package/some/core/dist/final/node/index.mjs',],
              },
            ],);
          },
        },),
        it({
          name: 'finds a second Claude Code plugin bundle beside the guardrail one',
          fn: async () => {
            expect(committedPluginBundlesOf({
              trackedPaths: [
                GUARDRAIL_FILE,
                STOP_REMINDER_FILE,
                `${STOP_REMINDER_BUNDLE}/index.d.mts`,
              ],
            },),).toStrictEqual([
              {
                plugin: 'package/claude-code-plugin/guardrail',
                folder: GUARDRAIL_BUNDLE,
                files: [GUARDRAIL_FILE,],
              },
              {
                plugin: STOP_REMINDER,
                folder: STOP_REMINDER_BUNDLE,
                files: [`${STOP_REMINDER_BUNDLE}/index.d.mts`, STOP_REMINDER_FILE,],
              },
            ],);
          },
        },),
        it({
          name: 'names the plugin, its build task and the one command a red check prints',
          fn: async () => {
            expect(pluginNameOf({ plugin: GUARDRAIL, },),).toBe('guardrail',);
            expect(pluginBuildTaskOf({ plugin: GUARDRAIL, },),).toBe(`//${GUARDRAIL}:build`,);
            expect(pluginBuildCommandOf({ plugin: GUARDRAIL, },),).toBe(`pants --no-pantsd export-codegen //${GUARDRAIL}:build`,);
          },
        },),
      ],
    },),
    describe({
      name: 'the plugin-bundles check',
      children: [
        it({
          name: 'reads plugin sources, the build config, root build inputs and any committed bundle, and leaves unrelated paths alone',
          fn: async () => {
            /**
             The catalogue check under test.
             */
            const check = pluginBundlesCheck();
            expect(check.tier,).toBe('quick',);
            expect(check.job,).toBe('quick',);
            expect(check.alwaysRun,).toBe(false,);
            /**
             Whether one path selects the check with no dependency graph.
             */
            function selects(path: string,): boolean {
              return coverageOf({
                check,
                changed: {
                  start: SINCE_COMMIT,
                  paths: new Set([path,],),
                },
                graph: NO_DECLARATIONS,
              },).changeCount > 0;
            }
            expect(selects(`${GUARDRAIL}/src/index.ts`,),).toBe(true,);
            expect(selects('package/claude-code-plugin/source/src/runtime/handler-runtime.ts',),).toBe(true,);
            expect(selects('package/config/rolldown/src/index.node.ts',),).toBe(true,);
            expect(selects(`${STOP_REMINDER}/src/index.ts`,),).toBe(true,);
            expect(selects(STOP_REMINDER_FILE,),).toBe(true,);
            expect(selects('.browserslistrc',),).toBe(true,);
            expect(selects(OTHER_FILE,),).toBe(true,);
            expect(selects('doc/plan/one.md',),).toBe(false,);
            expect(selects(`${UNRELATED_PACKAGE}/src/x.ts`,),).toBe(false,);
          },
        },),
        it({
          name: 'follows a plugin source package\'s workspace dependencies through the dependency graph',
          fn: async () => {
            /**
             The graph that gives the source package its terminal-title dependency.
             */
            const graph: DependencyGraph = {
              folderOfName: new Map<string, string>(),
              declares: new Map<string, readonly string[]>([
                ['package/claude-code-plugin/source', [TERMINAL_TITLE,],],
              ],),
            };
            expect(coverageOf({
              check: pluginBundlesCheck(),
              changed: {
                start: SINCE_COMMIT,
                paths: new Set([`${TERMINAL_TITLE}/src/index.ts`,],),
              },
              graph,
            },).changeCount,).toBeGreaterThan(0,);
          },
        },),
        it({
          name: 'follows the stop-reminder plugin\'s workspace dependencies through the dependency graph',
          fn: async () => {
            /**
             The graph that gives the stop-reminder plugin its source package dependency.
             */
            const graph: DependencyGraph = {
              folderOfName: new Map<string, string>(),
              declares: new Map<string, readonly string[]>([
                [STOP_REMINDER, [CLAUDE_CODE_PLUGIN_SOURCE,],],
              ],),
            };
            expect(coverageOf({
              check: pluginBundlesCheck(),
              changed: {
                start: SINCE_COMMIT,
                paths: new Set([`${CLAUDE_CODE_PLUGIN_SOURCE}/src/index.ts`,],),
              },
              graph,
            },).changeCount,).toBeGreaterThan(0,);
          },
        },),
        it({
          name: 'decides from a range whether any changed path belongs to a build or a root build input',
          fn: async () => {
            /**
             The bundles the tracked listing names.
             */
            const bundles = committedPluginBundlesOf({ trackedPaths: TRACKED_PATHS, },);
            /**
             Whether one path is read by a committed build.
             */
            function affects(path: string,): boolean {
              return buildsAffectedByChangedPaths({
                bundles,
                changedPaths: [path,],
                manifests: MANIFESTS,
              },);
            }
            expect(affects(`${GUARDRAIL}/src/index.ts`,),).toBe(true,);
            expect(affects(`${GUARDRAIL}/CHANGELOG.md`,),).toBe(false,);
            expect(affects('package/claude-code-plugin/source/src/runtime/handler-runtime.ts',),).toBe(true,);
            expect(affects(`${TERMINAL_TITLE}/src/index.ts`,),).toBe(true,);
            expect(affects('doc/plan/one.md',),).toBe(false,);
            expect(affects(`${UNRELATED_PACKAGE}/src/x.ts`,),).toBe(false,);
            for (const input of BUILD_ROOT_INPUTS) expect(affects(input,),).toBe(true,);
            /**
             The stop-reminder plugin's bundle and its manifest, which make its source and workspace dependency affect the range.
             */
            const reminderBundles = committedPluginBundlesOf({ trackedPaths: [STOP_REMINDER_FILE,], },);
            const reminderManifests: readonly ManifestFile[] = [
              {
                path: `${STOP_REMINDER}/package.json`,
                text: JSON.stringify({
                  name: '@monochromatic-dev/claude-code-plugin-stop-reminder',
                  devDependencies: { '@monochromatic-dev/claude-code-plugin-source': 'workspace:*', },
                },),
              },
              {
                path: `${CLAUDE_CODE_PLUGIN_SOURCE}/package.json`,
                text: JSON.stringify({ name: '@monochromatic-dev/claude-code-plugin-source', },),
              },
            ];
            /**
             Whether one path is read by the stop-reminder plugin's committed bundle.
             */
            function affectsReminder(path: string,): boolean {
              return buildsAffectedByChangedPaths({
                bundles: reminderBundles,
                changedPaths: [path,],
                manifests: reminderManifests,
              },);
            }
            expect(affectsReminder(`${STOP_REMINDER}/src/index.ts`,),).toBe(true,);
            expect(affectsReminder(`${CLAUDE_CODE_PLUGIN_SOURCE}/src/index.ts`,),).toBe(true,);
            expect(affectsReminder(`${UNRELATED_PACKAGE}/src/x.ts`,),).toBe(false,);
          },
        },),
      ],
    },),
    //region Reading Git's status
    describe({
      name: statusEntriesOf.name,
      children: [
        it({
          name: 'reads each status and path from a NUL-terminated porcelain listing',
          fn: async () => {
            expect(statusEntriesOf({
              text: ` M ${GUARDRAIL_FILE}\0?? ${GUARDRAIL_BUNDLE}/new.mjs\0 D ${GUARDRAIL_BUNDLE}/gone.mjs\0`,
            },),).toStrictEqual([
              { status: ' M', path: GUARDRAIL_FILE, },
              { status: '??', path: `${GUARDRAIL_BUNDLE}/new.mjs`, },
              { status: ' D', path: `${GUARDRAIL_BUNDLE}/gone.mjs`, },
            ],);
            expect(statusEntriesOf({ text: '', },),).toStrictEqual([],);
          },
        },),
      ],
    },),
    //endregion Reading Git's status
    //region The check's report
    describe({
      name: checkCommittedPluginBundles.name,
      children: [
        it({
          name: 'builds every discovered plugin in order and passes when Git reports no changed file',
          fn: async () => {
            /**
             What the check answered.
             */
            const result = await runCheck({},);
            expect(result.status,).toBe(OK_STATUS,);
            expect(result.errors,).toStrictEqual([],);
            expect(result.buildRequests.map(function taskOf(request,) {
              return request.args.at(-1);
            },),).toStrictEqual([
              `//${GUARDRAIL}:build`,
              `//${OTHER_PLUGIN}:build`,
            ],);
            expect(result.buildRequests.map(function argsOf(request,) {
              return request.args;
            },),).toStrictEqual([
              ['--no-pantsd', 'export-codegen', `//${GUARDRAIL}:build`,],
              ['--no-pantsd', 'export-codegen', `//${OTHER_PLUGIN}:build`,],
            ],);
            expect(result.printed.join('\n',),).toContain('Checking 2 committed plugin bundle folder(s)',);
            expect(result.printed.join('\n',),).toContain(`plugin guardrail (${GUARDRAIL}): 2 committed file(s) match the build.`);
            expect(result.gitRequests.filter(function isStatus(request,) {
              return request.args[0] === 'status';
            },).map(function folderOf(request,) {
              return request.args.at(-1);
            },),).toStrictEqual([GUARDRAIL_BUNDLE, OTHER_BUNDLE,],);
          },
        },),
        it({
          name: 'fails on a file the build changed, naming the plugin, the file and the one command that repairs it',
          fn: async () => {
            /**
             What the check answered when the guardrail build changed one tracked file and one new file.
             */
            const result = await runCheck({
              statuses: new Map([
                [GUARDRAIL_BUNDLE, {
                  status: OK_STATUS,
                  stdout: ` M ${GUARDRAIL_FILE}\0?? ${GUARDRAIL_BUNDLE}/new.mjs\0`,
                },],
              ],),
            },);
            expect(result.status,).toBe(FAILED_STATUS,);
            /**
             The command the red lines must name.
             */
            const command = `pants --no-pantsd export-codegen //${GUARDRAIL}:build`;
            expect(result.errors.length,).toBe(3,);
            expect(result.errors[0],).toContain(`plugin guardrail (${GUARDRAIL})`,);
            expect(result.errors[0],).toContain(GUARDRAIL_FILE,);
            expect(result.errors[0],).toContain(command,);
            expect(result.errors[0],).toContain(PLUGIN_BUNDLES_TAKE_COMMAND,);
            expect(result.errors[0],).toContain('differs from what its source builds',);
            expect(result.errors[1],).toContain(`${GUARDRAIL_BUNDLE}/new.mjs`,);
            expect(result.errors[1],).toContain('which the commit does not hold',);
            expect(result.errors[1],).toContain(command,);
            expect(result.errors[2],).toContain('1 plugin bundle(s) are not what their source builds',);
          },
        },),
        it({
          name: 'keeps built files only for a bundle that differs, and keeps nothing for a fresh bundle or a failed build',
          fn: async () => {
            /**
             What the check asked to keep.
             */
            const kept: {
              readonly plugin: string;
              readonly paths: readonly string[];
            }[] = [];
            /**
             Collects one keep request from the check.

             @param request - the bundle and changed entries the check asks to keep
             */
            async function keepBuilt({ bundle, entries, }: {
              readonly bundle: { readonly plugin: string; readonly folder: string; };
              readonly entries: readonly { readonly status: string; readonly path: string; }[];
            },): Promise<void> {
              kept.push({
                plugin: bundle.plugin,
                paths: builtFilesToKeep({
                  bundle: {
                    plugin: bundle.plugin,
                    folder: bundle.folder,
                    files: [],
                  },
                  entries,
                },),
              },);
            }
            /**
             What the check answered when the guardrail build changed one file.
             */
            const stale = await runCheck({
              statuses: new Map([
                [GUARDRAIL_BUNDLE, {
                  status: OK_STATUS,
                  stdout: ` M ${GUARDRAIL_FILE}\0 D ${GUARDRAIL_BUNDLE}/gone.mjs\0`,
                },],
              ],),
              keepBuilt,
            },);
            expect(stale.status,).toBe(FAILED_STATUS,);
            expect(kept,).toStrictEqual([
              {
                plugin: GUARDRAIL,
                paths: [GUARDRAIL_FILE,],
              },
            ],);
            /**
             What the check answered when every build matched its commit.
             */
            const fresh = await runCheck({ keepBuilt, },);
            expect(fresh.status,).toBe(OK_STATUS,);
            expect(kept,).toHaveLength(1,);
            /**
             What the check answered when the guardrail build failed.
             */
            const failed = await runCheck({
              buildAnswers: new Map([
                [`//${GUARDRAIL}:build`, { status: FAILED_STATUS, stdout: 'build error line\n', },],
              ],),
              statuses: new Map([
                [GUARDRAIL_BUNDLE, {
                  status: OK_STATUS,
                  stdout: ` M ${GUARDRAIL_FILE}\0`,
                },],
              ],),
              keepBuilt,
            },);
            expect(failed.status,).toBe(FAILED_STATUS,);
            expect(failed.errors.join('\n',),).toContain(`plugin guardrail (${GUARDRAIL})`,);
            expect(kept,).toHaveLength(1,);
          },
        },),
        it({
          name: 'refuses a built path that would leave its bundle folder',
          fn: async () => {
            expect(bundleFilePathWithinFolder({
              folder: GUARDRAIL_BUNDLE,
              path: `${GUARDRAIL_BUNDLE}/../../../../doc/outside.md`,
            },).present,).toBe(false,);
            expect(bundleFilePathWithinFolder({
              folder: GUARDRAIL_BUNDLE,
              path: 'package/other/plugin/bundle/node/index.mjs',
            },).present,).toBe(false,);
            expect(bundleFilePathWithinFolder({
              folder: GUARDRAIL_BUNDLE,
              path: GUARDRAIL_FILE,
            },),).toStrictEqual({ present: true, value: GUARDRAIL_FILE, },);
          },
        },),
        it({
          name: 'reports a build that failed with its output, the plugin and the command, and does not ask Git for its status',
          fn: async () => {
            /**
             What the check answered when the guardrail build failed.
             */
            const result = await runCheck({
              buildAnswers: new Map([
                [`//${GUARDRAIL}:build`, { status: FAILED_STATUS, stdout: 'build error line\n', },],
              ],),
            },);
            expect(result.status,).toBe(FAILED_STATUS,);
            /**
             The combined error output.
             */
            const errors = result.errors.join('\n',);
            expect(errors,).toContain('build error line',);
            expect(errors,).toContain(`plugin guardrail (${GUARDRAIL})`,);
            expect(errors,).toContain('exit status 1',);
            expect(errors,).toContain(`pants --no-pantsd export-codegen //${GUARDRAIL}:build`,);
            expect(result.gitRequests.filter(function isStatus(request,) {
              return request.args[0] === 'status';
            },).map(function folderOf(request,) {
              return request.args.at(-1);
            },),).toStrictEqual([OTHER_BUNDLE,],);
          },
        },),
        it({
          name: 'builds nothing when the range changes no path under a build, and reads the range through Git',
          fn: async () => {
            /**
             What the check answered for a range that changed only a document.
             */
            const result = await runCheck({
              since: SINCE_COMMIT,
              diff: 'doc/plan/one.md\0',
            },);
            expect(result.status,).toBe(OK_STATUS,);
            expect(result.buildRequests,).toStrictEqual([],);
            expect(result.printed.join('\n',),).toContain('changes nothing any committed plugin build reads',);
            /**
             What `git diff` was asked.
             */
            const diffRequest = result.gitRequests.find(function isDiff(request,) {
              return request.args[0] === 'diff';
            },);
            expect(diffRequest?.args,).toStrictEqual([
              'diff',
              '--name-only',
              '--no-renames',
              '-z',
              SINCE_COMMIT,
              'HEAD',
            ],);
          },
        },),
        it({
          name: 'builds when the range changes a plugin source or a root build input, and fails when no build is tracked',
          fn: async () => {
            /**
             What the check answered for a range that changed the guardrail source.
             */
            const changedSource = await runCheck({
              since: SINCE_COMMIT,
              diff: `${GUARDRAIL}/src/index.ts\0`,
            },);
            expect(changedSource.status,).toBe(OK_STATUS,);
            expect(changedSource.buildRequests.length,).toBe(2,);
            /**
             What the check answered when the listing holds no committed build file.
             */
            const none = await runCheck({
              listing: `${GUARDRAIL}/src/index.ts\0${UNRELATED_PACKAGE}/src/x.ts\0`,
            },);
            // Finding nothing to compare proves nothing about any bundle: a moved build folder would end green.
            expect(none.status,).toBe(FAILED_STATUS,);
            expect(none.buildRequests,).toStrictEqual([],);
            expect(none.errors.join('\n',),).toContain('No committed plugin bundle is tracked',);
          },
        },),
        it({
          name: 'fails clearly when Git refuses the tracked listing, the range diff, or a changed-file status',
          fn: async () => {
            /**
             What the check answered when `git ls-files` failed.
             */
            const listingFailed = await runCheck({
              listing: '',
              listingStatus: GIT_REFUSAL_STATUS,
            },);
            expect(listingFailed.status,).toBe(FAILED_STATUS,);
            expect(listingFailed.errors.join('\n',),).toContain(`git ls-files ended with status ${String(GIT_REFUSAL_STATUS,)}`,);
            expect(listingFailed.buildRequests,).toStrictEqual([],);
            /**
             What the check answered when `git diff` failed.
             */
            const diffFailed = await runCheck({
              since: SINCE_COMMIT,
              diffStatus: GIT_REFUSAL_STATUS,
            },);
            expect(diffFailed.status,).toBe(FAILED_STATUS,);
            expect(diffFailed.errors.join('\n',),).toContain(`git diff since ${SINCE_COMMIT} ended with status`,);
            /**
             What the check answered when one bundle's `git status` failed.
             */
            const statusFailed = await runCheck({
              statuses: new Map([
                [GUARDRAIL_BUNDLE, { status: GIT_REFUSAL_STATUS, stdout: '', },],
              ],),
            },);
            expect(statusFailed.status,).toBe(FAILED_STATUS,);
            expect(statusFailed.errors.join('\n',),).toContain(`plugin guardrail (${GUARDRAIL})`,);
            expect(statusFailed.errors.join('\n',),).toContain(`pants --no-pantsd export-codegen //${GUARDRAIL}:build`,);
          },
        },),
      ],
    },),
    //endregion The check's report
    //region The step's program on a real checkout
    describe({
      name: 'the step program',
      children: [
        it({
          name: 'passes on a commit whose bundle matches its build and fails naming the file and command when it does not',
          fn: async () => {
            /**
             The step program, run as the workflow starts it.
             */
            const program = join(import.meta.dirname, 'ci-push-checks-plugin-bundles-changed.ts',);
            /**
             The fixture repository and stand-in task runner.
             */
            await using fixture = await createRepositoryFixture();
            /**
             What one run of the program answered.
             */
            async function runProgramWith({ replacement, fail = false, }: { readonly replacement: string; readonly fail?: boolean; },) {
              /**
               The completed process.
               */
              const done = spawnSync(process.execPath, [program,], {
                cwd: fixture.checkout,
                encoding: 'utf8',
                env: {
                  ...fixtureGitEnvironment({
                    runtimeDirectory: join(fixture.folder, 'runtime',),
                    leadingSearchDirectories: [join(fixture.folder, 'stand-in',),],
                  },),
                  HOME: join(fixture.folder, 'home',),
                  GIT_CONFIG_GLOBAL: join(fixture.folder, 'missing-global-config',),
                  SINCE: WHOLE_TREE_START,
                  STAND_IN_TASK_RUN_BUNDLE: fixture.bundleFile,
                  STAND_IN_TASK_RUN_REPLACEMENT: replacement,
                  STAND_IN_TASK_RUN_FAIL: fail ? '1' : '0',
                },
              },);
              return {
                status: done.status ?? FAILED_STATUS,
                stdout: done.stdout,
                stderr: done.stderr,
              };
            }
            /**
             The content the fixture commits.
             */
            const committed = 'export const value = 1;\n';
            /**
             Where the check keeps the built files of a red run.
             */
            const artifactFolder = join(fixture.checkout, PLUGIN_BUNDLES_ARTIFACT_FOLDER,);
            /**
             The red run, whose build leaves bytes the commit does not hold.
             */
            const red = await runProgramWith({ replacement: 'export const value = 2;\n', },);
            expect(red.status,).toBe(FAILED_STATUS,);
            expect(red.stderr,).toContain('index.mjs',);
            expect(red.stderr,).toContain(`pants --no-pantsd export-codegen //${GUARDRAIL}:build`,);
            expect(red.stderr,).toContain(PLUGIN_BUNDLES_TAKE_COMMAND,);
            expect(red.stderr,).toContain('plugin guardrail',);
            expect(await readFile(join(artifactFolder, GUARDRAIL_FILE,), 'utf8',),).toBe('export const value = 2;\n',);
            /**
             The green run, whose build matches the commit: it keeps nothing.
             */
            const green = await runProgramWith({ replacement: committed, },);
            expect(green.status,).toBe(OK_STATUS,);
            expect(await pathExists(artifactFolder,),).toBe(false,);
            /**
             The failed build: it is named and keeps nothing.
             */
            const failed = await runProgramWith({ replacement: committed, fail: true, },);
            expect(failed.status,).toBe(FAILED_STATUS,);
            expect(failed.stderr,).toContain('plugin guardrail',);
            expect(failed.stderr,).toContain('its build failed',);
            expect(await pathExists(artifactFolder,),).toBe(false,);
          },
        },),
      ],
    },),
    //endregion The step's program on a real checkout
    //region The workflow's wiring
    describe({
      name: 'the push-checks workflow wiring',
      children: [
        it({
          name: 'runs the plugin-bundle check after the pnpm dependencies are prepared, with the plan\'s range, and records it only on success',
          fn: async () => {
            /**
             The workflow file's text.
             */
            const workflow = readFileSync(
              fileURLToPath(new URL('../../../../.github/workflows/push-checks.yml', import.meta.url,),),
              'utf8',
            );
            /**
             Where the dependency preparation step stands.
             */
            const prepareAt = workflow.indexOf('run: pants --no-pantsd export-codegen //:prepare.pnpm',);
            /**
             Where the plugin-bundle check step's id stands.
             */
            const checkAt = workflow.indexOf('id: plugin-bundles',);
            expect(prepareAt,).toBeGreaterThanOrEqual(0,);
            expect(checkAt,).toBeGreaterThan(prepareAt,);
            expect(workflow,).toContain('node package/monorepo-task/core-exec/src/ci-push-checks-plugin-bundles-changed.ts',);
            expect(workflow,).toContain(`SINCE: \${{ needs.choose-checks.outputs.check-plugin-bundles-since }}`,);
            expect(workflow,).toContain('record plugin-bundles ci-push-checks-plugin-bundles-v2',);
            expect(workflow,).toContain(`plugin-bundles-outcome: \${{ steps.plugin-bundles.outcome }}`,);
            expect(workflow,).toContain('name: plugin-bundles-built',);
            expect(workflow,).toContain('path: target/plugin-bundles-built/',);
            expect(workflow,).toContain(`if: \${{ !cancelled() && steps.plugin-bundles.outcome == 'failure' }}`,);
          },
        },),
      ],
    },),
    //endregion The workflow's wiring
  ],
},);
