/**
 The values a brief carries, and the reading of each of them: the keys, the kinds, the branch types, the `sized_as` texts and the two
 lists a brief holds.

 Every value here is a stand-in of a test's own: the shape is the session's, and no record of this repository decides it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  BRIEF_BRANCH_TYPES,
  BRIEF_KINDS,
  BRIEF_KEYS,
  BRIEF_SIZED_AS_TEXTS,
  branchTypeIn,
  kindIn,
  listOfNamesIn,
  sizedAsIn,
  textIn,
} from '../dist/final/node/index.mjs';

await describe({
  name: '',
  children: [
    describe({
      name: 'the shape a brief carries',
      children: [
        it({
          name: 'names the nine keys every brief carries, and the two kinds, five branch types and two sized_as texts it reads',
          fn: async () => {
            expect([...BRIEF_KEYS,],).toEqual([
              'kind',
              'name',
              'branch_type',
              'title',
              'body',
              'report',
              'files',
              'waits_for',
              'sized_as',
            ],);
            expect([...BRIEF_KINDS,],).toEqual(['wrapper-rented', 'driver-host',],);
            expect([...BRIEF_BRANCH_TYPES,],).toEqual(['fix', 'feat', 'test', 'refactor', 'docs',],);
            expect([...BRIEF_SIZED_AS_TEXTS,],).toEqual(['fix with a control', 'cheapest safe change and one control',],);
          },
        },),
      ],
    },),
    describe({
      name: textIn.name,
      children: [
        it({
          name: 'reads text, and nothing from a value that is empty, blank or no text at all',
          fn: async () => {
            expect(textIn({ value: 'a-round', },),).toEqual({ text: 'a-round', },);
            expect(textIn({ value: '', },),).toEqual({},);
            expect(textIn({ value: '   ', },),).toEqual({},);
            expect(textIn({ value: 7, },),).toEqual({},);
            expect(textIn({ value: undefined, },),).toEqual({},);
          },
        },),
      ],
    },),
    describe({
      name: kindIn.name,
      children: [
        it({
          name: 'reads each kind this package has, and nothing from a kind it does not read',
          fn: async () => {
            expect(kindIn({ value: 'wrapper-rented', },),).toEqual({ kind: 'wrapper-rented', },);
            expect(kindIn({ value: 'driver-host', },),).toEqual({ kind: 'driver-host', },);
            expect(kindIn({ value: 'wide', },),).toEqual({},);
            expect(kindIn({ value: '', },),).toEqual({},);
            expect(kindIn({ value: 4, },),).toEqual({},);
          },
        },),
      ],
    },),
    describe({
      name: branchTypeIn.name,
      children: [
        ...BRIEF_BRANCH_TYPES.map(function readsOne(branchType,) {
          return it({
            name: `reads ${branchType} as a branch type this package has`,
            fn: async () => {
              expect(branchTypeIn({ value: branchType, },),).toEqual({ branchType, },);
            },
          },);
        },),
        it({
          name: 'reads nothing from a branch type it does not have',
          fn: async () => {
            expect(branchTypeIn({ value: 'chore', },),).toEqual({},);
            expect(branchTypeIn({ value: undefined, },),).toEqual({},);
          },
        },),
      ],
    },),
    describe({
      name: sizedAsIn.name,
      children: [
        it({
          name: 'reads each text a brief may size its remedy as, and nothing from another',
          fn: async () => {
            expect(sizedAsIn({ value: 'fix with a control', },),).toEqual({ sizedAs: 'fix with a control', },);
            expect(sizedAsIn({ value: 'cheapest safe change and one control', },),).toEqual({ sizedAs: 'cheapest safe change and one control', },);
            expect(sizedAsIn({ value: 'a fix', },),).toEqual({},);
            expect(sizedAsIn({ value: null, },),).toEqual({},);
          },
        },),
      ],
    },),
    describe({
      name: listOfNamesIn.name,
      children: [
        it({
          name: 'reads a list of names, the empty list included',
          fn: async () => {
            expect(listOfNamesIn({ value: ['a.ts', 'b.ts',], },),).toEqual({ names: ['a.ts', 'b.ts',], },);
            expect(listOfNamesIn({ value: [], },),).toEqual({ names: [], },);
          },
        },),
        it({
          name: 'reads nothing from a value that is no list, or a list holding no name',
          fn: async () => {
            expect(listOfNamesIn({ value: 'a.ts', },),).toEqual({},);
            expect(listOfNamesIn({ value: ['a.ts', '',], },),).toEqual({},);
            expect(listOfNamesIn({ value: ['a.ts', 7,], },),).toEqual({},);
            expect(listOfNamesIn({ value: undefined, },),).toEqual({},);
          },
        },),
      ],
    },),
  ],
},);
