/**
 What `mvm list` prints when two rows carry one name: the provider's identifier at
 the end of each of those rows, so a person with two machines of one name can tell
 them apart, and on no other row.

 Every case runs the built `mvm` against the cloud stand-in of
 `fixture.cloud-api-stand-in.ts`, which holds the project the case wrote, so no
 request leaves this machine and no instance exists anywhere.

 @module
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createSandbox,
  runCli,
} from './fixture.cli-harness.ts';
import {
  ovhEnv,
  prepareCloud,
} from './fixture.cloud-cli-harness.ts';
import { it, } from './fixture.test-limits.ts';

//region Fixtures

/**
 The words that name the OVHcloud backend in a run's argument list.
 */
const OVH_BACKEND: readonly string[] = [
  '--backend',
  'ovh',
];

/**
 The rows of a listing one round's prefix answers for, in the order it printed them.

 @param listing - what `mvm list` printed

 @param prefix - the letters the round's machines begin with

 @returns the printed lines that begin with those letters

 @example
 ```ts
 const rows = roundRows({ listing: printed, prefix: 'yd-' });
 ```
 */
function roundRows({
  listing,
  prefix,
}: {
  readonly listing: string;
  readonly prefix: string;
},): readonly string[] {
  return listing.split('\n',)
    .filter(function isThisRounds(line,) {
      return line.startsWith(prefix,);
    },);
}

//endregion Fixtures

await describe({
  name: 'mvm list shows a shared name\'s identifier',
  concurrency: 1,
  children: [
    it({
      name: 'prints the identifier at the end of each row whose name another row also holds, and on no other row',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareCloud({
          machines: { instances: [
            {
              id: 'i-dev-one',
              name: 'mvm-yd-dev',
            },
            {
              id: 'i-dev-two',
              name: 'mvm-yd-dev',
            },
            {
              id: 'i-build',
              name: 'mvm-yd-build',
            },
          ], },
          sandbox,
        },);
        const listed = await runCli({
          args: ['list',],
          backendWords: OVH_BACKEND,
          env: ovhEnv({ state, },),
          sandbox,
        },);
        expect(listed.exitCode,).toBe(0,);
        const rows = roundRows({
          listing: listed.stdout,
          prefix: 'yd-',
        },);
        expect(rows,).toHaveLength(3,);
        // Both rows of the shared name end in their own identifier, so the two are
        // told apart by something a command takes.
        expect(rows[0]?.endsWith('  i-dev-one',),).toBe(true,);
        expect(rows[0]?.startsWith('yd-dev ',),).toBe(true,);
        expect(rows[1]?.endsWith('  i-dev-two',),).toBe(true,);
        expect(rows[1]?.startsWith('yd-dev ',),).toBe(true,);
        // The name no other row holds prints no identifier at all.
        expect(rows[2],).not.toContain('i-build',);
        expect(rows[2],).toContain('yd-build',);
      },
    },),
    it({
      name: 'prints no identifier where the prefix leaves the other machine of the name out of the listing',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareCloud({
          machines: { instances: [
            {
              id: 'i-dev-this-round',
              name: 'mvm-yd-dev',
            },
            {
              id: 'i-dev-other-round',
              name: 'mvm-ze-dev',
            },
          ], },
          sandbox,
        },);
        const listed = await runCli({
          args: [
            'list',
            '--prefix',
            'yd-',
          ],
          backendWords: OVH_BACKEND,
          env: ovhEnv({ state, },),
          sandbox,
        },);
        expect(listed.exitCode,).toBe(0,);
        const rows = roundRows({
          listing: listed.stdout,
          prefix: 'yd-',
        },);
        expect(rows,).toHaveLength(1,);
        // The row stands alone in this listing, so it prints no identifier, and the
        // machine it shares its name with is counted and never named.
        expect(rows[0],).not.toContain('i-dev-this-round',);
        expect(listed.stderr,).toContain('1 left out',);
      },
    },),
  ],
},);
