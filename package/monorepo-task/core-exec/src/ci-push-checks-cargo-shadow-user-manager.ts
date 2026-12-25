#!/usr/bin/env node

/**
 Publishes the lingering user manager's runtime directory and bus address to later workflow steps.

 The `cargo-shadow-suite` check gives the runner's user manager the io controller and enables linger for the runner's own
 user in the steps before this one, and its delegated-control-group tests need `XDG_RUNTIME_DIR` and
 `DBUS_SESSION_BUS_ADDRESS` to reach that manager. The work is `ci-push-checks-user-manager.ts` beside this file.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ci-push-checks-cargo-shadow-user-manager.ts
 ```
 */

import { publishUserManagerEnvironment, } from './ci-push-checks-user-manager.ts';

try {
  await publishUserManagerEnvironment();
} catch (error) {
  console.error(error,);
  process.exitCode = 1;
}
