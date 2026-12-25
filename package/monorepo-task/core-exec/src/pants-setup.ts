#!/usr/bin/env node

/**
 The steps of `.github/actions/pants-setup`, one per word: `versions`, `node`, `pnpm`, `pants`, `install` and
 `install-filtered`.

 The action runs right after checkout, so the first two words run on the Node the runner image carries, from source, by type
 stripping (Node 22.18 or later), and the program imports only `node:` modules and sibling files that do. Each step reads
 what it needs from the environment the action gives it.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/pants-setup.ts versions
 ```
 */

import {
  failWith,
  runStep,
} from './github-actions-step-support.ts';
import { installNode, } from './pants-setup-node.ts';
import { installPants, } from './pants-setup-pants.ts';
import {
  installFilteredPart,
  installPnpm,
  installWorkspace,
} from './pants-setup-pnpm.ts';
import { resolveVersions, } from './pants-setup-versions.ts';

/**
 The work of each word.
 */
const STEPS: ReadonlyMap<string, () => Promise<void>> = new Map([
  [
    'versions',
    resolveVersions,
  ],
  [
    'node',
    installNode,
  ],
  [
    'pnpm',
    installPnpm,
  ],
  [
    'pants',
    installPants,
  ],
  [
    'install',
    installWorkspace,
  ],
  [
    'install-filtered',
    installFilteredPart,
  ],
],);

await runStep(async function runNamedStep() {
  /**
   The word the action passed.
   */
  const name = process.argv[2] ?? '';
  /**
   Its work.
   */
  const step = STEPS.get(name,);
  if (step === undefined)
    failWith({
      message: `::error::pants-setup: unknown step '${name}'. The words are: ${[...STEPS.keys(),].join(', ',)}.`,
      status: 1,
    },);
  await step();
},);
