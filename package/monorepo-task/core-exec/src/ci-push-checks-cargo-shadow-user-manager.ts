#!/usr/bin/env node

/**
 Publishes the lingering user manager's runtime directory and bus address to later workflow steps.

 The `cargo-shadow-suite` check enables linger for the runner's own user in the step before this one.
 The delegated-control-group tests need `XDG_RUNTIME_DIR` and `DBUS_SESSION_BUS_ADDRESS` to reach that manager,
 so this waits for the user bus socket and appends both settings to the step's `GITHUB_ENV` file.

 Imports only `node:` modules because the heavy Linux job starts this step before any workspace dependency is installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ci-push-checks-cargo-shadow-user-manager.ts
 ```
 */

import {
  appendFile,
  stat,
} from 'node:fs/promises';
import { userInfo, } from 'node:os';
import { setTimeout as delay, } from 'node:timers/promises';

/**
 The wait bound in milliseconds: enough for logind to start the lingering manager and its bus socket.
 */
const BUS_WAIT_MS = 60_000;

/**
 How long to wait between checks for the user bus socket, in milliseconds.
 */
const POLL_INTERVAL_MS = 1_000;

/**
 Whether one path is a socket.

 @param path - path to inspect

 @returns whether `path` exists and is a socket
 */
async function isSocket(path: string,): Promise<boolean> {
  /**
   File metadata for the socket path, or undefined while nothing exists there yet.
   */
  const stats = await stat(
    path,
    { throwIfNoEntry: false, },
  );
  if (stats === undefined)
    return false;
  return stats.isSocket();
}

/**
 Waits until the user bus socket exists or the wait bound has passed.

 @param bus - path of the user manager's bus socket

 @param deadline - clock time after which waiting stops

 @returns whether the socket existed before the deadline
 */
async function socketAppeared({
  bus,
  deadline,
}: {
  readonly bus: string;
  readonly deadline: number;
},): Promise<boolean> {
  if (await isSocket(bus,))
    return true;
  if (Date.now() >= deadline)
    return false;
  await delay(POLL_INTERVAL_MS,);
  return socketAppeared({
    bus,
    deadline,
  },);
}

/**
 Waits for the user bus socket, then writes the two environment lines the later steps need.

 @throws When the bus socket does not appear within {@link BUS_WAIT_MS}, or `GITHUB_ENV` is unset
 */
async function publishUserManagerEnvironment(): Promise<void> {
  /**
   Runner's own account, whose lingering user manager owns the bus socket.
   */
  const { uid, } = userInfo();

  /**
   Runtime directory systemd gives that user manager.
   */
  const runtime = `/run/user/${uid}`;

  /**
   Path of the user manager's bus socket.
   */
  const bus = `${runtime}/bus`;

  /**
   Clock time after which waiting for the bus socket gives up.
   */
  const deadline = Date.now() + BUS_WAIT_MS;

  if (!(await socketAppeared({
    bus,
    deadline,
  },))) {
    throw new Error(`the lingering user manager's bus socket ${bus} did not appear within ${BUS_WAIT_MS} ms`,);
  }

  /**
   File GitHub Actions reads to pass variables to later workflow steps.
   */
  const { GITHUB_ENV: environmentFile, } = process.env;
  if (environmentFile === undefined) {
    throw new Error('GITHUB_ENV is not set, so later steps cannot receive the user manager environment',);
  }
  await appendFile(
    environmentFile,
    `XDG_RUNTIME_DIR=${runtime}\nDBUS_SESSION_BUS_ADDRESS=unix:path=${bus}\n`,
  );
}

try {
  await publishUserManagerEnvironment();
} catch (error) {
  console.error(error,);
  process.exitCode = 1;
}
