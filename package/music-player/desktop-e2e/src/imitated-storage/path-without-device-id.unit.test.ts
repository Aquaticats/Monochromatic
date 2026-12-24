/**
 Tests for cutting the device identifier out of a path. The paths are made-up stand-ins.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { withoutDeviceId, } from './path-without-device-id.ts';

await describe({
  name: withoutDeviceId.name,
  children: [
    it({
      name: 'puts a placeholder for the first identifier only, points after it included',
      fn: async ({ expect, }) => {
        expect(withoutDeviceId('/a/levels-0123456789abcdef-42.1.db-0123456789abcdef-7',),)
          .toBe('/a/levels-<device>db-0123456789abcdef-7',);
      },
    },),
    ...[
      '/a/b',
      '/a-0123456789abcde-1',
      '/a-0123456789abcdeg-1',
      '/a-0123456789abcdef_1',
      '/a-0123456789abcdef-.1',
      '/a-0123456789abcdef-',
    ].map(function unchanged(path,) {
      return it({
        name: `leaves ${path} as it is`,
        fn: async ({ expect, }) => {
          expect(withoutDeviceId(path,),).toBe(path,);
        },
      },);
    },),
  ],
},);
