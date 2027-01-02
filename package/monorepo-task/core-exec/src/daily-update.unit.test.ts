/**
 Tests for the daily update: the order of its steps, what a failed step restores, what it commits and whom it tells.
 Every effect is a scripted stand-in, so no test touches the network, git or the desktop.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  dailyUpdateGroups,
  type DailyUpdateEffects,
  FILE_NOT_THERE,
  INSTALL_TIMEOUT_MS,
  isAlive,
  programCommand,
  renderUnit,
  selects,
  runCommandBounded,
  runDailyUpdate,
  takeRunLock,
  type UpdateCommand,
  SERVICE_UNIT_NAME,
  TIMER_UNIT_NAME,
} from '../dist/final/node/testing.mjs';

/**
 Folder of the versioned unit sources, next to the package's `src` folder.
 */
const SYSTEMD_DIRECTORY = join(import.meta.dirname, '..', 'systemd',);

/**
 A process id above the kernel's ceiling, so no process can have it.
 */
const DEAD_PROCESS_ID = '9999999';

/**
 Highest disk weight the repository allows an agent-started unit.
 */
const MAXIMUM_IO_WEIGHT = 10;

//region Fixtures: a repository in memory and scripted commands

/**
 Absolute path of the pretend repository.
 */
const REPOSITORY = '/repo';

/**
 Absolute path of the pretend machine-global lock.
 */
const GLOBAL_LOCK = '/config/chromapm.lock.json';

/**
 Absolute path of the pretend machine-global plan, beside its lock.
 */
const GLOBAL_PLAN = '/config/chromapm.plan.jsonc';

/**
 Repository-relative path of the lock the repository holds and pnpm installs from.
 */
const PNPM_LOCK_PATH = 'pnpm-lock.yaml';

/**
 Repository-relative path of the lock pnpm writes from the lock it installed.

 `<modules_dir>/.pnpm/lock.yaml`, where `install_state_dir` stays at `<root>/node_modules/.pnpm`
 (`pnpm/crates/config/src/layout.rs:37-41,66`, tag `v12.26.0`), written at end-of-install by
 `save_current_to_install_state_dir` (`pnpm/crates/lockfile/src/save_lockfile.rs:411-441`, same tag), and read from the
 main checkout on 2026-11-30 as the file that stood ahead of its `pnpm-lock.yaml`
 (`doc/troubleshooting/pnpm-frozen-install-validation-drift.md:262-302`).
 */
const INSTALLED_LOCK_PATH = 'node_modules/.pnpm/lock.yaml';

/**
 What a fake run recorded and what the fake files hold.
 */
type World = {
  /**
   Labels of the commands that ran, in order.
   */
  readonly ran: string[];
  /**
   File texts by absolute path; a path that is absent is a file that is not there.
   */
  readonly files: Map<string, string>;
  /**
   Commits made.
   */
  readonly commits: { readonly message: string; readonly paths: readonly string[]; }[];
  /**
   Notifications sent.
   */
  readonly notifications: { readonly title: string; readonly body: string; }[];
  /**
   Lines written to the pretend journal.
   */
  readonly logLines: string[];
  /**
   One entry per command that laid the dependency tree down, in order: the command as the plan built it, and the text of
   the lock it installed from, absent where the repository held no lock.
   */
  readonly installs: { readonly command: UpdateCommand; readonly lock?: string; }[];
};

/**
 Builds a world and the effects over it.

 @param options - tracked file texts, the labels of commands that fail, per-command file edits, dirty paths, whether
   commits fail, the labels of commands that run past their time bound, the labels of commands that throw, and the
   labels whose first run fails while their later ones succeed, and the labels that fail before pnpm lays anything down

 @returns the effects and the world they act on
 */
function fakeWorld({
  tracked,
  failing = [],
  edits = {},
  dirty = [],
  commitFails = false,
  timedOut = [],
  throwing = [],
  failingFirst = [],
  failingBeforeInstalling = [],
}: {
  readonly tracked: Readonly<Record<string, string>>;
  readonly failing?: readonly string[];
  readonly edits?: Readonly<Record<string, Readonly<Record<string, string>>>>;
  readonly dirty?: readonly string[];
  readonly commitFails?: boolean;
  readonly timedOut?: readonly string[];
  readonly throwing?: readonly string[];
  readonly failingFirst?: readonly string[];
  readonly failingBeforeInstalling?: readonly string[];
},): { readonly effects: DailyUpdateEffects; readonly world: World; } {
  const world: World = {
    ran: [],
    files: new Map(Object.entries(tracked,).map(([path, text,],) => [`${REPOSITORY}/${path}`, text,]),),
    commits: [],
    notifications: [],
    logLines: [],
    installs: [],
  };
  world.files.set(GLOBAL_LOCK, 'global-before',);
  world.files.set(GLOBAL_PLAN, 'global-plan',);
  /**
   Paths that became dirty because a command edited them.
   */
  const edited = new Set<string>();
  /**
   How many times each label has run, so two runs of one label can answer differently.
   */
  const invocations = new Map<string, number>();
  const effects: DailyUpdateEffects = {
    repository: REPOSITORY,
    runCommand: (command: UpdateCommand,) => {
      world.ran.push(command.label,);
      if (throwing.includes(command.label,))
        throw new Error(`the stand-in for ${command.label} threw instead of answering`,);
      for (const [path, text,] of Object.entries(edits[command.label] ?? {},)) {
        world.files.set(path.startsWith('/',) ? path : `${REPOSITORY}/${path}`, text,);
        edited.add(path,);
      }
      // pnpm records the lock it installed in `node_modules/.pnpm/lock.yaml`, so the stand-in writes the lock the
      // repository holds at this instant there, as the producer does at end-of-install
      // (`pnpm/crates/lockfile/src/save_lockfile.rs:411-441`, tag v12.26.0).
      if (installsDependencies(command,)) {
        /**
         Whether this run of the command lays anything down: a command scripted to fail before installing writes no
         installed lock, which is the pnpm failure that comes before it reads the lock at all.
         */
        const laysItDown = !failingBeforeInstalling.includes(command.label,);
        /**
         The lock the repository holds as this command starts installing.
         */
        const lockText = world.files.get(`${REPOSITORY}/${PNPM_LOCK_PATH}`,);
        if (laysItDown) {
          world.installs.push({
            command,
            ...(lockText === undefined ? {} : { lock: lockText, }),
          },);
          if (lockText !== undefined)
            world.files.set(`${REPOSITORY}/${INSTALLED_LOCK_PATH}`, lockText,);
        }
      }
      /**
       Which run of this label this is, counting from one.
       */
      const invocation = (invocations.get(command.label,) ?? 0) + 1;
      invocations.set(command.label, invocation,);
      /**
       Whether this command is scripted to fail or to run out of time.
       */
      const failed = failing.includes(command.label,)
        || timedOut.includes(command.label,)
        || failingBeforeInstalling.includes(command.label,)
        || (failingFirst.includes(command.label,) && (invocation === 1));
      return Promise.resolve({
        exitCode: failed ? 1 : 0,
        timedOut: timedOut.includes(command.label,),
        outputTail: failed ? 'the last output line' : '',
        outputScan: failed ? 'the last output line' : '',
        outputScanStandardOutput: failed ? 'the last output line' : '',
      },);
    },
    dirtyPaths: () => Promise.resolve([...dirty, ...edited,],),
    trackedPaths: () => Promise.resolve(Object.keys(tracked,),),
    readText: (absolutePath,) => Promise.resolve(world.files
      .get(absolutePath,)
      ?? FILE_NOT_THERE,),
    writeText: ({ absolutePath, text, },) => {
      world.files.set(absolutePath, text,);
      return Promise.resolve();
    },
    removeFile: (absolutePath,) => {
      world.files.delete(absolutePath,);
      return Promise.resolve();
    },
    commit: ({ message, paths, },) => {
      if (commitFails) {
        return Promise.reject(new Error('commit refused',),);
      }
      world.commits.push({ message, paths, },);
      return Promise.resolve();
    },
    headCommit: () => Promise.resolve(`commit-${world.commits.length}`,),
    notify: (request,) => {
      world.notifications.push(request,);
      return Promise.resolve();
    },
    log: (line,) => {
      world.logLines.push(line,);
    },
  };
  return { effects, world, };
}

/**
 Whether a command installs the dependency tree from the lock on disk, as pnpm's `install` forms do and as the update's
 own task does: `pants --no-pantsd export-codegen //:deps.update` is `pnpm update --recursive --no-save`
 (`package/deps-update/cli/src/update.ts:51-55`), which installed what it resolved before it failed on 2026-11-30
 (`doc/troubleshooting/pnpm-frozen-install-validation-drift.md:262-302`). `--lockfile-only` writes the lock alone and
 installs nothing (`doc/handover/config-oxlint-stale-plugin-bundle-issue-570.md:317`).

 @param command - the command the run asked for

 @returns whether pnpm lays the dependency tree down when it runs
 */
function installsDependencies(command: UpdateCommand,): boolean {
  if (command.argv.includes('--lockfile-only',))
    return false;
  if (command.argv.includes('pnpm',) && command.argv.includes('install',))
    return true;
  return command.argv.includes('//:deps.update',);
}

/**
 The text of the lock the repository holds and of the lock pnpm installed from.

 @param world - the fixture the run acted on

 @returns both texts, so one comparison says whether the install is the one the lock names
 */
function lockAndInstall(world: World,): { readonly installed?: string; readonly lock?: string } {
  /**
   The lock pnpm last installed from.
   */
  const installed = world.files.get(`${REPOSITORY}/${INSTALLED_LOCK_PATH}`,);
  /**
   The lock the repository holds.
   */
  const lock = world.files.get(`${REPOSITORY}/${PNPM_LOCK_PATH}`,);
  return {
    ...(installed === undefined ? {} : { installed, }),
    ...(lock === undefined ? {} : { lock, }),
  };
}

/**
 Tracked files of a small repository: the toolchain lock, the pnpm files, the Rust catalog, one crate.
 */
const TRACKED: Readonly<Record<string, string>> = {
  'chromapm.lock.json': 'lock-before',
  'chromapm.plan.jsonc': 'plan',
  'pnpm-lock.yaml': 'pnpm-lock-before',
  'pnpm-workspace.yaml': 'workspace-before',
  'rust-catalog.toml': 'catalog-before',
  'package/a/Cargo.lock': 'cargo-lock-before',
  'package/a/Cargo.toml': 'manifest-before',
  'sandbox-deps.json': 'sandbox-deps-before',
  'README.md': 'readme',
};

/**
 Groups as the real run builds them.
 */
const GROUPS = dailyUpdateGroups({ globalLockPath: GLOBAL_LOCK, },);

/**
 Every command the plan holds, in the order the run reaches them: the groups, then each group's steps, then each step's
 commands. Read from the plan for the per-command questions below, never for the baseline of what a night runs.
 */
const PLAN_COMMANDS: readonly UpdateCommand[] = GROUPS.flatMap(function commandsOfGroup(group,) {
  return group.steps.flatMap(function commandsOfStep(step,) {
    return step.commands;
  },);
},);

/**
 The labels a night whose every step goes through logs, in order, written down rather than read from the plan.

 Deriving them from the plan would make the guard agree with any plan the plan itself was edited into: a command added,
 removed or reordered would move both the run and its expectation together. These are the labels the night ran on
 `main` before this branch, kept here so a change to them is a deliberate edit of this list.
 */
const EVERY_COMMAND: readonly string[] = [
  'pants --no-pantsd run //:chromapm.update',
  'chromapm install --help',
  'pants --no-pantsd run //:chromapm.install',
  'node package/monorepo-task/core-exec/src/give-the-android-sdk-githubs-highest-ndk.ts',
  'pants --no-pantsd export-codegen //:chromapm.rust-toolchain-file',
  'pants --no-pantsd export-codegen //:chromapm.playwright-dockerfile-bun-pin',
  'pants --no-pantsd run //:chromapm.update.global',
  'pants --no-pantsd run //:chromapm.install.global',
  'node package/monorepo-task/core-exec/src/write-gradle-checksums-on-a-rented-machine.ts',
  'pants --no-pantsd export-codegen //:deps.update',
  'node package/monorepo-task/core-exec/src/update-catalog-branch-revisions.ts',
  'pants --no-pantsd export-codegen //:sync.files',
  'cargo-shadow update',
  'pants --no-pantsd run //:catalog.tighten',
  'pants --no-pantsd export-codegen //:sync.files',
  'pnpm install',
  'pnpm install --frozen-lockfile',
  'cargo-shadow install',
  'cargo-shadow install --frozen-lockfile',
  'pants --no-pantsd export-codegen //:check.files',
  'pants --no-pantsd export-codegen //package/monorepo-task/pants-build:write.sandbox-deps',
  'pnpm install --lockfile-only --config.optimisticRepeatInstall=false --config.referenceTime=',
  'pants --no-pantsd export-codegen //:chromapm.playwright-dockerfile-image-pin',
  'pnpm install --lockfile-only --offline --config.optimisticRepeatInstall=false --reporter=ndjson --config.referenceTime=',
];

/**
 Whether the label a night logged is the one a baseline entry names.

 The two metadata-mirror commands are given the instant their step starts as their fixed reference time, so their
 labels differ on every night by the clock and no written-down label can equal one. The entry for those two stops at
 `--config.referenceTime=`, and a logged label that begins with it is that command.

 @param baseline - the entry from {@link EVERY_COMMAND}

 @param logged - the label the night logged

 @returns whether they name the same command
 */
function isTheCommandRun({
  baseline,
  logged,
}: {
  readonly baseline: string;
  readonly logged: string;
},): boolean {
  return baseline.endsWith('--config.referenceTime=',)
    ? logged.startsWith(baseline,)
    : logged === baseline;
}

/**
 The labels of the plan's own commands that lay the dependency tree down, in order: the pnpm update task, the tail's plain
 install and the tail's frozen proof.
 */
const PLAN_INSTALLS: readonly string[] = PLAN_COMMANDS
  .filter(function installs(command,) {
    return installsDependencies(command,);
  },)
  .map(function labelOf(command,) {
    return command.label;
  },);

//endregion Fixtures: a repository in memory and scripted commands

await describe({
  name: 'daily update',
  children: [
    describe({
      name: dailyUpdateGroups.name,
      children: [
        it({
          name: 'writes the Gradle checksum files in a group of its own, which commits only them',
          fn: async () => {
            const { effects, world, } = fakeWorld({
              tracked: {
                ...TRACKED,
                'package/linter/kotlin/gradle/verification-metadata.xml': 'checksums-before',
              },
              edits: {
                'node package/monorepo-task/core-exec/src/write-gradle-checksums-on-a-rented-machine.ts': {
                  'package/linter/kotlin/gradle/verification-metadata.xml': 'checksums-after',
                },
              },
            },);
            await runDailyUpdate({ effects, groups: GROUPS, },);
            /**
             Commit that landed the file.
             */
            const landed = world.commits.find(function landedTheFile(commit,) {
              return commit.paths.includes('package/linter/kotlin/gradle/verification-metadata.xml',);
            },);
            expect(landed?.paths,).toEqual(['package/linter/kotlin/gradle/verification-metadata.xml',],);
            expect(landed?.message,).toContain('chore(*): daily update of the Gradle library checksum files',);
          },
        },),
        it({
          name: 'builds no Gradle project here: no command of the plan runs the program that writes the checksum files',
          fn: async () => {
            /**
             Every command of every step, as its label spells it.
             */
            const labels = GROUPS.flatMap(group => group.steps
              .flatMap(step => step.commands
                .map(command => command.label)),);
            expect(labels.filter(label => label.includes('write-library-checksums',) || label.includes('gradlew',)),)
              .toEqual([],);
          },
        },),
        it({
          name: 'orders the dependency steps so catalogs come before manifests and manifests before lock files',
          fn: async () => {
            const { effects, world, } = fakeWorld({ tracked: TRACKED, },);
            await runDailyUpdate({ effects, groups: GROUPS, },);
            /**
             Position of a command in the run.
             */
            const at = (label: string,): number => world.ran.indexOf(label,);
            const lastAt = (label: string,): number => world.ran.lastIndexOf(label,);
            expect(at('node package/monorepo-task/core-exec/src/update-catalog-branch-revisions.ts',),)
              .toBeLessThan(at('pants --no-pantsd export-codegen //:sync.files',),);
            expect(at('pants --no-pantsd export-codegen //:sync.files',),)
              .toBeLessThan(at('cargo-shadow update',),);
            expect(at('pants --no-pantsd run //:catalog.tighten',),).toBeGreaterThan(at('cargo-shadow update',),);
            expect(at('pants --no-pantsd run //:catalog.tighten',),).toBeGreaterThan(at('pants --no-pantsd export-codegen //:deps.update',),);
            expect(lastAt('pants --no-pantsd export-codegen //:sync.files',),).toBeGreaterThan(at('pants --no-pantsd run //:catalog.tighten',),);
            expect(at('cargo-shadow install',),).toBeGreaterThan(lastAt('pants --no-pantsd export-codegen //:sync.files',),);
            expect(at('cargo-shadow install --frozen-lockfile',),).toBeGreaterThan(
              at('cargo-shadow install',),
            );
            expect(at('pnpm install',),).toBeGreaterThan(lastAt('pants --no-pantsd export-codegen //:sync.files',),);
            expect(at('pnpm install --frozen-lockfile',),).toBeGreaterThan(
              at('pnpm install',),
            );
            expect(at('pants --no-pantsd export-codegen //:check.files',),).toBeGreaterThan(at('cargo-shadow install --frozen-lockfile',),);
          },
        },),
        it({
          name: 'writes sandbox-deps.json after the lock and final install, and owns it in the dependency group',
          fn: async () => {
            const { effects, world, } = fakeWorld({
              tracked: TRACKED,
              edits: {
                'pants --no-pantsd export-codegen //:deps.update': { [PNPM_LOCK_PATH]: 'pnpm-lock-after', },
                'pants --no-pantsd export-codegen //package/monorepo-task/pants-build:write.sandbox-deps': {
                  'sandbox-deps.json': 'sandbox-deps-after',
                },
              },
            },);
            const reports = await runDailyUpdate({ effects, groups: GROUPS, },);
            /**
             Label of the manifest writer command.
             */
            const generator = 'pants --no-pantsd export-codegen //package/monorepo-task/pants-build:write.sandbox-deps';
            expect(world.ran,).toContain(generator,);
            expect(world.ran.indexOf(generator,),).toBeGreaterThan(
              world.ran.indexOf('pnpm install --frozen-lockfile',),
            );
            expect(world.ran.indexOf(generator,),).toBeGreaterThan(world.ran.indexOf('pants --no-pantsd export-codegen //:check.files',),);
            /**
             Dependency group that owns both the lock and the manifest.
             */
            const dependencyGroup = GROUPS.find(function ownsTheLock(group,) {
              return selects({ selector: group.owns, repositoryPath: PNPM_LOCK_PATH, },);
            },);
            expect(
              selects({ selector: dependencyGroup?.owns ?? { exact: [], suffixes: [], }, repositoryPath: 'sandbox-deps.json', },),
            ).toBe(true,);
            /**
             Commit that landed the dependency group.
             */
            const dependency = world.commits.find(function landedTheLock(commit,) {
              return commit.paths.includes(PNPM_LOCK_PATH,);
            },);
            expect([...dependency?.paths ?? [],].toSorted(),).toEqual([
              'pnpm-lock.yaml',
              'sandbox-deps.json',
            ],);
            expect(reports.at(-1,)?.outcome,).toBe('landed',);
          },
        },),
        it({
          name: 'restores sandbox-deps.json with the lock when its writer fails',
          fn: async () => {
            const { effects, world, } = fakeWorld({
              tracked: TRACKED,
              edits: {
                'pants --no-pantsd export-codegen //:deps.update': { [PNPM_LOCK_PATH]: 'pnpm-lock-after', },
                'pants --no-pantsd export-codegen //package/monorepo-task/pants-build:write.sandbox-deps': {
                  'sandbox-deps.json': 'sandbox-deps-half',
                },
              },
              failing: ['pants --no-pantsd export-codegen //package/monorepo-task/pants-build:write.sandbox-deps',],
            },);
            await runDailyUpdate({ effects, groups: GROUPS, },);
            expect(world.files.get(`${REPOSITORY}/sandbox-deps.json`,),).toBe('sandbox-deps-before',);
            expect(world.commits,).toEqual([],);
          },
        },),
        it({
          name: 'updates before it installs in each toolchain group',
          fn: async () => {
            const { effects, world, } = fakeWorld({ tracked: TRACKED, },);
            await runDailyUpdate({ effects, groups: GROUPS, },);
            expect(world.ran.indexOf('pants --no-pantsd run //:chromapm.update',),).toBeLessThan(world.ran.indexOf('pants --no-pantsd run //:chromapm.install',),);
            expect(world.ran.indexOf('pants --no-pantsd run //:chromapm.update.global',),).toBeLessThan(
              world.ran.indexOf('pants --no-pantsd run //:chromapm.install.global',),
            );
          },
        },),
        it({
          name: 'gives every command a finite time bound',
          fn: async () => {
            for (const group of GROUPS) {
              for (const step of group.steps) {
                for (const command of step.commands) {
                  expect(Number.isFinite(command.timeoutMs,),).toBe(true,);
                  expect(command.timeoutMs,).toBeGreaterThan(0,);
                }
              }
            }
          },
        },),
        it({
          name: 'builds the install that follows a restore the way the plan builds its own installs',
          fn: async () => {
            const { effects, world, } = fakeWorld({
              tracked: TRACKED,
              edits: { 'pants --no-pantsd export-codegen //:deps.update': { [PNPM_LOCK_PATH]: 'pnpm-lock-half-resolved', }, },
              failing: ['pants --no-pantsd export-codegen //:deps.update', 'pants --no-pantsd run //:catalog.tighten',],
            },);
            await runDailyUpdate({ effects, groups: GROUPS, },);
            /**
             The install the run made right after the failed pnpm step.
             */
            const repair = world.installs
              .find(function followsTheStep(install,) {
                return install.command.label === world.ran[world.ran.indexOf('pants --no-pantsd export-codegen //:deps.update',) + 1];
              },);
            // Built as the plan builds its own installs, with the same words and under the install bound.
            expect(repair?.command,).toEqual(programCommand({
              words: [
                'pnpm',
                'install',
              ],
              timeoutMs: INSTALL_TIMEOUT_MS,
            },),);
            expect(repair?.command.timeoutMs,).toBe(INSTALL_TIMEOUT_MS,);
          },
        },),
        it({
          name: 'declares every command that lays the dependency tree down as one that installs it',
          fn: async () => {
            // A command that installs and is not declared leaves the install the plan's own state, so the declaration is
            // kept against the words the command runs: the fixture knows which words install.
            for (const command of PLAN_COMMANDS) {
              if (!installsDependencies(command,))
                continue;
              expect({ installs: command.installsDependencies, label: command.label, },).toEqual({
                installs: true,
                label: command.label,
              },);
            }
          },
        },),
      ],
    },),
    describe({
      name: runDailyUpdate.name,
      children: [
        it({
          name: 'commits exactly the owned files that changed and tells nobody when everything succeeds',
          fn: async () => {
            const { effects, world, } = fakeWorld({
              tracked: TRACKED,
              edits: {
                'pants --no-pantsd run //:chromapm.update': { 'chromapm.lock.json': 'lock-after', },
                'pants --no-pantsd export-codegen //:deps.update': { 'pnpm-lock.yaml': 'pnpm-lock-after', },
                'cargo-shadow update': { 'package/a/Cargo.lock': 'cargo-lock-after', },
              },
            },);
            const reports = await runDailyUpdate({ effects, groups: GROUPS, },);
            expect(world.commits.map((commit,) => [...commit.paths,].toSorted(),),).toEqual([
              ['chromapm.lock.json',],
              ['package/a/Cargo.lock', 'pnpm-lock.yaml',],
            ],);
            expect(world.notifications,).toEqual([],);
            expect(reports.map((report,) => report.outcome,),).toEqual(['landed', 'unchanged', 'unchanged', 'landed',],);
          },
        },),
        it({
          name: 'puts the group back and commits nothing when its install fails, while the other groups still run',
          fn: async () => {
            const { effects, world, } = fakeWorld({
              tracked: TRACKED,
              edits: { 'pants --no-pantsd run //:chromapm.update': { 'chromapm.lock.json': 'lock-after', }, },
              failing: ['pants --no-pantsd run //:chromapm.install',],
            },);
            const reports = await runDailyUpdate({ effects, groups: GROUPS, },);
            expect(world.files.get(`${REPOSITORY}/chromapm.lock.json`,),).toBe('lock-before',);
            expect(world.commits,).toEqual([],);
            expect(reports[0]?.outcome,).toBe('failed',);
            expect(world.ran,).toContain('pants --no-pantsd export-codegen //:deps.update',);
            expect(world.notifications.length,).toBe(1,);
            expect(world.notifications[0]?.body,).toContain('nothing from this group was landed',);
            expect(world.notifications[0]?.body,).toContain('the last output line',);
          },
        },),
        it({
          name: 'puts the machine-global lock back when its install fails, and commits nothing for it',
          fn: async () => {
            const { effects, world, } = fakeWorld({
              tracked: TRACKED,
              edits: { 'pants --no-pantsd run //:chromapm.update.global': { [GLOBAL_LOCK]: 'global-after', }, },
              failing: ['pants --no-pantsd run //:chromapm.install.global',],
            },);
            await runDailyUpdate({ effects, groups: GROUPS, },);
            expect(world.files.get(GLOBAL_LOCK,),).toBe('global-before',);
            expect(world.commits,).toEqual([],);
          },
        },),
        it({
          name: 'records a machine-global lock that is not there as missing, and leaves it absent again when its group fails',
          fn: async () => {
            const { effects, world, } = fakeWorld({
              tracked: TRACKED,
              edits: { 'pants --no-pantsd run //:chromapm.update.global': { [GLOBAL_LOCK]: 'global-after', }, },
              failing: ['pants --no-pantsd run //:chromapm.install.global',],
            },);
            world.files.delete(GLOBAL_LOCK,);
            const reports = await runDailyUpdate({ effects, groups: GROUPS, },);
            // A file that was not there is put back by not being there: nothing is written and nothing is left behind.
            expect(world.files.has(GLOBAL_LOCK,),).toBe(false,);
            expect(reports[1]?.outcome,).toBe('failed',);
            expect(world.notifications[0]?.body,).toContain('machine-global toolchain',);
          },
        },),
        it({
          name: 'does nothing and says so in one line when the machine has no global plan, and the groups after it run',
          fn: async () => {
            const { effects, world, } = fakeWorld({ tracked: TRACKED, },);
            world.files.delete(GLOBAL_PLAN,);
            const reports = await runDailyUpdate({ effects, groups: GROUPS, },);
            expect(world.ran,).not.toContain('pants --no-pantsd run //:chromapm.update.global',);
            expect(world.ran,).not.toContain('pants --no-pantsd run //:chromapm.install.global',);
            expect(world.ran,).toContain('pants --no-pantsd export-codegen //:deps.update',);
            expect(reports.map(function outcome(report,) {
              return report.outcome;
            },),).toEqual([
              'unchanged',
              'unchanged',
              'unchanged',
              'unchanged',
            ],);
            // A machine that never had a global toolchain is not a failed update and needs no notification.
            expect(world.notifications,).toEqual([],);
            const said = world.logLines.filter(function namesThePlan(line,) {
              return line.includes(GLOBAL_PLAN,);
            },);
            expect(said.length,).toBe(1,);
            expect(said[0],).toContain('no plan',);
            expect(said[0],).toContain('chromapm',);
          },
        },),
        describe({
          name: 'a group that throws',
          children: [
            it({
              name: 'in the first group lands nothing, puts the repository toolchain back and lets the later groups run',
              fn: async () => {
                const { effects, world, } = fakeWorld({
                  tracked: TRACKED,
                  edits: { 'pants --no-pantsd run //:chromapm.update': { 'chromapm.lock.json': 'lock-after', }, },
                  throwing: ['pants --no-pantsd run //:chromapm.install',],
                },);
                const reports = await runDailyUpdate({ effects, groups: GROUPS, },);
                expect(reports[0]?.outcome,).toBe('failed',);
                expect(world.files.get(`${REPOSITORY}/chromapm.lock.json`,),).toBe('lock-before',);
                expect(world.commits,).toEqual([],);
                expect(world.ran,).toContain('pants --no-pantsd export-codegen //:deps.update',);
                expect(world.notifications[0]?.body,).toContain('repository toolchain',);
                expect(world.notifications[0]?.body,).toContain('threw',);
              },
            },),
            it({
              name: 'in a middle group lands nothing, puts the machine-global lock back and lets the later groups run',
              fn: async () => {
                const { effects, world, } = fakeWorld({
                  tracked: TRACKED,
                  edits: { 'pants --no-pantsd run //:chromapm.update.global': { [GLOBAL_LOCK]: 'global-after', }, },
                  throwing: ['pants --no-pantsd run //:chromapm.install.global',],
                },);
                const reports = await runDailyUpdate({ effects, groups: GROUPS, },);
                expect(reports[1]?.outcome,).toBe('failed',);
                expect(world.files.get(GLOBAL_LOCK,),).toBe('global-before',);
                expect(world.commits,).toEqual([],);
                expect(world.ran,).toContain('pants --no-pantsd export-codegen //:deps.update',);
                expect(world.notifications[0]?.body,).toContain('machine-global toolchain',);
                expect(world.notifications[0]?.body,).toContain('threw',);
              },
            },),
            it({
              name: 'in the last group lands none of the dependency files, names the group and runs on to the end',
              fn: async () => {
                const { effects, world, } = fakeWorld({
                  tracked: TRACKED,
                  edits: { 'pants --no-pantsd export-codegen //:deps.update': { 'pnpm-lock.yaml': 'pnpm-lock-after', }, },
                  // A throw this round's stand-in models: a command that ends by throwing rather than answering. The drift
                  // the night keeps is the one the earlier pnpm update installed from, because the throw path puts the
                  // group's files back and no install follows that restore.
                  throwing: ['cargo-shadow update',],
                },);
                const reports = await runDailyUpdate({ effects, groups: GROUPS, },);
                expect(reports.at(-1,)?.outcome,).toBe('failed',);
                // A throw is not a failed command of a soft step: the whole group goes, its first step's file too.
                expect(world.files.get(`${REPOSITORY}/pnpm-lock.yaml`,),).toBe('pnpm-lock-before',);
                expect(world.commits,).toEqual([],);
                expect(world.notifications[0]?.body,).toContain('dependency locks',);
                expect(world.notifications[0]?.body,).toContain('threw',);
                // The pair is not in step, and nothing the night says claims it is: the first step installed from the
                // lock it wrote, the throw put that lock back, and no install follows the restore.
                expect(lockAndInstall(world,),).toEqual({ installed: 'pnpm-lock-after', lock: 'pnpm-lock-before', },);
                expect(world.notifications[0]?.body,).not.toContain('The dependencies were installed again',);
              },
            },),
          ],
        },),
        it({
          name: 'restores only the pnpm files when the pnpm update fails and lands the Cargo update',
          fn: async () => {
            const { effects, world, } = fakeWorld({
              tracked: TRACKED,
              edits: {
                'pants --no-pantsd export-codegen //:deps.update': { 'pnpm-lock.yaml': 'pnpm-lock-half-written', },
                'cargo-shadow update': { 'package/a/Cargo.lock': 'cargo-lock-after', },
              },
              failing: ['pants --no-pantsd export-codegen //:deps.update',],
            },);
            await runDailyUpdate({ effects, groups: GROUPS, },);
            expect(world.files.get(`${REPOSITORY}/pnpm-lock.yaml`,),).toBe('pnpm-lock-before',);
            expect(world.commits.at(-1,)?.paths,).toEqual(['package/a/Cargo.lock',],);
            expect(world.notifications[0]?.body,).toContain('the rest of the group went on',);
          },
        },),
        describe({
          name: 'an install after a failed step',
          children: [
            it({
              name: 'installs again from the lock it put back when the pnpm update fails after installing',
              fn: async () => {
                const { effects, world, } = fakeWorld({
                  tracked: TRACKED,
                  edits: { 'pants --no-pantsd export-codegen //:deps.update': { [PNPM_LOCK_PATH]: 'pnpm-lock-half-resolved', }, },
                  // The night the issue measured on 2026-11-30 had two failures: the pnpm update installed what it
                  // resolved and then failed, and the tail never got as far as an install of its own. Only then does
                  // the install the pnpm step left stand at the end of the night.
                  failing: ['pants --no-pantsd export-codegen //:deps.update', 'pants --no-pantsd run //:catalog.tighten',],
                },);
                await runDailyUpdate({ effects, groups: GROUPS, },);
                /**
                 The install the run made right after the failed pnpm step, found by the command that follows it.
                 */
                const nextInstall = world.installs
                  .find(function followsTheStep(install,) {
                    return install.command.label === world.ran[world.ran.indexOf('pants --no-pantsd export-codegen //:deps.update',) + 1];
                  },);
                // The tree is laid down again before the rest of the group goes on, and from the text the lock was put
                // back to rather than from the half-resolved text the failed step left.
                expect(nextInstall?.lock,).toBe('pnpm-lock-before',);
                // The lock is back at its snapshot text, and the tree is installed from that text.
                expect(world.files.get(`${REPOSITORY}/${PNPM_LOCK_PATH}`,),).toBe('pnpm-lock-before',);
                expect(lockAndInstall(world,),).toEqual({ installed: 'pnpm-lock-before', lock: 'pnpm-lock-before', },);
                /**
                 What the owner was told about the night.
                 */
                const told = world.notifications[0]?.body ?? '';
                // The night says, in a sentence, that the install was brought back to the lock it put back, so a reader of
                // the notification learns the tree is in step without opening the journal.
                /**
                 The sentence a repaired night carries, as `daily-update-run-steps.ts` builds it.
                 */
                const repaired = 'The dependencies were installed again from the lock as it was put back, so '
                  + '`node_modules` holds what `pnpm-lock.yaml` names again.';
                expect(told,).toContain(repaired,);
                expect(told,).toContain('"update the pnpm lock" failed and its files were put back',);
              },
            },),
            it({
              name: 'installs again from the lock it put back when the tail fails at an installing command',
              fn: async () => {
                const { effects, world, } = fakeWorld({
                  tracked: TRACKED,
                  edits: {
                    'pants --no-pantsd export-codegen //:deps.update': { [PNPM_LOCK_PATH]: 'pnpm-lock-after', },
                    'pants --no-pantsd run //:catalog.tighten': { 'rust-catalog.toml': 'catalog-after', },
                    'pants --no-pantsd export-codegen //:sync.files': { 'package/a/Cargo.toml': 'manifest-after', },
                  },
                  // The tail's own install, which pnpm lays the tree down from before it fails; the install from the
                  // restored lock is the second run of that command and it goes through.
                  failingFirst: ['pnpm install',],
                },);
                await runDailyUpdate({ effects, groups: GROUPS, },);
                // Every file the group owns goes back, the lock among them, and the tree is installed from the lock it
                // went back to.
                expect(world.files.get(`${REPOSITORY}/rust-catalog.toml`,),).toBe('catalog-before',);
                expect(world.files.get(`${REPOSITORY}/package/a/Cargo.toml`,),).toBe('manifest-before',);
                expect(lockAndInstall(world,),).toEqual({ installed: 'pnpm-lock-before', lock: 'pnpm-lock-before', },);
              },
            },),
            it({
              name: 'installs again from the lock it put back when the tail fails at the frozen install',
              fn: async () => {
                const { effects, world, } = fakeWorld({
                  tracked: TRACKED,
                  edits: { 'pants --no-pantsd export-codegen //:deps.update': { [PNPM_LOCK_PATH]: 'pnpm-lock-after', }, },
                  failing: ['pnpm install --frozen-lockfile',],
                },);
                await runDailyUpdate({ effects, groups: GROUPS, },);
                expect(lockAndInstall(world,),).toEqual({ installed: 'pnpm-lock-before', lock: 'pnpm-lock-before', },);
              },
            },),
            describe({
              name: 'a re-install that fails',
              children: [
                it({
                  name: 'after it laid the tree down leaves the two locks in step, and the night still says it cannot know that',
                  fn: async () => {
                    const { effects, world, } = fakeWorld({
                      tracked: TRACKED,
                      edits: { 'pants --no-pantsd export-codegen //:deps.update': { [PNPM_LOCK_PATH]: 'pnpm-lock-half-resolved', }, },
                      failing: ['pants --no-pantsd export-codegen //:deps.update', 'pants --no-pantsd run //:catalog.tighten', 'pnpm install',],
                    },);
                    await runDailyUpdate({ effects, groups: GROUPS, },);
                    /**
                     What the owner was told about the night.
                     */
                    const told = world.notifications[0]?.body ?? '';
                    expect(told,).toContain('installing again from the lock it just put back failed too',);
                    // The night does not claim the tree is back in step: the sentence a repaired night carries is absent.
                    expect(told,).not.toContain('The dependencies were installed again from the lock as it was put back',);
                    // pnpm writes the installed lock before it can fail, so a repair that got that far leaves the two in
                    // step; the run cannot read that from the two files, which is why its sentence is the cautious one.
                    expect(lockAndInstall(world,),).toEqual({
                      installed: 'pnpm-lock-before',
                      lock: 'pnpm-lock-before',
                    },);
                  },
                },),
                it({
                  name: 'before pnpm laid anything down leaves the two locks out of step, and the night says it cannot know that',
                  fn: async () => {
                    const { effects, world, } = fakeWorld({
                      tracked: TRACKED,
                      edits: { 'pants --no-pantsd export-codegen //:deps.update': { [PNPM_LOCK_PATH]: 'pnpm-lock-half-resolved', }, },
                      failing: ['pants --no-pantsd export-codegen //:deps.update', 'pants --no-pantsd run //:catalog.tighten',],
                      // The repair's own pnpm refuses before it reads the lock, as a peer or configuration refusal does,
                      // so nothing is written and the tree still holds what the failed step installed from.
                      failingBeforeInstalling: ['pnpm install',],
                    },);
                    await runDailyUpdate({ effects, groups: GROUPS, },);
                    /**
                     What the owner was told about the night.
                     */
                    const told = world.notifications[0]?.body ?? '';
                    expect(told,).toContain('installing again from the lock it just put back failed too',);
                    expect(told,).toContain('is not known to match `pnpm-lock.yaml`',);
                    // The state the night leaves: the tree is still installed from the half-resolved lock the failed step
                    // left, and the run says so instead of claiming the pair is in step.
                    expect(lockAndInstall(world,),).toEqual({
                      installed: 'pnpm-lock-half-resolved',
                      lock: 'pnpm-lock-before',
                    },);
                  },
                },),
              ],
            },),
          ],
        },),
        it({
          name: 'runs exactly the commands a night whose every step goes through runs, with no install added',
          fn: async () => {
            const { effects, world, } = fakeWorld({ tracked: TRACKED, },);
            await runDailyUpdate({ effects, groups: GROUPS, },);
            // The positive control: the night logged as many commands as the baseline holds, so a shorter baseline cannot
            // pass by comparing less.
            expect(world.ran.length,).toBe(EVERY_COMMAND.length,);
            /**
             The labels as they compare to the baseline, in order: a label that is the command keeps the baseline entry,
             and one that is not keeps itself, so a failure names what ran instead.
             */
            const compared = world.ran.map(function comparedToBaseline(ran, position,) {
              /**
               The baseline entry this position should hold.
               */
              const baseline = EVERY_COMMAND[position] ?? '';
              return isTheCommandRun({
                baseline,
                logged: ran,
              },) ? baseline : ran;
            },);
            expect(compared,).toEqual([...EVERY_COMMAND,],);
          },
        },),
        it({
          name: 'pays no install when the night first fails in a group that installs none',
          fn: async () => {
            const night = fakeWorld({ tracked: TRACKED, },);
            await runDailyUpdate({ effects: night.effects, groups: GROUPS, },);
            // The positive control: the night that goes through installs what the plan's own installing commands
            // install, so an empty list would make the comparison below say nothing.
            expect(night.world.installs.map(function labelOf(install,) {
              return install.command.label;
            },),).toEqual(PLAN_INSTALLS,);
            const failed = fakeWorld({ tracked: TRACKED, failing: ['pants --no-pantsd run //:chromapm.install',], },);
            await runDailyUpdate({ effects: failed.effects, groups: GROUPS, },);
            // The toolchain group installs nothing of pnpm's, so putting its files back lays nothing down: the night
            // installs exactly what the night that goes through installs.
            expect(failed.world.installs.map(function labelOf(install,) {
              return install.command.label;
            },),).toEqual(PLAN_INSTALLS,);
          },
        },),
        it({
          name: 'pays one more install, and no other, for a dependency night whose failed step laid nothing down',
          fn: async () => {
            // The soft pnpm step refuses before it installs anything (a resolution refused before it reads the lock), and
            // the tail then goes through on its own installs. The night lays the plan's installs down and one more, which
            // is the repair the branch pays on every failing dependency night.
            const { effects, world, } = fakeWorld({
              tracked: TRACKED,
              failing: ['pants --no-pantsd export-codegen //:deps.update',],
              failingBeforeInstalling: ['pants --no-pantsd export-codegen //:deps.update',],
            },);
            await runDailyUpdate({ effects, groups: GROUPS, },);
            /**
             The installs the night laid down, in order.
             */
            const laidDown = world.installs.map(function labelOf(install,) {
              return install.command.label;
            },);
            expect(laidDown,).toEqual([
              'pnpm install',
              'pnpm install',
              'pnpm install --frozen-lockfile',
            ],);
            // The positive control: the night that goes through lays the plan's installs down, so a list that stayed
            // empty would make the comparison above say nothing.
            const night = fakeWorld({ tracked: TRACKED, },);
            await runDailyUpdate({ effects: night.effects, groups: GROUPS, },);
            expect(night.world.installs.map(function labelOf(install,) {
              return install.command.label;
            },),).toEqual(PLAN_INSTALLS,);
          },
        },),
        it({
          name: 'lands nothing from the dependency group when a regenerated manifest names a floor its lock does not satisfy',
          fn: async () => {
            const { effects, world, } = fakeWorld({
              tracked: TRACKED,
              edits: {
                // The floor moves, `file-enforcer write` renders it into the manifest, and the plain install leaves the
                // lock as it was while reporting success, which is the pair the frozen install has to refuse.
                'pants --no-pantsd run //:catalog.tighten': { 'rust-catalog.toml': 'catalog-after', },
                'pants --no-pantsd export-codegen //:sync.files': { 'package/a/Cargo.toml': 'manifest-after', },
                'cargo-shadow install': { 'package/a/Cargo.lock': 'cargo-lock-before', },
              },
              failing: ['cargo-shadow install --frozen-lockfile',],
            },);
            const reports = await runDailyUpdate({ effects, groups: GROUPS, },);
            const dependency = reports.at(-1,);
            expect(dependency?.outcome,).toBe('failed',);
            // Nothing landed: no commit names the raised floor, the rendered manifest or the stale lock.
            expect(world.commits,).toEqual([],);
            expect(world.files.get(`${REPOSITORY}/rust-catalog.toml`,),).toBe('catalog-before',);
            expect(world.files.get(`${REPOSITORY}/package/a/Cargo.toml`,),).toBe('manifest-before',);
            expect(world.files.get(`${REPOSITORY}/package/a/Cargo.lock`,),).toBe('cargo-lock-before',);
            expect(world.notifications[0]?.body,).toContain('nothing from this group was landed',);
          },
        },),
        it({
          name: 'reports a command that ran past its time bound as stopped, not as an exit status',
          fn: async () => {
            const { effects, world, } = fakeWorld({ tracked: TRACKED, timedOut: ['pants --no-pantsd run //:chromapm.update',], },);
            await runDailyUpdate({ effects, groups: GROUPS, },);
            expect(world.notifications[0]?.body,).toContain('ran past its time bound',);
          },
        },),
        it({
          name: 'skips a group whose files have uncommitted changes, runs none of its commands and names the files',
          fn: async () => {
            const { effects, world, } = fakeWorld({ tracked: TRACKED, dirty: ['package/a/Cargo.toml',], },);
            const reports = await runDailyUpdate({ effects, groups: GROUPS, },);
            expect(reports.map((report,) => report.outcome,),).toEqual(['unchanged', 'unchanged', 'unchanged', 'skipped',],);
            expect(world.ran,).not.toContain('pants --no-pantsd export-codegen //:deps.update',);
            expect(world.notifications[0]?.body,).toContain('package/a/Cargo.toml',);
          },
        },),
        it({
          name: 'leaves a changed file outside the group uncommitted and says so',
          fn: async () => {
            const { effects, world, } = fakeWorld({
              tracked: TRACKED,
              edits: {
                'pants --no-pantsd run //:chromapm.update': { 'chromapm.lock.json': 'lock-after', },
                'pants --no-pantsd run //:chromapm.install': { 'README.md': 'readme-changed', },
              },
            },);
            await runDailyUpdate({ effects, groups: GROUPS, },);
            expect(world.commits[0]?.paths,).toEqual(['chromapm.lock.json',],);
            expect(world.notifications[0]?.body,).toContain('README.md',);
          },
        },),
        it({
          name: 'reports a failed commit and keeps the changed files in the working tree',
          fn: async () => {
            const { effects, world, } = fakeWorld({
              tracked: TRACKED,
              edits: { 'pants --no-pantsd run //:chromapm.update': { 'chromapm.lock.json': 'lock-after', }, },
              commitFails: true,
            },);
            const reports = await runDailyUpdate({ effects, groups: GROUPS, },);
            expect(reports[0]?.outcome,).toBe('failed',);
            expect(world.files.get(`${REPOSITORY}/chromapm.lock.json`,),).toBe('lock-after',);
            expect(world.notifications[0]?.body,).toContain('commit failed',);
          },
        },),
        it({
          name: 'writes why a group failed into the journal before the next group starts',
          fn: async () => {
            const { effects, world, } = fakeWorld({
              tracked: TRACKED,
              edits: { 'pants --no-pantsd run //:chromapm.update': { 'chromapm.lock.json': 'lock-after', }, },
              commitFails: true,
            },);
            await runDailyUpdate({ effects, groups: GROUPS, },);
            /**
             Where the journal says why the first group failed, or -1 when it does not.
             */
            const reason = world.logLines.findIndex(line => line.includes('commit refused',));
            /**
             Where the second group starts.
             */
            const nextGroup = world.logLines.indexOf(`group: ${GROUPS[1]?.name ?? ''}`,);
            // The run of 2026-12-25 was stopped before its end, and the reason its first group failed was lost with it.
            expect(reason,).toBeGreaterThan(-1,);
            expect(nextGroup,).toBeGreaterThan(reason,);
          },
        },),
      ],
    },),
    describe({
      name: renderUnit.name,
      children: [
        it({
          name: 'replaces every placeholder and refuses a placeholder without a value',
          fn: async () => {
            expect(renderUnit({ template: 'a=@ONE@ b=@ONE@ c=@TWO@', values: { ONE: '1', TWO: '2', }, },),).toBe('a=1 b=1 c=2',);
            expect(() => renderUnit({ template: '@MISSING@', values: {}, },),).toThrow('MISSING',);
          },
        },),
      ],
    },),
    describe({
      name: 'unit file sources',
      children: [
        it({
          name: 'start nothing at login: the service has no install section and the timer is the only scheduler',
          fn: async () => {
            const service = (await readFile(join(SYSTEMD_DIRECTORY, SERVICE_UNIT_NAME,), 'utf8',)).split('\n',);
            const timer = (await readFile(join(SYSTEMD_DIRECTORY, TIMER_UNIT_NAME,), 'utf8',)).split('\n',);
            expect(service.includes('[Install]',),).toBe(false,);
            expect(timer.includes('OnCalendar=daily',),).toBe(true,);
            expect(timer.includes('Persistent=true',),).toBe(true,);
            expect(timer.some((line,) => line.startsWith('RandomizedDelaySec=',),),).toBe(true,);
          },
        },),
        it({
          name: 'cap the service with a disk weight of at most ten and a finite start timeout',
          fn: async () => {
            const service = (await readFile(join(SYSTEMD_DIRECTORY, SERVICE_UNIT_NAME,), 'utf8',)).split('\n',);
            const weightLine = service.find((line,) => line.startsWith('IOWeight=',),) ?? 'IOWeight=NaN';
            const weight = Number(weightLine.slice('IOWeight='.length,),);
            expect(weight,).toBeLessThanOrEqual(MAXIMUM_IO_WEIGHT,);
            expect(weight,).toBeGreaterThan(0,);
            for (const name of ['TimeoutStartSec', 'CPUQuota', 'MemoryMax', 'TasksMax',]) {
              expect(service.some((line,) => line.startsWith(`${name}=`,),),).toBe(true,);
            }
          },
        },),
      ],
    },),
    describe({
      name: 'the run lock and bounded commands',
      children: [
        it({
          name: 'refuses a second holder, replaces the lock of a dead process, and knows which processes live',
          fn: async () => {
            const directory = await mkdtemp(join(scratchRoot(), 'daily-update-lock-',),);
            const lockPath = join(directory, 'run.lock',);
            await using first = await takeRunLock(lockPath,);
            expect(first.acquired,).toBe(true,);
            await using second = await takeRunLock(lockPath,);
            expect(second.acquired,).toBe(false,);
            await writeFile(lockPath, DEAD_PROCESS_ID,);
            expect(
              isAlive(Number(DEAD_PROCESS_ID,),),
            ).toBe(false,);
            await using third = await takeRunLock(lockPath,);
            expect(third.acquired,).toBe(true,);
            expect(isAlive(process.pid,),).toBe(true,);
            await rm(directory, { recursive: true, force: true, },);
          },
        },),
        it({
          name: 'stops a command that runs past its time bound and reports it as timed out',
          fn: async () => {
            const outcome = await runCommandBounded({
              repository: scratchRoot(),
              command: { label: 'sleep', argv: ['node', '-e', 'setTimeout(() => {}, 60000)',], timeoutMs: 300, },
            },);
            expect(outcome.timedOut,).toBe(true,);
            expect(outcome.exitCode,).not.toBe(0,);
          },
        },),
        it({
          name: 'keeps the tail of a finished command output and its exit status',
          fn: async () => {
            const outcome = await runCommandBounded({
              repository: scratchRoot(),
              command: { label: 'echo', argv: ['node', '-e', 'console.log("hello"); process.exit(3)',], timeoutMs: 30_000, },
            },);
            expect(outcome.exitCode,).toBe(3,);
            expect(outcome.timedOut,).toBe(false,);
            expect(outcome.outputTail,).toContain('hello',);
          },
        },),
        it({
          name: 'shows the line naming the reason beside a long progress bar line in a failed step report',
          fn: async () => {
            // Tonight's output captured from the user journal of 2027-01-02 01:30, holding the progress bar line
            // that fills the tail bound beside the line naming the failed tool and operation.
            const capture = join(import.meta.dirname, 'daily-update-captures', 'chromapm-global-install-progress-bar-2027-01-02.txt',);
            const outcome = await runCommandBounded({
              repository: scratchRoot(),
              command: {
                label: 'capture',
                argv: ['node', '-e', 'process.stdout.write(require("node:fs").readFileSync(process.argv[1]))', capture,],
                timeoutMs: 30_000,
              },
            },);
            expect(outcome.exitCode,).toBe(0,);
            expect(outcome.outputTail,).toContain('chromapm install: github:openinterpreter/openinterpreter failed: bin install (i) failed',);
          },
        },),
        it({
          name: 'keeps standard output apart from standard error, so a report is read without the lines a runner writes',
          fn: async () => {
            const outcome = await runCommandBounded({
              repository: scratchRoot(),
              command: {
                label: 'two streams',
                argv: ['node', '-e', 'console.log("the report"); console.error("the line beside it");',],
                timeoutMs: 30_000,
              },
            },);
            // The scan a reader of a report reads holds standard output alone.
            expect(outcome.outputScanStandardOutput,).toBe('the report\n',);
            // The scan a package manager's diagnostic block is read out of still holds both streams.
            expect(outcome.outputScan,).toContain('the line beside it',);
            expect(outcome.outputScan,).toContain('the report',);
          },
        },),
      ],
    },),
  ],
},);
