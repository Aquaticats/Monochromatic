/**
 Controls for the capacity tier of a Beam container: spot first, a dearer tier
 only when the one before has no room, and a tier an offer pinned stays alone.

 The stand-in `beam` command runs no Python and asks no provider anything.

 @module
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createSandbox,
  runCli,
} from '../../fixture.cli-harness.ts';
import { it, } from '../../fixture.test-limits.ts';
import {
  beamEnv,
  type BeamWorld,
  prepareBeamWorld,
  readBeamWorld,
} from '../beam/fixture.beam-world.ts';

/**
 Creates one Beam container against the stand-in.

 @param scenario - what the stand-in answers

 @returns the command's result, the tiers asked and the containers left

 @example
 ```ts
 const { tiers } = await createAtBeam({});
 ```
 */
async function createAtBeam(scenario: Omit<BeamWorld, 'machines'>, rental?: string,) {
  await using sandbox = await createSandbox({},);
  const state = await prepareBeamWorld({
    machines: {},
    sandbox,
    scenario,
  },);
  const result = await runCli({
    args: ['--backend', 'beam-container', 'create', '--vcpus', '4', '--memory', '8', ...(rental === undefined ? [] : ['--rental', rental,]), 'dev-01',],
    backendWords: [],
    env: beamEnv({ state, },),
    sandbox,
  },);
  const world = await readBeamWorld({ state, },);
  return {
    containers: Object.keys(world.containers ?? {},),
    result,
    tiers: (world.containerAsks ?? []).map(function tierOf({ tier, },) {
      return tier;
    },),
  };
}

await describe({
  name: 'the capacity tier of a Beam container',
  children: [
    it({
      name: 'asks for spot and says what an hour costs there',
      fn: async () => {
        const { containers, result, tiers, } = await createAtBeam({},);
        expect(result.exitCode,).toBe(0,);
        expect(tiers,).toEqual(['spot',],);
        expect(containers,).toEqual(['container-mvm-dev-01',],);
        expect(`${result.stdout}${result.stderr}`,).toContain('on the spot tier',);
      },
    },),
    it({
      name: 'asks the next tier when spot has no room',
      fn: async () => {
        const { result, tiers, } = await createAtBeam({ containerTiersWithoutRoom: ['spot',], },);
        expect(result.exitCode,).toBe(0,);
        expect(tiers,).toEqual(['spot', 'shared',],);
        expect(`${result.stdout}${result.stderr}`,).toContain('on the shared tier',);
      },
    },),
    it({
      name: 'asks no dearer tier when the account is full, because the limit counts them all',
      fn: async () => {
        const { containers, result, tiers, } = await createAtBeam({
          containerCreateFails: 'Unable to connect to sandbox: concurrency_limit_reached: cpu quota exceeded',
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(tiers,).toEqual(['spot',],);
        expect(containers,).toEqual([],);
        expect(result.stderr,).toContain('cpu quota exceeded',);
      },
    },),
    it({
      name: 'asks shared for on-demand, names the kind and asks no spot tier',
      fn: async () => {
        const { result, tiers, } = await createAtBeam({}, 'on-demand',);
        expect(result.exitCode,).toBe(0,);
        expect(tiers,).toEqual(['shared',],);
        expect(`${result.stdout}${result.stderr}`,).toContain('on the shared tier',);
        expect(`${result.stdout}${result.stderr}`,).toContain('rented as on-demand',);
        expect(`${result.stdout}${result.stderr}`,).not.toContain('on the spot tier',);
      },
    },),
    it({
      name: 'asks spot alone for spot and refuses when spot has no room',
      fn: async () => {
        const { result, tiers, } = await createAtBeam({ containerTiersWithoutRoom: ['spot',], }, 'spot',);
        expect(result.exitCode,).not.toBe(0,);
        expect(tiers,).toEqual(['spot',],);
        expect(`${result.stdout}${result.stderr}`,).toContain('on the spot tier',);
      },
    },),
    it({
      name: 'ends with what Beam said when no tier has room',
      fn: async () => {
        const { result, tiers, } = await createAtBeam({ containerTiersWithoutRoom: ['spot', 'shared', 'performance',], },);
        expect(result.exitCode,).not.toBe(0,);
        expect(tiers,).toEqual(['spot', 'shared', 'performance',],);
        expect(result.stderr,).toContain('no_spare_capacity',);
      },
    },),
  ],
},);
