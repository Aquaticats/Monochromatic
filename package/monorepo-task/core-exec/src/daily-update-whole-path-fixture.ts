/**
 A disposable repository, a recording stand-in for `gh`, a notification service on a private bus, and the real daily
 update run over them.

 The update's own commands (`chromapm:update`, `cargo-shadow update` and the rest) are replaced by small scripts that
 move a lock the way the real ones do, and two crates and one TypeScript package declare check targets the update must
 start none of, and compiler stand-ins record being started. Everything else is real: `git`, the process groups, the run
 lock, the pending file and the `gh` call path. The repository has no remote and the stand-in `gh` is first on `PATH`, so
 no real issue can be opened. The update's session bus is a private one, whose notification service records each call, and
 its home, data and config folders are the fixture's, so no notification reaches the person's desktop. The recording
 service and the program that builds it are the notification package's test fixtures, so this needs Cargo and
 `dbus-daemon`.

 @module
 */

import { startRecordingService, } from '@monochromatic-dev/desktop-notification-core/ts/recording-service-fixture.ts';
import { buildRustPrograms, } from '@monochromatic-dev/desktop-notification-core/ts/rust-programs-fixture.ts';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  realpath,
  stat,
  symlink,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';

import {
  FAKE_GH,
  parseGhCall,
} from './daily-update-whole-path-github-fixture.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { GITHUB_CHECKS_STATE_PATH, } from '../dist/final/node/testing.mjs';
import type {
  RecordedGhCall as RecordedGhCallShape,
  RecordedMvmCall as RecordedMvmCallShape,
  RecordedSystemdRunCall as RecordedSystemdRunCallShape,
  WholePathOptions as WholePathOptionsShape,
  WholePathResult as WholePathResultShape,
} from './daily-update-whole-path-fixture-types.ts';
import {
  layOutMvmFixture,
  parseMvmCalls,
  parseSystemdRunCalls,
} from './daily-update-whole-path-mvm-fixture.ts';

import { run, } from './daily-update-whole-path-programs-fixture.ts';
import {
  readCommits,
  readDependencyFileTexts,
  readTextOrEmpty,
  type RecordedCommit,
} from './daily-update-whole-path-recorded-state-fixture.ts';
import {
  layOutRepository,
  put,
  putExecutable,
} from './daily-update-whole-path-repository-fixture.ts';
import { layOutNightBefore, } from './daily-update-whole-path-night-before-fixture.ts';
import { layOutStartedPrograms, } from './daily-update-whole-path-started-programs-fixture.ts';
import {
  FAKE_CARGO_SHADOW,
  FAKE_PANTS,
  FAKE_PNPM,
} from './daily-update-whole-path-scripts-fixture.ts';

/**
 A call the stand-in `gh` received; defined in `daily-update-whole-path-fixture-types.ts`.
 */
export type RecordedGhCall = RecordedGhCallShape;

/**
 A call the stand-in `mvm` received; defined in `daily-update-whole-path-fixture-types.ts`.
 */
export type RecordedMvmCall = RecordedMvmCallShape;

/**
 A call the stand-in `systemd-run` received; defined in `daily-update-whole-path-fixture-types.ts`.
 */
export type RecordedSystemdRunCall = RecordedSystemdRunCallShape;

/**
 What the whole run left behind; defined in `daily-update-whole-path-fixture-types.ts`.
 */
export type WholePathResult = WholePathResultShape;

/**
 Options of the whole-path run; defined in `daily-update-whole-path-fixture-types.ts`.
 */
export type WholePathOptions = WholePathOptionsShape;


/**
 Folder of the daily update's TypeScript source, which the fixture runs directly as the unit does.
 */
const SOURCE_DIRECTORY = join(import.meta.dirname,);

/**
 The recording notification service, built once. The other programs the build gives are the notification package's.
 */
const { recordingService, } = await buildRustPrograms();

/**
 Runs the real daily update over the disposable repository with the stand-in `gh`.

 @param ghExitCode - exit status the stand-in `gh` gives to every call; zero for a working GitHub

 @param pnpmSkipsLockfileWrite - whether the stand-in `pnpm` leaves the lock as it was on a plain install

 @param cargoShadowSkipsLockWrite - whether the stand-in `cargo-shadow` reports a successful plain install and leaves one
   crate's lock stale

 @param hasGlobalToolchain - whether the machine-global plan and lock are there

 @returns what the run printed, which commits it made, what `gh` was asked, and what it kept for later

 @throws Error when a step of the fixture fails

 @example
 ```ts
 const result = await runWholePath({ cargoShadowSkipsLockWrite: false, ghExitCode: 0, pnpmSkipsLockfileWrite: false, hasGlobalToolchain: true, },);
 ```
 */
export async function runWholePath({
  ghExitCode,
  pnpmSkipsLockfileWrite,
  cargoShadowSkipsLockWrite,
  hasGlobalToolchain,
  mvmFailBackends = [],
  mvmUnusableBackends = [],
  pluginBundles,
}: WholePathOptions,): Promise<WholePathResult> {
  /**
   The disposable folder that holds the whole run, removed when the function ends.
   */
  await using disposable = await mkdtempDisposable(join(
    scratchRoot(),
    'daily-update-whole-path-',
  ),);
  /**
   Canonical path of the fixture root.
   */
  const base = await realpath(disposable.path,);
  /**
   The repository.
   */
  const root = join(
    base,
    'repository',
  );
  /**
   The folder of stand-in programs.
   */
  const bin = join(
    base,
    'bin',
  );
  /**
   The file the stand-in `gh` records its calls in.
   */
  const ghLog = join(
    base,
    'gh-calls.jsonl',
  );
  /**
   The machine-global lock the update changes.
   */
  const globalLock = join(
    base,
    'global',
    'chromapm.lock.json',
  );
  /**
   The machine-global plan, beside its lock.
   */
  const globalPlan = join(
    base,
    'global',
    'chromapm.plan.jsonc',
  );
  /**
   The update's session bus and the notification service that records what arrives on it.
   */
  await using desktop = await startRecordingService({ program: recordingService, },);
  /**
   Fixture home folder the cloud credential stores live under.
   */
  const home = join(
    base,
    'home',
  );
  /**
   The stand-in mvm programs, their logs and the environment entries they add.
   */
  const mvmFixture = await layOutMvmFixture({
    base,
    bin,
    home,
    mvmFailBackends,
    mvmUnusableBackends,
  },);
  /**
   The compiler stand-ins and the record of what was started.
   */
  const started = await layOutStartedPrograms({
    base,
    bin,
  },);
  /**
   Environment of every process: the stand-ins first on `PATH`, fixture-owned homes, no ambient credentials.
   */
  /**
   File holding the artifact content the stand-in `gh run download` copies, empty when no artifact is asked for.
   */
  const pluginBundlesArtifactSource = join(
    base,
    'plugin-bundles-artifact-content',
  );
  const environment: Readonly<Record<string, string>> = {
    PATH: [
      bin,
      '/usr/bin',
      '/bin',
    ].join(delimiter,),
    HOME: home,
    XDG_CONFIG_HOME: join(
      base,
      'config',
    ),
    XDG_CACHE_HOME: join(
      base,
      'cache',
    ),
    XDG_DATA_HOME: join(
      base,
      'data',
    ),
    XDG_STATE_HOME: join(
      base,
      'state',
    ),
    GIT_CONFIG_GLOBAL: join(
      base,
      'gitconfig',
    ),
    GIT_AUTHOR_NAME: 'Fixture',
    GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
    GIT_COMMITTER_NAME: 'Fixture',
    GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
    NO_COLOR: '1',
    DBUS_SESSION_BUS_ADDRESS: desktop.address,
    FIXTURE_GH_LOG: ghLog,
    ...started.environment,
    FIXTURE_GH_EXIT: String(ghExitCode,),
    FIXTURE_PNPM_SKIPS_LOCKFILE_WRITE: pnpmSkipsLockfileWrite ? '1' : '0',
    FIXTURE_CARGO_SHADOW_SKIPS_LOCK_WRITE: cargoShadowSkipsLockWrite ? '1' : '0',
    FIXTURE_GLOBAL_LOCK: globalLock,
    FIXTURE_PLUGIN_BUNDLES_CONCLUSION: pluginBundles?.conclusion ?? 'success',
    FIXTURE_PLUGIN_BUNDLES_ARTIFACT_REPO_PATH: pluginBundles?.artifact?.path ?? '',
    FIXTURE_PLUGIN_BUNDLES_ARTIFACT_PATH: pluginBundles?.artifact === undefined
      ? ''
      : pluginBundlesArtifactSource,
    FIXTURE_PLUGIN_BUNDLES_LOG: pluginBundles?.log ?? '',
    ...mvmFixture.environment,
  };
  // Only the program folders the fixture names are on `PATH`: the folder that holds the node symlink also holds the
  // repository's Git wrapper, which needs a user service manager that a disposable repository must not start.
  await mkdir(
    bin,
    { recursive: true, },
  );
  await symlink(
    process.execPath,
    join(
      bin,
      'node',
    ),
  );
  await Promise.all([
    putExecutable({
      directory: bin,
      name: 'pants',
      content: FAKE_PANTS,
    },),
    putExecutable({
      directory: bin,
      name: 'gh',
      content: FAKE_GH,
    },),
    putExecutable({
      directory: bin,
      name: 'cargo-shadow',
      content: FAKE_CARGO_SHADOW,
    },),
    putExecutable({
      directory: bin,
      name: 'pnpm',
      content: FAKE_PNPM,
    },),
    ...pluginBundles?.artifact === undefined
      ? []
      : [
        put({
          path: pluginBundlesArtifactSource,
          content: pluginBundles.artifact.text,
        },),
      ],
    // A machine that never had a machine-global toolchain has neither file; the fixture must not paint one in.
    ...hasGlobalToolchain
      ? [
        put({
          path: globalPlan,
          content: '{"tools":{}}\n',
        },),
        put({
          path: globalLock,
          content: '{"tools":{"rust":{"version":"nightly-1"}}}\n',
        },),
      ]
      : [],
  ],);
  await layOutRepository({
    root,
    environment,
  },);
  /**
   The commits of the night before: the one it started from and its update.
   */
  const nightBefore = await layOutNightBefore({
    root,
    environment,
  },);
  /**
   The daily update, run the way the task runs it.
   */
  const update = await run({
    program: process.execPath,
    args: [
      join(
        SOURCE_DIRECTORY,
        'daily-update.ts',
      ),
      '--repository',
      root,
      '--global-lock',
      globalLock,
    ],
    directory: root,
    environment: {
      ...environment,
      FIXTURE_BEFORE_COMMIT: nightBefore.before,
      FIXTURE_CHECKED_COMMIT: nightBefore.commit,
    },
  },);
  /**
   Every commit with the paths it landed, newest first.
   */
  const commits = await readCommits({
    root,
    environment,
  },);
  /**
   Text of the pending file, empty when absent.
   */
  const pendingText = await readTextOrEmpty(join(
    root,
    '.cache',
    'chromapm-daily-update-pending-issues.json',
  ),);
  /**
   Text every dependency file holds after the run, so a restored group can be told from a landed one.
   */
  const dependencyFileTexts = await readDependencyFileTexts(root,);
  /**
   Whether the machine-global plan and lock are there after the run.
   */
  const [globalPlanAfter, globalLockAfter,] = await Promise.all([
    stat(
      globalPlan,
      { throwIfNoEntry: false, },
    ),
    stat(
      globalLock,
      { throwIfNoEntry: false, },
    ),
  ],);
  return {
    exitCode: update.exitCode,
    journal: update.stderr,
    ghCalls: (await readFile(
      ghLog,
      'utf8',
    ))
      .split('\n',)
      .filter(function nonEmpty(line,) {
        return line !== '';
      },)
      .map(function parseCall(line,) {
        return parseGhCall(line,);
      },),
    notifications: await desktop.calls(),
    commitSubjects: commits.map(function subjectOf(commit,) {
      return commit.subject;
    },),
    commits,
    dependencyFileTexts,
    pendingText,
    globalLockExists: globalLockAfter !== undefined,
    globalPlanExists: globalPlanAfter !== undefined,
    ...await started.read(),
    checkStateText: await readTextOrEmpty(join(
      root,
      GITHUB_CHECKS_STATE_PATH,
    ),),
    mvmCalls: parseMvmCalls(await readTextOrEmpty(mvmFixture.mvmLog,),),
    systemdRunCalls: parseSystemdRunCalls(await readTextOrEmpty(mvmFixture.systemdRunLog,),),
    launcherBundleText: await readTextOrEmpty(join(
      root,
      'package',
      'environment',
      'launcher',
      'bundle',
      'node',
      'bin.mjs',
    ),),
  };
}
