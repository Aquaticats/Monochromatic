/**
 Starts libvirt's session daemon in a user unit of its own before mvm's first
 `virsh` call, so that the daemon and every guest it starts leave the cgroup of
 the command that ran `mvm`.

 `virsh` starts `virtqemud` on demand, and the daemon it starts inherits the
 cgroup of the command that ran `virsh` (libvirt 12.9,
 `virNetSocketForkDaemon` in `src/rpc/virnetsocket.c`); that command's memory
 cap, time limit or cleanup then kills the daemon and every guest of every
 session. libvirt starts a daemon of its own only when `LIBVIRT_AUTOSTART` is
 unset or not `0` (`src/libvirt.c`, `virConnectOpen`; `remoteGetURIDaemonInfo`
 in `src/remote/remote_sockets.c`), so mvm asks with that variable set to `0`,
 which connects without starting anything, and starts the daemon itself when
 nothing answers.

 This check establishes availability for queries and cleanup. The launch path
 verifies the actual listener in `session-daemon-placement.ts` on every attempt.

 The unit runs with `ExitType=cgroup`, so systemd keeps it and its cgroup while
 any guest process runs after the daemon exits: a guest outlived a daemon that
 started it on `main`, and this keeps that. When mvm cannot use a unit at all
 (no `systemd-run`, or a user manager it cannot reach), it lets `virsh` start the
 daemon the way it did before and warns, naming the cgroup defect that leaves.

 The question asked before any start lives in `session-daemon-question.ts`, the
 fallback that lets `virsh` start the daemon when no unit can be used in
 `session-daemon-fallback.ts`, the memory cap in `libvirt-session-policy/memory.ts`, and
 the retry of a start the unit name refuses in `session-daemon-retry.ts`.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  LIBVIRT_URI,
  SESSION_DAEMON_UNIT,
} from './config.ts';
import {
  SessionDaemonCommandError,
  SessionDaemonStartError,
} from './libvirt-errors.ts';
import {
  libvirtTools,
  type ToolCommand,
  VIRTQEMUD_COMMAND_ENV,
} from './libvirt-tools.ts';
import {
  sessionDaemonCommand,
  startArguments,
  SYSTEMD_RUN,
  SYSTEMD_RUN_DEADLINE_MS,
  SYSTEMD_RUN_ENV,
  VERSION_ARGUMENT,
} from './session-daemon-command.ts';
import { takeFallback, } from './session-daemon-fallback.ts';
import { sessionDaemonMemoryMax, } from './libvirt-session-policy/memory.ts';
import {
  answerDeadlineMs,
  daemonAnswers,
  PROBE_DEADLINE_MS,
} from './session-daemon-question.ts';
import {
  retryStartsUntil,
  type EarlierStarts,
  type StartOutcome,
} from './session-daemon-retry.ts';
import {
  CommandFailedError,
  CommandTimedOutError,
  ExecutableNotFoundError,
  renderCommandLine,
} from './spawn-errors.ts';
import { spawn, } from './spawn.ts';

export { sessionDaemonCommand, } from './session-daemon-command.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);


//region Starting the unit

/**
 Checks whether a failed `systemd-run` failed only because the unit name is
 taken, which is how a second starter of the same unit loses.

 systemd 262.2-1 answers `Failed to start transient service unit: Unit
 mvm-libvirt-session.service was already loaded or has a fragment file.`
 (recorded 2026-11-21).

 @param error - Value caught from the `systemd-run` call

 @returns Whether the unit name was already taken

 @example
 ```ts
 reportsExistingUnit(error); // true for the message above
 ```
 */
function reportsExistingUnit(error: unknown,): boolean {
  return (error instanceof CommandFailedError)
    && error.stderr
      .includes(`${SESSION_DAEMON_UNIT}.service`,)
    && error.stderr
      .includes('already',);
}

/**
 Checks whether `systemd-run` answered that it cannot reach the user manager, as
 it does when `XDG_RUNTIME_DIR` is not the one the user manager uses.

 Recorded here on 2026-11-21 from a caller with a private runtime directory:
 `Failed to connect to user scope bus via local transport: No such file or
 directory`.

 @param error - Value caught from the `systemd-run` call

 @returns Whether the user manager could not be reached, narrowed to the failed command that said so

 @example
 ```ts
 reportsUnreachableUserManager(error); // true for the message above
 ```
 */
function reportsUnreachableUserManager(error: unknown,): error is CommandFailedError {
  return (error instanceof CommandFailedError)
    && error.stderr
      .includes('Failed to connect to',)
    && error.stderr
      .includes('bus',);
}

/**
 Whether this host has `systemd-run` at all, asked without starting anything and
 without contacting the user manager.

 @returns Whether the executable runs and reports its version

 @example
 ```ts
 await systemdRunExists();
 ```
 */
async function systemdRunExists(): Promise<boolean> {
  try {
    await spawn({
      args: [VERSION_ARGUMENT,],
      command: SYSTEMD_RUN,
      deadlineMs: SYSTEMD_RUN_DEADLINE_MS,
      env: SYSTEMD_RUN_ENV,
    },);
    return true;
  }
  catch (error) {
    // Any failure other than a missing executable still means the program is there.
    return (!(error instanceof ExecutableNotFoundError));
  }
}

/**
 Starts the daemon as a transient user unit named {@link SESSION_DAEMON_UNIT},
 or recognises that another process got there first.

 @param daemon - Command that runs `virtqemud`, then its leading arguments

 @param deadlineMs - Milliseconds this attempt may take, never more than what is left of the caller's deadline

 @param earlierStarts - What the attempts before this one answered

 @param memoryMax - Cap on the memory of every guest together

 @param virsh - Command mvm runs `virsh` with, used for the failure's advice

 @returns What this attempt did

 @throws {@link SessionDaemonStartError} when the unit could not be started for another reason

 @example
 ```ts
 await startUnit({ daemon: ['virtqemud'], deadlineMs: 30_000, memoryMax: '47364M', virsh: { argv: ['virsh'], origin: 'path' } });
 ```
 */
async function startUnit({
  daemon,
  deadlineMs,
  earlierStarts,
  memoryMax,
  virsh,
}: {
  readonly daemon: readonly string[];
  readonly deadlineMs: number;
  readonly earlierStarts: EarlierStarts;
  readonly memoryMax: string;
  readonly virsh: ToolCommand;
},): Promise<StartOutcome> {
  /**
   Logger scoped to the start so its outcome is attributable.
   */
  const rl = tagged({
    tag: startUnit.name,
    l,
  },);
  /**
   Complete `systemd-run` arguments.
   */
  const args = startArguments({
    daemon,
    memoryMax,
  },);
  /**
   The start as a reader can repeat it.
   */
  const commandLine = renderCommandLine({
    args,
    command: SYSTEMD_RUN,
  },);
  rl.debug(`starting the session daemon: ${commandLine}`,);
  try {
    await spawn({
      args,
      command: SYSTEMD_RUN,
      deadlineMs,
      env: SYSTEMD_RUN_ENV,
      notFoundRemedy: [
        `mvm starts libvirt's session daemon as a transient user unit, which ${SYSTEMD_RUN} launches.`,
        'Install systemd, whose user manager mvm needs here, or start the daemon by hand once; the error below says how.',
      ].join('\n',),
    },);
    return { state: 'claimed', };
  }
  catch (error) {
    if (reportsExistingUnit(error,)) {
      rl.debug(`the unit ${SESSION_DAEMON_UNIT}.service is still loaded; retrying the start while it stays loaded`,);
      return { state: 'already-loaded', };
    }
    if (error instanceof ExecutableNotFoundError) {
      rl.debug(`${SYSTEMD_RUN} does not exist`,);
      return {
        reason: 'no-systemd-run',
        state: 'fallback',
      };
    }
    if (reportsUnreachableUserManager(error,)) {
      /**
       What the user manager answered, on one line.
       */
      const answer = error.stderr
        .trim();
      rl.debug(`systemd's user manager cannot be reached: ${answer}`,);
      return {
        reason: 'user-manager-unreachable',
        state: 'fallback',
      };
    }
    throw new SessionDaemonStartError({
      cause: error,
      startCommandLine: commandLine,
      unitStillLoaded: earlierStarts.lastStartRefused && (error instanceof CommandTimedOutError),
      virsh,
    },);
  }
}

/**
 Starts the unit and waits for its daemon to answer, retrying the start while a
 unit of that name stays loaded (see
 `session-daemon-retry.ts`), until the daemon answers or
 {@link answerDeadlineMs} runs out.

 @param daemon - Command that runs `virtqemud`, then its leading arguments

 @param virsh - Command mvm runs `virsh` with

 @throws {@link SessionDaemonStartError} when the daemon does not answer in time

 @throws {@link SessionDaemonMemoryError} when the machine's total memory cannot be read

 @example
 ```ts
 await startAndWait({ daemon: ['virtqemud'], virsh: { argv: ['virsh'], origin: 'path' } });
 ```
 */
async function startAndWait({
  daemon,
  virsh,
}: {
  readonly daemon: readonly string[];
  readonly virsh: ToolCommand;
},): Promise<void> {
  /**
   Logger scoped to the start and the wait so its outcome is attributable.
   */
  const rl = tagged({
    tag: startAndWait.name,
    l,
  },);
  /**
   Cap on the memory of every guest together, read from this machine now.
   */
  const memoryMax = await sessionDaemonMemoryMax();
  rl.debug(`the machine's total memory gives the session daemon unit MemoryMax=${memoryMax}`,);
  /**
   What ended the retry: an answer, a host that can give mvm no unit, or the deadline.
   */
  const outcome = await retryStartsUntil({
    deadlineMs: answerDeadlineMs(),
    players: {
      answers({ remainingMs, },) {
        return daemonAnswers({
          deadlineMs: Math.min(
            PROBE_DEADLINE_MS,
            remainingMs,
          ),
          virsh,
        },);
      },
      now: Date.now,
      start(
        { remainingMs, },
        earlierStarts,
      ) {
        return startUnit({
          daemon,
          deadlineMs: Math.min(
            SYSTEMD_RUN_DEADLINE_MS,
            remainingMs,
          ),
          earlierStarts,
          memoryMax,
          virsh,
        },);
      },
      waitFor: wait,
    },
  },);
  if (outcome.state === 'answered') {
    rl.debug(`the session daemon in ${SESSION_DAEMON_UNIT}.service answers`,);
    return;
  }
  if (outcome.state === 'fallback') {
    takeFallback(outcome.reason,);
    return;
  }
  throw new SessionDaemonStartError({
    startCommandLine: renderCommandLine({
      args: startArguments({
        daemon,
        memoryMax,
      },),
      command: SYSTEMD_RUN,
    },),
    unitStillLoaded: outcome.lastStartRefused,
    virsh,
  },);
}

/**
 Uses the daemon that answers, or starts one in its own user unit and waits for
 it to answer.

 @throws {@link SessionDaemonStartError} when no daemon answers and none could be started

 @example
 ```ts
 await checkAndStart();
 ```
 */
async function checkAndStart(): Promise<void> {
  /**
   Logger scoped to the check so its outcome is attributable.
   */
  const rl = tagged({
    tag: checkAndStart.name,
    l,
  },);
  /**
   Command that runs virsh on this host.
   */
  const { virsh, } = await libvirtTools();
  if (await daemonAnswers({
    deadlineMs: PROBE_DEADLINE_MS,
    virsh,
  },)) {
    rl.debug('a session daemon answers, guest placement is checked separately',);
    return;
  }
  try {
    /**
     Command that runs the daemon this host's libvirt needs.
     */
    const daemon = sessionDaemonCommand({
      override: process.env[VIRTQEMUD_COMMAND_ENV]
        ?? '',
      virsh,
    },);
    await startAndWait({
      daemon,
      virsh,
    },);
  }
  catch (error) {
    if (!(error instanceof SessionDaemonCommandError))
      throw error;

    // A unit needs a command to run in it; the on-demand start needs none. Without systemd-run there is no unit to
    // start, so the command that runs the daemon is not the caller's problem here.
    if (await systemdRunExists())
      throw error;

    rl.debug('no systemd-run, and nothing here can name the daemon command; letting virsh start the daemon instead',);
    takeFallback('no-systemd-run',);
  }
}

//endregion Starting the unit

//region Entry point

/**
 Not yet settled first check, so a long-lived process such as the MCP server
 asks once; `pending` is absent again after a failed check, so a later call asks
 again.
 */
const checks: { pending?: Promise<void>; } = {};

/**
 Makes sure libvirt's session daemon answers, starting it in its own user unit
 when none does. The first call in a process does the work; later calls await
 the same result.

 @param force - Whether to ask and start again even when this process already checked

 @throws {@link SessionDaemonStartError} when no daemon answers and none could be started

 @throws {@link SessionDaemonCommandError} when the daemon command cannot be derived

 @throws {@link ExecutableNotFoundError} when the command that runs `virsh` does not exist

 @example
 ```ts
 await ensureSessionDaemon();
 ```
 */
export async function ensureSessionDaemon(
  { force = false, }: { readonly force?: boolean; } = {},
): Promise<void> {
  if (force) {
    delete checks.pending;
  }
  /**
   Check this process already started, when it did.
   */
  const started = checks.pending;
  if (started !== undefined) {
    await started;
    return;
  }
  /**
   Check this call starts; recorded before the first `await` so a concurrent caller waits on it.
   */
  const pending = checkAndStart();
  checks.pending = pending;
  try {
    await pending;
  }
  catch (error) {
    if (checks.pending === pending) {
      delete checks.pending;
    }
    throw error;
  }
}

//endregion Entry point
