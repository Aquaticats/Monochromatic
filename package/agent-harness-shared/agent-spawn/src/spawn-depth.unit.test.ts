/**
 Built counter and depth checks. No test launches a terminal or an agent.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  DEFAULT_MAX_SPAWN_DEPTH,
  MAX_SPAWN_DEPTH_ENV,
  SPAWN_COUNTERS,
  maxSpawnDepth,
  spawnChainDecision,
  spawnDepth,
} from '../dist/final/node/index.mjs';

//region Guard checks

await describe({
  name: spawnChainDecision.name,
  children: [
    it({
      name: 'keeps the two counters separate while applying the same override',
      fn: async () => {
        /**
         A full Pi chain and a fresh Claude chain share an environment.
         */
        const env = {
          [SPAWN_COUNTERS.pi]: String(DEFAULT_MAX_SPAWN_DEPTH,),
          [MAX_SPAWN_DEPTH_ENV]: String(DEFAULT_MAX_SPAWN_DEPTH,),
        };
        expect(spawnChainDecision({ product: 'claude', env, },),).toEqual({ childDepth: 1, },);
        /**
         A refusal explains which limit the process reached.
         */
        const decision = spawnChainDecision({ product: 'pi', env, },);
        if (!('diagnostic' in decision)) throw new Error('Pi accepted another generation',);
        expect(decision.diagnostic,).toContain('spawn-pi',);
        expect(decision.diagnostic,).toContain(MAX_SPAWN_DEPTH_ENV,);
      },
    },),
    it({
      name: 'refuses malformed markers and falls back on invalid limits',
      fn: async () => {
        /**
         A malformed marker on one host must not reset its depth or affect the other host.
         */
        const env = {
          [SPAWN_COUNTERS.pi]: 'broken',
          [SPAWN_COUNTERS.claude]: '1',
          [MAX_SPAWN_DEPTH_ENV]: '2',
        };
        /**
         The diagnostic must identify the actual marker.
         */
        const decision = spawnChainDecision({ product: 'pi', env, },);
        if (!('diagnostic' in decision)) throw new Error('Pi accepted a broken counter',);
        expect(decision.diagnostic,).toContain(SPAWN_COUNTERS.pi,);
        expect(spawnChainDecision({ product: 'claude', env, },),).toEqual({ childDepth: 2, },);
        expect(spawnDepth('  ',),).toBe(0,);
        expect(maxSpawnDepth('bad',),).toBe(DEFAULT_MAX_SPAWN_DEPTH,);
        expect(maxSpawnDepth('0',),).toBe(DEFAULT_MAX_SPAWN_DEPTH,);
        expect(maxSpawnDepth('2',),).toBe(2,);
      },
    },),
  ],
},);

//endregion Guard checks
