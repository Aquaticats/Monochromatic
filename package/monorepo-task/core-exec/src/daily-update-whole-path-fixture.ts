/**
 A disposable repository, a recording stand-in for `gh`, and the real daily update run over them.

 The update's own commands (`toolchain:update`, `cargo-shadow update` and the rest) are replaced by small scripts that
 move a lock the way the real ones do, and two crates and one TypeScript package are checked through real `mise` tasks.
 Everything else is real: `mise`, `git`, the process groups, the run lock, the pending file and the `gh` call path.
 The repository has no remote and the stand-in `gh` is first on `PATH`, so no real issue can be opened.

 @module
 */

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

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  assertHostedOnPrivateBus,
  findRecorder,
  parseNotificationLog,
  type RecordedNotification,
} from './daily-update-notification-recorder-fixture.ts';
import {
  directoryOf,
  run,
} from './daily-update-whole-path-programs-fixture.ts';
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
import {
  FAKE_CARGO_SHADOW,
  FAKE_GH,
  FAKE_PNPM,
} from './daily-update-whole-path-scripts-fixture.ts';

/**
 Folder of the daily update's TypeScript source, which the fixture runs directly as the unit does.
 */
const SOURCE_DIRECTORY = join(import.meta.dirname,);

/**
 The repository this fixture belongs to, where the recorder's build is looked for.
 */
const SOURCE_REPOSITORY = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 A call the stand-in `gh` received.
 */
export type RecordedGhCall = {
  /**
   Arguments after `gh`.
   */
  readonly args: readonly string[];
  /**
   Text sent on standard input.
   */
  readonly stdin: string;
  /**
   The environment values the update promises to set, as `gh` saw them.
   */
  readonly environment: Readonly<Record<string, string>>;
};

/**
 What the whole run left behind.
 */
export type WholePathResult = {
  /**
   Exit status of the daily update.
   */
  readonly exitCode: number;
  /**
   Everything the update printed on standard error, which is its journal.
   */
  readonly journal: string;
  /**
   Calls the stand-in `gh` received, in order.
   */
  readonly ghCalls: readonly RecordedGhCall[];
  /**
   The notifications the update sent through the real `notify-send`, read back from the recording service on the
   private bus, in the order they were sent.
   */
  readonly notifications: readonly RecordedNotification[];
  /**
   Commit subjects of the repository, newest first.
   */
  readonly commitSubjects: readonly string[];
  /**
   Every commit of the repository, newest first, with the repository-relative paths it landed.
   */
  readonly commits: readonly RecordedCommit[];
  /**
   Text every Dependency file the update's third group may change holds after the run, by repository-relative path.
   */
  readonly dependencyFileTexts: Readonly<Record<string, string>>;
  /**
   Text of the pending issues file, empty when the run wrote none.
   */
  readonly pendingText: string;
  /**
   Whether the machine-global lock exists after the run.
   */
  readonly globalLockExists: boolean;
  /**
   Whether the machine-global plan exists after the run.
   */
  readonly globalPlanExists: boolean;
};

/**
 Options of the whole-path run.
 */
export type WholePathOptions = {
  /**
   Exit status the stand-in `gh` gives to every call; zero for a working GitHub.
   */
  readonly ghExitCode: number;
  /**
   Whether the stand-in `pnpm` leaves the lock as it was on a plain install, which is the state a run that stops before
   the tail leaves behind.
   */
  readonly pnpmSkipsLockfileWrite: boolean;
  /**
   Whether the stand-in `cargo-shadow` reports a successful plain install while leaving `package/a/broken-crate`'s lock at
   the release it held before the floor moved. This stands in for an install that reports success and writes nothing; it is
   a fault the fixture injects, not a defect of the real `cargo-shadow`, whose install fails and restores every lock.
   */
  readonly cargoShadowSkipsLockWrite: boolean;
  /**
   Whether the machine-global plan and lock are there, as a machine seeded at install has them. When false the fixture
   writes neither, which is the state of a machine that never had a machine-global toolchain.
   */
  readonly hasGlobalToolchain: boolean;
};

/**
 Reads one line the stand-in `gh` recorded.

 @param line - one JSON line

 @returns the recorded call

 @throws Error when the line is not a recorded call

 @example
 ```ts
 const call = parseGhCall('{"args":[],"stdin":"","environment":{}}',);
 ```
 */
export function parseGhCall(line: string,): RecordedGhCall {
  /**
   The parsed line.
   */
  const parsed: unknown = JSON.parse(line,);
  if (
    ((typeof parsed) !== 'object') || (parsed === null)
      || (!('args' in parsed))
      || (!Array.isArray(parsed.args,))
      || (!('stdin' in parsed))
      || ((typeof parsed.stdin) !== 'string')
      || (!('environment' in parsed))
      || ((typeof parsed.environment) !== 'object')
      || (parsed.environment === null)
  ) {
    throw new Error(`the stand-in gh recorded a line that is not a call: ${line}`,);
  }
  /**
   The environment values the call carried, as text.
   */
  const environment: Record<string, string> = {};
  for (const [name, value,] of Object.entries(parsed.environment,))
    environment[name] = String(value,);
  return {
    args: parsed.args
      .map(String,),
    stdin: parsed.stdin,
    environment,
  };
}

/**
 Runs the real daily update over the disposable repository with the stand-in `gh`.

 @param ghExitCode - exit status the stand-in `gh` gives to every call; zero for a working GitHub

 @param pnpmSkipsLockfileWrite - whether the stand-in `pnpm` leaves the lock as it was on a plain install

 @param cargoShadowSkipsLockWrite - whether the stand-in `cargo-shadow` reports a successful plain install and leaves one
   crate's lock stale

 @param hasGlobalToolchain - whether the machine-global plan and lock are there

 @returns what the run printed, which commits it made, what `gh` was asked, and what it kept for later

 @throws Error when `mise` or `node` is not on `PATH` or a step of the fixture fails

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
    'toolchain.lock.json',
  );
  /**
   The machine-global plan, beside its lock.
   */
  const globalPlan = join(
    base,
    'global',
    'toolchain.plan.jsonc',
  );
  /**
   The recording notification bus: the recorder runs the update on a private session bus and logs what it sent.
   */
  const recorder = await findRecorder(SOURCE_REPOSITORY,);
  /**
   The file the recorder writes the notification log to.
   */
  const notificationLog = join(
    base,
    'notifications.log',
  );
  /**
   What goes before the hosted command: the recorder and its options.
   */
  const launcher = [
    recorder,
    '--log',
    notificationLog,
    '--',
  ];
  /**
   Environment of every process: the stand-ins first on `PATH`, fixture-owned homes, no ambient credentials.
   */
  const environment: Readonly<Record<string, string>> = {
    PATH: [
      bin,
      '/usr/bin',
      '/bin',
    ].join(delimiter,),
    HOME: join(
      base,
      'home',
    ),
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
    MISE_TRUSTED_CONFIG_PATHS: base,
    MISE_CEILING_PATHS: dirname(base,),
    MISE_TASK_RUN_AUTO_INSTALL: 'false',
    MISE_YES: '1',
    NO_COLOR: '1',
    // The recorder needs the runtime directory for its own bus socket; it takes it away from the hosted command.
    XDG_RUNTIME_DIR: process.env
      .XDG_RUNTIME_DIR
      ?? base,
    FIXTURE_GH_LOG: ghLog,
    FIXTURE_GH_EXIT: String(ghExitCode,),
    FIXTURE_PNPM_SKIPS_LOCKFILE_WRITE: pnpmSkipsLockfileWrite ? '1' : '0',
    FIXTURE_CARGO_SHADOW_SKIPS_LOCK_WRITE: cargoShadowSkipsLockWrite ? '1' : '0',
    FIXTURE_GLOBAL_LOCK: globalLock,
  };
  // Only the program folders the fixture names are on `PATH`: the folder that holds `mise` also holds the repository's
  // Git wrapper, which needs a user service manager that a disposable repository must not start.
  await mkdir(
    bin,
    { recursive: true, },
  );
  await Promise.all([
    symlink(
      await realpath(join(
        await directoryOf('mise',),
        'mise',
      ),),
      join(
        bin,
        'mise',
      ),
    ),
    symlink(
      process.execPath,
      join(
        bin,
        'node',
      ),
    ),
  ],);
  await Promise.all([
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
    put({
      path: ghLog,
      content: '',
    },),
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
  // The real `notify-send` runs in this fixture, so the probe stands before anything else can start it.
  await assertHostedOnPrivateBus({
    launcher,
    environment,
  },);
  await layOutRepository({
    root,
    environment,
  },);
  /**
   The daily update, run the way the task runs it.
   */
  const update = await run({
    program: recorder,
    args: [
      '--log',
      notificationLog,
      '--',
      process.execPath,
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
    environment,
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
    'toolchain-daily-update-pending-issues.json',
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
      .map(parseGhCall,),
    notifications: parseNotificationLog(await readTextOrEmpty(notificationLog,),),
    commitSubjects: commits.map(function subjectOf(commit,) {
      return commit.subject;
    },),
    commits,
    dependencyFileTexts,
    pendingText,
    globalLockExists: globalLockAfter !== undefined,
    globalPlanExists: globalPlanAfter !== undefined,
  };
}
