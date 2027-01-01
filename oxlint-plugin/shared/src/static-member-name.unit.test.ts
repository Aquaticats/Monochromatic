import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  NO_STATIC_MEMBER_NAME,
  staticMemberName,
} from '../dist/final/node/index.mjs';

await describe({
  name: '',
  children: [
    describe({
      name: staticMemberName.name,
      children: [
        it({
          name: 'reads the identifier name of a non-computed member',
          fn: async () => {
            expect(staticMemberName({
              member: {
                computed: false,
                property: {
                  type: 'Identifier',
                  name: 'push',
                },
              },
            },),).toBe('push',);
          },
        },),
        it({
          name: 'rejects a computed identifier member',
          fn: async () => {
            expect(staticMemberName({
              member: {
                computed: true,
                property: {
                  type: 'Identifier',
                  name: 'push',
                },
              },
            },),).toBe(NO_STATIC_MEMBER_NAME,);
          },
        },),
        it({
          name: 'rejects a computed string-literal member',
          fn: async () => {
            expect(staticMemberName({
              member: {
                computed: true,
                property: {
                  type: 'Literal',
                  value: 'push',
                },
              },
            },),).toBe(NO_STATIC_MEMBER_NAME,);
          },
        },),
        it({
          name: 'rejects a private identifier member',
          fn: async () => {
            expect(staticMemberName({
              member: {
                computed: false,
                property: {
                  type: 'PrivateIdentifier',
                  name: 'push',
                },
              },
            },),).toBe(NO_STATIC_MEMBER_NAME,);
          },
        },),
        it({
          name: 'rejects a non-computed literal member and an Identifier without a string name',
          fn: async () => {
            expect(staticMemberName({
              member: {
                computed: false,
                property: {
                  type: 'Literal',
                  value: 'push',
                },
              },
            },),).toBe(NO_STATIC_MEMBER_NAME,);
            expect(staticMemberName({
              member: {
                computed: false,
                property: {
                  type: 'Identifier',
                },
              },
            },),).toBe(NO_STATIC_MEMBER_NAME,);
          },
        },),
      ],
    },),
  ],
},);
