/**
 Renews the mvm images after the daily update's locks have landed, and removes
 expired cloud images.

 Each usable backend's `mvm update --only-what-changed` starts in a transient
 user unit of its own, at the lowest priority an image bake takes, so the daily
 update never waits for a Windows bake and holds no lock on the checkout while
 the unit runs. The unit
 keeps one fixed name per backend and `--collect` unloads it when it ends, so the
 next day's run starts another one.

 A backend this machine cannot use is left out with one journal line and no
 error. A failure to start a unit is kept in the run's problems, and a failure
 inside a unit is recorded for the next run to report, so neither fails the
 update.

 @module
 */

import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import type { CheckEffects, } from './daily-update-package-check-types.ts';
import type { UpdateCommand, } from './daily-update-plan.ts';
import type { DailyUpdateEffects, } from './daily-update-run-types.ts';
import {
  IMAGE_KEEPING_BACKENDS,
  type BackendUsability,
  type ImageBackendProbe,
  type ImageKeepingBackend,
  imageBackendUsability,
} from './daily-update-image-backends.ts';
import {
  clearImageUpdateFailure,
  imageUpdateFailureFile,
  NO_IMAGE_UPDATE_FAILURE,
  takeImageUpdateFailure,
} from './daily-update-image-update-failures.ts';
import type { ImageUpdateFailureRecord, } from './daily-update-image-update-failures.ts';
import { reportImageUpdateFailures, } from './daily-update-image-update-issue.ts';

//region Constants

/**
 The `systemd-run` words that put an image bake's unit behind everything else on
 the machine, for processor and disk.
 Copied from `LOWEST_PRIORITY_OF_A_BAKE_UNIT` in
 `package/mvm/cli/src/priority-of-an-image-bake.ts` because the daily update
 package does not depend on the mvm package and only starts `mvm` through PATH.
 */
export const LOWEST_PRIORITY_OF_AN_IMAGE_UPDATE_UNIT: readonly string[] = [
  '--property=CPUWeight=idle',
  '--property=IOWeight=1',
];

/**
 Prefix of the transient user unit one backend's image update runs in, without
 `.service`.
 */
export const IMAGE_UPDATE_UNIT_PREFIX = 'mvm-daily-image-update';

/**
 Longest `systemd-run` may take to start an image update unit, in milliseconds.
 Measured here on 2026-11-21, `systemd-run --user` returned in 8 to 29 ms; a
 user manager that has not answered in thirty seconds is stuck, and the bake
 itself is bounded by the unit's RuntimeMaxSec instead.
 */
export const IMAGE_UPDATE_START_TIMEOUT_MS = 30_000;

/**
 Longest one image update unit may run, as a systemd time span.
 Matches the daily update service's own `TIMEOUT_START` (`4h`, from
 `SERVICE_LIMITS` in `daily-update-timer-install-logic.ts`, measured in
 `doc/planning/toolchain-always-latest.md`): a Windows dev-tools bake measured 3
 to 8 minutes, a new Windows installation takes up to 30 minutes, and the unit
 also renews the other fixed images.
 */
export const IMAGE_UPDATE_UNIT_RUNTIME_MAX_SEC = '4h';

/**
 Environment keys the unit receives with `--setenv=`, because a user unit
 inherits the user manager's environment rather than this process's own.
 The mvm command variables are the ones mvm's own background unit starters pass
 (`package/mvm/cli/src/dev-tools-template-bake-start.ts`,
 `package/mvm/cli/src/backend/podman/dev-tools-image-bake-start.ts`,
 `package/mvm/cli/src/windows-dev-tools-bake-start.ts`,
 `package/mvm/cli/src/backend/gcloud/stored-image-bake-start.ts`), together with
 the cloud configuration names an update reads.
 */
export const IMAGE_UPDATE_PASSED_ENVIRONMENT_KEYS: readonly string[] = [
  'HOME',
  'PATH',
  'XDG_CACHE_HOME',
  'XDG_RUNTIME_DIR',
  'DBUS_SESSION_BUS_ADDRESS',
  'CLOUDSDK_CONFIG',
  'CLOUDSDK_CORE_PROJECT',
  'MVM_DEV_TOOLS_LOCK_ROOT',
  'MVM_VIRSH_COMMAND',
  'MVM_QEMU_IMG_COMMAND',
  'MVM_PODMAN_COMMAND',
  'MVM_GCLOUD_COMMAND',
  'MVM_GCLOUD_PROJECT',
  'MVM_GCLOUD_ZONES',
  'MVM_GCLOUD_NETWORK',
  'MVM_GCLOUD_MACHINE_TYPE',
  'MVM_GCLOUD_DATA_DIR',
  'MVM_BEAM_COMMAND',
  'MVM_BEAM_DATA_DIR',
  'MVM_TEST_UPDATE_ONLY_IMAGES',
];

//endregion Constants

//region The unit command

/**
 Name of the transient user unit one backend's image update runs in.

 @param backend - backend whose update runs

 @returns unit name without `.service`

 @example
 ```ts
 imageUpdateUnitName('libvirt'); // 'mvm-daily-image-update-libvirt'
 ```
 */
export function imageUpdateUnitName(backend: ImageKeepingBackend,): string {
  return `${IMAGE_UPDATE_UNIT_PREFIX}-${backend}`;
}

/**
 Path of the helper program the image update unit runs.

 @returns absolute path of the source helper, or of its built file from a bundle

 @example
 ```ts
 imageUpdateUnitProgram();
 ```
 */
function imageUpdateUnitProgram(): string {
  /**
   Extension of the running module: TypeScript source or a built bundle.
   */
  const extension = import.meta.filename
    .endsWith('.ts',)
    ? 'ts'
    : 'mjs';
  return join(
    import.meta.dirname,
    `daily-update-image-unit.${extension}`,
  );
}

/**
 Environment settings the unit receives from this process.

 @param environment - this process's environment

 @returns one `--setenv=NAME=VALUE` word per defined, non-empty key

 @example
 ```ts
 imageUpdateSetenvWords({ HOME: '/home/me', },);
 ```
 */
export function imageUpdateSetenvWords(
  environment: Readonly<NodeJS.ProcessEnv>,
): readonly string[] {
  /**
   Words collected so far.
   */
  const words: string[] = [];
  for (const key of IMAGE_UPDATE_PASSED_ENVIRONMENT_KEYS) {
    /**
     Value this process holds for the key, when any.
     */
    const value = environment[key];
    if ((value === undefined) || (value === ''))
      continue;
    words.push(`--setenv=${key}=${value}`,);
  }
  return words;
}

/**
 Builds the command that starts one backend's `mvm update` in its transient user
 unit.

 @param backend - backend whose update runs

 @param environment - this process's environment

 @param repository - absolute repository root the unit runs in

 @returns the command for the daily update's bounded runner

 @example
 ```ts
 imageUpdateUnitCommand({ backend: 'libvirt', environment: process.env, repository: '/r', },);
 ```
 */
export function imageUpdateUnitCommand({
  backend,
  environment,
  repository,
}: {
  readonly backend: ImageKeepingBackend;
  readonly environment: Readonly<NodeJS.ProcessEnv>;
  readonly repository: string;
},): UpdateCommand {
  /**
   Fixed unit name whose name gives one image update per backend at a time.
   */
  const unitName = imageUpdateUnitName(backend,);
  return {
    argv: [
      'systemd-run',
      '--user',
      `--unit=${unitName}`,
      '--collect',
      ...LOWEST_PRIORITY_OF_AN_IMAGE_UPDATE_UNIT,
      `--property=RuntimeMaxSec=${IMAGE_UPDATE_UNIT_RUNTIME_MAX_SEC}`,
      `--working-directory=${repository}`,
      '--expand-environment=no',
      ...imageUpdateSetenvWords(environment,),
      process.execPath,
      imageUpdateUnitProgram(),
      '--backend',
      backend,
      '--failure-file',
      imageUpdateFailureFile({
        backend,
        repository,
      },),
    ],
    label: `mvm --backend ${backend} update --only-what-changed`,
    timeoutMs: IMAGE_UPDATE_START_TIMEOUT_MS,
  };
}

//endregion The unit command

//region Running

/**
 The failure text for a backend update whose unit did not start.

 @param command - the command that starts the unit

 @param outcome - what the bounded runner answered

 @returns one problem sentence for the notification and the journal

 @example
 ```ts
 imageUpdateProblemText({ command, outcome, });
 ```
 */
function imageUpdateProblemText({
  command,
  outcome,
}: {
  readonly command: UpdateCommand;
  readonly outcome: Awaited<ReturnType<DailyUpdateEffects['runCommand']>>;
},): string {
  /**
   Why the command ended, in words the owner can act on.
   */
  const reason = outcome.timedOut
    ? 'ran past its time bound and was stopped'
    : `exited with status ${outcome.exitCode}`;
  return `mvm images: \`${command.label}\` ${reason} while starting its unit. Last output:\n${outcome.outputTail}`;
}

/**
 One backend's failure record an earlier run's unit left behind.
 */
type TakenImageUpdateFailure = {
  /**
   Backend whose update failed.
   */
  readonly backend: ImageKeepingBackend;
  /**
   The record the unit wrote.
   */
  readonly record: ImageUpdateFailureRecord;
};

/**
 Reports every failure record an earlier run's units left behind.

 @param effects - daily update effects for reading and removing files

 @param problems - where problem sentences are collected

 @param repository - absolute repository root

 @returns the records read, in backend order

 @example
 ```ts
 await takeEarlierImageUpdateFailures({ effects, problems: [], repository: '/repo', },);
 ```
 */
async function takeEarlierImageUpdateFailures({
  effects,
  problems,
  repository,
}: {
  readonly effects: DailyUpdateEffects;
  readonly problems: string[];
  readonly repository: string;
},): Promise<readonly TakenImageUpdateFailure[]> {
  /**
   Records read so far, in backend order.
   */
  const failures: TakenImageUpdateFailure[] = [];
  for (const backend of IMAGE_KEEPING_BACKENDS) {
    // oxlint-disable-next-line no-await-in-loop -- one record read after the other keeps problem order in backend order
    /**
     Record read for this backend, or NO_IMAGE_UPDATE_FAILURE when none was there.
     */
    const record = await takeImageUpdateFailure({
      backend,
      effects,
      problems,
      repository,
    },);
    if (record !== NO_IMAGE_UPDATE_FAILURE)
      failures.push({
        backend,
        record,
      },);
  }
  return failures;
}

/**
 Runs `mvm update` for every backend that keeps an image and can be used on this
 machine, after the daily update's locks have landed.

 A backend this machine cannot use is left out with one journal line. A failure
 to start a unit, or a failure an earlier unit recorded, is added to `problems`,
 which the daily update reports without changing its exit status.

 @param checkEffects - the checks' outside world, for the issues of failed image updates; absent publishes none

 @param effects - the daily update's outside world

 @param probe - machine probe, this machine's own when absent

 @param problems - where failure sentences are collected

 @param releaseRunLock - releases the checkout's run lock before the units start

 @param repository - absolute repository root, effects.repository when absent

 @example
 ```ts
 await updateMvmImages({ checkEffects, effects, problems, repository: '/r', },);
 ```
 */
export async function updateMvmImages({
  checkEffects,
  effects,
  probe,
  problems,
  releaseRunLock,
  repository,
}: {
  readonly checkEffects?: CheckEffects;
  readonly effects: DailyUpdateEffects;
  readonly probe?: ImageBackendProbe;
  readonly problems: string[];
  readonly releaseRunLock?: () => Promise<void>;
  readonly repository?: string;
},): Promise<void> {
  /**
   Every backend's usability, in the order the daily update runs them.
   */
  const usability: readonly BackendUsability[] = await imageBackendUsability(probe,);
  /**
   Absolute repository root the units and failure records live under.
   */
  const root = repository ?? effects.repository;
  /**
   Failure records an earlier run's units left behind.
   */
  const earlierFailures = await takeEarlierImageUpdateFailures({
    effects,
    problems,
    repository: root,
  },);
  // The image update units outlive this run, so the checkout's run lock is
  // released before any of them starts.
  if (releaseRunLock !== undefined)
    await releaseRunLock();
  for (const entry of usability) {
    if (!entry.usable) {
      effects.log(`mvm images: ${entry.backend} is left out: ${entry.reason}`,);
      continue;
    }
    /**
     Command that starts this backend's update unit.
     */
    const command = imageUpdateUnitCommand({
      backend: entry.backend,
      environment: process.env,
      repository: root,
    },);
    effects.log(`running: ${command.label}`,);
    /**
     What starting the unit answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- units start one after another so the journal keeps backend order
    const outcome = await effects.runCommand(command,);
    if (outcome.exitCode === 0) {
      effects.log(`mvm images: ${entry.backend} update runs in ${imageUpdateUnitName(entry.backend,)}.service`,);
      continue;
    }
    /**
     What this failure says to the owner.
     */
    const problem = imageUpdateProblemText({
      command,
      outcome,
    },);
    effects.log(problem,);
    problems.push(problem,);
    // A synchronously run stand-in may already have written the unit's own
    // failure record; the start failure above reports it once.
    // oxlint-disable-next-line no-await-in-loop -- one record cleared for the failed backend
    await clearImageUpdateFailure({
      backend: entry.backend,
      effects,
      repository: root,
    },);
  }
  /**
   Every failure record read this run, one for each failed backend.
   */
  const failures = [
    ...earlierFailures,
    ...await takeEarlierImageUpdateFailures({
      effects,
      problems,
      repository: root,
    },),
  ];
  if ((checkEffects !== undefined) && (failures.length > 0)) {
    await reportImageUpdateFailures({
      checkEffects,
      effects,
      failures,
      problems,
    },);
  }
}

//endregion Running
