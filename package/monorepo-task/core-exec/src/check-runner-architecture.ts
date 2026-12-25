#!/usr/bin/env node

/**
 The "Check the runner architecture" step of a release build: fails unless the runner is the machine the matrix entry
 names, so no later gate checks the wrong build.

 Reads `MACHINE` (the `uname -m` spelling the entry expects) and `ARCH` (the entry's name in the message). Imports only
 `node:` modules and sibling files that do, so it runs on the runner's own Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/check-runner-architecture.ts
 ```
 */

import { machine, } from 'node:os';

import {
  requiredEnvironment,
  say,
} from './github-actions-step-support.ts';

/**
 The machine name this runner reports, as `uname -m` prints it.
 */
const actual = machine();

/**
 The machine name the matrix entry expects.
 */
const expected = requiredEnvironment('MACHINE',);

say(`runner machine: ${actual}, expected: ${expected}`,);
if (actual !== expected) {
  say(`::error::The runner is ${actual}, the matrix entry ${requiredEnvironment('ARCH',)} expects ${expected}.`,);
  process.exitCode = 1;
}
