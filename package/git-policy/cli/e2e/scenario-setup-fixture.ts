/**
 Setup steps shared by several scenarios:
 trace seeding,
 token-free amend bases,
 and partial staging.

 @module
 */

import {
  editText,
  synthesizeText,
} from './content-fixture.ts';
import {
  hookDisableArguments,
  type HookEvent,
} from './hook-program-fixture.ts';
import { realGit, } from './repository-fixture.ts';
import type { ScenarioContext, } from './scenario-model-fixture.ts';
import type { planTraceOperations, } from './trace-replay-fixture.ts';
import {
  runWrapper,
  writeWorktree,
} from './worker-fixture.ts';

//region Constants

/**
 Every commit hook event the hook scenarios install.
 */
export const ALL_HOOK_EVENTS: readonly HookEvent[] = [
  'pre-commit',
  'prepare-commit-msg',
  'commit-msg',
  'post-commit',
];

/**
 Per-commit change cap for trace replay.
 */
export const TRACE_MAX_CHANGES = 16;

//endregion Constants

//region Setup steps

/**
 Commits trace seed files with real Git before the replay window.
 Seeding bypasses the wrapper and its hooks on purpose:
 it is fixture setup,
 not workload.

 @param context - scenario context

 @param seeds - seed paths

 @example
 ```ts
 await seedTracePaths({ context, seeds });
 ```
 */
export async function seedTracePaths({
  context,
  seeds,
}: Readonly<{
  context: ScenarioContext;
  seeds: ReturnType<typeof planTraceOperations>['seeds'];
}>,): Promise<void> {
  if (seeds.length === 0)
    return;
  await Promise.all(seeds.map(async function seed(entry,) {
    await writeWorktree({
      ...context,
      path: entry.path,
      bytes: synthesizeText({
        random: context.random
          .fork(`seed:${entry.path}`,),
        size: entry.size,
      },),
    },);
  },),);
  await realGit({
    repository: context.repository,
    args: [
      'add',
      '--',
      ...seeds.map(function seedPath(entry,) {
        return entry.path;
      },),
    ],
  },);
  await realGit({
    repository: context.repository,
    args: [
      ...hookDisableArguments(ALL_HOOK_EVENTS,),
      'commit',
      '--quiet',
      '--no-verify',
      '--message',
      'e2e trace seed',
    ],
  },);
  await realGit({
    repository: context.repository,
    args: [
      'push',
      '--quiet',
    ],
  },);
}

/**
 Commits one setup change with real Git so an amend has a token-free commit to replace.

 @param context - scenario context

 @param path - path the setup commit changes

 @returns commit ID of the setup commit an amend may replace

 @example
 ```ts
 await commitAmendBase({ context, path: 'amend.txt' });
 ```
 */
export async function commitAmendBase({
  context,
  path,
}: Readonly<{
  context: ScenarioContext;
  path: string;
}>,): Promise<string> {
  await writeWorktree({
    ...context,
    path,
    bytes: synthesizeText({
      random: context.random
        .fork('amend-base',),
      size: 300,
    },),
  },);
  await realGit({
    repository: context.repository,
    args: [
      ...hookDisableArguments(ALL_HOOK_EVENTS,),
      'commit',
      '--quiet',
      '--no-verify',
      '--message',
      'e2e amend base',
      '--',
      path,
    ],
  },);
  await realGit({
    repository: context.repository,
    args: [
      'push',
      '--quiet',
    ],
  },);
  return (await realGit({
    repository: context.repository,
    args: [
      'rev-parse',
      'HEAD',
    ],
  },)).trim();
}

/**
 Stages new bytes for a path,
 then leaves a different unstaged tail in the worktree.

 @param context - scenario context

 @param path - tracked path

 @example
 ```ts
 await stagePartially({ context, path: 'partial.txt' });
 ```
 */
export async function stagePartially({
  context,
  path,
}: Readonly<{
  context: ScenarioContext;
  path: string;
}>,): Promise<void> {
  /**
   Staged version.
   */
  const staged = synthesizeText({
    random: context.random
      .fork(`${path}:staged`,),
    size: 600,
  },);
  await writeWorktree({
    ...context,
    path,
    bytes: staged,
  },);
  await runWrapper({
    ...context,
    label: `add ${path}`,
    args: [
      'add',
      '--',
      path,
    ],
    mustSucceed: true,
  },);
  context.ledger
    .recordStaged({
      path,
      staged: true,
    },);
  await writeWorktree({
    ...context,
    path,
    bytes: editText({
      random: context.random
        .fork(`${path}:tail`,),
      current: staged,
      added: 2,
      deleted: 0,
    },),
  },);
}

//endregion Setup steps
