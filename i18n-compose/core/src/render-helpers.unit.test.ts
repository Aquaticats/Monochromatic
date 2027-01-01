/**
 Tests for `applyCapitalization` and `joinTokens`.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  applyCapitalization,
  joinTokens,
} from '../dist/final/neutral/index.mjs';

await describe({
  name: '',
  children: [
    describe({
      name: applyCapitalization.name,
      children: [
        it({
          name: 'preserves text when mode is preserve',
          fn: async () => {
            expect(
              applyCapitalization({ text: 'hello world', mode: 'preserve',
                caseInvariants: new Set(), },),
            )
              .toBe('hello world',);
          },
        },),

        it({
          name: 'uppercases first character when mode is firstLetter',
          fn: async () => {
            expect(
              applyCapitalization({ text: 'hello world', mode: 'firstLetter',
                caseInvariants: new Set(), },),
            )
              .toBe('Hello world',);
          },
        },),

        it({
          name: 'uppercases an astral first character when mode is firstLetter',
          fn: async () => {
            expect(
              applyCapitalization({ text: '\u{10428}tail', mode: 'firstLetter',
                caseInvariants: new Set(), },),
            )
              .toBe('\u{10400}tail',);
          },
        },),

        it({
          name: 'leaves invariant first token untouched',
          fn: async () => {
            expect(
              applyCapitalization({ text: 'I run', mode: 'firstLetter',
                caseInvariants: new Set(['I',],), },),
            )
              .toBe('I run',);
          },
        },),

        it({
          name: 'returns empty string unchanged',
          fn: async () => {
            expect(
              applyCapitalization({ text: '', mode: 'firstLetter',
                caseInvariants: new Set(), },),
            )
              .toBe('',);
          },
        },),
      ],
    },),

    describe({
      name: joinTokens.name,
      children: [
        it({
          name: 'joins truthy tokens with single spaces',
          fn: async () => {
            expect(joinTokens(['Do', 'I', 'have', '1 cat',],),).toBe('Do I have 1 cat',);
          },
        },),

        it({
          name: 'drops empty-string tokens without doubled spaces',
          fn: async () => {
            expect(joinTokens(['Save', '', 'now',],),).toBe('Save now',);
          },
        },),

        it({
          name: 'omits spaces at adjacent CJK token boundaries',
          fn: async () => {
            expect(joinTokens(['我', '有', '1 只猫',],),).toBe('我有 1 只猫',);
          },
        },),

        it({
          name: 'reads an astral CJK code point at the left boundary',
          fn: async () => {
            expect(joinTokens(['\u{20000}', '我',],),).toBe('\u{20000}我',);
          },
        },),

        it({
          name: 'treats an unpaired trailing surrogate as non-CJK',
          fn: async () => {
            expect(joinTokens(['a\u{DC00}', '我',],),).toBe('a\u{DC00} 我',);
          },
        },),

        it({
          name: 'returns empty string for an empty list',
          fn: async () => {
            expect(joinTokens([],),).toBe('',);
          },
        },),
      ],
    },),
  ],
},);
