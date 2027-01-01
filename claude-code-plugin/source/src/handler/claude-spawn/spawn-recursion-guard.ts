/**
 Claude Code uses the shared generation policy with the Claude counter.
 Keep the adapter's names for command and control fixtures.
 */

import {
  SPAWN_COUNTERS,
  type SpawnChainDecision,
  spawnChainDecision as decideSpawn,
} from '@monochromatic-dev/agent-harness-shared-agent-spawn/ts';

import type { Environment, } from './paths.ts';

/**
 Counter inherited only by this product's children.
 */
export const SPAWN_DEPTH_ENV: string = SPAWN_COUNTERS.claude;

/**
 Read the Claude generation and the shared maximum before creating state.

 @param env - environment of the parent Claude session

 @returns next generation or diagnostic explaining why the child cannot launch

 @example
 ```ts
 spawnChainDecision(process.env);
 ```
 */
export function spawnChainDecision(env: Environment,): SpawnChainDecision {
  return decideSpawn({
    product: 'claude',
    env,
  },);
}

export {
  DEFAULT_MAX_SPAWN_DEPTH,
  MAX_SPAWN_DEPTH_ENV,
  maxSpawnDepth,
  spawnDepth,
  type SpawnAllowed,
  type SpawnChainDecision,
  type SpawnRefused,
} from '@monochromatic-dev/agent-harness-shared-agent-spawn/ts';
