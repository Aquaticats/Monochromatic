/**
 Tests for `resolveReference`: local references under the dist root resolve to
 an absolute path, references that climb out of the root or leave it by scheme
 return `UNRESOLVABLE_REFERENCE`, and a filename that merely begins with two
 dots is not mistaken for the parent-directory segment.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  resolveReference,
  UNRESOLVABLE_REFERENCE,
} from '../dist/final/node/resolve.mjs';

/** Absolute dist root all cases resolve against. */
const ROOT = '/srv/dist';

/** Absolute path of a page directly under the root. */
const ROOT_PAGE = '/srv/dist/index.html';

/** Absolute path of a page inside a subdirectory of the root. */
const NESTED_PAGE = '/srv/dist/pages/index.html';

await describe({
  name: '',
  children: [
    describe({
      name: resolveReference.name,
      children: [
        //region Files whose name starts with two dots

        it({
          name: 'resolves a dot-dot-prefixed filename directly under the root',
          fn: async () => {
            expect(
              resolveReference({
                root: ROOT,
                fromFile: ROOT_PAGE,
                ref: '..logo.png',
              },),
            ).toBe('/srv/dist/..logo.png',);
          },
        },),

        it({
          name: 'resolves a dot-dot-prefixed filename from a nested page',
          fn: async () => {
            expect(
              resolveReference({
                root: ROOT,
                fromFile: NESTED_PAGE,
                ref: '../..logo.png',
              },),
            ).toBe('/srv/dist/..logo.png',);
          },
        },),

        //endregion Files whose name starts with two dots

        //region Root containment

        it({
          name: 'rejects a relative reference that climbs out of the root',
          fn: async () => {
            expect(
              resolveReference({
                root: ROOT,
                fromFile: ROOT_PAGE,
                ref: '../outside.png',
              },),
            ).toBe(UNRESOLVABLE_REFERENCE,);
          },
        },),

        it({
          name: 'rejects the bare parent-directory segment from the root',
          fn: async () => {
            expect(
              resolveReference({
                root: ROOT,
                fromFile: ROOT_PAGE,
                ref: '..',
              },),
            ).toBe(UNRESOLVABLE_REFERENCE,);
          },
        },),

        it({
          name: 'resolves a root-absolute reference under the root',
          fn: async () => {
            expect(
              resolveReference({
                root: ROOT,
                fromFile: NESTED_PAGE,
                ref: '/assets/logo.png',
              },),
            ).toBe('/srv/dist/assets/logo.png',);
          },
        },),

        it({
          name: 'rejects an external scheme reference',
          fn: async () => {
            expect(
              resolveReference({
                root: ROOT,
                fromFile: ROOT_PAGE,
                ref: 'https://cdn.example.com/logo.png',
              },),
            ).toBe(UNRESOLVABLE_REFERENCE,);
          },
        },),

        //endregion Root containment
      ],
    },),
  ],
},);
