#!/usr/bin/env node

/**
 Installs the timer that stops Namespace's machines shortly before the plan is used up: renders the two unit files into
 `~/.config/systemd/user` and enables the timer without reloading the user manager, for the reason that
 `daily-update-timer-install-logic.ts` gives. Run it from the main checkout, whose path the units name.

 After a change of a unit file, stop the timer first (`systemctl --user stop namespace-plan-limit.timer`), so the manager
 lets go of its older copy.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/namespace-plan-limit-install.ts
 ```

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  findOnPath,
  outputOf,
  renderUnit,
  requireMainCheckout,
  UNIT_SOURCE_DIRECTORY,
} from './daily-update-timer-install-units.ts';

/**
 The timer unit.
 */
const TIMER = 'namespace-plan-limit.timer';
/**
 The main checkout.
 */
const repository = process.cwd();
await requireMainCheckout(repository,);
/**
 Where the user manager reads its units.
 */
const unitDirectory = join(
  homedir(),
  '.config',
  'systemd',
  'user',
);
await mkdir(
  unitDirectory,
  { recursive: true, },
);
/**
 The values of the placeholders.
 */
const values = {
  REPOSITORY: repository,
  HOME: homedir(),
  NODE: await findOnPath('node',),
};
await Promise.all([
  'namespace-plan-limit.service',
  TIMER,
].map(async function install(name,): Promise<void> {
  await writeFile(
    join(
      unitDirectory,
      name,
    ),
    renderUnit({
      template: await readFile(
        join(
          repository,
          UNIT_SOURCE_DIRECTORY,
          name,
        ),
        'utf8',
      ),
      values,
    },),
  );
},),);
await outputOf({
  program: 'systemctl',
  args: [
    '--user',
    'enable',
    '--no-reload',
    '--now',
    TIMER,
  ],
},);
process.stdout
  .write(`${TIMER} is enabled: ${await outputOf({
    program: 'systemctl',
    args: [
      '--user',
      'show',
      TIMER,
      '--property=ActiveState,NextElapseUSecRealtime',
    ],
  },)}\n`,);
