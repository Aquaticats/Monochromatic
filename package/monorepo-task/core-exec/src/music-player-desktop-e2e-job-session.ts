/**
 The job user's systemd user session for the desktop end-to-end release step: GitHub's Ubuntu runner starts a job
 with no logind session, so enabling linger for the job's own user starts its user manager and bus socket.

 @module
 */

import {
  stat,
} from 'node:fs/promises';
import {
  userInfo,
} from 'node:os';

import {
  runProgram,
} from './github-actions-step-support.ts';
import {
  SetupFailedError,
  setupLineOf,
} from './music-player-desktop-e2e-job-archive.ts';
import {
  waitFor,
} from './music-player-flatpak-job-background.ts';

/**
 Runs one transient unit in the job user's systemd user manager, to see whether it answers.

 @param env - Environment the probe gets

 @returns What the probe left

 @example
 ```ts
 const probed = await runUserManagerProbe({ XDG_RUNTIME_DIR: '/run/user/1000', },);
 ```
 */
async function runUserManagerProbe(env: Readonly<Record<string, string>>,): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  return await runProgram({
    file: 'systemd-run',
    args: [
      '--user',
      '--wait',
      '--collect',
      '--unit=music-player-e2e-release-probe',
      '--expand-environment=no',
      'true',
    ],
    captureStdout: true,
    captureStderr: true,
    cwd: process.cwd(),
    env,
    reportStartFailure: false,
  },);
}

/**
 Ends a wait for a condition that never ends by itself.

 @returns False always

 @example
 ```ts
 neverEnded(); // false
 ```
 */
function neverEnded(): boolean {
  return false;
}

/**
 Whether a path is a socket.

 @param path - Path to inspect

 @returns True when the path exists and is a socket

 @example
 ```ts
 const there = await isSocket('/run/user/1000/bus');
 ```
 */
async function isSocket(path: string,): Promise<boolean> {
  /**
   What the path is, or undefined while nothing exists there.
   */
  const stats = await stat(
    path,
    { throwIfNoEntry: false, },
  );
  return (stats !== undefined) && stats.isSocket();
}

/**
 Brings up the job user's systemd user session, as an ordinary user already has one on a desktop.

 GitHub's Ubuntu runner starts a job with no logind session, so enabling linger for the job's own user starts the
 user manager and its bus socket, the same way the push checks' user-manager jobs do.

 @returns The runtime directory and bus address every child of the session gets

 @throws {@link SetupFailedError} When the user manager does not come up and answer

 @example
 ```ts
 const env = await bringUpUserSession();
 ```
 */
export async function bringUpUserSession(): Promise<Record<string, string>> {
  /**
   The runner's own account, which is an ordinary user already.
   */
  const {
    uid,
    username,
  } = userInfo();
  /**
   The runtime directory systemd gives that user's manager.
   */
  const runtime = `/run/user/${String(uid,)}`;
  /**
   The user manager's bus socket.
   */
  const bus = `${runtime}/bus`;
  /**
   The environment every child of the session gets.
   */
  const env = {
    XDG_RUNTIME_DIR: runtime,
    DBUS_SESSION_BUS_ADDRESS: `unix:path=${bus}`,
  };
  /**
   What the first probe left.
   */
  const first = await runUserManagerProbe(env,);
  if (first.status === 0)
    return env;
  /**
   What enabling linger left.
   */
  const linger = await runProgram({
    file: 'sudo',
    args: [
      'loginctl',
      'enable-linger',
      username,
    ],
    captureStdout: true,
    captureStderr: true,
    cwd: process.cwd(),
  },);
  if (linger.status !== 0) {
    throw new SetupFailedError(setupLineOf({
      stage: 'the systemd user session',
      reason: `systemd-run --user failed with status ${String(first.status,)} (${first.stderr
        .trim()
        || first.stdout
          .trim()}), and enabling linger for ${username} ended with status ${String(linger.status,)}: ${linger.stderr
            .trim()
            || linger.stdout
              .trim()}.`,
    },),);
  }
  /**
   Whether the user manager's bus socket appeared within the bound.
   */
  const appeared = await waitFor({
    holds: async function busSocketThere(): Promise<boolean> {
      return await isSocket(bus,);
    },
    ended: neverEnded,
    deadline: 60_000,
  },);
  if (!appeared) {
    throw new SetupFailedError(setupLineOf({
      stage: 'the systemd user session',
      reason: `the lingering user manager's bus socket ${bus} did not appear within 60 seconds after enabling linger for ${username}.`,
    },),);
  }
  /**
   What the second probe left.
   */
  const second = await runUserManagerProbe(env,);
  if (second.status !== 0) {
    throw new SetupFailedError(setupLineOf({
      stage: 'the systemd user session',
      reason: `systemd-run --user still ended with status ${String(second.status,)} after ${bus} appeared: ${second.stderr
        .trim()
        || second.stdout
          .trim()}. The suite starts every session in a systemd user unit, so without a user manager nothing can run.`,
    },),);
  }
  return env;
}
