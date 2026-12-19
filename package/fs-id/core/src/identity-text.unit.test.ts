import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  assertFsId,
  isFsId,
} from '../dist/final/node/index.mjs';

/**
 One identity of every mechanism.
 */
const IDENTITIES: readonly string[] = [
  'fs-uuid_abcd',
  'volume-uuid_abcd',
  'volume-serial_1a2b-3c4d',
  'zfs-fsid_9979e8b900c1ddb3',
  'f-fsid_abcd',
  'device-number_1',
];

/**
 Texts that are no identity; the last one would be cut to a valid one by C.
 */
const OTHER_TEXTS: readonly string[] = [
  '',
  'abcd',
  'unknown_abcd',
  'fs-uuid_',
  'fs-uuid_-',
  'fs-uuid_a:b',
  'fs-uuid_ABCD',
  'fs-uuid_é',
  'fs-uuid_abcd\0',
];

await describe({
  name: '',
  children: [
    describe({
      name: isFsId.name,
      children: [
        ...IDENTITIES.map(function acceptedTest(text,) {
          return it({
            name: `accepts ${text}`,
            fn: async () => {
              expect(isFsId(text,),).toBe(true,);
            },
          },);
        },),
        ...OTHER_TEXTS.map(function refusedTest(text,) {
          return it({
            name: `refuses ${JSON.stringify(text,)}`,
            fn: async () => {
              expect(isFsId(text,),).toBe(false,);
            },
          },);
        },),
      ],
    },),
    describe({
      name: assertFsId.name,
      children: [
        it({
          name: 'passes an identity and throws for other text',
          fn: async () => {
            expect(() => assertFsId('fs-uuid_abcd',),).not.toThrow();
            expect(() => assertFsId('fs-uuid_a:b',),).toThrow(TypeError,);
          },
        },),
      ],
    },),
  ],
},);
