/**
 What a person meets when `--image` names a property every plain object inherits:
 the command refuses the identifier with the unknown-image sentence that lists the
 built-in images and the custom template path, rather than failing later with a
 bare TypeError about a path argument.

 The command is the built `mvm` in a disposable home with the stand-in host tools
 the package's test harness prepares. No domain, no download and no provider
 request exists in this file, because the refusal stands before anything is made.

 @module
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createSandbox,
  fakeVirshEnv,
  runCli,
} from './fixture.cli-harness.ts';
import { it, } from './fixture.test-limits.ts';

//region Fixtures

/**
 Names that are inherited properties of a plain object rather than registry
 entries: each answers a function from Object.prototype when a lookup by index is
 used alone.
 */
const INHERITED_NAMES: readonly string[] = [
  'constructor',
  'hasOwnProperty',
  'toString',
  'valueOf',
];

//endregion Fixtures

await describe({
  name: 'a create refuses an image identifier a plain object inherits',
  concurrency: 1,
  children: [
    ...INHERITED_NAMES.map(function caseFor(identifier,) {
      return it({
        name: `refuses --image ${identifier} with the unknown-image sentence`,
        fn: async () => {
          await using sandbox = await createSandbox({},);
          const made = await runCli({
            args: [
              'create',
              '--image',
              identifier,
              'dev',
            ],
            env: fakeVirshEnv(sandbox,),
            sandbox,
          },);
          expect(made.exitCode,).toBe(1,);
          expect(made.stderr,).toContain(`unknown image "${identifier}"`,);
          expect(made.stderr,).toContain('Built-in images:',);
          expect(made.stderr,).toContain(`${identifier}.qcow2`,);
        },
      },);
    },),

    it({
      name: 'gives the same unknown-image sentence for a name that is no inherited property either',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const made = await runCli({
          args: [
            'create',
            '--image',
            'no-such-image',
            'dev',
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(made.exitCode,).toBe(1,);
        expect(made.stderr,).toContain('unknown image "no-such-image"',);
        expect(made.stderr,).toContain('Built-in images:',);
      },
    },),
  ],
},);
