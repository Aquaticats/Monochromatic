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

import { appendFileSync, statSync, } from 'node:fs';
import { userInfo, } from 'node:os';

/**
 The wait bound in milliseconds: enough for logind to start the lingering manager and its bus socket.
 */
const BUS_WAIT_MS = 60_000;

/**
 Whether one path is a socket.

 @param path - the path to inspect

 @returns whether `path` exists and is a socket
 */
function isSocket(path: string,): boolean {
  try {
    return statSync(path,).isSocket();
  } catch {
    return false;
  }
}

/**
 Waits for the user bus socket, then writes the two environment lines the later steps need.

 @throws {Error} When the bus socket does not appear within {@link BUS_WAIT_MS}, or `GITHUB_ENV` is unset
 */
async function publishUserManagerEnvironment(): Promise<void> {
  const runtime = `/run/user/${userInfo().uid}`;
  const bus = `${runtime}/bus`;
  const deadline = Date.now() + BUS_WAIT_MS;
  while (!isSocket(bus,) && Date.now() < deadline) {
    await new Promise(function wait(resolve,) {
      setTimeout(resolve, 1_000,);
    },);
  }
  if (!isSocket(bus,)) {
    throw new Error(`the lingering user manager's bus socket ${bus} did not appear within ${BUS_WAIT_MS} ms`,);
  }
  const environmentFile = process.env.GITHUB_ENV;
  if (environmentFile === undefined) {
    throw new Error('GITHUB_ENV is not set, so later steps cannot receive the user manager environment',);
  }
  appendFileSync(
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
