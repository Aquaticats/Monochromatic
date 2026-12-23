/**
 Starting one Beam dev-tools template bake in a transient user unit of its own,
 so it survives the end of the create that started it and never holds that
 create up.

 The unit is started the way the Google Cloud bake and the libvirt session
 daemon are started (`systemd-run --user --unit=...`), which puts the bake
 outside the caller's cgroup, so a caller that is itself inside a guarded
 `systemd-run --scope` does not take the bake down with it. A fixed unit name
 and `--collect` give one bake per backend at a time. The command is spawned
 detached and never awaited: a create pays no wait for it.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';
import { access, } from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
  resolve,
} from 'node:path';

import { VM_PREFIX, } from '../../config.ts';

//region Constants

/**
 Name of the transient user unit one Beam bake runs in, without `.service`.
 */
export const BEAM_BAKE_UNIT: string = `${VM_PREFIX}beam-stored-image-bake`;

/**
 Environment variable naming the repository root the background bake reads its
 recipe from, set by the create that starts the unit.
 */
export const BEAM_BAKE_ROOT_ENV = 'MVM_BEAM_BAKE_ROOT';

/**
 Environment keys of the create that the bake needs, passed with `--setenv=`
 because a user unit inherits the user manager's environment, not this
 process's own.
 */
const PASSED_ENVIRONMENT_KEYS: readonly string[] = [
  'HOME',
  'PATH',
  'MVM_BEAM_COMMAND',
  'MVM_BEAM_DATA_DIR',
  'MVM_BEAM_DESTROY_POLL_MS',
  'MVM_BEAM_QUOTA_RETRY_MS',
  'MVM_BEAM_TTL_SECONDS',
  'MVM_PRICE_LISTS_DIR',
  'XDG_CACHE_HOME',
];

/**
 Environment `systemd-run` itself runs under: one language for its error
 messages.
 */
const SYSTEMD_RUN_ENV = { LC_ALL: 'C', } as const;

/**
 File whose folder is the repository root the recipe reads.
 */
const REPOSITORY_MARKER = 'chromapm.lock.json';

//endregion Constants

//region Path lookup

/**
 Finds one executable on this process's `PATH`.

 @param name - executable name to look up

 @returns its absolute path, or empty text when no directory on `PATH` holds it
 */
async function executableOnPath(name: string,): Promise<string> {
  for (const directory of (process.env
    .PATH
    ?? '').split(delimiter,)) {
    if (directory === '')
      continue;
    /**
     Candidate path in this `PATH` directory.
     */
    const candidate = join(
      directory,
      name,
    );
    try {
      // oxlint-disable-next-line no-await-in-loop -- one PATH entry checked at a time until the executable is found
      await access(candidate,);
      return candidate;
    }
    catch (error: unknown) {
      if (!(Error.isError(error,)))
        throw error;
    }
  }
  return '';
}

/**
 Finds the nearest folder at or above one starting folder that holds the
 repository's lock file.

 @param start - folder to start the search from

 @returns the folder holding the lock file, or the resolved starting folder when
 none above it does
 */
async function repositoryRootFrom(start: string,): Promise<string> {
  /**
   Resolved folder the search starts from.
   */
  const resolvedStart = resolve(start,);
  for (
    let current = resolvedStart;
    ;
    current = dirname(current,)
  ) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one folder at a time up the tree, ending at the filesystem root
      await access(join(
        current,
        REPOSITORY_MARKER,
      ),);
      return current;
    }
    catch (error: unknown) {
      if (!(Error.isError(error,)))
        throw error;
    }
    if (dirname(current,) === current)
      return resolvedStart;
  }
}

//endregion Path lookup

//region Starting

/**
 Starts one Beam dev-tools template bake as a transient user unit and answers
 at once, never waiting for the bake or for `systemd-run`.

 @param rl - logger the start reports through

 @param root - repository root the bake reads its recipe from, or omitted to
 search upward from this command's working folder

 @returns whether a unit start was spawned; false when `systemd-run` is not on
 `PATH` or this command has no script path

 @example
 ```ts
 await startBeamDevToolsImageBake({ rl, root: '/repo' });
 ```
 */
export async function startBeamDevToolsImageBake({
  rl,
  root,
}: {
  readonly rl: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void;
  };
  readonly root?: string;
},): Promise<boolean> {
  /**
   Script that runs this mvm command, which the unit starts.
   */
  const entry = process.argv[1] ?? '';
  if (entry === '') {
    rl.info('the Beam dev-tools template bake could not start: this mvm command has no script path to run in a unit',);
    return false;
  }
  /**
   Absolute path of `systemd-run` on this process's `PATH`, or empty text.
   */
  const systemdRun = await executableOnPath('systemd-run',);
  if (systemdRun === '') {
    rl.info('the Beam dev-tools template bake could not start: systemd-run is not on PATH, so no unit can outlive this command',);
    return false;
  }
  /**
   Environment settings the unit receives.
   */
  const passedEnvironment: string[] = [];
  for (const key of PASSED_ENVIRONMENT_KEYS) {
    /**
     Value this process holds for the key, when any.
     */
    const value = process.env[key];
    if ((value === undefined) || (value === ''))
      continue;
    passedEnvironment.push(`--setenv=${key}=${value}`,);
  }
  /**
   Repository root the bake reads its recipe from.
   */
  const recipeRoot = root ?? await repositoryRootFrom(process.cwd(),);
  /**
   Complete `systemd-run` arguments.
   */
  const args = [
    '--user',
    `--unit=${BEAM_BAKE_UNIT}`,
    '--collect',
    '--expand-environment=no',
    ...passedEnvironment,
    `--setenv=${BEAM_BAKE_ROOT_ENV}=${recipeRoot}`,
    process.execPath,
    entry,
    '--backend',
    'beam',
    'bake-stored-image',
  ];
  /**
   Detached `systemd-run` child, whose streams this command does not hold.
   */
  const child = startProcess(
    systemdRun,
    args,
    {
      detached: true,
      env: {
        ...process.env,
        ...SYSTEMD_RUN_ENV,
      },
      stdio: 'ignore',
    },
  );
  child.on(
    'error',
    function onStartError(error: unknown,): void {
      rl.debug(`the Beam dev-tools template bake unit start failed: ${String(error)}`,);
    },
  );
  child.unref();
  rl.info(`started a dev-tools template bake in the background unit ${BEAM_BAKE_UNIT}.service`,);
  return true;
}

//endregion Starting
