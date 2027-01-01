// The stand-in world one detached-step check case runs its child in.
//
// What:  makes a fresh folder, a stand-in `mvm` on a private search path, the controls its scenario names, and starts
//        the child that runs the recipe's detached step; then reads what the child said, what the host log and call
//        log hold, and whether the guest's process is still running.

import {
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  chmod,
  mkdir,
  mkdtemp,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  hostname,
} from 'node:os';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

import {
  isSignalName,
  markerAppeared,
  textFileOf,
} from './reading-a-detached-step-check-world.ts';
import { shellQuote, } from './the-command-a-guest-is-sent.ts';

//region Constants and types

/**
 The stand-in `mvm` that runs a guest command line in a local shell.
 */
export const STAND_IN: string = join(
  import.meta.dirname,
  'the-stand-in-mvm-that-runs-the-guest-locally.ts',
);

/**
 The child program that runs one detached step.
 */
export const CHILD: string = join(
  import.meta.dirname,
  'running-a-detached-step-in-a-child.ts',
);

/**
 The guest timeout the recipe's `guestCommandOf` needs so its own margin stays positive.
 */
export const STEP_TIMEOUT_MS: number = 65_000;

/**
 The bound on one child run, short so a broken wait fails the check rather than hanging it.
 */
const CHILD_TIMEOUT_MS = 15_000;

/**
 The permission bits of the folder the stand-in is reached through.
 */
const PRIVATE_BIN_MODE = 0o700;

/**
 How one case's child ended.
 */
type CaseRunExit =
  | {
    readonly kind: 'exited';
    readonly code: number;
  }
    | {
      readonly kind: 'signalled';
      readonly signal: NodeJS.Signals;
    }
    | { readonly kind: 'other'; };

/**
 What one case's run answered.
 */
export type CaseRun = {
  readonly failed: string;
  readonly exit: CaseRunExit;
  readonly elapsedMs: number;
  readonly log: string;
  readonly guestPid: number;
  readonly marker: string;
};

//endregion Constants and types

//region One case

/**
 Runs one detached step in a child process against a fresh world.

 @param controls - control files the stand-in reads, by their names

 @param folder - parent folder the case's own folder is made under

 @param script - the guest script the step runs

 @param backend - backend the options resolve

 @param name - guest name the options name

 @param timeoutMs - the step's bound

 @param signalAfterMarker - starts the child, waits for a marker file and sends SIGTERM as soon as it appears

 @returns what the child said and what its host log holds

 @example
 ```ts
 await runCase({ controls: {}, folder: '/home/a/check', script: 'true' });
 ```
 */
export async function runCase({
  backend = 'libvirt',
  controls,
  folder: parent,
  name = hostname(),
  script,
  signalAfterMarker = false,
  timeoutMs = STEP_TIMEOUT_MS,
}: {
  readonly backend?: 'gcloud' | 'libvirt';
  readonly controls: Readonly<Record<string, string>>;
  readonly folder: string;
  readonly name?: string;
  readonly script: string;
  readonly signalAfterMarker?: boolean;
  readonly timeoutMs?: number;
},): Promise<CaseRun> {
  /**
   The folder this case owns.
   */
  const folder = await mkdtemp(join(
    parent,
    'case-',
  ),);
  /**
   The stand-in's own folder.
   */
  const state = join(
    folder,
    'state',
  );
  /**
   The folder the stand-in is reached through.
   */
  const bin = join(
    folder,
    'bin',
  );
  /**
   The run's log folder.
   */
  const logDir = join(
    folder,
    'logs',
  );
  /**
   The log name the detached step writes.
   */
  const log = 'step10-suite.log';
  await Promise.all([
    mkdir(
      state,
      { recursive: true, },
    ),
    mkdir(
      bin,
      { recursive: true, },
    ),
    mkdir(
      logDir,
      { recursive: true, },
    ),
    mkdir(
      join(
        folder,
        'tmp',
      ),
      { recursive: true, },
    ),
  ],);
  await symlink(
    STAND_IN,
    join(
      bin,
      'mvm',
    ),
  );
  await symlink(
    process.execPath,
    join(
      bin,
      'node',
    ),
  );
  await chmod(
    bin,
    PRIVATE_BIN_MODE,
  );
  await Promise.all(
    Object.entries(controls,)
      .map(async function writeControl([controlName, value,]: readonly [
        string,
        string,
      ],): Promise<void> {
        await writeFile(
          join(
            state,
            controlName,
          ),
          value,
        );
      },),
  );
  /**
   Where a case's guest script writes its start marker.
   */
  const marker = join(
    folder,
    'started',
  );
  /**
   Where a case's guest script writes the process number it runs under.
   */
  const pidFile = join(
    folder,
    'guest.pid',
  );
  /**
   The request the child reads.
   */
  const request = JSON.stringify({
    backend,
    name,
    logDir,
    log,
    script: script
      .replaceAll(
      '{marker}',
      shellQuote(marker,),
      )
      .replaceAll(
      '{pidFile}',
      shellQuote(pidFile,),
      ),
    timeout: timeoutMs,
  },);
  /**
   The child process running the detached step.
   */
  const child = spawn(
    process.execPath,
    [CHILD,],
    {
      env: {
        ...process.env,
        HOME: join(
          folder,
          'home',
        ),
        TMPDIR: join(
          folder,
          'tmp',
        ),
        TMP: join(
          folder,
          'tmp',
        ),
        MVM_STAND_IN_ROOT: state,
        MVM_STAND_IN_DETACHED_STEP_REQUEST: request,
        PATH: `${bin}:/bin:/usr/bin`,
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   The moment the child started.
   */
  const startedAt = Date.now();
  /**
   Timer that ends a child whose wait never ends.
   */
  const limit = setTimeout(
    function endChild(): void {
      child.kill('SIGKILL',);
    },
    CHILD_TIMEOUT_MS,
  );
  if (signalAfterMarker) {
    await markerAppeared(marker,);
    child.kill('SIGTERM',);
  }
  /**
   What the child's streams and close event gave.
   */
  const [, stderr, closed,] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  clearTimeout(limit,);
  /**
   What the host log holds after the run.
   */
  const written = await textFileOf(join(
    logDir,
    log,
  ),);
  /**
   The guest process number the case wrote, or zero when the script never recorded one.
   */
  const guestPid = Number(await textFileOf(pidFile,),);
  /**
   What the guest script wrote to its start marker.
   */
  const markerText = await textFileOf(marker,);
  await rm(
    folder,
    {
      force: true,
      recursive: true,
    },
  );
  /**
   How the child ended.
   */
  const exit: CaseRun['exit'] = ((typeof closed[0]) === 'number')
    ? {
      kind: 'exited',
      code: closed[0],
    }
    : (isSignalName(closed[1],)
      ? {
        kind: 'signalled',
        signal: closed[1],
      }
      : { kind: 'other', });
  return {
    failed: stderr,
    exit,
    elapsedMs: Date.now() - startedAt,
    log: written,
    guestPid,
    marker: markerText,
  };
}

//endregion One case
