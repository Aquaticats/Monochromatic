/**
 The shapes the daily update's whole-path fixture takes, records and hands back.

 @module
 */

import type { RecordedCall, } from '@monochromatic-dev/desktop-notification-core/ts/recording-service-fixture.ts';

import type { RecordedCommit, } from './daily-update-whole-path-recorded-state-fixture.ts';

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
 A call the stand-in `mvm` received.
 */
export type RecordedMvmCall = {
  /**
   Arguments after `mvm`.
   */
  readonly args: readonly string[];
  /**
   Backend kind the call named after `--backend`.
   */
  readonly backend: string;
  /**
   Working directory the call ran in.
   */
  readonly cwd: string;
  /**
   Whether the checkout's daily update run lock was there while the call ran.
   */
  readonly lockExists: boolean;
  /**
   Text of `chromapm.lock.json` in the call's working directory.
   */
  readonly lockText: string;
};

/**
 A call the stand-in `systemd-run` received.
 */
export type RecordedSystemdRunCall = {
  /**
   Arguments after `systemd-run`.
   */
  readonly args: readonly string[];
  /**
   Working directory the unit was given.
   */
  readonly cwd: string;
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
   The `Notify` calls that arrived on the update's private bus, in the order they arrived.
   */
  readonly notifications: readonly RecordedCall[];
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
  /**
   Arguments of every call of the stand-in `pants`, in order.
   */
  readonly pantsCalls: readonly (readonly string[])[];
  /**
   Every start of a compiler or linter stand-in.
   */
  readonly compilerCalls: readonly string[];
  /**
   Text of the check state file after the run.
   */
  readonly checkStateText: string;
  /**
   Calls the stand-in `mvm` received, in order.
   */
  readonly mvmCalls: readonly RecordedMvmCall[];
  /**
   Calls the stand-in `systemd-run` received, in order.
   */
  readonly systemdRunCalls: readonly RecordedSystemdRunCall[];
  /**
   Text of the environment launcher's committed bundle after the run.
   */
  readonly launcherBundleText: string;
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
  /**
   Backends whose stand-in `mvm` update fails, by backend kind.
   */
  readonly mvmFailBackends?: readonly string[];
  /**
   Backends the fixture makes unusable on this machine, by backend kind. The rest are made usable: their commands and
   credential stores are laid out in the fixture's own folders.
   */
  readonly mvmUnusableBackends?: readonly string[];
  /**
   What the stand-in GitHub answers for the update's commit on `plugin-bundles`: green by default, or red with an
   artifact holding one bundle file.
   */
  readonly pluginBundles?: {
    readonly conclusion: 'failure' | 'success';
    readonly artifact?: {
      readonly path: string;
      readonly text: string;
    };
    readonly log?: string;
  };
};
