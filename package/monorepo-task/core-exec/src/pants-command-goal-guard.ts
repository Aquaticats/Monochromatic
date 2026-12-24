#!/usr/bin/env node

/**
 Runs the locked Pants binary behind a check that refuses a command whose goal cannot run a named target.

 `pants --no-pantsd export-codegen <target>` prints `[WARN] No codegen files/targets matched.` and exits 0 when every
 named target's BUILD kind has no codegen source, which is true for every `run_shell_command` task. The installed
 Pants 2.34.0 `pants/backend/codegen/export_codegen_goal.py` has no option for that warning and always returns exit
 code 0 there, so this launcher refuses such a command with exit code 2 and the working `run` command, and otherwise
 passes its arguments, standard streams and exit status to the real Pants binary unchanged.

 Imports only `node:` modules, because a job's first `pants` call can run before any dependency is installed.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- the launcher checks for the locked binary and PATH candidates synchronously. */
/* oxlint-disable no-restricted-syntax/no-nullish-union -- Node's spawn exit event reports code and signal as null; process environment values include undefined. */
/* oxlint-disable typescript/no-unsafe-type-assertion -- events.once types its result as any[]; the child exit event yields a code and a signal. */

import {
  spawn,
  type ChildProcess,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  existsSync,
} from 'node:fs';
import {
  delimiter,
  join,
  resolve,
  sep,
} from 'node:path';

import {
  NO_REFUSAL,
  pantsCommandRefusalOf,
  REAL_PANTS_PROGRAM_VARIABLE,
  REFUSAL_EXIT_CODE,
} from './pants-goal-refusal.ts';
import {
  repositoryRootOf,
} from './pants-target-kind-of-build.ts';

//region Constants

/**
 Program name Pants is exposed under.
 */
const PANTS_PROGRAM_NAME = 'pants';

/**
 Answer of {@link realPantsProgramOf} when no real Pants program is found.
 */
const NO_PANTS_PROGRAM: unique symbol = Symbol('no real Pants program found',);

//endregion Constants

//region Finding the real Pants program

/**
 Whether one PATH entry is a workspace bin directory that can hold this launcher's own shim.

 @param entry - one PATH entry

 @returns true when the entry ends in `node_modules/.bin`
 */
function isWorkspaceBinDirectory(entry: string,): boolean {
  return (entry === `node_modules${sep}.bin`)
    || entry.endsWith(`${sep}node_modules${sep}.bin`,);
}

/**
 The real Pants binary to run behind this launcher.

 @param environment - process environment of the caller

 @param launcherPath - path of this launcher's script

 @param repositoryRoot - repository root holding `pants.toml`

 @returns path of the locked Pants program, or {@link NO_PANTS_PROGRAM} when none is found
 */
function realPantsProgramOf({
  environment,
  launcherPath,
  repositoryRoot,
}: {
  readonly environment: Readonly<Record<string, string | undefined>>;
  readonly launcherPath: string;
  readonly repositoryRoot: string;
},): string | typeof NO_PANTS_PROGRAM {
  /**
   Program the environment names explicitly.
   */
  const configured = environment[REAL_PANTS_PROGRAM_VARIABLE];
  if ((configured !== undefined) && (configured !== '')) return configured;
  /**
   Exposure link chromapm installs for the locked binary in this checkout.
   */
  const exposed = join(
    repositoryRoot,
    '.cache',
    'chromapm-bin',
    PANTS_PROGRAM_NAME,
  );
  if (existsSync(exposed,)) return exposed;
  /**
   Normalized launcher script path, which PATH search must skip.
   */
  const ownPath = resolve(launcherPath,);
  /**
   Directory search list from the caller.
   */
  const pathValue = environment.PATH ?? '';
  for (const directory of pathValue.split(delimiter,)) {
    if ((directory === '') || isWorkspaceBinDirectory(directory,)) continue;
    /**
     Candidate program in this PATH entry.
     */
    const candidate = join(
      directory,
      PANTS_PROGRAM_NAME,
    );
    if (!existsSync(candidate,)) continue;
    if (resolve(candidate,) === ownPath) continue;
    return candidate;
  }
  return NO_PANTS_PROGRAM;
}

//endregion Finding the real Pants program

//region Running the real Pants program

/**
 One listener forwarding a termination signal to a child process.
 */
type ForwardedSignal = {
  readonly signal: NodeJS.Signals;
  readonly forward: () => void;
};

/**
 Forwards one termination signal to the Pants child process.

 @param child - child process receiving the signal

 @param signal - termination signal to forward
 */
function killChildWithSignal({
  child,
  signal,
}: {
  readonly child: ChildProcess;
  readonly signal: NodeJS.Signals;
},): void {
  child.kill(signal,);
}

/**
 Installs listeners that forward termination signals to a child process until disposal.

 @param child - child process receiving the signals

 @returns disposable holding the installed listeners
 */
function forwardSignalsTo(child: ChildProcess,): Disposable {
  /**
   Installed signal listeners.
   */
  const forwarded: ForwardedSignal[] = [];
  for (
    const signal of [
      'SIGINT',
      'SIGTERM',
      'SIGHUP',
    ] as const
  ) {
    /**
     Forwards one termination signal to the Pants child process.
     */
    const forward = killChildWithSignal.bind(
      undefined,
      {
        child,
        signal,
      },
    );
    process.on(
      signal,
      forward,
    );
    forwarded.push({
      signal,
      forward,
    },);
  }
  return {
    [Symbol.dispose](): void {
      for (const entry of forwarded) process.off(
        entry.signal,
        entry.forward,
      );
    },
  };
}

/**
 Runs the real Pants program with inherited standard streams and forwarded termination signals.

 @param program - real Pants binary

 @param words - arguments passed to Pants

 @param environment - process environment of the caller

 @returns the child's exit status, or 1 when a signal ended it
 */
async function spawnRealPants({
  environment,
  program,
  words,
}: {
  readonly environment: Readonly<Record<string, string | undefined>>;
  readonly program: string;
  readonly words: readonly string[];
},): Promise<number> {
  /**
   Child process running the real Pants program.
   */
  const child = spawn(
    program,
    words,
    {
      env: environment as NodeJS.ProcessEnv,
      stdio: 'inherit',
    },
  );
  /**
   Signal listeners removed when this call ends.
   */
  using forwarded = forwardSignalsTo(child,);
  /**
   Exit code and signal the child reported.
   */
  const [code, signal] = await once(
    child,
    'exit',
  ) as [
    number | null,
    NodeJS.Signals | null,
  ];
  if (signal !== null) {
    process.kill(
      process.pid,
      signal,
    );
    return 1;
  }
  return code ?? 1;
}

/**
 Runs the launcher's check and then the real Pants program.

 @param words - arguments passed to Pants

 @param repositoryRoot - repository root holding `pants.toml`

 @param environment - process environment of the caller

 @returns the exit status the process should report

 @throws Error when the real Pants child process cannot be started
 */
async function pantsCommandGoalGuardMain({
  environment = process.env,
  repositoryRoot,
  words,
}: {
  readonly environment?: Readonly<Record<string, string | undefined>>;
  readonly repositoryRoot?: string;
  readonly words?: readonly string[];
} = {},): Promise<number> {
  /**
   Arguments this invocation gives Pants.
   */
  const args = words
    ?? process.argv
      .slice(2,);
  /**
   Repository root to read BUILD files from.
   */
  const root = repositoryRoot ?? repositoryRootOf(
    resolve(
      process.cwd(),
    ),
  );
  /**
   Refusal that replaces the Pants call.
   */
  const refusal = pantsCommandRefusalOf({
    repositoryRoot: root,
    words: args,
  },);
  if (refusal !== NO_REFUSAL) {
    console.error(refusal,);
    return REFUSAL_EXIT_CODE;
  }
  /**
   Real Pants program behind this launcher.
   */
  const program = realPantsProgramOf({
    environment,
    launcherPath: process.argv[1] ?? '',
    repositoryRoot: root,
  },);
  if (program === NO_PANTS_PROGRAM) {
    console.error(`pants: could not find the Pants program; set ${REAL_PANTS_PROGRAM_VARIABLE} to the locked pants binary`,);
    return 1;
  }
  return await spawnRealPants({
    environment,
    program,
    words: args,
  },);
}

//endregion Running the real Pants program

if (import.meta.main) {
  try {
    process.exitCode = await pantsCommandGoalGuardMain();
  }
  catch (error) {
    console.error(String(error,),);
    process.exitCode = 1;
  }
}
